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

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;

    fn scratch_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is after the epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "nostalgia-flock-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("the scratch directory is creatable");
        root
    }

    // The lock file is the coordination point between writers, so it must be
    // the owner's alone; another account that can write it can replace it.
    #[test]
    fn open_lock_file_creates_an_owner_only_file() {
        let root = scratch_dir("mode");
        let path = root.join("lock");

        drop(open_lock_file(&path).expect("the lock file is creatable"));

        let mode = std::fs::metadata(&path)
            .expect("the created file is readable")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            mode, 0o600,
            "a lock file must be readable by its owner alone"
        );
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }

    // A symlink planted at the lock path would redirect the open to a file
    // another account controls, so the open refuses the link instead of
    // following it. The test leaves the link in place and checks the target
    // was neither opened nor changed.
    #[test]
    fn open_lock_file_refuses_a_symlink_planted_at_the_lock_path() {
        let root = scratch_dir("symlink");
        let target = root.join("victim");
        std::fs::write(&target, "user bytes\n").expect("the target file is writable");
        let link = root.join("lock");
        symlink(&target, &link).expect("the planted link is creatable");

        open_lock_file(&link).expect_err("a symlink at the lock path must be refused");

        assert_eq!(
            std::fs::read_to_string(&target).expect("the target is readable"),
            "user bytes\n",
            "a refused open must leave the link's target alone"
        );
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }

    // A lock another writer holds is waited out rather than refused: the
    // waiter takes it once the holder's file is closed.
    #[test]
    fn lock_exclusively_waits_out_a_holder_that_releases() {
        let root = scratch_dir("wait");
        let path = root.join("lock");
        let held = open_lock_file(&path).expect("the lock file is creatable");
        lock_exclusively(&held, Duration::ZERO, "process", "cache")
            .expect("a free lock is taken immediately");

        let waiter_path = path.clone();
        let waiter = std::thread::spawn(move || {
            let file = open_lock_file(&waiter_path).expect("the waiter opens the lock file");
            lock_exclusively(&file, Duration::from_secs(5), "process", "cache")
        });
        std::thread::sleep(Duration::from_millis(50));
        drop(held);

        waiter
            .join()
            .expect("the waiter thread does not panic")
            .expect("the waiter takes the released lock");
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }

    // A lock still held when the bound passes reports a timeout naming the
    // holder, the lock and the bound, so each caller's report can say what
    // was skipped and why. It must not report success or a generic failure.
    #[test]
    fn lock_exclusively_times_out_naming_the_holder_and_the_lock() {
        let root = scratch_dir("timeout");
        let path = root.join("lock");
        let held = open_lock_file(&path).expect("the lock file is creatable");
        lock_exclusively(&held, Duration::ZERO, "process", "cache")
            .expect("a free lock is taken immediately");
        let waiter = open_lock_file(&path).expect("the waiter opens the lock file");

        let error = lock_exclusively(
            &waiter,
            Duration::from_millis(20),
            "launch",
            "socket replacement",
        )
        .expect_err("a lock held past the bound must time out");

        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        let report = error.to_string();
        assert!(report.contains("another launch"), "{report}");
        assert!(report.contains("socket replacement"), "{report}");
        assert!(report.contains("20ms"), "{report}");
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }
}
