//! Reading a Winamp `.wsz` skin pack.
//!
//! A `.wsz` is a zip archive of classic-skin bitmaps plus two text color
//! tables. [`Skin::load`] reads the zip and decodes the uncompressed
//! (`BI_RGB`) 8- and 24-bit BMPs a classic skin uses. The launch reads the pack
//! named by the saved `skin=` path and maps its colors into the chrome palette;
//! no view draws the pack's bitmaps yet. A pack is untrusted input from disk, so
//! [`load_file`] reads it without trusting its path or reported length — a
//! nonblocking open of a regular file, capped in bytes — and the loader caps the
//! archive's entry count and declared sizes and rejects any other BMP depth or
//! compression before allocating pixel storage. The file it reads from disk
//! must be a regular file no larger than the read cap, so a FIFO or an oversized
//! path cannot stall the UI thread or be read without bound.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use crate::regular_file::{open_regular_file, read_bounded};
use crate::report_text::escaped_report_text;

/// The images a classic skin may supply, in canonical lower-case form.
const IMAGE_NAMES: [&str; 15] = [
    "main.bmp",
    "titlebar.bmp",
    "cbuttons.bmp",
    "text.bmp",
    "numbers.bmp",
    "playpaus.bmp",
    "shufrep.bmp",
    "posbar.bmp",
    "volume.bmp",
    "balance.bmp",
    "eqmain.bmp",
    "eq_ex.bmp",
    "pledit.bmp",
    "monoster.bmp",
    "video.bmp",
];

/// The playlist color table.
const PLAYLIST_NAME: &str = "pledit.txt";

/// The visualizer palette.
const VISCOLOR_NAME: &str = "viscolor.txt";

/// The most entries one pack may contain.
const MAX_ENTRIES: usize = 64;

/// The largest declared uncompressed size of one pack entry.
const MAX_ENTRY_BYTES: u64 = 8 * 1024 * 1024;

/// The largest declared uncompressed size of all entries together.
const MAX_TOTAL_BYTES: u64 = 32 * 1024 * 1024;

/// The largest `.wsz` file [`load_file`] will read from disk.
///
/// A classic pack is under a megabyte, and the archive's declared entries are
/// already capped at [`MAX_TOTAL_BYTES`]; this leaves room for the zip's
/// headers and central directory while bounding a path that names an
/// accidental or oversized file before its bytes are read into memory. Both
/// [`load_file`] callers — the launch install in `init_ui` and the Preferences
/// row's check — read the saved path, which can sit in a settings directory a
/// legacy install left group-writable, so a huge file, a device, or a FIFO
/// there must not be read into memory or waited on.
const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;

/// How long a pack load may run before its caller reports the pack as unreadable.
///
/// The read is already capped and the open is nonblocking, but a regular file
/// on a wedged mount (an unresponsive network home directory, say) can still
/// hold a filesystem read forever. The launch's palette load, the Preferences
/// row's check, and the remote `--set-skin` command's canonicalize-and-load all
/// go through [`run_load_within`], so none waits on such a read without a bound.
pub(crate) const LOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// The thread name a bounded pack load carries, so a panic there is attributed
/// to `nostalgia-skin-load` rather than `<unnamed>`.
const LOAD_THREAD_NAME: &str = "nostalgia-skin-load";

/// The most pack-load helpers that may still be stuck in a filesystem call at
/// once.
///
/// A load still blocked at [`LOAD_TIMEOUT`] cannot be cancelled: its helper
/// thread, and the filesystem call it is inside, end only when the wedged
/// mount answers. The launch, every Preferences check, and the remote
/// `--set-skin` command all load through [`run_load_within`], so a mount that
/// wedges every read would otherwise leave one abandoned thread per attempt
/// for the life of the process. Once this many are outstanding, another load
/// is refused at once instead of adding another; the next slot frees when one
/// of the stalled calls finally returns.
const MAX_STALLED_LOADS: usize = 16;

/// The process-wide count of pack-load helpers still inside their load.
static STALLED_LOADS: AtomicUsize = AtomicUsize::new(0);

/// The largest width or height of a decoded BMP, in pixels.
const MAX_DIMENSION: u32 = 4096;

/// A loaded skin pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skin {
    /// The decoded images, keyed by their canonical lower-case file name.
    pub images: BTreeMap<String, Image>,
    /// The colors the pack's `pledit.txt` supplies.
    pub playlist: PlaylistColors,
    /// The `r,g,b` rows from `viscolor.txt`, in file order.
    pub vis: Vec<[u8; 3]>,
}

