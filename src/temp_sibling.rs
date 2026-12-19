//! The hidden sibling temp name the crash-safe writers stage replacements
//! under. Both atomic writers — the settings file's text write
//! ([`crate::settings::atomic_write`]) and the artwork cache's byte write
//! ([`crate::artwork::disk`]) — draw their staged sibling from here, so a
//! killed save leaves debris in the one shape the settings sweep knows how to
//! clean: a dot-prefixed sibling of the target named
//! `.{target}.tmp-{pid}-{counter}`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// A sibling of `path` to stage a replacement in. The process id and a
/// per-process counter keep concurrent saves (and concurrent processes) from
/// staging into the same file. The counter is shared by every writer in the
/// process, so two staged names never collide even across modules.
pub fn temporary_sibling(path: &Path) -> PathBuf {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let mut name = OsString::from(".");
    if let Some(file_name) = path.file_name() {
        name.push(file_name);
    }
    name.push(format!(
        ".tmp-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_staged_sibling_is_a_hidden_dot_prefixed_temp_of_the_target() {
        let target = Path::new("/cfg/nostalgia/settings.ini");
        let staged = temporary_sibling(target);
        assert_eq!(staged.parent(), Some(Path::new("/cfg/nostalgia")));
        let file_name = staged.file_name().unwrap().to_string_lossy();
        assert!(
            file_name.starts_with(".settings.ini.tmp-"),
            "unexpected staged name {file_name}"
        );
        // The pid-and-counter tail: the name carries this process's id and a
        // decimal counter, the shape the settings' stale-temp sweep matches.
        let tail = &file_name[".settings.ini.tmp-".len()..];
        let (pid, counter) = tail.split_once('-').expect("pid and counter");
        assert_eq!(pid, std::process::id().to_string());
        assert!(counter.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn two_draws_never_stage_into_the_same_name() {
        let target = Path::new("/cfg/nostalgia/artwork-cache.bin");
        assert_ne!(temporary_sibling(target), temporary_sibling(target));
    }

    #[test]
    fn a_target_without_a_file_name_still_stages_a_sibling() {
        // A path like `/` has no file name; the draw keeps the hidden
        // dot-prefix shape rather than panicking, matching the
        // pre-extraction behavior of both writers.
        let staged = temporary_sibling(Path::new("/"));
        assert_eq!(staged.parent(), Some(Path::new("/")));
        assert!(
            staged
                .file_name()
                .unwrap()
                .to_string_lossy()
                .contains(".tmp-")
        );
    }
}
