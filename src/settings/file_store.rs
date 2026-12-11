//! [`FileStore`], the production [`SettingsWriter`] that reads and writes the
//! line-based settings file.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use super::Settings;
use super::atomic_write::{WriteOutcome, sweep_stale_temporaries, write_atomically_reported};
use super::seam::SettingsWriter;

/// Whether `path` is not absolute, so it depends on a current directory.
///
/// On Windows this also rejects rooted paths without a drive such as `/xdg`
/// (they resolve on the current drive) and drive-relative paths such as
/// `C:config`; only drive-rooted and UNC paths pass.
fn starts_relative(path: &Path) -> bool {
    !path.is_absolute()
}

/// The production [`SettingsWriter`]: a text file on disk.
///
/// The path is resolved once at startup by [`FileStore::from_environment`];
/// with no resolvable location persistence is disabled and every operation is
/// a no-op.
#[derive(Debug, Clone)]
pub struct FileStore {
    path: Option<PathBuf>,
    /// Set when [`Self::load`] found the file but could not read it, so its
    /// values are unknown. Saves then refuse to replace it rather than write
    /// defaults over a file the user never saw. Shared with clones: the
    /// production writer runs on a clone of the store `main` loaded from.
    read_failed: Arc<AtomicBool>,
    /// The new snapshot is compared with this base so a save can tell which
    /// fields this process changed and keep the newer values another player
    /// wrote to the same file. It starts as the loaded snapshot and advances
    /// to the merged snapshot every successful save writes, so a value changed
    /// back to the value the store loaded — after an intervening save wrote
    /// the changed one — counts as this process's edit again instead of as an
    /// untouched field that should take the file's earlier value. Shared with
    /// clones. `None` until a load succeeds, which is the first-run and
    /// disabled-persistence case where a whole snapshot is written.
    baseline: Arc<Mutex<Option<Settings>>>,
}

impl FileStore {
    /// Resolve the settings path from the environment.
    ///
    /// `NOSTALGIA_SETTINGS_PATH` is the cross-platform override (read once at
    /// startup), then `$XDG_CONFIG_HOME/nostalgia/settings.ini`, then
    /// `$HOME/.config/nostalgia/settings.ini`. An empty variable is treated as
    /// unset, and a relative `XDG_CONFIG_HOME` is ignored because the XDG Base
    /// Directory spec requires it to be absolute; when none resolves,
    /// persistence is disabled, which is reported on stderr so a launch that
    /// silently forgets every setting says why.
    #[must_use]
    pub fn from_environment() -> Self {
        let path = Self::environment_path();
        if path.is_none() {
            eprintln!("{}", disabled_persistence_report());
        }
        Self {
            path,
            read_failed: Arc::new(AtomicBool::new(false)),
            baseline: Arc::new(Mutex::new(None)),
        }
    }

    /// The settings path this process's environment resolves, or `None` when
    /// none does. Unlike [`Self::from_environment`] this prints nothing, so a
    /// caller that only needs the location (the remote-control socket's
    /// fallback directory) does not report disabled persistence.
    #[must_use]
    pub fn environment_path() -> Option<PathBuf> {
        Self::resolve_path(
            std::env::var_os("NOSTALGIA_SETTINGS_PATH"),
            std::env::var_os("XDG_CONFIG_HOME"),
            std::env::var_os("HOME"),
        )
    }

