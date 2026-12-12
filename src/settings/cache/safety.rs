//! The filesystem guards the cache applies before staging a write and
//! before every read: create a missing settings tree owner-only, refuse a
//! directory writable by group or other accounts, and refuse a cache-file
//! symlink owned by another account.

use std::io;
use std::path::Path;

use super::super::atomic_write::sweep_stale_temporaries;
use super::reports::{foreign_cache_symlink_report, unsafe_cache_dir_report};

/// Applies the write path's directory and link guards before anything is
/// staged or locked: creates a missing settings tree owner-only, refuses a
/// directory writable by group or other accounts, and refuses a
/// `browse-cache.json` symlink owned by another account. Returns `Ok(false)`
/// when a guard refused the write (after reporting it) and the caller must
/// stop. Once the location passes, it also sweeps stale staging temps a
/// killed cache write left behind.
///
/// The cache write also applies the settings save's two link guards before
/// staging anything. A group- or world-writable directory can hold a
/// `browse-cache.json` symlink another account planted, and a private
/// directory can still hold one planted before it was tightened; following
/// either would replace the link's target with cache JSON. Refusing the
/// write leaves the target alone; the cache is best-effort, so a refused
/// update merely falls back to no cache for that level.
pub(super) fn prepare_cache_write(path: &Path) -> io::Result<bool> {
    let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) else {
        return Ok(true);
    };
    crate::settings::file_store::create_owner_only_dir(dir)?;
    let safe = cache_location_is_safe(path)?;
    if safe {
        // A cache write killed before its rename leaves its hidden staging
        // sibling behind, and no load sweeps it (unlike the settings save's
        // load). Sweep only once the location is safe, and only temps old
        // enough not to belong to a write still in flight, so a crash cannot
        // accumulate multi-megabyte siblings across launches.
        sweep_stale_temporaries(path);
    }
    Ok(safe)
}

/// Applies the settings save's directory and link guards to a cache path:
/// refuses a directory writable by group or other accounts and a cache file
/// symlinked by another account, reporting each refusal and returning
/// `Ok(false)`. A missing cache path is normal (no file to read yet) and the
/// link check allows it; the directory check still runs, so a cache that does
/// not exist yet cannot be raced in through a writable directory. Shared by
/// the write path (after it builds the tree) and both read paths, so a cache
/// write cannot be redirected to overwrite a file and a cache read cannot be
/// fed rows from a file another account chose.
pub(super) fn cache_location_is_safe(path: &Path) -> io::Result<bool> {
    let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) else {
        return Ok(true);
    };
    match crate::settings::file_store::settings_directory_is_private(dir) {
        Ok(true) => {}
        Ok(false) => {
            eprintln!("{}", unsafe_cache_dir_report(dir, path));
            return Ok(false);
        }
        Err(error) => return Err(error),
    }
    match crate::settings::file_store::settings_symlink_is_foreign(path) {
        Ok(false) => {}
        Ok(true) => {
            eprintln!("{}", foreign_cache_symlink_report(path));
            return Ok(false);
        }
        Err(error) => return Err(error),
    }
    match crate::settings::file_store::settings_link_target_directory_if_unsafe(path) {
        Ok(None) => {}
        Ok(Some(directory)) => {
            eprintln!("{}", unsafe_cache_dir_report(&directory, path));
            return Ok(false);
        }
        Err(error) => return Err(error),
    }
    Ok(true)
}
