//! The disk persistence tier for fetched cover art: a bounded store for one
//! file, `artwork-cache.bin`, beside the settings file, so File info serves
//! covers across restarts and offline.
//!
//! The in-memory cache in [`crate::artwork`] is per process: every relaunch
//! refetches the covers of every album the user reopens, and an offline launch
//! shows none of them. This module gives successful fetches a matching
//! persistence tier — a successful fetch writes its bytes here, and opening
//! File info for a track whose cover a previous launch fetched serves them
//! from disk without a network fetch. Permanent misses stay session-scoped in
//! the in-memory cache, as they are today: only successful fetches are stored.
//!
//! The file is resolved exactly like the browse cache
//! ([`crate::settings::cache::BrowseCache::beside_settings`]): the settings
//! file's parent directory, and invalid when no settings path resolves — reads
//! answer `None` and writes do nothing, the same disabled degradation the
//! browse cache takes.
//!
//! The format is length-prefixed binary: a `u32` version and a `u64` entry
//! count header, then per entry a `u64` URL length, the UTF-8 URL, a `u64`
//! byte length, and the image bytes, in insertion order. Every length is
//! checked against the file cap before any allocation; a truncated, oversized,
//! or otherwise malformed file reads as empty — no panic, no partial entries.
//!
//! The store holds at most [`crate::artwork::MAX_ARTWORK_ENTRIES`] (32) entries
//! and at most [`MAX_DISK_BYTES`] (64 MiB) of stored bytes in total; an insert
//! past either evicts oldest-first. A hit never rewrites the file (no LRU
//! promotion).
//!
//! Writes are serialized by one mutex per store — concurrent fetch completions
//! can store at the same time — and land atomically as a temp file plus rename
//! in the settings directory, under the same directory-safety rules
//! [`crate::settings::cache`] applies there (sticky-bit ancestor trust,
//! symlink refusal); a directory that cannot be made safe leaves the store
//! invalid for the launch. A failed store prints one stderr line naming the
//! path and the cause, and the fetch still succeeds with the decoded cover.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::artwork::MAX_ARTWORK_ENTRIES;
use crate::report_text::report_path;
use crate::settings::file_store::{
    create_owner_only_dir, settings_directory_is_private, settings_link_target_directory_if_unsafe,
};
use crate::temp_sibling::temporary_sibling;

/// The name of the cover-art cache file beside the settings file.
pub(crate) const CACHE_FILE_NAME: &str = "artwork-cache.bin";

/// The most stored bytes the cache file may carry in total.
///
/// Each stored cover is one fetched body, bounded by the artwork module's
/// per-image `MAX_ARTWORK_BYTES` cap (8 MiB), so the total bound keeps
/// roughly eight covers' worth of room past the entry bound's typical content
/// and keeps a long-lived file from growing without limit across launches.
const MAX_DISK_BYTES: u64 = 64 * 1024 * 1024;

/// The version of the file format this module writes and accepts. A file
/// carrying another version reads as empty, so a format change cannot serve
/// bytes an older or newer build misparses.
const FORMAT_VERSION: u32 = 1;

/// The fixed header length: a `u32` version and a `u64` entry count.
const HEADER_LEN: usize = 12;

/// The smallest size one entry can have: a URL length, an empty URL, a byte
/// length, and empty bytes — sixteen bytes of length prefixes.
const ENTRY_MIN_LEN: u64 = 16;

/// The store's bounds: the most entries, the most total stored bytes, and the
/// largest file a read will buffer. Production uses the fixed caps above; the
/// tests build a store with smaller bounds so eviction and the oversized-file
/// refusal are exercised without allocating megabytes.
#[derive(Clone, Copy)]
struct Caps {
    entries: usize,
    bytes: u64,
    file: u64,
}

impl Caps {
    /// The production bounds: the in-memory cache's entry cap, [`MAX_DISK_BYTES`],
    /// and a file cap that leaves room for the header and every entry's length
    /// prefixes on top of the stored-byte bound.
    fn production() -> Self {
        Self {
            entries: MAX_ARTWORK_ENTRIES,
            bytes: MAX_DISK_BYTES,
            file: MAX_DISK_BYTES + HEADER_LEN as u64 + ENTRY_MIN_LEN * MAX_ARTWORK_ENTRIES as u64,
        }
    }
}

