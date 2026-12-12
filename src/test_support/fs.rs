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

/// A unique scratch directory under the system temp directory, created
/// owner-only so settings and cache reads accept it as a configuration
/// directory.
pub(crate) fn scratch_dir(label: &str) -> std::path::PathBuf {
    let root = unique_temp_path(label);
    std::fs::create_dir_all(&root).expect("the scratch directory is creatable");
    // A permissive umask can leave a fresh directory group-writable, which
    // settings and cache reads refuse; model the normal owner-only config dir.
    #[cfg(unix)]
    set_mode(&root, 0o700);
    root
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
