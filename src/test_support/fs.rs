//! Unique scratch directories and file-age fixtures shared by test modules.

use std::path::Path;
use std::time::{Duration, SystemTime};

/// A unique path under the system temp directory, not created: tests that
/// want a file write to it, tests that want a directory pass it to
/// [`scratch_dir`].
pub(crate) fn unique_temp_path(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("nostalgia-{label}-{}-{nanos}", std::process::id()))
}

/// Sets `path`'s Unix permission bits to `mode`.
#[cfg(unix)]
pub(crate) fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("the path's permissions are settable");
}

/// A scratch directory that removes itself when dropped.
///
/// [`scratch_dir`] hands one of these out, so the directory is cleaned
/// up on the way out — panics included — and no `scratch_dir` call site
/// carries a manual `remove_dir_all` line. Deref (and `AsRef`) give the
/// inner [`Path`], so `root.join(..)`, `&root`, and friends keep working.
pub(crate) struct ScratchDir(std::path::PathBuf);

impl Drop for ScratchDir {
    fn drop(&mut self) {
        // Test hygiene, not a contract: a removal that fails leaks a temp
        // directory, but must never panic — least of all while unwinding.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

/// A unique scratch directory under the system temp directory, created
/// owner-only so settings and cache reads accept it as a configuration
/// directory. The [`ScratchDir`] removes the directory when it drops.
pub(crate) fn scratch_dir(label: &str) -> ScratchDir {
    let root = unique_temp_path(label);
    std::fs::create_dir_all(&root).expect("the scratch directory is creatable");
    // A permissive umask can leave a fresh directory group-writable, which
    // settings and cache reads refuse; model the normal owner-only config dir.
    #[cfg(unix)]
    set_mode(&root, 0o700);
    ScratchDir(root)
}

/// Moves `path`'s modification time `seconds` into the past.
pub(crate) fn age_file(path: &Path, seconds: u64) {
    let file = std::fs::File::options()
        .write(true)
        .open(path)
        .expect("the aged file is writable");
    file.set_modified(SystemTime::now() - Duration::from_secs(seconds))
        .expect("the file's modification time is settable");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scratch_dir_removes_its_directory_when_dropped() {
        let path = {
            let root = scratch_dir("guard-drop");
            let path = root.join("settings.ini");
            std::fs::write(&path, b"volume=0.25").unwrap();
            assert!(
                root.is_dir(),
                "the scratch directory exists while the guard is held"
            );
            path
        };
        assert!(
            !path.exists(),
            "dropping the guard removed the directory and its file"
        );
    }

    #[test]
    fn a_scratch_dir_cleans_up_even_when_its_scope_panics() {
        let path = std::cell::Cell::new(None::<std::path::PathBuf>);
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let root = scratch_dir("guard-panic");
            let p = root.join("settings.ini");
            path.set(Some(p.clone()));
            std::fs::write(&p, b"volume=0.25").unwrap();
            panic!("the simulated test failure");
        }));
        assert!(panicked.is_err(), "the guarded scope panicked as intended");
        let path = path
            .into_inner()
            .expect("the guarded scope recorded its path");
        assert!(
            !path.exists(),
            "unwinding dropped the guard, which removed the directory"
        );
    }
}
