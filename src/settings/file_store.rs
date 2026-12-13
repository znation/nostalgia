//! [`FileStore`], the production [`SettingsWriter`] that reads and writes the
//! line-based settings file.
//!
//! The stderr diagnostics live in the private `reports` submodule, the
//! directory and symlink guards in `safety`, and the advisory lock that
//! serializes writers in `lock`; this module keeps the store's path
//! resolution, read, and read-merge-write itself.

use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::regular_file::{open_regular_file, read_bounded};

use super::Settings;
use super::atomic_write::{WriteOutcome, sweep_stale_temporaries, write_atomically_reported};
use super::seam::SettingsWriter;

mod lock;
mod reports;
mod safety;

use self::lock::SettingsLock;
use self::reports::{
    disabled_persistence_report, foreign_settings_load_report, foreign_settings_symlink_report,
    oversized_settings_save_report, read_failure_message, settings_dir_create_report,
    settings_lock_failure_report, settings_merge_read_report, settings_write_report,
    unreadable_settings_save_report, unsafe_settings_dir_report, unsafe_settings_load_report,
};
#[cfg(test)]
pub(super) use self::safety::directory_is_private;
pub(super) use self::safety::settings_symlink_is_foreign;
use self::safety::tighten_settings_file_permissions;
pub(crate) use self::safety::{
    create_owner_only_dir, effective_uid, settings_directory_is_private,
    settings_file_owner_is_trusted, settings_link_target_directory_if_unsafe,
    socket_directory_is_private,
};

// Counts the read-parse-merge runs the current test thread performs, so a test
// can prove a save with nothing to merge skips it.
#[cfg(test)]
thread_local! {
    static MERGE_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many read-parse-merge runs the current test thread has performed.
/// Test-only.
#[cfg(test)]
pub(super) fn merge_count() -> usize {
    MERGE_COUNT.with(std::cell::Cell::get)
}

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
///
/// `Debug` is hand-written because `last_write` holds the complete settings
/// text, including the `music_kit_user_token=` line. A derived `Debug` would
/// print that bearer token if the store were ever included in a log line, a
/// panic payload, or a failed assertion; this one names the state without
/// rendering either copy of the snapshot.
#[derive(Clone)]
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
    /// The exact text this store last published, shared with clones. When the
    /// file still holds it byte for byte, the file is this process's own last
    /// save, so a later save can skip parsing it back into a snapshot and
    /// merging field by field. `None` before the first published save, which
    /// keeps the merge for a file another process may have written.
    last_write: Arc<Mutex<Option<String>>>,
}