/// The process-wide store the fetch path consults and writes to, built at
/// startup from the resolved settings path (see [`configure`]).
static GLOBAL: OnceLock<ArtworkDisk> = OnceLock::new();

/// Hands the resolved settings path to the process-wide store at startup.
///
/// The store resolves [`CACHE_FILE_NAME`] in the settings file's directory,
/// exactly like the browse cache; a path that does not resolve leaves the
/// store disabled for the launch. The first call wins, so a launch that wires
/// the store twice keeps the first wiring.
pub(crate) fn configure(settings_path: Option<&Path>) {
    let _ = GLOBAL.set(ArtworkDisk::beside_settings(settings_path));
}

/// The process-wide store the artwork fetch path consults and writes to.
///
/// Before [`configure`] runs, the store is the disabled one: reads answer
/// `None` and writes do nothing, so the fetch path behaves exactly as it does
/// with no settings file.
pub(crate) fn global() -> &'static ArtworkDisk {
    GLOBAL.get_or_init(|| ArtworkDisk::beside_settings(None))
}

/// A bounded disk store for one cover-art cache file.
pub(crate) struct ArtworkDisk {
    path: Option<PathBuf>,
    caps: Caps,
    /// Serializes the read-merge-write of every store — concurrent fetch
    /// completions cannot interleave one store's read with another's
    /// unpublished write — and records whether the settings directory failed a
    /// safety guard, which leaves the store invalid for the launch.
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// Set when the settings directory could not be made safe: the store
    /// stops reading and writing for the launch, like a disabled store.
    invalid: bool,
}

impl ArtworkDisk {
    /// A store for [`CACHE_FILE_NAME`] in the directory of `settings_path`,
    /// resolved exactly like
    /// [`crate::settings::cache::BrowseCache::beside_settings`]: the settings
    /// file's parent directory, and `None` — a disabled store — when no
    /// settings path or no parent directory resolves.
    pub(crate) fn beside_settings(settings_path: Option<&Path>) -> Self {
        let path = settings_path
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(|dir| dir.join(CACHE_FILE_NAME));
        Self::with_path_and_caps(path, Caps::production())
    }

    /// A store for `path` with the production bounds.
    fn with_path_and_caps(path: Option<PathBuf>, caps: Caps) -> Self {
        Self {
            path,
            caps,
            state: Mutex::new(State::default()),
        }
    }

    /// The stored cover bytes for `url`, or `None` when the store is disabled,
    /// its directory is unsafe, the file is missing, the file does not hold
    /// `url`, or the file is malformed or oversized and reads as empty. A hit
    /// never rewrites the file, so a disk read leaves no trace on disk.
    pub(crate) fn get(&self, url: &str) -> Option<Vec<u8>> {
        let path = self.path.as_ref()?;
        if self.lock().invalid {
            return None;
        }
        if !read_location_is_safe(path) {
            return None;
        }
        let bytes = read_file(path, self.caps.file)?;
        let entries = parse_entries(&bytes, self.caps.entries)?;
        entries
            .into_iter()
            .find(|(entry_url, _)| entry_url == url)
            .map(|(_, cover)| cover)
    }

    /// Stores `bytes` under `url` in the cache file, replacing any bytes
    /// already stored under `url` and evicting oldest-first past either bound.
    ///
    /// A failed store prints one stderr line naming the path and the cause and
    /// never fails the caller's fetch: cover art is supplementary, and the
    /// cover is shown for this session even when it is not cached for a later
    /// one. A settings directory that cannot be made safe leaves the store
    /// invalid for the launch — later reads answer `None` and later writes do
    /// nothing — while any other write failure is reported and retried by the
    /// next store.
    pub(crate) fn store(&self, url: &str, bytes: &[u8]) {
        let Some(path) = self.path.as_ref() else {
            return;
        };
        let mut state = self.lock();
        if state.invalid {
            return;
        }
        if let Err(error) = prepare_directory(path) {
            eprintln!(
                "cover art will not be saved to {}: {error}; the artwork disk cache is \
                 disabled for this launch",
                report_path(path)
            );
            state.invalid = true;
            return;
        }
        if let Err(error) = self.write_entry(path, url, bytes) {
            eprintln!(
                "could not save cover art to {}: {error}; this cover was not cached for a \
                 later launch",
                report_path(path)
            );
        }
    }

