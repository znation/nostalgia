//! The offline browse cache: the last successful fetch's rows per browse
//! level, written beside the settings file as JSON and served when the same
//! level's fetch later fails, so a dead network or expired token still shows
//! the library's shape instead of only an error report. Stale rows are never
//! presented as live ones: the serving handler appends
//! [`CACHED_LIBRARY_NOTE`], which the view renders beside the rows, and a
//! level whose cached rows are missing, empty, or unreadable falls back to
//! the plain failure report.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

use super::atomic_write::write_atomically;

/// The cache file's name, resolved beside the settings file
/// ([`super::file_store::FileStore::cache_path`]).
pub const CACHE_FILE_NAME: &str = "browse-cache.json";

/// The note appended to a level's rows when they are served from this cache,
/// so the user never mistakes stale rows for live ones.
pub const CACHED_LIBRARY_NOTE: &str = "cached library — not refreshed";

// One key per browse level, shared by the write and read paths so a typo in
// one cannot silently mismatch the other.
/// The Artists level's key.
pub const LEVEL_ARTISTS: &str = "artists";
/// The Albums level's key.
pub const LEVEL_ALBUMS: &str = "albums";
/// The Songs level's key.
pub const LEVEL_SONGS: &str = "songs";
/// The All Songs level's key.
pub const LEVEL_ALL_SONGS: &str = "all_songs";
/// The All Albums level's key.
pub const LEVEL_ALL_ALBUMS: &str = "all_albums";
/// The Recently Added level's key.
pub const LEVEL_RECENTLY_ADDED: &str = "recently_added";
/// The Recently Played level's key.
pub const LEVEL_RECENTLY_PLAYED: &str = "recently_played";
/// The Playlists level's key.
pub const LEVEL_PLAYLISTS: &str = "playlists";
/// The Genres level's key.
pub const LEVEL_GENRES: &str = "genres";
/// The Years level's key.
pub const LEVEL_YEARS: &str = "years";
/// The Composers level's key.
pub const LEVEL_COMPOSERS: &str = "composers";

/// One JSON file holding every browse level's last successful fetch.
///
/// The file holds a JSON object mapping each level's key to that level's row
/// array; `write_level` rewrites it atomically through
/// [`write_atomically`], and `read_level` parses one level back out. Every
/// operation is best-effort: the cache never reports to the caller, and a
/// missing, corrupt, or unwritable file degrades to no cache — the failure
/// report the fetch would otherwise show is the fallback. Tests and the
/// player before `init_ui` attach one use [`Self::disabled`].
#[derive(Debug, Clone)]
pub struct BrowseCache {
    path: Option<PathBuf>,
}

impl BrowseCache {
    /// A cache that reads and writes nothing.
    #[must_use]
    pub fn disabled() -> Self {
        Self { path: None }
    }

    /// A cache for the file named beside `settings_path`, or
    /// [`Self::disabled`] when no settings path resolved (like the settings
    /// writer, the cache is skipped when persistence is disabled) or the
    /// path has no parent directory to sit in.
    #[must_use]
    pub fn beside_settings(settings_path: Option<&Path>) -> Self {
        let path = settings_path
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(|dir| dir.join(CACHE_FILE_NAME));
        Self { path }
    }

    /// Replaces `level`'s cached rows with `rows`, preserving the other
    /// levels', and writes the file atomically so a crash mid-write leaves
    /// the previous cache intact. A file that cannot be read or parsed
    /// counts as empty, so one corrupt cache degrades to a rewrite instead
    /// of never updating again.
    pub fn write_level<T: Serialize>(&self, level: &str, rows: &[T]) {
        let Some(path) = &self.path else { return };
        let mut map: serde_json::Map<String, serde_json::Value> = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let Ok(rows) = serde_json::to_value(rows) else {
            return;
        };
        map.insert(level.to_string(), rows);
        let Ok(text) = serde_json::to_string(&map) else {
            return;
        };
        if let Err(error) = write_cache(path, &text) {
            eprintln!(
                "nostalgia: could not update the offline browse cache at {}: {error}",
                path.display()
            );
        }
    }

    /// The rows cached for `level`, or `None` when the cache is disabled,
    /// the file is missing or corrupt, the level is absent, or its rows do
    /// not parse as the expected type.
    #[must_use]
    pub fn read_level<T: DeserializeOwned>(&self, level: &str) -> Option<Vec<T>> {
        let path = self.path.as_ref()?;
        let text = std::fs::read_to_string(path).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        let rows = value.get(level)?;
        serde_json::from_value(rows.clone()).ok()
    }
}