impl Skin {
    /// Reads a pack from its zip bytes.
    ///
    /// Only `main.bmp` is required; any of [`IMAGE_NAMES`], the playlist
    /// table, and the visualizer palette may be absent. Entry names are
    /// matched case-insensitively and stored in canonical lower-case form.
    ///
    /// # Errors
    ///
    /// Returns [`SkinError`] when `bytes` is not a zip, the pack exceeds an
    /// entry or size cap, an image is not a supported uncompressed BMP, or the
    /// pack has no `main.bmp`.
    pub fn load(bytes: &[u8]) -> Result<Skin, SkinError> {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|error| SkinError::new(None, format!("not a zip archive: {error}")))?;
        if archive.len() > MAX_ENTRIES {
            return Err(SkinError::new(
                None,
                format!(
                    "pack has {} entries, more than the {MAX_ENTRIES} allowed",
                    archive.len()
                ),
            ));
        }

        let mut entries = BTreeMap::new();
        let mut total = 0u64;
        for index in 0..archive.len() {
            let entry = archive
                .by_index_raw(index)
                .map_err(|error| SkinError::new(None, format!("entry {index}: {error}")))?;
            let name = entry
                .name()
                .map_err(|error| {
                    SkinError::new(None, format!("entry {index}: unusable name: {error}"))
                })?
                .to_ascii_lowercase();
            let size = entry.size();
            if size > MAX_ENTRY_BYTES {
                return Err(SkinError::new(
                    Some(&name),
                    format!(
                        "declared size {size} exceeds the {MAX_ENTRY_BYTES}-byte per-entry cap"
                    ),
                ));
            }
            total = total.saturating_add(size);
            if total > MAX_TOTAL_BYTES {
                return Err(SkinError::new(
                    Some(&name),
                    format!("pack's declared size exceeds the {MAX_TOTAL_BYTES}-byte cap"),
                ));
            }
            if is_known(&name) {
                entries.insert(name, (index, size));
            }
        }

        let mut images = BTreeMap::new();
        let mut playlist = PlaylistColors::default();
        let mut vis = Vec::new();
        for (name, (index, size)) in entries {
            let entry = archive.by_index(index).map_err(|error| {
                SkinError::new(Some(&name), format!("could not open entry: {error}"))
            })?;
            let mut data = Vec::new();
            entry
                .take(size + 1)
                .read_to_end(&mut data)
                .map_err(|error| {
                    SkinError::new(Some(&name), format!("could not read entry: {error}"))
                })?;
            if data.len() as u64 > size {
                return Err(SkinError::new(
                    Some(&name),
                    "entry holds more data than its declared size",
                ));
            }
            match name.as_str() {
                PLAYLIST_NAME => playlist = PlaylistColors::parse(&data),
                VISCOLOR_NAME => vis = parse_viscolor(&data),
                _ => {
                    let image = Image::decode(&name, &data)?;
                    images.insert(name, image);
                }
            }
        }

        if !images.contains_key("main.bmp") {
            return Err(SkinError::new(Some("main.bmp"), "pack has no main.bmp"));
        }
        Ok(Skin {
            images,
            playlist,
            vis,
        })
    }
}

/// Reads a pack from the file at `path`.
///
/// This is the launch path's entry point: it reads the file and hands the
/// bytes to [`Skin::load`], naming the path whether the file cannot be read
/// or its bytes are rejected.
///
/// # Errors
///
/// Returns [`SkinError`] when the file cannot be read or [`Skin::load`]
/// rejects its bytes, naming the path in either case. A path that is not a
/// regular file, or whose file is larger than [`MAX_PACK_BYTES`], is reported
/// as unreadable before its contents are read.
pub fn load_file(path: &Path) -> Result<Skin, SkinError> {
    let bytes = read_pack_file(path).map_err(|error| {
        SkinError::new(
            None,
            format!(
                "could not read {}: {error}",
                escaped_report_text(&path.display().to_string())
            ),
        )
    })?;
    Skin::load(&bytes).map_err(|error| error.naming_pack_path(path))
}

/// Runs `load` on a named helper thread and waits at most `timeout` for its
/// result.
///
/// A pack read can sit on a wedged filesystem call that never returns, and a
/// blocking read cannot be cancelled. The helper is therefore abandoned at the
/// deadline — it exits whenever the filesystem call finally returns — and the
/// caller reports the pack as unreadable instead of waiting without a bound.
/// This is the same shape as the audio worker's stream head read and the
/// output-device enumeration: the caller owns a deadline, not a cancel.
///
/// # Errors
///
/// Returns `load`'s own error, a timeout naming the path and the bound, a
/// spawn failure for the helper thread, or a helper that ends without a
/// result.
pub(crate) fn run_load_within<T: Send + 'static>(
    path: &Path,
    timeout: Duration,
    load: impl FnOnce(&Path) -> Result<T, SkinError> + Send + 'static,
) -> Result<T, SkinError> {
    run_load_within_with_cap(
        path,
        timeout,
        load,
        spawn_load,
        MAX_STALLED_LOADS,
        &STALLED_LOADS,
    )
}