    /// Removes the cache file from the settings directory, so every later
    /// read answers `None` and the next successful store repopulates the file
    /// the way a malformed one's does. A missing file counts as success; any
    /// other delete failure prints one stderr line naming the path and the
    /// cause and leaves the caller unaffected, mirroring `store`'s
    /// write-failure report. With no settings path resolved, an invalid store, or
    /// a location `read_location_is_safe` would not trust, clear is a silent
    /// no-op: the store never deletes through a location it would not read
    /// from either.
    pub(crate) fn clear(&self) {
        let Some(path) = self.path.as_ref() else {
            return;
        };
        let state = self.lock();
        if state.invalid {
            return;
        }
        if !read_location_is_safe(path) {
            return;
        }
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => eprintln!(
                "could not clear the cover art cache at {}: {error}; the saved covers stay \
                 until a later clear removes them",
                report_path(path)
            ),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        crate::mutex::lock(&self.state)
    }

    /// Reads the file's entries, upserts `url`, enforces both bounds, and
    /// writes the whole store back atomically.
    fn write_entry(&self, path: &Path, url: &str, bytes: &[u8]) -> io::Result<()> {
        let mut entries = read_file(path, self.caps.file)
            .and_then(|file| parse_entries(&file, self.caps.entries))
            .unwrap_or_default();
        match entries.iter_mut().find(|(entry_url, _)| entry_url == url) {
            Some((_, stored)) => *stored = bytes.to_vec(),
            None => entries.push((url.to_string(), bytes.to_vec())),
        }
        evict_oldest(&mut entries, self.caps);
        write_atomic(path, &serialize(&entries))
    }
}

/// Removes entries oldest-first while the store is past either bound, so a
/// store over the entry cap or the total-byte cap shrinks back inside both.
/// An entry that alone exceeds the byte bound is evicted too — the bound
/// wins, and the fetch it belongs to still succeeded for this session.
fn evict_oldest(entries: &mut Vec<(String, Vec<u8>)>, caps: Caps) {
    let mut total: u64 = entries
        .iter()
        .map(|(_, bytes)| u64::try_from(bytes.len()).unwrap_or(u64::MAX))
        .sum();
    while !entries.is_empty() && (entries.len() > caps.entries || total > caps.bytes) {
        let (_, oldest) = entries.remove(0);
        total = total.saturating_sub(u64::try_from(oldest.len()).unwrap_or(u64::MAX));
    }
}