/// [`write_atomically`] after making sure the settings directory exists: on a
/// first launch the settings file may not have been written yet, and the
/// cache must not fail (and report) for that alone. The tree is built
/// owner-only like the settings save's own ([`super::file_store::
/// create_owner_only_dir`]): a first launch's boot fetch can land and write
/// the cache before the first save runs, so a directory built with the
/// platform default mode would stay umask-permissive for good — the save
/// deliberately leaves an existing directory's mode alone — and the
/// token-bearing settings file the user later signs in with would sit in a
/// group- or world-accessible directory.
///
/// The cache write also applies the settings save's two link guards before
/// staging anything. A group- or world-writable directory can hold a
/// `browse-cache.json` symlink another account planted, and a private
/// directory can still hold one planted before it was tightened; following
/// either would replace the link's target with cache JSON. Refusing the
/// write leaves the target alone; the cache is best-effort, so a refused
/// update merely falls back to no cache for that level.
fn write_cache(path: &Path, text: &str) -> io::Result<()> {
    let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) else {
        return write_atomically(path, text);
    };
    super::file_store::create_owner_only_dir(dir)?;
    match super::file_store::settings_directory_is_private(dir) {
        Ok(true) => {}
        Ok(false) => {
            eprintln!("{}", unsafe_cache_dir_report(dir, path));
            return Ok(());
        }
        Err(error) => return Err(error),
    }
    match super::file_store::settings_symlink_is_foreign(path, dir) {
        Ok(false) => {}
        Ok(true) => {
            eprintln!("{}", foreign_cache_symlink_report(path));
            return Ok(());
        }
        Err(error) => return Err(error),
    }
    write_atomically(path, text)
}

/// The diagnostic for a cache update refused because the settings directory
/// is writable by group or other accounts: names the directory, why the
/// update stopped, and the mode fix, so a cache that stops refreshing says
/// what to change instead of failing silently.
fn unsafe_cache_dir_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to update the offline browse cache {}: its directory {} is writable by group or \
         other accounts, which could replace the cache file with a link and overwrite the file that \
         link names; make that directory owner-only (for example chmod 700 {}) and restart to \
         update the cache again",
        path.display(),
        directory.display(),
        directory.display()
    )
}