/// Starts a pack-load helper through the shared fallible named spawner.
fn spawn_load(work: Box<dyn FnOnce() + Send>) -> io::Result<()> {
    crate::threads::spawn_named(LOAD_THREAD_NAME, work)
}

/// [`run_load_within`] with its spawner, stalled-helper cap, and counter
/// injected, so a test can spend the cap with blocked loads without leaving the
/// process-wide counter nonzero for its siblings, or make the spawn fail.
///
/// A load that finds every slot taken is refused immediately with the cap
/// named, rather than spawning a helper that may never end; the caller reports
/// it like any failed load. A slot is taken before the spawn and freed by
/// [`StalledCallSlot`], so spawn failures and panics cannot leak it.
fn run_load_within_with_cap<T: Send + 'static>(
    path: &Path,
    timeout: Duration,
    load: impl FnOnce(&Path) -> Result<T, SkinError> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>,
    cap: usize,
    active: &'static AtomicUsize,
) -> Result<T, SkinError> {
    if active.fetch_add(1, Ordering::SeqCst) >= cap {
        active.fetch_sub(1, Ordering::SeqCst);
        return Err(SkinError::new(
            None,
            format!(
                "could not read {}: all {cap} skin-pack loads are still stalled; refusing another \
                 until one ends",
                escaped_report_text(&path.display().to_string())
            ),
        ));
    }
    let slot = StalledCallSlot(active);
    let (sender, receiver) = mpsc::channel();
    let owned = path.to_path_buf();
    let work = Box::new(move || {
        let _slot = slot;
        let _ = sender.send(load(&owned));
    });
    if let Err(error) = spawn(work) {
        return Err(SkinError::new(
            None,
            format!(
                "could not read {}: starting the load thread failed: {error}",
                escaped_report_text(&path.display().to_string())
            ),
        ));
    }
    match receiver.recv_timeout(timeout) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(SkinError::new(
            None,
            format!(
                "could not read {}: the load did not finish within {timeout:?}",
                escaped_report_text(&path.display().to_string())
            ),
        )),
        Err(RecvTimeoutError::Disconnected) => Err(SkinError::new(
            None,
            format!(
                "could not read {}: the load thread ended without a result",
                escaped_report_text(&path.display().to_string())
            ),
        )),
    }
}