/// Renders `entries` in the file format: the version and count header, then
/// per entry the URL length, the UTF-8 URL, the byte length, and the bytes,
/// in insertion order.
fn serialize(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        HEADER_LEN
            + entries
                .iter()
                .map(|(url, bytes)| ENTRY_MIN_LEN as usize + url.len() + bytes.len())
                .sum::<usize>(),
    );
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(
        &u64::try_from(entries.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    for (url, bytes) in entries {
        // The format's length prefixes are `u64` on every platform, so the
        // lengths are widened before they are written.
        out.extend_from_slice(&u64::try_from(url.len()).unwrap_or(u64::MAX).to_le_bytes());
        out.extend_from_slice(url.as_bytes());
        out.extend_from_slice(&u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    out
}

/// Parses the file format into its entries, or `None` when the file is
/// malformed: a short or wrong-version header, a count past the entry cap or
/// past what the file can hold, a length that does not fit the file before it
/// is read, a URL that is not UTF-8, or trailing bytes after the last entry.
/// A malformed file reads as empty — no panic, no partial entries.
fn parse_entries(bytes: &[u8], entry_cap: usize) -> Option<Vec<(String, Vec<u8>)>> {
    if bytes.len() < HEADER_LEN {
        return None;
    }
    let version = u32::from_le_bytes(bytes[..4].try_into().ok()?);
    if version != FORMAT_VERSION {
        return None;
    }
    let count = u64::from_le_bytes(bytes[4..HEADER_LEN].try_into().ok()?);
    // A count past the entry cap is malformed rather than a basis for an
    // allocation: a well-formed file never carries more than the cap.
    if count > u64::try_from(entry_cap).unwrap_or(u64::MAX) {
        return None;
    }
    let mut entries = Vec::new();
    let mut rest = &bytes[HEADER_LEN..];
    for _ in 0..count {
        let (url, after_url) = take_string(rest)?;
        let (cover, after_cover) = take_bytes(after_url)?;
        entries.push((url, cover));
        rest = after_cover;
    }
    if !rest.is_empty() {
        return None;
    }
    Some(entries)
}

/// The leading `u64` length prefix and the bytes after it, or `None` when the
/// prefix does not fit.
fn take_length(bytes: &[u8]) -> Option<(u64, &[u8])> {
    if bytes.len() < 8 {
        return None;
    }
    Some((u64::from_le_bytes(bytes[..8].try_into().ok()?), &bytes[8..]))
}

/// The length-prefixed UTF-8 URL and the bytes after it, or `None` when the
/// length does not fit the file or the URL is not valid UTF-8.
fn take_string(bytes: &[u8]) -> Option<(String, &[u8])> {
    let (len, rest) = take_length(bytes)?;
    let len = usize::try_from(len).ok()?;
    if len > rest.len() {
        return None;
    }
    let (text, rest) = rest.split_at(len);
    Some((std::str::from_utf8(text).ok()?.to_string(), rest))
}

/// The length-prefixed cover bytes and the bytes after them, or `None` when
/// the length does not fit the file. The length is checked against the file
/// before the copy allocates, so a hostile file cannot force a huge
/// allocation.
fn take_bytes(bytes: &[u8]) -> Option<(Vec<u8>, &[u8])> {
    let (len, rest) = take_length(bytes)?;
    let len = usize::try_from(len).ok()?;
    if len > rest.len() {
        return None;
    }
    let (value, rest) = rest.split_at(len);
    Some((value.to_vec(), rest))
}

/// Reads the cache file bounded by `cap`, or `None` when the file is missing,
/// is not a regular file, or is oversized — an oversized file reads as empty
/// rather than being buffered.
fn read_file(path: &Path, cap: u64) -> Option<Vec<u8>> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let reported_len = metadata.len();
    if reported_len > cap {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    crate::regular_file::read_bounded(file, reported_len, cap, |_| {
        io::Error::other("cover-art cache file is oversized")
    })
    .ok()
}

/// Whether a read of `path` may trust its directory: the directory is private,
/// the file is not a symlink another account owns, and a symlink at the file
/// does not point into a directory another account controls. An error or an
/// unsafe location reads as empty; the read path never reports, because a
/// missing cover is already visible as one and the store reports its own
/// write-side failures.
fn read_location_is_safe(path: &Path) -> bool {
    let Some(dir) = path.parent() else {
        return true;
    };
    if !settings_directory_is_private(dir).unwrap_or(false) {
        return false;
    }
    // A symlink at the cache file owned by another account, or pointing into a
    // directory another account controls, is unsafe; the link walk refuses a
    // foreign link as an error and an unsafe target directory as `Some`, so
    // only `Ok(None)` — no link, or a link to a private directory — reads as
    // safe.
    matches!(settings_link_target_directory_if_unsafe(path), Ok(None))
}

/// Applies the browse cache's write-side directory guards to `path`: builds a
/// missing settings tree owner-only, refuses a directory writable by group or
/// other accounts, refuses a cache-file symlink another account owns, and
/// refuses a symlink at the cache file whose target directory is unsafe.
fn prepare_directory(path: &Path) -> io::Result<()> {
    let Some(dir) = path.parent() else {
        return Ok(());
    };
    create_owner_only_dir(dir)?;
    if !settings_directory_is_private(dir)? {
        return Err(io::Error::other(format!(
            "the settings directory {} is writable by group or other accounts",
            report_path(dir)
        )));
    }
    // A symlink at the cache file owned by another account is refused as an
    // error by the link walk below; a link whose target directory another
    // account controls is refused as the unsafe target directory.
    if let Some(directory) = settings_link_target_directory_if_unsafe(path)? {
        return Err(io::Error::other(format!(
            "the link target directory {} for {} is not private",
            report_path(&directory),
            report_path(path)
        )));
    }
    Ok(())
}

/// Replaces `path` with `bytes` by writing a hidden sibling temp file — opened
/// exclusively, so whatever already sits at a drawn sibling name is never
/// truncated or written through — syncing it, and renaming it over the target,
/// so a process killed mid-write leaves the previous file intact. The staged
/// file is published owner-only, whatever the process umask is, because the
/// file holds the user's fetched cover art. A failed write, sync, or rename
/// removes the temp file and reports the error; the parent directory is synced
/// best-effort after the rename, so a failure there does not un-publish a file
/// already in place.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = temporary_sibling(path);
    let result = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        file.sync_all()?;
        std::fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    if result.is_ok() {
        #[cfg(unix)]
        {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            if let Ok(directory) = std::fs::File::open(parent) {
                let _ = directory.sync_all();
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::scratch_dir;

    const URL: &str = "https://example.test/cover.jpg";
    const OTHER_URL: &str = "https://example.test/other.jpg";

    fn store_at(root: &Path) -> ArtworkDisk {
        ArtworkDisk::beside_settings(Some(&root.join("settings.ini")))
    }

    fn cache_file(root: &Path) -> PathBuf {
        root.join("artwork-cache.bin")
    }

    // Criterion 1: a round trip through the file named `artwork-cache.bin`
    // beside the settings file.
    #[test]
    fn storing_a_cover_writes_the_cache_file_beside_the_settings_file_and_reads_back() {
        let root = scratch_dir("disk-round-trip");
        let disk = store_at(&root);
        disk.store(URL, b"cover-bytes");

        assert!(
            cache_file(&root).is_file(),
            "the store must write artwork-cache.bin beside the settings file"
        );
        assert_eq!(
            disk.get(URL).as_deref(),
            Some(&b"cover-bytes"[..]),
            "a stored cover must read back byte for byte"
        );
        assert_eq!(
            disk.get(OTHER_URL),
            None,
            "a URL the store never held must read as a miss"
        );
    }

    // The restart story: a store rebuilt over the same file — a new process —
    // serves the cover a previous launch stored, with no network.
    #[test]
    fn a_store_rebuilt_over_the_same_file_serves_a_previous_launch_s_cover() {
        let root = scratch_dir("disk-restart");
        store_at(&root).store(URL, b"cover-bytes");

        let reopened = store_at(&root);
        assert_eq!(
            reopened.get(URL).as_deref(),
            Some(&b"cover-bytes"[..]),
            "a relaunch must serve the cover the cache file holds"
        );
    }

    // Criterion 4, entry bound: the 33rd distinct cover evicts the
    // first-stored one; the evicted URL reads as a miss on the next open while
    // the newest entry is present.
    #[test]
    fn the_store_holds_at_most_the_entry_cap_and_evicts_the_oldest_first() {
        let root = scratch_dir("disk-entry-cap");
        let disk = store_at(&root);
        for index in 0..=32 {
            disk.store(
                &format!("https://example.test/{index}.jpg"),
                format!("cover-{index}").as_bytes(),
            );
        }

        assert_eq!(
            disk.get("https://example.test/0.jpg"),
            None,
            "the first-stored cover must be evicted by the 33rd"
        );
        assert_eq!(
            disk.get("https://example.test/32.jpg").as_deref(),
            Some(&b"cover-32"[..]),
            "the newest cover must be present"
        );
        // The evicted entry is gone from the file itself, so the next launch
        // agrees: reopening the file sees 32 entries, oldest first out.
        let reopened = store_at(&root);
        assert_eq!(reopened.get("https://example.test/0.jpg"), None);
        assert_eq!(
            reopened.get("https://example.test/1.jpg").as_deref(),
            Some(&b"cover-1"[..]),
            "the second-stored cover must survive the entry bound"
        );
    }

    // Criterion 4, byte bound: a total-bytes overrun evicts oldest-first the
    // same way the entry bound does. The store's bounds are injectable so the
    // eviction is proven without allocating the 64 MiB production bound.
    #[test]
    fn a_total_bytes_overrun_evicts_oldest_first() {
        let root = scratch_dir("disk-byte-cap");
        let caps = Caps {
            entries: 32,
            bytes: 50,
            file: 4096,
        };
        let disk = ArtworkDisk::with_path_and_caps(Some(cache_file(&root)), caps);

        let chunk = |seed: u8| vec![seed; 30];
        disk.store(URL, &chunk(1));
        disk.store(OTHER_URL, &chunk(2));
        // Two 30-byte covers are 60 bytes, past the 50-byte bound: the
        // oldest is evicted, the newest stays.
        assert_eq!(disk.get(URL), None, "the oldest cover must be evicted");
        assert_eq!(
            disk.get(OTHER_URL).as_deref(),
            Some(&chunk(2)[..]),
            "the newest cover must stay inside the bound"
        );

        // A third cover pushes the total past the bound again and evicts the
        // next-oldest, oldest-first.
        disk.store("https://example.test/third.jpg", &chunk(3));
        assert_eq!(disk.get(OTHER_URL), None);
        assert_eq!(
            disk.get("https://example.test/third.jpg").as_deref(),
            Some(&chunk(3)[..])
        );
    }

    // Criterion 5: a truncated, malformed, or oversized cache file yields no
    // cover and no crash, and the next successful fetch repopulates the file.
    #[test]
    fn a_malformed_or_oversized_file_reads_as_empty_and_the_next_store_repopulates_it() {
        let root = scratch_dir("disk-malformed");
        let path = cache_file(&root);

        let valid = serialize(&[(URL.to_string(), b"cover".to_vec())]);
        let mut truncated = valid.clone();
        truncated.truncate(valid.len() - 2);

        let mut wrong_version = Vec::new();
        wrong_version.extend_from_slice(&9_u32.to_le_bytes());
        wrong_version.extend_from_slice(&valid[4..]);

        let mut trailing = valid.clone();
        trailing.push(0);

        let mut count_over_cap = Vec::new();
        count_over_cap.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        count_over_cap.extend_from_slice(&33_u64.to_le_bytes());

        let mut url_len_over_file = Vec::new();
        url_len_over_file.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        url_len_over_file.extend_from_slice(&1_u64.to_le_bytes());
        url_len_over_file.extend_from_slice(&99_u64.to_le_bytes());
        url_len_over_file.extend_from_slice(b"ab");

        let cases: Vec<(&str, Vec<u8>)> = vec![
            ("truncated", truncated),
            ("wrong version", wrong_version),
            ("trailing bytes", trailing),
            ("count past the entry cap", count_over_cap),
            ("URL length past the file", url_len_over_file),
        ];

        for (label, malformed) in cases {
            std::fs::write(&path, &malformed).expect("the malformed file is writable");
            let disk = store_at(&root);
            assert_eq!(
                disk.get(URL),
                None,
                "a {label} cache file must read as empty, not panic or serve partial entries"
            );

            // The next successful fetch repopulates the file.
            disk.store(URL, b"fresh cover");
            assert_eq!(
                disk.get(URL).as_deref(),
                Some(&b"fresh cover"[..]),
                "the store after a {label} file must repopulate the cache file"
            );
        }

        // An oversized file — past the largest read the store will buffer —
        // reads as empty the same way.
        let root = scratch_dir("disk-oversized");
        let caps = Caps {
            entries: 32,
            bytes: 4096,
            file: 80,
        };
        let disk = ArtworkDisk::with_path_and_caps(Some(cache_file(&root)), caps);
        disk.store(URL, b"cover");
        let oversized = vec![0xFF; 100];
        std::fs::write(cache_file(&root), &oversized).expect("the oversized file is writable");
        assert_eq!(
            disk.get(URL),
            None,
            "a file past the read cap must read as empty"
        );
        disk.store(OTHER_URL, b"fresh cover");
        assert_eq!(
            disk.get(OTHER_URL).as_deref(),
            Some(&b"fresh cover"[..]),
            "a store over an oversized file must repopulate it"
        );
    }

    // Criterion 6: two stores running concurrently leave a file that parses
    // back to both entries — the per-store mutex serializes the
    // read-merge-write, so neither store's write lands inside the other's read.
    #[test]
    fn two_concurrent_stores_leave_a_file_that_parses_back_to_both_entries() {
        let root = scratch_dir("disk-concurrent");
        let disk = std::sync::Arc::new(store_at(&root));
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let writers = [
            (std::sync::Arc::clone(&disk), URL, vec![1_u8; 8]),
            (std::sync::Arc::clone(&disk), OTHER_URL, vec![2_u8; 8]),
        ];
        let handles: Vec<_> = writers
            .into_iter()
            .map(|(disk, url, bytes)| {
                let barrier = std::sync::Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    disk.store(url, &bytes);
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("a concurrent store must not panic");
        }

        let reopened = store_at(&root);
        assert_eq!(
            reopened.get(URL).as_deref(),
            Some(&vec![1_u8; 8][..]),
            "the first concurrent store's entry must survive"
        );
        assert_eq!(
            reopened.get(OTHER_URL).as_deref(),
            Some(&vec![2_u8; 8][..]),
            "the second concurrent store's entry must survive"
        );
    }

    // Criterion 7: with no settings path resolved, reads answer `None`, writes
    // do nothing, and nothing panics — the launch behaves exactly as it does
    // today.
    #[test]
    fn with_no_settings_path_reads_answer_none_and_writes_do_nothing() {
        let disk = ArtworkDisk::beside_settings(None);
        disk.store(URL, b"cover");
        assert_eq!(disk.get(URL), None);

        // A settings path with no parent directory — a bare file name — is
        // disabled the same way, like the browse cache's resolution.
        let bare = ArtworkDisk::beside_settings(Some(Path::new("settings.ini")));
        bare.store(URL, b"cover");
        assert_eq!(bare.get(URL), None);
    }

    // The remote clear-cache's disk leg: removing the file makes every read
    // answer `None`, and the next successful store repopulates it exactly
    // like the malformed-file path. A cover a fetch stores after the clear
    // lands — the fetch never knew about the clear — reappears in the file,
    // and a later clear removes it again.
    #[test]
    fn clear_removes_the_cache_file_and_a_later_store_repopulates_it() {
        let root = scratch_dir("disk-clear");
        let disk = store_at(&root);
        disk.store(URL, b"cover");
        assert!(cache_file(&root).exists(), "the store wrote the cache file");

        disk.clear();
        assert!(
            !cache_file(&root).exists(),
            "the clear must remove the cache file"
        );
        assert_eq!(
            disk.get(URL),
            None,
            "every read must answer None after the clear"
        );

        disk.store(OTHER_URL, b"fresh cover");
        assert!(
            cache_file(&root).exists(),
            "the next store must repopulate the cache file"
        );
        assert_eq!(
            disk.get(OTHER_URL).as_deref(),
            Some(&b"fresh cover"[..]),
            "the late store's cover must be the one the file holds"
        );
        assert_eq!(
            disk.get(URL),
            None,
            "the clear dropped the earlier cover for good"
        );

        disk.clear();
        assert!(
            !cache_file(&root).exists(),
            "a later clear must remove the repopulated file again"
        );
    }

    // Clear is a silent no-op with no settings path resolved: nothing to
    // resolve, nothing created, no panic — the same disabled degradation the
    // reads and writes take.
    #[test]
    fn clear_is_a_silent_no_op_without_a_settings_path() {
        ArtworkDisk::beside_settings(None).clear();
        // A bare file name — no parent directory — is disabled the same way.
        ArtworkDisk::beside_settings(Some(Path::new("settings.ini"))).clear();
    }

    // The clear's safety gates: an invalid store never deletes, and a
    // location the read guard refuses is never touched — the file survives a
    // directory that turns group-writable after the store, and a later clear
    // over the trusted location removes it.
    #[cfg(unix)]
    #[test]
    fn clear_never_deletes_through_an_unsafe_location_or_an_invalid_store() {
        use std::os::unix::fs::PermissionsExt;

        // An invalid store — the settings directory could not be made safe —
        // leaves clear a silent no-op: the store never wrote, and the clear
        // does not create.
        let root = scratch_dir("disk-clear-unsafe");
        let dir = root.join("cfg");
        std::fs::create_dir(&dir).expect("the settings directory is creatable");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o775))
            .expect("the group-writable mode is settable");
        let disk = ArtworkDisk::beside_settings(Some(&dir.join("settings.ini")));
        disk.store(URL, b"cover");
        disk.clear();
        assert!(
            !cache_file_at(&dir).exists(),
            "the invalid store never wrote, and the clear must not create"
        );

        // A store that wrote while the directory was private keeps the file
        // when the directory turns group-writable: the read guard refuses the
        // location, so the clear leaves the file alone, exactly like `get`.
        let root = scratch_dir("disk-clear-guarded");
        let dir = root.join("cfg");
        std::fs::create_dir(&dir).expect("the settings directory is creatable");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .expect("the owner-only mode is settable");
        let disk = ArtworkDisk::beside_settings(Some(&dir.join("settings.ini")));
        disk.store(URL, b"cover");
        assert!(
            cache_file_at(&dir).exists(),
            "the store wrote the cache file"
        );

        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o775))
            .expect("the group-writable mode is settable");
        disk.clear();
        assert!(
            cache_file_at(&dir).exists(),
            "the clear must not delete through a location the read guard refuses"
        );
        assert_eq!(
            disk.get(URL),
            None,
            "the same guard keeps the read answered None"
        );

        // Tightening the directory again does not resurrect the store's
        // writes — it was never invalid — and the next clear removes the file.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .expect("the owner-only mode is settable");
        disk.clear();
        assert!(
            !cache_file_at(&dir).exists(),
            "a clear over the trusted location must remove the file"
        );
    }

    // The directory-safety rule: a settings directory writable by group or
    // other accounts leaves the store invalid for the launch — the store never
    // writes through it, and tightening the directory afterwards does not
    // revive it.
    #[cfg(unix)]
    #[test]
    fn a_group_writable_settings_directory_invalidates_the_store_for_the_launch() {
        use std::os::unix::fs::PermissionsExt;

        let root = scratch_dir("disk-unsafe-dir");
        let dir = root.join("cfg");
        std::fs::create_dir(&dir).expect("the settings directory is creatable");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o775))
            .expect("the group-writable mode is settable");

        let disk = ArtworkDisk::beside_settings(Some(&dir.join("settings.ini")));
        disk.store(URL, b"cover");
        assert_eq!(disk.get(URL), None);
        assert!(
            !cache_file_at(&dir).exists(),
            "the store must not write through an unsafe directory"
        );

        // The store stays invalid for the launch even after the directory is
        // made private again.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .expect("the owner-only mode is settable");
        disk.store(OTHER_URL, b"other");
        assert_eq!(disk.get(OTHER_URL), None);
        assert!(!cache_file_at(&dir).exists());
    }

    fn cache_file_at(dir: &Path) -> PathBuf {
        dir.join(CACHE_FILE_NAME)
    }

    // The file format's own guarantees: lengths are checked against the file
    // before any allocation, and a well-formed file parses back to its entries
    // in insertion order.
    #[test]
    fn a_well_formed_file_parses_back_to_its_entries_in_insertion_order() {
        let entries = vec![
            (URL.to_string(), b"first cover".to_vec()),
            (OTHER_URL.to_string(), b"second cover".to_vec()),
        ];
        let parsed = parse_entries(&serialize(&entries), 32).expect("the file must parse");
        assert_eq!(parsed, entries);
    }
}