/// The diagnostic for a cache update refused because the cache path is a
/// symlink some other account created: names the link, why the update
/// stopped, and the recovery, so a planted link left behind after its
/// directory was tightened cannot redirect the cache write.
fn foreign_cache_symlink_report(path: &Path) -> String {
    format!(
        "refusing to update the offline browse cache {}: it is a symbolic link created by another \
         account, which could make the cache overwrite a file that account chose; remove that link \
         (the next cache update then writes a regular file) and restart to update the cache again",
        path.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Album, Artist, Song};
    use crate::test_support::{sample_album, sample_artist, sample_song};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "nostalgia-cache-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        // The settings-directory guard refuses a group- or world-writable
        // parent; this host's umask can make a fresh temp directory 0775, so
        // tests whose parent is the scratch root need it private.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = std::fs::metadata(&root).unwrap().permissions();
            permissions.set_mode(0o700);
            std::fs::set_permissions(&root, permissions).unwrap();
        }
        root
    }

    fn artists() -> Vec<Artist> {
        vec![sample_artist()]
    }

    // `Artist::album_count` is derived display data serde skips, so a cached
    // row reads back with it zeroed: the cache keeps the library's shape, and
    // the serving handler recomposes the labels from that shape.
    fn uncached_artist_count() -> Artist {
        Artist {
            album_count: 0,
            ..sample_artist()
        }
    }

    fn songs() -> Vec<Song> {
        vec![sample_song()]
    }

    #[test]
    fn a_written_level_reads_back_through_the_same_key() {
        let root = scratch_dir("roundtrip");
        let settings = root.join("settings.ini");
        let cache = BrowseCache::beside_settings(Some(&settings));

        cache.write_level(LEVEL_ARTISTS, &artists());
        cache.write_level(LEVEL_SONGS, &songs());

        let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
        assert_eq!(read, vec![uncached_artist_count()]);
        let read: Vec<Song> = cache.read_level(LEVEL_SONGS).expect("songs cached");
        assert_eq!(read, songs());
        assert_eq!(
            cache.read_level::<Artist>(LEVEL_ALBUMS),
            None,
            "a level never written reads as no cache"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_cache_file_sits_beside_the_settings_file_and_carries_every_level() {
        let root = scratch_dir("path");
        let settings = root.join("settings.ini");
        let cache = BrowseCache::beside_settings(Some(&settings));

        cache.write_level(LEVEL_ARTISTS, &artists());

        assert_eq!(
            std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
            format!(
                r#"{{"{}":[{{"id":"artist-1","name":"The Sample Band"}}]}}"#,
                LEVEL_ARTISTS
            ),
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn writing_one_level_preserves_the_others() {
        let root = scratch_dir("preserve");
        let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
        cache.write_level(LEVEL_ARTISTS, &artists());

        let mut album = sample_album();
        album.title = "Second".to_string();
        cache.write_level(LEVEL_ALBUMS, &[album]);

        let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists kept");
        assert_eq!(read, vec![uncached_artist_count()]);
        let read: Vec<Album> = cache.read_level(LEVEL_ALBUMS).expect("albums written");
        assert_eq!(
            read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
            ["Second"]
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write() {
        let root = scratch_dir("corrupt");
        let path = root.join(CACHE_FILE_NAME);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(&path, "not json at all").unwrap();
        let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));

        assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);

        cache.write_level(LEVEL_ARTISTS, &artists());
        let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("rewritten");
        assert_eq!(read, vec![uncached_artist_count()]);
        std::fs::remove_dir_all(&root).unwrap();
    }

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

        cache.write_level(LEVEL_ARTISTS, &artists());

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

    // A legacy group-writable settings directory is not safe for the cache
    // file either: another account with those rights can plant a
    // `browse-cache.json` symlink to a file it can read, and a cache write
    // that followed the link would replace that file with cache JSON. The
    // cache must refuse the directory and leave the link's target alone.
    #[cfg(unix)]
    #[test]
    fn a_group_writable_settings_directory_refuses_a_planted_cache_symlink() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let root = scratch_dir("unsafe-dir");
        let config = root.join("config");
        std::fs::create_dir_all(&config).unwrap();
        let mut permissions = std::fs::metadata(&config).unwrap().permissions();
        permissions.set_mode(0o775);
        std::fs::set_permissions(&config, permissions).unwrap();
        let target = root.join("user-file.json");
        std::fs::write(&target, "user bytes\n").unwrap();
        let path = config.join(CACHE_FILE_NAME);
        symlink(&target, &path).unwrap();
        let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

        cache.write_level(LEVEL_ARTISTS, &artists());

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

    // The guard must not reject the supported case: a cache file symlinked by
    // its owner in a private directory is still written through to its target.
    #[cfg(unix)]
    #[test]
    fn a_cache_symlink_its_owner_created_in_a_private_directory_is_still_followed() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let root = scratch_dir("owned-symlink");
        let private = root.join("config");
        std::fs::create_dir_all(&private).unwrap();
        let mut permissions = std::fs::metadata(&private).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&private, permissions).unwrap();
        let target = root.join("cache.json");
        std::fs::write(&target, "{}").unwrap();
        let path = private.join(CACHE_FILE_NAME);
        symlink(&target, &path).unwrap();
        let cache = BrowseCache::beside_settings(Some(&private.join("settings.ini")));

        cache.write_level(LEVEL_ARTISTS, &artists());

        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
        assert_eq!(read, vec![uncached_artist_count()]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn unsafe_cache_dir_report_names_the_directory_and_the_recovery() {
        let report = unsafe_cache_dir_report(
            Path::new("/cfg/nostalgia"),
            Path::new("/cfg/nostalgia/browse-cache.json"),
        );
        assert!(report.contains("/cfg/nostalgia"), "{report}");
        assert!(report.contains("writable by group or other"), "{report}");
        assert!(report.contains("chmod 700"), "{report}");
        assert!(report.contains("restart"), "{report}");
    }

    #[test]
    fn foreign_cache_symlink_report_names_the_link_and_the_recovery() {
        let report = foreign_cache_symlink_report(Path::new("/cfg/nostalgia/browse-cache.json"));
        assert!(
            report.contains("/cfg/nostalgia/browse-cache.json"),
            "{report}"
        );
        assert!(report.contains("symbolic link"), "{report}");
        assert!(report.contains("remove that link"), "{report}");
        assert!(report.contains("restart"), "{report}");
    }

    #[test]
    fn a_disabled_cache_reads_and_writes_nothing() {
        let cache = BrowseCache::disabled();
        cache.write_level(LEVEL_ARTISTS, &artists());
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
}