    /// The settings file's path: the override, else the XDG config directory,
    /// else the home directory's `.config`, else `None`. Empty values count as
    /// unset. A relative `XDG_CONFIG_HOME` counts as unset: the XDG Base
    /// Directory spec requires an absolute path, and resolving a relative one
    /// would put the settings file under whatever directory the player happened
    /// to start in.
    #[must_use]
    fn resolve_path(
        override_path: Option<OsString>,
        xdg_config_home: Option<OsString>,
        home: Option<OsString>,
    ) -> Option<PathBuf> {
        let non_empty = |value: Option<OsString>| value.filter(|value| !value.is_empty());
        if let Some(path) = non_empty(override_path) {
            return Some(PathBuf::from(path));
        }
        if let Some(config_home) =
            non_empty(xdg_config_home).filter(|value| !starts_relative(Path::new(value)))
        {
            return Some(
                PathBuf::from(config_home)
                    .join("nostalgia")
                    .join("settings.ini"),
            );
        }
        non_empty(home).map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("nostalgia")
                .join("settings.ini")
        })
    }

    /// The offline browse cache file's path: [`cache::CACHE_FILE_NAME`] beside
    /// this store's resolved settings path, so `NOSTALGIA_SETTINGS_PATH` moves
    /// the cache with it and the XDG locations keep it next to the settings
    /// file. `None` when persistence is disabled (no path resolved) or the
    /// settings path has no parent directory to sit the cache in — the caller
    /// then skips the cache exactly as this store skips every save.
    ///
    /// [`cache::CACHE_FILE_NAME`]: crate::settings::cache::CACHE_FILE_NAME
    #[must_use]
    pub fn cache_path(&self) -> Option<PathBuf> {
        self.path
            .as_deref()
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(|dir| dir.join(crate::settings::cache::CACHE_FILE_NAME))
    }

    /// A store over an explicit path, for tests and callers that already know
    /// where the file belongs.
    #[must_use]
    pub fn at(path: PathBuf) -> Self {
        Self {
            path: Some(path),
            read_failed: Arc::new(AtomicBool::new(false)),
            baseline: Arc::new(Mutex::new(None)),
        }
    }

    /// Read and parse the settings file, or `None` when persistence is
    /// disabled, the file is missing, or it cannot be read. Malformed lines
    /// fall back per key through the settings text parser, and each line the
    /// parse cannot use prints one stderr report naming the line number and
    /// why (see [`Settings::from_text_with_reports`]).
    ///
    /// A file that exists but cannot be read is not the defaults: its values
    /// are unknown, so the store records the failure and later [`save`] calls
    /// refuse to replace it (see [`Self::save`]). A missing file is the normal
    /// first run and records nothing.
    ///
    /// [`save`]: SettingsWriter::save
    #[must_use]
    pub fn load(&self) -> Option<Settings> {
        self.load_with(read_settings_file)
    }

    /// [`Self::load`] with the byte reader injected, so a test can make the
    /// read fail without relying on file permissions (which differ for a
    /// privileged test runner).
    fn load_with(&self, read: impl FnOnce(&Path) -> io::Result<Vec<u8>>) -> Option<Settings> {
        let path = self.path.as_ref()?;
        // The save refuses the two shapes another account can plant in a
        // settings directory it can write: a directory writable by group or
        // other, and a symlink it owns. Reading through them would apply its
        // chosen settings, and the sweep would follow the link to delete
        // matching files in a directory of its choosing. Check the directory
        // before trusting the file's presence: in a directory it can write,
        // another account can create the settings path (or a symlink at it)
        // after a missing-file check, so a missing file is only the normal
        // first run when the directory is missing or private.
        if let Some(directory) = settings_parent(path) {
            match settings_directory_is_private(directory) {
                Ok(true) => {}
                Ok(false) => {
                    eprintln!("{}", unsafe_settings_load_report(directory, path));
                    self.read_failed.store(true, Ordering::Relaxed);
                    return None;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    if let Some(message) = read_failure_message(path, &error) {
                        eprintln!("{message}");
                    }
                    self.read_failed.store(true, Ordering::Relaxed);
                    return None;
                }
            }
        }
        match std::fs::symlink_metadata(path) {
            Ok(_) => {
                if !self.settings_link_is_allowed(path) {
                    self.read_failed.store(true, Ordering::Relaxed);
                    return None;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                if let Some(message) = read_failure_message(path, &error) {
                    self.read_failed.store(true, Ordering::Relaxed);
                    eprintln!("{message}");
                }
                return None;
            }
        }
        sweep_stale_temporaries(path);
        // Read bytes and decode lossily: one corrupt byte must spoil only its
        // own line, not make `read_to_string` reject the whole file and reset
        // every other setting. Each line the parse cannot use is reported on
        // stderr, so a hand-edited or damaged file says what was ignored
        // instead of silently resetting those settings.
        match read(path) {
            Ok(bytes) => {
                let (settings, reports) =
                    Settings::from_text_with_reports(&String::from_utf8_lossy(&bytes));
                for report in reports {
                    eprintln!("{report}");
                }
                // Keep the load-time values for the save side's field-by-field
                // merge with a second player's file.
                *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(settings.clone());
                Some(settings)
            }
            Err(error) => {
                if let Some(message) = read_failure_message(path, &error) {
                    // The file's values are unknown, so replacing it with a
                    // snapshot built from defaults would lose them.
                    self.read_failed.store(true, Ordering::Relaxed);
                    eprintln!("{message}");
                }
                None
            }
        }
    }

    /// Whether `path` may be read: it is not a symlink another account owns.
    /// Its directory is checked separately, before the file's existence is
    /// consulted, so a missing file in an unsafe directory is refused too. A
    /// refusal is reported on stderr, so a launch running on defaults says why.
    fn settings_link_is_allowed(&self, path: &Path) -> bool {
        match settings_symlink_is_foreign(path) {
            Ok(false) => true,
            Ok(true) => {
                eprintln!("{}", foreign_settings_load_report(path));
                false
            }
            Err(error) => {
                if let Some(message) = read_failure_message(path, &error) {
                    eprintln!("{message}");
                }
                false
            }
        }
    }
}