impl fmt::Debug for FileStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `try_lock` rather than `lock`: formatting happens on panic and error
        // paths, and a lock held elsewhere must not turn a debug print into a
        // deadlock. A busy lock is named as such instead of guessed at.
        let baseline = match self.baseline.try_lock() {
            Ok(baseline) if baseline.is_some() => "Some(<snapshot>)",
            Ok(_) => "None",
            Err(_) => "<locked>",
        };
        let last_write = match self.last_write.try_lock() {
            Ok(last_write) if last_write.is_some() => "Some(\"<redacted>\")",
            Ok(_) => "None",
            Err(_) => "<locked>",
        };
        formatter
            .debug_struct("FileStore")
            .field("path", &self.path)
            .field("read_failed", &self.read_failed.load(Ordering::Relaxed))
            .field("baseline", &baseline)
            .field("last_write", &last_write)
            .finish()
    }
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
        if let Some(report) = disabled_persistence_report(path.as_deref()) {
            eprintln!("{report}");
        }
        Self {
            path,
            read_failed: Arc::new(AtomicBool::new(false)),
            baseline: Arc::new(Mutex::new(None)),
            last_write: Arc::new(Mutex::new(None)),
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
            last_write: Arc::new(Mutex::new(None)),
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
        self.load_within(LOAD_TIMEOUT, read_settings_file)
    }

    /// [`Self::load`] with the wall bound around the whole filesystem load and
    /// the byte reader injected.
    ///
    /// The directory and symlink guards, the stale-temp sweep, and the read run
    /// on a named helper thread; the caller waits at most `timeout`. Those
    /// filesystem calls cannot be cancelled, so a wedged mount can hold the
    /// helper forever, but the caller still returns with the defaults instead of
    /// keeping the player from starting. A helper that cannot start, times out,
    /// or ends without a result is recorded as a failed read, exactly like an
    /// unreadable file, so later saves leave the file alone instead of replacing
    /// values this run never saw.
    fn load_within(
        &self,
        timeout: Duration,
        read: impl FnOnce(&Path) -> io::Result<Vec<u8>> + Send + 'static,
    ) -> Option<Settings> {
        let path = self.path.clone()?;
        let store = self.clone();
        let (sender, receiver) = std::sync::mpsc::channel();
        let work = Box::new(move || {
            let _ = sender.send(store.load_with(read));
        });
        if let Err(error) = crate::threads::spawn_named(LOAD_THREAD_NAME, work) {
            self.record_load_failure(&path, &error);
            return None;
        }
        match receiver.recv_timeout(timeout) {
            Ok(loaded) => loaded,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                self.record_load_failure(
                    &path,
                    &io::Error::new(
                        io::ErrorKind::TimedOut,
                        format!("the settings load did not finish within {timeout:?}"),
                    ),
                );
                None
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                self.record_load_failure(
                    &path,
                    &io::Error::other("the settings load thread ended without a result"),
                );
                None
            }
        }
    }

    /// Records a load that produced no snapshot — a refused helper thread, an
    /// elapsed bound, or a helper that ended without a result — as a failed
    /// read, so saves refuse to replace a file this run never saw.
    fn record_load_failure(&self, path: &Path, error: &io::Error) {
        if report_load_failure(path, error) {
            self.read_failed.store(true, Ordering::Relaxed);
        }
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
        if !self.settings_path_is_trusted(path) {
            return None;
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
                if report_load_failure(path, &error) {
                    // The file's values are unknown, so replacing it with a
                    // snapshot built from defaults would lose them.
                    self.read_failed.store(true, Ordering::Relaxed);
                }
                None
            }
        }
    }

    /// Whether `path` may be read: its parent directory is private (or does
    /// not exist yet), and the file itself is not a symlink another account
    /// owns. A refusal is reported on stderr and marks the store's read as
    /// failed, so a launch running on defaults says why and later saves leave
    /// the file alone.
    fn settings_path_is_trusted(&self, path: &Path) -> bool {
        if let Some(directory) = settings_parent(path)
            && !self.settings_directory_is_trusted(directory, path)
        {
            return false;
        }
        match std::fs::symlink_metadata(path) {
            Ok(_) => {
                let allowed = self.settings_link_is_allowed(path);
                if !allowed {
                    self.read_failed.store(true, Ordering::Relaxed);
                }
                allowed
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => true,
            Err(error) => {
                if report_load_failure(path, &error) {
                    self.read_failed.store(true, Ordering::Relaxed);
                }
                false
            }
        }
    }

    /// Whether the settings file's parent directory is safe to read from: it
    /// is missing (the normal first run) or private to this account. An
    /// unsafe or unreadable directory is reported and marks the store's read
    /// as failed.
    fn settings_directory_is_trusted(&self, directory: &Path, path: &Path) -> bool {
        match settings_directory_is_private(directory) {
            Ok(true) => true,
            Ok(false) => {
                eprintln!("{}", unsafe_settings_load_report(directory, path));
                self.read_failed.store(true, Ordering::Relaxed);
                false
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => true,
            Err(error) => {
                if report_load_failure(path, &error) {
                    self.read_failed.store(true, Ordering::Relaxed);
                }
                false
            }
        }
    }

    /// Whether `path` may be read: it is not a symlink another account owns.
    /// Its directory is checked separately, before the file's existence is
    /// consulted, so a missing file in an unsafe directory is refused too. A
    /// refusal is reported on stderr, so a launch running on defaults says why.
    fn settings_link_is_allowed(&self, path: &Path) -> bool {
        match settings_symlink_is_foreign(path) {
            Ok(false) => {}
            Ok(true) => {
                eprintln!("{}", foreign_settings_load_report(path));
                return false;
            }
            Err(error) => {
                report_load_failure(path, &error);
                return false;
            }
        }
        match settings_link_target_directory_if_unsafe(path) {
            Ok(None) => true,
            Ok(Some(directory)) => {
                eprintln!("{}", unsafe_settings_load_report(&directory, path));
                false
            }
            Err(error) => {
                report_load_failure(path, &error);
                false
            }
        }
    }
}

/// Reports a failed settings-file read on stderr, returning whether it was
/// reported. A missing file is the normal first-run case and is not reported.
fn report_load_failure(path: &Path, error: &io::Error) -> bool {
    let Some(message) = read_failure_message(path, error) else {
        return false;
    };
    eprintln!("{message}");
    true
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

/// How long the startup settings load may run before the store treats the file
/// as unreadable.
///
/// The read is capped and a FIFO cannot block its open, but the directory and
/// symlink guards, the stale-temp sweep, and a regular file on a wedged mount
/// can still hold a filesystem call forever. The load runs on
/// [`LOAD_THREAD_NAME`] with this wall bound, so a stuck mount costs one startup
/// delay instead of keeping the window from ever opening.
const LOAD_TIMEOUT: Duration = Duration::from_secs(10);

/// The thread name a bounded settings load carries, so a panic there is
/// attributed to `nostalgia-settings-load` rather than `<unnamed>`.
const LOAD_THREAD_NAME: &str = "nostalgia-settings-load";

/// Reads the settings file without trusting its path or length.
///
/// `std::fs::read` opens whatever the path names: a FIFO or device can block
/// the caller forever, and a huge file can exhaust memory. [`FileStore::load`]
/// runs on the startup thread before the window opens, so either fault leaves
/// the player unable to start. On Unix a nonblocking open prevents a FIFO
/// from waiting for a writer, even if the path or its symlink changes. Metadata
/// is checked on the opened handle before reading. [`read_bounded`] also covers
/// unreliable lengths (`/proc` files report zero).
fn read_settings_file(path: &Path) -> io::Result<Vec<u8>> {
    read_settings_file_with(path, safety::effective_uid())
}

/// [`read_settings_file`] with the reader's effective user injected, so a test
/// can prove a file owned by another account is refused without owning a
/// second account it could chown a scratch file to.
fn read_settings_file_with(path: &Path, effective_uid: u32) -> io::Result<Vec<u8>> {
    let (file, metadata) = open_regular_file(path, "the settings path is not a regular file")?;
    // The directory guards run before the file exists, and the mode check below
    // only tightens an opened file. A regular file another account planted
    // while a legacy install left the settings directory group-writable stays
    // theirs after the directory is tightened, and one created `0600` has no
    // group or world bit to tighten. Its saved `music_kit_user_token=` would
    // seed a session for that account, so the opened file's owner is the one
    // link-chain check the directory walk cannot make.
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;

        if !safety::settings_file_owner_is_trusted(metadata.uid(), effective_uid) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "it is owned by another account, so a saved sign-in token or skin path in it is \
                 not this account's choice; remove it and restart so this account can save its \
                 own",
            ));
        }
    }
    #[cfg(not(unix))]
    let _ = effective_uid;
    tighten_settings_file_permissions(&file, &metadata).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "the settings file is readable by group or other accounts and its \
                 permissions could not be made owner-only: {error}; run chmod 600 on it \
                 and restart"
            ),
        )
    })?;
    read_bounded(
        file,
        metadata.len(),
        MAX_SETTINGS_BYTES,
        oversized_settings_error,
    )
}

