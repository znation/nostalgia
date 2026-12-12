//! The cross-process advisory lock files that serialize writers in different
//! processes.
//!
//! A lock file is created owner-only and opened without following a symlink,
//! so another account cannot redirect the open. The lock is held on the open
//! file, so the process exiting or crashing releases it and the lock file
//! itself is left in place (removing it would race another process that has
//! just opened it).

use std::fs::File;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

/// How often a waiting caller checks a lock it did not get. Short enough that
/// a lock held for one short write is picked up promptly, long enough that the
/// wait does not spin.
pub(crate) const LOCK_POLL: Duration = Duration::from_millis(5);

/// Open (creating if needed) the lock file at `path`, owner-only and without
/// following a symlink another account may have planted there.
pub(crate) fn open_lock_file(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;

    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
        .open(path)
}

/// Take the exclusive advisory lock on `file`, polling every [`LOCK_POLL`]
/// until `wait` has passed. A lock another writer holds is waited out; any
/// other lock failure is returned at once. A timeout returns
/// [`io::ErrorKind::TimedOut`] naming the `holder` ("process" or "launch") and
/// the `lock_name` for the caller's report.
pub(crate) fn lock_exclusively(
    file: &File,
    wait: Duration,
    holder: &str,
    lock_name: &str,
) -> io::Result<()> {
    let deadline = Instant::now() + wait;
    loop {
        match rustix::fs::flock(file, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(()),
            Err(error) => {
                let error = io::Error::from(error);
                if error.kind() != io::ErrorKind::WouldBlock {
                    return Err(error);
                }
            }
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("another {holder} held the {lock_name} lock for more than {wait:?}"),
            ));
        }
        std::thread::sleep(LOCK_POLL);
    }
}