/// The largest settings file [`FileStore::load`] will read.
///
/// The file holds a fixed set of short lines, so a legitimate one is a few
/// hundred bytes. A much larger file is not this app's settings: an
/// accidentally overridden path, a corrupted file, or a file whose reported
/// length is meaningless must not be read into memory on the startup thread.
/// Oversized input is treated like an unreadable file, so the load falls back
/// to defaults and later saves leave it alone.
const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;

/// Reads the settings file without trusting its path or length.
///
/// `std::fs::read` opens whatever the path names: a FIFO or device can block
/// the caller forever, and a huge file can exhaust memory. [`FileStore::load`]
/// runs on the startup thread before the window opens, so either fault leaves
/// the player unable to start. On Unix a nonblocking open prevents a FIFO
/// from waiting for a writer, even if the path or its symlink changes. Metadata
/// is checked on the opened handle before reading. The read bound also covers
/// unreliable lengths (`/proc` files report zero).
fn read_settings_file(path: &Path) -> io::Result<Vec<u8>> {
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the settings path is not a regular file",
        ));
    }
    read_settings_bytes(file, metadata.len())
}

/// Check the reported length and bound the actual read independently of it.
fn read_settings_bytes(reader: impl Read, reported_len: u64) -> io::Result<Vec<u8>> {
    if reported_len > MAX_SETTINGS_BYTES {
        return Err(oversized_settings_error());
    }
    let mut bytes = Vec::new();
    reader
        .take(MAX_SETTINGS_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_SETTINGS_BYTES {
        return Err(oversized_settings_error());
    }
    Ok(bytes)
}

/// The error for a settings file larger than [`MAX_SETTINGS_BYTES`], naming
/// the cap so the stderr line explains why the file was not read.
fn oversized_settings_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "the settings file is larger than {} KiB",
            MAX_SETTINGS_BYTES / 1024
        ),
    )
}

/// The diagnostic for a settings file that exists but cannot be read, or
/// `None` for a missing file, which is the normal first-run state.
fn read_failure_message(path: &Path, error: &std::io::Error) -> Option<String> {
    (error.kind() != std::io::ErrorKind::NotFound).then(|| {
        format!(
            "failed to read the settings file {}: {error}; using defaults",
            path.display()
        )
    })
}

