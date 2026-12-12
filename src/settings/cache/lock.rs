//! The cross-process advisory lock a cache writer holds from its snapshot
//! read through its rename, so writers in different processes cannot
//! interleave their read-modify-write cycles and drop each other's levels.

use std::io;
use std::path::Path;

/// The sibling file whose advisory lock serializes cache writers in different
/// processes. It is created once and left in place: removing a lock file races
/// another process that has just opened it, while `flock` releases the lock
/// when the holder exits or crashes.
#[cfg(unix)]
const CACHE_LOCK_FILE_NAME: &str = "browse-cache.json.lock";

/// How long a cache write waits for another process's cache lock before it
/// gives up and reports that this update was skipped. The holder is another
/// player doing one short atomic write, so this bounds the update thread's
/// wait without turning a wedged holder into a UI hang. A test can inject
/// another wait through [`CacheLock::acquire`]; production passes this value.
pub(super) const CACHE_LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// How often a waiting cache write checks the lock again.
#[cfg(unix)]
const CACHE_LOCK_POLL: std::time::Duration = std::time::Duration::from_millis(5);

/// The advisory lock a cache writer holds from its snapshot read through its
/// rename, so writers in different processes cannot interleave their
/// read-modify-write cycles and drop each other's levels.
#[cfg(unix)]
pub(super) struct CacheLock {
    /// The open lock file. Closing it, including by the process exiting or
    /// crashing, releases the lock.
    _file: std::fs::File,
}

#[cfg(unix)]
impl CacheLock {
    /// Takes the lock, waiting at most `wait` (production passes
    /// [`CACHE_LOCK_WAIT`]). The lock file is created owner-only and is never
    /// followed if another account replaced it with a symlink; a refused lock
    /// is returned, not ignored, so the caller can skip the write and report
    /// it.
    pub(super) fn acquire(cache_path: &Path, wait: std::time::Duration) -> io::Result<Self> {
        use std::os::unix::fs::OpenOptionsExt;

        let directory = cache_path
            .parent()
            .filter(|directory| !directory.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let lock_path = directory.join(CACHE_LOCK_FILE_NAME);
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
            .open(&lock_path)?;
        let deadline = std::time::Instant::now() + wait;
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
                    format!("another process held the cache lock for more than {wait:?}"),
                ));
            }
            std::thread::sleep(CACHE_LOCK_POLL);
        }
    }
}

/// A no-op lock on platforms without `flock`; the stamp check still notices a
/// rewrite that already finished there.
#[cfg(not(unix))]
pub(super) struct CacheLock;

#[cfg(not(unix))]
impl CacheLock {
    pub(super) fn acquire(_cache_path: &Path, _wait: std::time::Duration) -> io::Result<Self> {
        Ok(Self)
    }
}
