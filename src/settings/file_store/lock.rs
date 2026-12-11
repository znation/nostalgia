//! The cross-process advisory lock a settings save holds across its
//! read-merge-rename, so writers in different processes cannot interleave and
//! drop each other's changes.

use std::fs::File;
use std::io;
use std::path::Path;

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
pub(super) struct SettingsLock {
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
    pub(super) fn acquire(settings_path: &Path) -> io::Result<Self> {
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
pub(super) struct SettingsLock;

#[cfg(not(unix))]
impl SettingsLock {
    pub(super) fn acquire(_settings_path: &Path) -> io::Result<Self> {
        Ok(Self)
    }
}