/// The diagnostic for a launch where no settings path resolves: names the
/// variables that would have given one and what changes, so settings that
/// quietly stop surviving relaunches are explained instead of silent.
#[must_use]
fn disabled_persistence_report() -> String {
    "settings are not saved: no settings file location could be resolved from \
     NOSTALGIA_SETTINGS_PATH, XDG_CONFIG_HOME or HOME, so every setting returns \
     to its default at the next launch; set one of them (for example \
     XDG_CONFIG_HOME=$HOME/.config) and restart to save settings again"
        .to_owned()
}

/// The diagnostic for a save refused because the file could not be read at
/// startup: names the file, why the save stopped, and the way to recover, so a
/// settings file that is never updated for the rest of the run is explained
/// instead of silent.
fn unreadable_settings_save_report(path: &Path) -> String {
    format!(
        "refusing to overwrite the settings file {}: it could not be read at startup, so its values are unknown; repair or remove it and restart to save settings again",
        path.display()
    )
}

/// The diagnostic for a save refused because the snapshot is larger than the
/// loader reads back: names the file, the snapshot's size and the limit, and
/// says the previous file is left alone, so settings that would brick the next
/// launch say why they were not written instead of silently doing it.
#[must_use]
fn oversized_settings_save_report(path: &Path, length: u64) -> String {
    format!(
        "refusing to save the settings file {}: the settings are {length} bytes, over the \
         {MAX_SETTINGS_BYTES} byte limit the loader reads, so the next launch could not read them \
         back; the previous settings file is left as it was (shorten saved playlists, notes or the \
         title format to save again)",
        path.display()
    )
}

/// The diagnostic for a settings directory that could not be created: names the
/// directory, the OS error, what the user loses, and what to change, so a
/// launch that keeps forgetting its settings says where to look instead of
/// printing a bare `fs` error.
#[must_use]
fn settings_dir_create_report(dir: &Path, error: &std::io::Error) -> String {
    format!(
        "failed to create the settings directory {}: {error}; settings cannot be saved and return \
         to their defaults at the next launch, until that directory can be created (check its \
         permissions, or point NOSTALGIA_SETTINGS_PATH at a writable file path); restart after \
         fixing it",
        dir.display()
    )
}

/// The diagnostic for a load refused because an existing settings file sits in
/// a directory writable by group or other accounts: names the file and the
/// directory, why the read stopped, and the recovery, so a launch running on
/// defaults says what to change.
#[must_use]
fn unsafe_settings_load_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to read the settings file {}: its directory {} is writable by group or other \
         accounts, which could replace it with a file they control; using defaults instead (make \
         that directory owner-only, for example chmod 700 {}, and restart to load settings again)",
        path.display(),
        directory.display(),
        directory.display()
    )
}

/// The diagnostic for a load refused because the settings path is a symlink
/// some other account created: names the link, why the read stopped, and the
/// recovery, so a planted link is never followed into a file it chose.
#[must_use]
fn foreign_settings_load_report(path: &Path) -> String {
    format!(
        "refusing to read the settings file {}: it is a symbolic link created by another account, \
         which could redirect the read to a file that account controls; using defaults instead \
         (remove that link and restart to load settings again)",
        path.display()
    )
}

/// The diagnostic for a save refused because an existing settings directory is
/// writable by group or other accounts: names the directory, why the save
/// stopped (another account could redirect the token-bearing file), and the
/// recovery, so a launch whose settings stop saving says what to change.
#[must_use]
fn unsafe_settings_dir_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to save the settings file {}: its directory {} is writable by group or other \
         accounts, which could replace the settings file with a link and publish the stored MusicKit \
         token into a file they can read; make that directory owner-only (for example chmod 700 {}) \
         and restart to save settings again",
        path.display(),
        directory.display(),
        directory.display()
    )
}

