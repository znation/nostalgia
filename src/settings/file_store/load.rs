//! The bounded settings load and the read guards around it: the directory and
//! symlink checks, the size cap, and the wall bound on the startup read. This
//! module produces a [`Settings`] snapshot and never writes the file.

use std::io;
use std::path::Path;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::regular_file::{open_regular_file, read_bounded};

use super::super::Settings;
use super::super::atomic_write::sweep_stale_temporaries;
use super::reports::{
    foreign_settings_load_report, read_failure_message, unsafe_settings_load_report,
};
use super::safety::{
    effective_uid, settings_directory_is_private, settings_file_owner_is_trusted,
    settings_link_target_directory_if_unsafe, settings_symlink_is_foreign,
    tighten_settings_file_permissions,
};
use super::{FileStore, MAX_SETTINGS_BYTES, settings_parent};

impl FileStore {
    /// Read and parse the settings file, or `None` when persistence is
    /// disabled, the file is missing, or it cannot be read. Malformed lines
    /// fall back per key through the settings text parser, and each line the
    /// parse cannot use prints one stderr report naming the line number and
    /// why (see [`Settings::from_text_with_reports`]).
    ///
    /// A file that exists but cannot be read is not the defaults: its values
    /// are unknown, so the store records the failure and later [`save`] calls
    /// refuse to replace it (see
    /// [`Self::save`](super::super::seam::SettingsWriter::save)). A
    /// missing file is the normal first run and records nothing.
    ///
    /// [`save`]: super::super::seam::SettingsWriter::save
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
    pub(super) fn load_within(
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
    pub(super) fn load_with(
        &self,
        read: impl FnOnce(&Path) -> io::Result<Vec<u8>>,
    ) -> Option<Settings> {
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
pub(crate) fn read_settings_file(path: &Path) -> io::Result<Vec<u8>> {
    read_settings_file_with(path, effective_uid())
}

/// [`read_settings_file`] with the reader's effective user injected, so a test
/// can prove a file owned by another account is refused without owning a
/// second account it could chown a scratch file to.
pub(crate) fn read_settings_file_with(path: &Path, effective_uid: u32) -> io::Result<Vec<u8>> {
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

        if !settings_file_owner_is_trusted(metadata.uid(), effective_uid) {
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
pub(crate) fn oversized_settings_error(observed: Option<u64>) -> io::Error {
    let cap_kib = MAX_SETTINGS_BYTES / 1024;
    let reason = match observed {
        Some(bytes) => {
            format!("the settings file is {bytes} bytes, larger than the {cap_kib} KiB cap")
        }
        None => format!("the settings file is larger than the {cap_kib} KiB cap"),
    };
    io::Error::new(io::ErrorKind::InvalidData, reason)
}