/// The error for a settings file larger than [`MAX_SETTINGS_BYTES`], naming
/// the cap so the stderr line explains why the file was not read. When
/// `observed` carries the opened file's reported length the message names that
/// size too, matching the save-side oversized report.
fn oversized_settings_error(observed: Option<u64>) -> io::Error {
    let cap_kib = MAX_SETTINGS_BYTES / 1024;
    let reason = match observed {
        Some(bytes) => {
            format!("the settings file is {bytes} bytes, larger than the {cap_kib} KiB cap")
        }
        None => format!("the settings file is larger than the {cap_kib} KiB cap"),
    };
    io::Error::new(io::ErrorKind::InvalidData, reason)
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
        self.save_with_hooks_and_read(settings, write, read_settings_file, after_merge);
    }

    /// [`Self::save_with_hooks`] with the merge's file read injected, so a test
    /// can make the existing file unreadable at save time without relying on
    /// the OS to produce that failure.
    fn save_with_hooks_and_read(
        &self,
        settings: &Settings,
        write: impl FnOnce(&Path, &str) -> WriteOutcome,
        read: impl Fn(&Path) -> io::Result<Vec<u8>>,
        after_merge: impl FnOnce(),
    ) {
        let read: &dyn Fn(&Path) -> io::Result<Vec<u8>> = &read;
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
        match settings_link_target_directory_if_unsafe(path) {
            Ok(None) => {}
            Ok(Some(directory)) => {
                eprintln!("{}", unsafe_settings_dir_report(&directory, path));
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
        // The file holding the exact text this store last published is this
        // process's own last save, so there is nothing another player changed
        // to merge in. Comparing the bytes is much cheaper than parsing them
        // back into a snapshot and merging field by field, which a file
        // carrying large saved lists pays for on every save.
        let file_unchanged = self.file_holds_last_write(path, read);
        let merged = if file_unchanged {
            None
        } else {
            match self.merged_for_save(settings, read) {
                Some(merged) => Some(merged),
                // The existing file could not be read, so this process cannot
                // tell which of its values another player changed. Writing the
                // whole snapshot would silently drop the other player's
                // changes; leave the file as it was and report the skipped save.
                None => return,
            }
        };
        let text = match &merged {
            None => text,
            Some(merged) if *merged == *settings => text,
            Some(merged) => {
                // The merged snapshot can encode longer than this one (another
                // player's lists may be larger), so re-check the cap.
                let text = merged.to_text();
                let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
                if length > MAX_SETTINGS_BYTES {
                    eprintln!("{}", oversized_settings_save_report(path, length));
                    return;
                }
                text
            }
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
        if outcome.published {
            let next_base = merged.unwrap_or_else(|| settings.clone());
            *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(next_base);
            *self
                .last_write
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(text);
        }
    }

    /// Whether the file still holds byte for byte the text this store last
    /// published, which means it holds this process's own last save and the
    /// merge would find nothing another player changed. A file that cannot be
    /// read, or that was rewritten since (by another process or an editor),
    /// answers `false`, so the save takes the full read-parse-merge path.
    fn file_holds_last_write(
        &self,
        path: &Path,
        read: &dyn Fn(&Path) -> io::Result<Vec<u8>>,
    ) -> bool {
        let last_write = self
            .last_write
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(last_write) = last_write.as_ref() else {
            return false;
        };
        read(path).is_ok_and(|bytes| bytes == last_write.as_bytes())
    }
}

impl FileStore {
    /// `settings` with every field this process left at its load-time value
    /// replaced by the value currently in the file, so two players changing
    /// different settings keep each other's changes instead of the last save
    /// writing a whole stale snapshot.
    ///
    /// The whole snapshot is returned when there is no baseline (no successful
    /// load, which is the first run), when the current file is absent, or when
    /// a recognized line cannot be applied: a missing value in a damaged file
    /// would otherwise read as a default and replace a value this process
    /// kept. A file written entirely by the player parses with no reports, so
    /// its values are the other player's real snapshot. An unknown key — a
    /// newer player's setting this build does not have, or a typo — does not
    /// block the merge: every recognized field still parsed, so its other
    /// values are still merged instead of being overwritten by this process's
    /// stale copy. `None` means the existing file is present but could not be
    /// read, so the caller must not overwrite it with this process's snapshot:
    /// that would silently drop whatever the other player wrote.
    fn merged_for_save(
        &self,
        settings: &Settings,
        read: &dyn Fn(&Path) -> io::Result<Vec<u8>>,
    ) -> Option<Settings> {
        #[cfg(test)]
        MERGE_COUNT.with(|count| count.set(count.get() + 1));
        let Some(path) = self.path.as_ref() else {
            return Some(settings.clone());
        };
        let base = self
            .baseline
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(base) = base else {
            return Some(settings.clone());
        };
        let bytes = match read(path) {
            Ok(bytes) => bytes,
            // A file that disappeared between the last-write check and the
            // merge is the first-run shape again: there is nothing to merge.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Some(settings.clone());
            }
            Err(error) => {
                eprintln!("{}", settings_merge_read_report(path, &error));
                return None;
            }
        };
        let Some(theirs) = Settings::from_text_for_merge(&String::from_utf8_lossy(&bytes)) else {
            return Some(settings.clone());
        };
        Some(settings.merged_with(&base, &theirs))
    }
}

#[cfg(test)]
mod tests;