/// The diagnostic for a save refused because the settings path is a symlink
/// some other account created: names the link, why the save stopped, and the
/// recovery, so a planted link left behind after its directory was tightened
/// cannot redirect the token.
#[must_use]
fn foreign_settings_symlink_report(path: &Path) -> String {
    format!(
        "refusing to save the settings file {}: it is a symbolic link created by another account, \
         which could redirect the stored MusicKit token into a file that account can read; remove \
         that link (the next save then writes a regular owner-only file) and restart to save \
         settings again",
        path.display()
    )
}

/// The diagnostic for a settings file that could not be written: names the
/// file, the OS error, and what the user loses — every change made this run —
/// so a run whose settings silently stop surviving relaunches explains itself.
#[must_use]
fn settings_write_report(path: &Path, error: &std::io::Error) -> String {
    format!(
        "failed to write the settings file {}: {error}; the settings changed since the last saved \
         one are lost at the next launch, until that file can be replaced (check that the file and \
         its directory are writable, or point NOSTALGIA_SETTINGS_PATH at a writable file path)",
        path.display()
    )
}

/// Creates `directory`, including any component above it that does not yet
/// exist, owner-only on Unix: each directory it creates is made with `0o700`
/// at creation, so its mode cannot gain group or world bits whatever the
/// umask — the same owner-only dir the sign-in bootstrap page gets. Where
/// directory modes do not apply it behaves like `create_dir_all`. An existing
/// component is left exactly as it is: `create_dir_all` would not have changed
/// its mode either.
///
/// The directory holds the settings file, whose content can carry the
/// `MusicKit` sign-in token, and the sibling temp files a save stages before
/// the rename. A settings directory created with the platform default mode is
/// group- or world-writable under permissive umasks (a `002` umask alone
/// yields `0775`), which would let another account sharing those rights plant
/// a sibling at the save's temp name and read the staged token through it —
/// the same exposure the settings file's own `0600` staging closed.
///
/// The save, the browse cache, and the remote-control listener all build a
/// missing settings tree through this function: the listener can start before
/// the first save when the socket falls back beside the settings file, so a
/// directory it created at the umask default would leave the later save's
/// owner-only guard refusing to write.
///
/// # Errors
///
/// Returns the error creating the tree failed with, reported by the
/// [`SettingsWriter for FileStore`] save like `create_dir_all`'s was.
#[cfg(unix)]
pub(crate) fn create_owner_only_dir(directory: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    builder.mode(SETTINGS_DIR_MODE);
    builder.create(directory)
}

/// Directory permission bits do not apply on non-Unix platforms, so the tree
/// is created the default-way like `create_dir_all` built it.
#[cfg(not(unix))]
pub(crate) fn create_owner_only_dir(directory: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new().recursive(true).create(directory)
}

/// The mode (`st_mode` permission bits) a settings directory the save creates
/// is made with. See [`create_owner_only_dir`].
#[cfg(unix)]
const SETTINGS_DIR_MODE: u32 = 0o700;

/// Whether `directory` is private enough to hold the token-bearing settings
/// file on Unix: it is a directory owned by this process's effective user and
/// carries no group or other write bit. A save never tightens an existing
/// directory (see [`create_owner_only_dir`]), so a legacy `0775` or `0777`
/// directory would let another account plant or replace the settings file —
/// for example with a symlink the save would follow — and publish the token
/// through it; such a save is refused instead. Ownership is checked as well as
/// the mode: a directory owned by another account is writable by that account
/// even when its mode is `0755`, so it could plant the settings file or a link
/// at it. The remote-control listener uses the same check before it binds its
/// socket, because a directory another account controls lets that account
/// replace the socket path the listener's path-based permission change
/// follows. Directory modes do not apply on non-Unix platforms, where this
/// always answers `true`.
#[cfg(unix)]
pub(crate) fn settings_directory_is_private(directory: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let metadata = std::fs::metadata(directory)?;
    Ok(directory_is_private(
        metadata.is_dir(),
        metadata.mode(),
        metadata.uid(),
        effective_uid(),
    ))
}