/// Frees one stalled-call slot when its helper ends, whether the load returns
/// a result, fails, or unwinds. The spawn-failure path drops the closure before
/// any thread runs, and this guard with it.
struct StalledCallSlot(&'static AtomicUsize);

impl Drop for StalledCallSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Canonicalizes a skin pack path and loads the file it names.
///
/// The returned path is absolute and names the same file the load read, so a
/// caller that saves it can launch from any directory and still reach the
/// pack. A path that cannot be canonicalized is reported as unreadable, naming
/// the typed path.
///
/// The returned path must also be valid UTF-8: the remote command carries it
/// on a UTF-8 line and the settings file stores it as text, so a lossy
/// conversion would save a path that the next launch cannot reopen. A
/// canonical path that is not valid UTF-8 is refused here instead.
///
/// The canonicalize and load run together on [`run_load_within`]'s helper
/// thread and are bounded by [`LOAD_TIMEOUT`]: a regular file on a wedged
/// mount can hold either step forever, and the remote-control command that
/// calls this must report a refused pack instead of hanging.
///
/// # Errors
///
/// Returns [`SkinError`] when the path cannot be canonicalized, when the
/// canonical path is not valid UTF-8, when the file it names cannot be read,
/// when [`Skin::load`] rejects its bytes, or when the whole step does not
/// finish within [`LOAD_TIMEOUT`].
pub(crate) fn canonical_pack_path(path: &Path) -> Result<PathBuf, SkinError> {
    canonical_pack_path_within(path, LOAD_TIMEOUT, |canonical| {
        load_file(canonical).map(|_skin| ())
    })
}

/// [`canonical_pack_path`] with the pack load and the bound injected, so a test
/// can prove a load that never returns is reported at the bound instead of
/// holding the remote-control command forever. The Preferences row calls it too,
/// with its own load and bound, so the path it saves is the canonical path that
/// check read rather than the text typed into the box.
pub(crate) fn canonical_pack_path_within(
    path: &Path,
    timeout: Duration,
    load: impl FnOnce(&Path) -> Result<(), SkinError> + Send + 'static,
) -> Result<PathBuf, SkinError> {
    run_load_within(path, timeout, move |typed| {
        let canonical = canonicalize_pack_path(typed)?;
        load(&canonical)?;
        Ok(canonical)
    })
}

/// The canonical absolute path `path` names, refusing one that is not valid
/// UTF-8 because the remote-control line and the `skin=` setting carry text.
fn canonicalize_pack_path(path: &Path) -> Result<PathBuf, SkinError> {
    let canonical = path.canonicalize().map_err(|error| {
        SkinError::new(
            None,
            format!(
                "could not read {}: {error}",
                escaped_report_text(&path.display().to_string())
            ),
        )
    })?;
    let canonical_text = canonical.to_str().ok_or_else(|| {
        SkinError::new(
            None,
            "its canonical path is not valid UTF-8, so the remote-control line cannot name it; \
             the saved skin is unchanged"
                .to_string(),
        )
    })?;
    if canonical_text.chars().any(char::is_control) {
        return Err(SkinError::new(
            None,
            "its canonical path carries a control character, so the settings file and \
             remote-control line cannot name it; the saved skin is unchanged"
                .to_string(),
        ));
    }
    Ok(canonical)
}

/// Reads a pack file without trusting its path or reported length.
///
/// The open is nonblocking on Unix and the metadata comes from the opened
/// handle, so a path swapped between naming and opening still cannot make the
/// read block on a FIFO, and a character device such as `/dev/zero` is refused
/// rather than read forever. [`read_bounded`] enforces [`MAX_PACK_BYTES`] on
/// both the reported and the actual length, so a file whose reported length is
/// unreliable (a device may report zero) is still bounded.
fn read_pack_file(path: &Path) -> io::Result<Vec<u8>> {
    let (file, metadata) = open_regular_file(path, "the skin pack path is not a regular file")?;
    read_bounded(file, metadata.len(), MAX_PACK_BYTES, oversized_pack_error)
}

/// The error for a pack file larger than [`MAX_PACK_BYTES`], naming the cap so
/// the launch and Preferences reports explain why the file was not read. When
/// `observed` carries the opened file's reported length the message names that
/// size too, so an oversized pack reads as a concrete file size rather than
/// only as a cap it passed.
fn oversized_pack_error(observed: Option<u64>) -> io::Error {
    let cap_mib = MAX_PACK_BYTES / (1024 * 1024);
    let reason = match observed {
        Some(bytes) => format!("the skin pack is {bytes} bytes, larger than the {cap_mib} MiB cap"),
        None => format!("the skin pack is larger than the {cap_mib} MiB cap"),
    };
    io::Error::new(io::ErrorKind::InvalidData, reason)
}
fn is_known(name: &str) -> bool {
    IMAGE_NAMES.contains(&name) || name == PLAYLIST_NAME || name == VISCOLOR_NAME
}

mod colors;
mod image;
#[cfg(test)]
mod tests;

pub use colors::PlaylistColors;
use colors::parse_viscolor;
pub use image::Image;

/// A pack could not be loaded.
///
/// The message names the offending entry when the problem belongs to one;
/// both that entry name and a path the reason quotes are debug-escaped,
/// since both are file text that reaches the terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkinError {
    entry: Option<String>,
    reason: String,
}

impl SkinError {
    fn new(entry: Option<&str>, reason: impl Into<String>) -> Self {
        Self {
            entry: entry.map(str::to_string),
            reason: reason.into(),
        }
    }

    /// Returns this failure with `path` named as the pack that could not be
    /// read, so a decode failure says which file it came from as well as
    /// which entry (or pack-level reason) was rejected. [`load_file`] applies
    /// it to every error [`Skin::load`] returns. The path is debug-escaped
    /// like the file-read reports: it is file text headed for the terminal.
    fn naming_pack_path(mut self, path: &Path) -> Self {
        self.reason = format!(
            "could not read {}: {}",
            escaped_report_text(&path.display().to_string()),
            self.reason
        );
        self
    }
}

impl fmt::Display for SkinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.entry {
            Some(entry) => write!(
                formatter,
                "skin entry {}: {}",
                escaped_report_text(entry),
                self.reason
            ),
            None => write!(formatter, "skin pack: {}", self.reason),
        }
    }
}

impl std::error::Error for SkinError {}
