//! Where the browse cache file lives and whether that location is safe: the
//! owner-only settings tree, the stale staging temps, the directory and symlink
//! refusals, and the path derivation that disables the cache.

use super::*;

#[cfg(unix)]
use crate::test_support::set_mode;
use crate::test_support::{age_file, scratch_dir};
use std::path::{Path, PathBuf};

// A first launch's boot fetch can land — and write the cache — before
// the first settings save runs, so the tree the cache builds is the one
// that will hold the later token-bearing settings file. It must be the
// same owner-only tree the save builds: the save leaves an existing
// directory's mode alone, so a umask-permissive directory here would
// never be tightened.
#[cfg(unix)]
#[test]
fn a_first_launch_cache_write_creates_the_settings_tree_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let root = scratch_dir("owner-only");
    let cache = BrowseCache::beside_settings(Some(&root.join("a/b/settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    for component in ["a", "a/b"] {
        let mode = std::fs::metadata(root.join(component))
            .expect("the cache built the settings tree")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o077,
            0,
            "group/world bits set on {component}: {mode:o}"
        );
    }
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache write killed between staging and its rename leaves its hidden
// sibling behind. The next write sweeps that debris once it is old enough,
// while leaving a fresh temp (which may belong to a write still in flight)
// and another file's temp alone.
#[test]
fn a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write() {
    let root = scratch_dir("stale-temp");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let stale = root.join(format!(".{CACHE_FILE_NAME}.tmp-999999-0"));
    let fresh = root.join(format!(".{CACHE_FILE_NAME}.tmp-999999-1"));
    let unrelated = root.join(".other.json.tmp-999999-0");
    std::fs::write(&stale, "partial").unwrap();
    std::fs::write(&fresh, "in flight").unwrap();
    std::fs::write(&unrelated, "other file's temp").unwrap();
    age_file(&stale, 1200);

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert!(
        !stale.exists(),
        "a cache write must sweep the stale temp a killed write left"
    );
    assert!(
        fresh.exists(),
        "a fresh temp may belong to an in-flight write"
    );
    assert!(
        unrelated.exists(),
        "another file's temp is not the cache's to remove"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A legacy group-writable settings directory is not safe for the cache
// file either: another account with those rights can plant a
// `browse-cache.json` symlink to a file it can read, and a cache write
// that followed the link would replace that file with cache JSON. The
// cache must refuse the directory and leave the link's target alone.
#[cfg(unix)]
#[test]
fn a_group_writable_settings_directory_refuses_a_planted_cache_symlink() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-dir");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    set_mode(&config, 0o775);
    let target = root.join("user-file.json");
    std::fs::write(&target, "user bytes\n").unwrap();
    let path = config.join(CACHE_FILE_NAME);
    symlink(&target, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert_eq!(std::fs::read_to_string(&target).unwrap(), "user bytes\n");
    let mut entries: Vec<_> = std::fs::read_dir(&config)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from(CACHE_FILE_NAME)],
        "the refused cache write must leave only the planted link"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache read must apply the write path's location guards too: a legacy
// group-writable settings directory lets another account plant a
// `browse-cache.json` symlink, and following it would serve that account's
// rows from a file of its choosing. The read must refuse the link and
// leave both the target and the link alone.
#[cfg(unix)]
#[test]
fn a_group_writable_settings_directory_refuses_a_planted_cache_symlink_on_read() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-read");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    set_mode(&config, 0o775);
    let target = root.join("attacker-cache.json");
    let planted = format!(
        r#"{{"{}":{}}}"#,
        LEVEL_ARTISTS,
        serde_json::to_string(&artists()).unwrap()
    );
    std::fs::write(&target, &planted).unwrap();
    let path = config.join(CACHE_FILE_NAME);
    symlink(&target, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "a cache link planted in a group-writable directory must not be read"
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), planted);
    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache link this account owns can point into a directory another account
// can write, which can plant the target (or a link to a private file it wants
// replaced with cache JSON). The cache must refuse the link out of the private
// tree on both its read and write paths and leave the target alone.
#[cfg(unix)]
#[test]
fn a_cache_link_into_a_group_writable_target_directory_is_refused() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-target-dir");
    let config = root.join("config");
    let shared = root.join("shared");
    let victim = root.join("victim");
    for directory in [&config, &victim] {
        std::fs::create_dir_all(directory).unwrap();
        set_mode(directory, 0o700);
    }
    std::fs::create_dir_all(&shared).unwrap();
    set_mode(&shared, 0o775);

    let target = victim.join("cache.json");
    std::fs::write(&target, "user bytes\n").unwrap();
    let planted = shared.join(CACHE_FILE_NAME);
    symlink(&target, &planted).unwrap();
    let path = config.join(CACHE_FILE_NAME);
    symlink(&planted, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "user bytes\n",
        "a cache write through a writable target directory must leave the target alone"
    );
    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// The guard must not reject the supported case: a cache file symlinked by
// its owner in a private directory is still written through to its target.
#[cfg(unix)]
#[test]
fn a_cache_symlink_its_owner_created_in_a_private_directory_is_still_followed() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("owned-symlink");
    let private = root.join("config");
    std::fs::create_dir_all(&private).unwrap();
    set_mode(&private, 0o700);
    let target = root.join("cache.json");
    std::fs::write(&target, "{}").unwrap();
    let path = private.join(CACHE_FILE_NAME);
    symlink(&target, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&private.join("settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_disabled_cache_reads_and_writes_nothing() {
    let cache = BrowseCache::disabled();
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
}

#[test]
fn the_cache_path_follows_the_settings_path_or_is_disabled() {
    let root = scratch_dir("derive");
    let _ = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    assert!(
        std::fs::metadata(root.join(CACHE_FILE_NAME)).is_err(),
        "derivation alone creates no file"
    );

    // A settings path with no directory (a bare override) has nowhere to
    // sit the cache, so it is disabled rather than dropped in the
    // current directory.
    let bare = BrowseCache::beside_settings(Some(Path::new("settings.ini")));
    assert_eq!(bare.path, None);
    assert_eq!(BrowseCache::beside_settings(None).path, None);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_file_store_names_the_cache_file_beside_the_settings_file() {
    use crate::settings::file_store::FileStore;

    let root = scratch_dir("store");
    let store = FileStore::at(root.join("settings.ini"));
    assert_eq!(store.cache_path(), Some(root.join("browse-cache.json")));

    // A store with no resolved path disables the cache with it.
    let disabled =
        BrowseCache::beside_settings(FileStore::at(PathBuf::from("")).cache_path().as_deref());
    assert_eq!(disabled.path, None);
    std::fs::remove_dir_all(&root).unwrap();
}