/// Whether a directory with `is_directory`, `mode`, and `owner` belongs to
/// `effective_uid` and cannot be written by group or other accounts. Kept pure
/// so the owner rule is testable with a chosen effective user, which a test
/// cannot otherwise become on a shared host.
#[cfg(unix)]
fn directory_is_private(is_directory: bool, mode: u32, owner: u32, effective_uid: u32) -> bool {
    is_directory && mode & 0o022 == 0 && owner == effective_uid
}

/// This process's effective user id, the account whose files a save may trust.
#[cfg(unix)]
fn effective_uid() -> u32 {
    rustix::process::geteuid().as_raw()
}
/// Directory modes do not apply on non-Unix platforms, so this always
/// answers `true`.
#[cfg(not(unix))]
pub(crate) fn settings_directory_is_private(_directory: &Path) -> io::Result<bool> {
    Ok(true)
}

/// The directory a save writes `path` into, or `None` when `path` has no
/// parent at all (the empty path). A bare relative file name such as
/// `settings.ini` has the empty path as its textual parent but lives in the
/// current directory, so it is checked there: a working directory another
/// account can write is no safer than any other settings directory.
fn settings_parent(path: &Path) -> Option<&Path> {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => Some(parent),
        Some(_) => Some(Path::new(".")),
        None => None,
    }
}

/// How long a save waits for another process's settings lock before it
/// proceeds without it.
///
/// A settings save is a read-merge-write: it reads the file, merges the other
/// player's untouched fields, and renames its replacement over it. Without a
/// lock, two players can both read the old file and then publish their own
/// snapshot, so the later rename drops the earlier player's change even though
/// both merges were correct for the file they saw. The wait is bounded so a
/// process stuck holding the lock cannot stall the writer thread forever; on a
/// timeout the save still runs (never silently discarding this process's
/// change) and reports that it could not serialize with the other player.
#[cfg(unix)]
const SETTINGS_LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// How often a waiting save checks the settings lock again.
#[cfg(unix)]
const SETTINGS_LOCK_POLL: std::time::Duration = std::time::Duration::from_millis(5);

/// The advisory lock a settings save holds across its read-merge-rename, so
/// writers in different processes cannot interleave and drop each other's
/// changes.
#[cfg(unix)]
struct SettingsLock {
    /// The open lock file. Closing it, including by the process exiting or
    /// crashing, releases the lock.
    _file: File,
}

#[cfg(unix)]
impl SettingsLock {
    /// Takes the lock beside the resolved settings file, waiting at most
    /// [`SETTINGS_LOCK_WAIT`]. The lock file is created owner-only and is never
    /// followed if another account replaced it with a symlink; a refused lock
    /// is returned so the caller can report it and still save.
    fn acquire(settings_path: &Path) -> io::Result<Self> {
        use std::os::unix::fs::OpenOptionsExt;

        let resolved =
            std::fs::canonicalize(settings_path).unwrap_or_else(|_| settings_path.to_path_buf());
        let mut lock_name = resolved
            .file_name()
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "the settings path has no file name to lock",
                )
            })?
            .to_os_string();
        lock_name.push(".lock");
        let lock_path = resolved.with_file_name(lock_name);
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
            .open(&lock_path)?;
        let deadline = std::time::Instant::now() + SETTINGS_LOCK_WAIT;
        loop {
            let error = match rustix::fs::flock(
                &file,
                rustix::fs::FlockOperation::NonBlockingLockExclusive,
            ) {
                Ok(()) => return Ok(Self { _file: file }),
                Err(error) => io::Error::from(error),
            };
            if error.kind() != io::ErrorKind::WouldBlock {
                return Err(error);
            }
            if std::time::Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "another process held the settings lock for more than \
                         {SETTINGS_LOCK_WAIT:?}"
                    ),
                ));
            }
            std::thread::sleep(SETTINGS_LOCK_POLL);
        }
    }
}

