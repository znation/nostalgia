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
fn write_cache(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        super::file_store::create_owner_only_dir(dir)?;
    }
    write_atomically(path, text)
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