/// A no-op lock on platforms without `flock`; the merge is still best-effort.
#[cfg(not(unix))]
struct SettingsLock;

#[cfg(not(unix))]
impl SettingsLock {
    fn acquire(_settings_path: &Path) -> io::Result<Self> {
        Ok(Self)
    }
}

/// The report for a save that could not take the settings lock: names the file
/// and the OS error, and says the save still proceeds without serialization,
/// so a concurrent change in the other player may be lost. Pure, so the report
/// contract is testable without capturing stderr.
fn settings_lock_failure_report(path: &Path, error: &io::Error) -> String {
    format!(
        "could not serialize the save of the settings file {} with another player: {error}; \
         this save proceeds without the lock, so a concurrent change in the other player may be lost",
        path.display()
    )
}

/// Whether the settings path is a symlink created by an account other than
/// this process's effective user, on Unix. A link its owner put there on
/// purpose is followed like before, but one another account planted — even
/// the owner of the settings directory itself, who can write there whatever
/// its mode — can outlive a later `chmod 700`; following it would publish the
/// token into the link's target, so the save is refused instead. Comparing
/// with the process's own user, not the directory's owner, is what refuses a
/// link planted by a directory owner that is not this account.
#[cfg(unix)]
pub(super) fn settings_symlink_is_foreign(path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let link = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    if !link.file_type().is_symlink() {
        return Ok(false);
    }
    Ok(link.uid() != effective_uid())
}
/// A symlink has no owner check on non-Unix platforms, so this always
/// answers `false`.
#[cfg(not(unix))]
pub(super) fn settings_symlink_is_foreign(_path: &Path) -> io::Result<bool> {
    Ok(false)
}

impl SettingsWriter for FileStore {
    fn save(&self, settings: &Settings) {
        self.save_with(settings, write_atomically_reported);
    }
}

impl FileStore {
    /// [`SettingsWriter::save`] with the publishing write injected, so a test
    /// can make the rename succeed and the directory sync fail without
    /// relying on the OS to produce that failure.
    fn save_with(&self, settings: &Settings, write: impl FnOnce(&Path, &str) -> WriteOutcome) {
        self.save_with_hooks(settings, write, || {});
    }

    /// [`Self::save_with`] with a hook run after the merge snapshot is built
    /// and before it is written, so a test can hold this save at the exact
    /// point where an unlocked second save would compute its own snapshot from
    /// the same old file.
    fn save_with_hooks(
        &self,
        settings: &Settings,
        write: impl FnOnce(&Path, &str) -> WriteOutcome,
        after_merge: impl FnOnce(),
    ) {
        let Some(path) = self.path.as_ref() else {
            return;
        };
        // A save writes the whole snapshot the app has, which on a failed load
        // is built from defaults. Replacing a file whose contents could not be
        // read would destroy values the user still has, so refuse it and name
        // both the reason and how to recover.
        if self.read_failed.load(Ordering::Relaxed) {
            eprintln!("{}", unreadable_settings_save_report(path));
            return;
        }
        // The loader refuses a file larger than MAX_SETTINGS_BYTES, so writing
        // one would leave a file the next launch cannot read: it would start
        // from defaults and refuse every save for the rest of that run. Refuse
        // the oversized snapshot here instead, keeping the previous file.
        let text = settings.to_text();
        let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
        if length > MAX_SETTINGS_BYTES {
            eprintln!("{}", oversized_settings_save_report(path, length));
            return;
        }
        if let Some(parent) = settings_parent(path) {
            if let Err(error) = create_owner_only_dir(parent) {
                eprintln!("{}", settings_dir_create_report(parent, &error));
                return;
            }
            match settings_directory_is_private(parent) {
                Ok(true) => {}
                Ok(false) => {
                    eprintln!("{}", unsafe_settings_dir_report(parent, path));
                    return;
                }
                Err(error) => {
                    eprintln!("{}", settings_write_report(path, &error));
                    return;
                }
            }
        }
        match settings_symlink_is_foreign(path) {
            Ok(false) => {}
            Ok(true) => {
                eprintln!("{}", foreign_settings_symlink_report(path));
                return;
            }
            Err(error) => {
                eprintln!("{}", settings_write_report(path, &error));
                return;
            }
        }
        // Hold the cross-process lock from the file read through the rename,
        // so a second player's read-merge-write cannot interleave with this
        // one and publish a snapshot that drops this save's change. A lock
        // that cannot be taken within the bound is reported and the save still
        // proceeds: refusing it would silently discard the user's setting.
        let _lock = match SettingsLock::acquire(path) {
            Ok(lock) => Some(lock),
            Err(error) => {
                eprintln!("{}", settings_lock_failure_report(path, &error));
                None
            }
        };
        // A second player may have written a setting this process has not
        // touched since it loaded; merge those values in before rendering the
        // replacement. A merge that leaves the snapshot unchanged — the steady
        // state, where the file still holds this process's own last save —
        // would render the identical snapshot again, so reuse the text already
        // rendered for the size check above. Rendering is the expensive part of
        // a save for a file carrying large saved lists.
        let merged = self.merged_for_save(settings);
        let text = if merged == *settings {
            text
        } else {
            // The merged snapshot can encode longer than this one (another
            // player's lists may be larger), so re-check the cap.
            let text = merged.to_text();
            let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
            if length > MAX_SETTINGS_BYTES {
                eprintln!("{}", oversized_settings_save_report(path, length));
                return;
            }
            text
        };
        after_merge();
        let outcome = write(path, &text);
        if let Err(error) = &outcome.result {
            eprintln!("{}", settings_write_report(path, error));
            if !outcome.published {
                return;
            }
        }
        // The file now holds `merged` — even when only the directory sync
        // after the rename failed — so that snapshot is the base for the next
        // save's merge. Leaving the load-time base standing would make a
        // field changed back to its loaded value look untouched (`mine ==
        // base`), and the merge would take the file's earlier value — this
        // process's own previous save — over the revert. An unpublished
        // failure above leaves the base alone, because the file did not take
        // `merged`.
        *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(merged);
    }
}

impl FileStore {
    /// `settings` with every field this process left at its load-time value
    /// replaced by the value currently in the file, so two players changing
    /// different settings keep each other's changes instead of the last save
    /// writing a whole stale snapshot.
    ///
    /// The whole snapshot is returned when there is no baseline (no successful
    /// load, which is the first run), or when the current file cannot be read
    /// or a recognized line cannot be applied: a missing value in a damaged
    /// file would otherwise read as a default and replace a value this process
    /// kept. A file written entirely by the player parses with no reports, so
    /// its values are the other player's real snapshot. An unknown key — a
    /// newer player's setting this build does not have, or a typo — does not
    /// block the merge: every recognized field still parsed, so its other
    /// values are still merged instead of being overwritten by this process's
    /// stale copy.
    fn merged_for_save(&self, settings: &Settings) -> Settings {
        let Some(path) = self.path.as_ref() else {
            return settings.clone();
        };
        let base = self
            .baseline
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(base) = base else {
            return settings.clone();
        };
        let Ok(bytes) = read_settings_file(path) else {
            return settings.clone();
        };
        let Some(theirs) = Settings::from_text_for_merge(&String::from_utf8_lossy(&bytes)) else {
            return settings.clone();
        };
        settings.merged_with(&base, &theirs)
    }
}

#[cfg(test)]
mod tests;
