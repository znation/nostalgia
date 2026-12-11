//! The offline browse cache: the last successful fetch's rows per browse
//! level, written beside the settings file as JSON and served when the same
//! level's fetch later fails, so a dead network or expired token still shows
//! the library's shape instead of only an error report. Stale rows are never
//! presented as live ones: the serving handler appends
//! [`CACHED_LIBRARY_NOTE`], which the view renders beside the rows, and a
//! level whose cached rows are missing, empty, or unreadable falls back to
//! the plain failure report.

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use serde::{Serialize, de::DeserializeOwned};

use super::atomic_write::write_atomically;

/// The cache file's name, resolved beside the settings file
/// ([`super::file_store::FileStore::cache_path`]).
pub const CACHE_FILE_NAME: &str = "browse-cache.json";

/// The sibling file whose advisory lock serializes cache writers in different
/// processes. It is created once and left in place: removing a lock file races
/// another process that has just opened it, while `flock` releases the lock
/// when the holder exits or crashes.
#[cfg(unix)]
const CACHE_LOCK_FILE_NAME: &str = "browse-cache.json.lock";

/// How long a cache write waits for another process's cache lock before it
/// gives up and reports that this update was skipped. The holder is another
/// player doing one short atomic write, so this bounds the update thread's
/// wait without turning a wedged holder into a UI hang.
#[cfg(unix)]
const CACHE_LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// How often a waiting cache write checks the lock again.
#[cfg(unix)]
const CACHE_LOCK_POLL: std::time::Duration = std::time::Duration::from_millis(5);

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

/// One JSON file holding every browse level's last successful fetch, with the
/// serialized levels kept in memory after the first write.
///
/// The file holds a JSON object mapping each level's key to that level's row
/// array; `write_level` rewrites it atomically through
/// [`write_atomically`], and `read_level` parses one level back out. Every
/// operation is best-effort: the cache never reports to the caller, and a
/// missing, corrupt, or unwritable file degrades to no cache — the failure
/// report the fetch would otherwise show is the fallback. Tests and the
/// player before `init_ui` attach one use [`Self::disabled`].
///
/// The first write reads and parses the existing file into one serialized
/// text per level; each later write serializes only the level it replaces and
/// splices it into that snapshot, re-reading it first if another process
/// rewrote the file. A large library's file is megabytes, so re-reading and
/// re-serializing every other level on each write would make a one-row level
/// update pay for the whole file on iced's update thread.
#[derive(Clone)]
pub struct BrowseCache {
    path: Option<PathBuf>,
    /// The serialized levels, loaded from the file by the first write and
    /// shared by clones. `None` until then; a missing or corrupt file loads
    /// as an empty map.
    levels: Arc<Mutex<Option<Levels>>>,
}

/// The cache's serialized levels and the identity of the file they came from.
struct Levels {
    /// Each level's rows as their serialized JSON text.
    texts: BTreeMap<String, String>,
    /// The stamp of the file these texts were loaded from or last written to,
    /// or `None` when the file was missing. Before a write, a file that is
    /// now present with another stamp was rewritten by another process (a
    /// second player keeps running when its remote-control socket fails to
    /// bind), so the snapshot is reloaded instead of clobbering its levels.
    file: Option<FileStamp>,
}

/// A file's identity for spotting an external rewrite: its length, its
/// modification time, and (on Unix) its inode, which each atomic write's
/// rename changes.
#[derive(Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    inode: u64,
}

impl FileStamp {
    fn of(metadata: &std::fs::Metadata) -> Self {
        Self {
            len: metadata.len(),
            modified: metadata.modified().ok(),
            #[cfg(unix)]
            inode: std::os::unix::fs::MetadataExt::ino(metadata),
        }
    }
}

/// Shows the path alone: the cached level texts are megabytes on a large
/// library and must not turn a test failure's `Debug` output into one.
impl std::fmt::Debug for BrowseCache {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BrowseCache")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl BrowseCache {
    /// A cache that reads and writes nothing.
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            path: None,
            levels: Arc::new(Mutex::new(None)),
        }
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
        Self {
            path,
            levels: Arc::new(Mutex::new(None)),
        }
    }

    /// Replaces `level`'s cached rows with `rows`, preserving the other
    /// levels', and writes the file atomically so a crash mid-write leaves
    /// the previous cache intact. A file that cannot be read or parsed
    /// counts as empty, so one corrupt cache degrades to a rewrite instead
    /// of never updating again. Rows that cannot be serialized report the
    /// level and cause on stderr and skip the update, leaving the file alone.
    ///
    /// Only the level being replaced is serialized; the others are the texts
    /// loaded from the file, so an update's cost follows its own rows plus
    /// the file's bytes, not every level's rows again. The whole read-merge-
    /// rename runs under a cross-process lock, so two players writing the
    /// cache at the same instant cannot publish snapshots that each drop the
    /// other's level. A lock held past the bounded wait skips this update and
    /// reports it rather than blocking the update thread or racing the
    /// holder's write.
    pub fn write_level<T: Serialize>(&self, level: &str, rows: &[T]) {
        self.write_level_with(level, rows, || {});
    }

    /// [`Self::write_level`] with a hook run after the cache lock and the
    /// loaded snapshot are in hand and before the level is spliced in, so a
    /// test can make another writer arrive at the one point the lock is meant
    /// to serialize.
    fn write_level_with<T: Serialize>(
        &self,
        level: &str,
        rows: &[T],
        after_snapshot: impl FnOnce(),
    ) {
        let Some(path) = &self.path else { return };
        let rows = match serde_json::to_string(rows) {
            Ok(rows) => rows,
            Err(error) => {
                eprintln!("{}", cache_serialize_failure_report(level, &error));
                return;
            }
        };
        match prepare_cache_write(path) {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                eprintln!("{}", cache_write_failure_report(path, level, &error));
                return;
            }
        }
        let _lock = match CacheLock::acquire(path) {
            Ok(lock) => lock,
            Err(error) => {
                eprintln!("{}", cache_lock_failure_report(path, level, &error));
                return;
            }
        };
        let mut levels = self.loaded_levels();
        let Some(levels) = levels.as_mut() else {
            return;
        };
        after_snapshot();
        levels.texts.insert(level.to_string(), rows);
        let text = levels_text(&levels.texts);
        if let Err(error) = write_atomically(path, &text) {
            eprintln!("{}", cache_write_failure_report(path, level, &error));
        }
        // The write may have failed after publishing the file (the
        // directory sync is the last step), so stamp whatever is there now
        // rather than assuming the old stamp still names it.
        levels.file = self.file_stamp();
    }

    /// The cache's serialized levels, reading and parsing the file on the
    /// first call and again when the file has been rewritten since. A
    /// missing, unreadable, corrupt, or non-object file counts as empty, so
    /// one corrupt cache degrades to a rewrite instead of never updating
    /// again. A file that disappeared since the snapshot was loaded keeps the
    /// snapshot: the earlier write's levels are still this process's best
    /// copy, as pinned by `a_later_write_keeps_the_levels_an_earlier_write_stored`.
    fn loaded_levels(&self) -> MutexGuard<'_, Option<Levels>> {
        let mut levels = self.levels.lock().unwrap_or_else(PoisonError::into_inner);
        let reload = match levels.as_ref() {
            None => true,
            Some(current) => {
                let on_disk = self.file_stamp();
                on_disk.is_some() && on_disk != current.file
            }
        };
        if reload {
            *levels = Some(self.read_snapshot());
        }
        levels
    }

    /// The file's levels now, with an empty map and the current file stamp
    /// when it is missing, unreadable, corrupt, or not a JSON object.
    fn read_snapshot(&self) -> Levels {
        match self.read_file_levels() {
            Some((texts, file)) => Levels {
                texts,
                file: Some(file),
            },
            None => Levels {
                texts: BTreeMap::new(),
                file: self.file_stamp(),
            },
        }
    }

    /// The current cache file's stamp, or `None` when it cannot be read.
    fn file_stamp(&self) -> Option<FileStamp> {
        let path = self.path.as_ref()?;
        std::fs::metadata(path)
            .ok()
            .map(|metadata| FileStamp::of(&metadata))
    }

    /// The file's levels as their serialized JSON texts and the stamp of the
    /// file they came from, or `None` when the file is missing, unreadable, or
    /// not a JSON object. The read goes through the same bounded regular-file
    /// reader as [`Self::read_level`].
    fn read_file_levels(&self) -> Option<(BTreeMap<String, String>, FileStamp)> {
        let path = self.path.as_ref()?;
        let (bytes, stamp) = read_cache_file(path).ok()?;
        let value: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&bytes).ok()?;
        let mut levels = BTreeMap::new();
        for (level, rows) in value {
            levels.insert(level, serde_json::to_string(&rows).ok()?);
        }
        Some((levels, stamp))
    }

    /// The rows cached for `level`, or `None` when the cache is disabled,
    /// the file is missing or corrupt, the level is absent, or its rows do
    /// not parse as the expected type.
    #[must_use]
    pub fn read_level<T: DeserializeOwned>(&self, level: &str) -> Option<Vec<T>> {
        let path = self.path.as_ref()?;
        let (bytes, _) = read_cache_file(path).ok()?;
        let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        let rows = value.get(level)?;
        serde_json::from_value(rows.clone()).ok()
    }
}

/// The cache file's text for `levels`: a JSON object with each level's
/// already serialized rows spliced in, keys in the same sorted order
/// `serde_json`'s map writes them. Each key is escaped by `serde_json`, so an
/// arbitrary level name still produces valid JSON.
fn levels_text(levels: &BTreeMap<String, String>) -> String {
    let mut text = String::from("{");
    let mut first = true;
    for (level, rows) in levels {
        let Ok(key) = serde_json::to_string(level) else {
            continue;
        };
        if !first {
            text.push(',');
        }
        first = false;
        text.push_str(&key);
        text.push(':');
        text.push_str(rows);
    }
    text.push('}');
    text
}

/// The largest browse-cache file either read path will take.
///
/// The cache holds the last successful rows for every level, so a large
/// library is a real multi-megabyte file; a cap with room for that still bounds
/// an accidental or hostile path. Both reads run on iced's update thread, so a
/// huge file must not be read into memory there.
const MAX_CACHE_BYTES: u64 = 16 * 1024 * 1024;

/// Reads the cache file without trusting its path or reported length.
///
/// Both [`BrowseCache::read_level`] and the one file read the first
/// [`BrowseCache::write_level`] does happen on iced's update thread, and the settings
/// directory beside the file can be one another account wrote while a legacy
/// install left it group-writable (or can still hold a file it planted before
/// the directory was tightened). A plain `read_to_string` there would block the
/// UI forever on a planted FIFO and read a device such as `/dev/zero` — or any
/// oversized file — until memory ran out. The open is nonblocking on Unix and
/// the metadata comes from the opened handle, so a path swapped between naming
/// and opening still cannot make the read block; the length check and the
/// bounded read then refuse an oversized file even when its reported length is
/// unreliable.
fn read_cache_file(path: &Path) -> io::Result<(Vec<u8>, FileStamp)> {
    if !cache_location_is_safe(path)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the browse cache location is not private",
        ));
    }
    let mut options = std::fs::File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the cache path is not a regular file",
        ));
    }
    if metadata.len() > MAX_CACHE_BYTES {
        return Err(oversized_cache_error());
    }
    let mut bytes = Vec::new();
    file.take(MAX_CACHE_BYTES + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_CACHE_BYTES {
        return Err(oversized_cache_error());
    }
    Ok((bytes, FileStamp::of(&metadata)))
}

/// The error for a cache file larger than [`MAX_CACHE_BYTES`]; the read paths
/// treat it like any other unreadable cache and fall back to no cache.
fn oversized_cache_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "the cache file is larger than the {} MiB cap",
            MAX_CACHE_BYTES / (1024 * 1024)
        ),
    )
}

/// The advisory lock a cache writer holds from its snapshot read through its
/// rename, so writers in different processes cannot interleave their
/// read-modify-write cycles and drop each other's levels.
#[cfg(unix)]
struct CacheLock {
    /// The open lock file. Closing it, including by the process exiting or
    /// crashing, releases the lock.
    _file: std::fs::File,
}

#[cfg(unix)]
impl CacheLock {
    /// Takes the lock, waiting at most [`CACHE_LOCK_WAIT`]. The lock file is
    /// created owner-only and is never followed if another account replaced
    /// it with a symlink; a refused lock is returned, not ignored, so the
    /// caller can skip the write and report it.
    fn acquire(cache_path: &Path) -> io::Result<Self> {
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
        let deadline = std::time::Instant::now() + CACHE_LOCK_WAIT;
        loop {
            match rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => return Ok(Self { _file: file }),
                Err(error) => {
                    let error = io::Error::from(error);
                    if error.kind() != io::ErrorKind::WouldBlock {
                        return Err(error);
                    }
                    if std::time::Instant::now() >= deadline {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            format!(
                                "another process held the cache lock for more than {CACHE_LOCK_WAIT:?}"
                            ),
                        ));
                    }
                    std::thread::sleep(CACHE_LOCK_POLL);
                }
            }
        }
    }
}

/// A no-op lock on platforms without `flock`; the stamp check still notices a
/// rewrite that already finished there.
#[cfg(not(unix))]
struct CacheLock;

#[cfg(not(unix))]
impl CacheLock {
    fn acquire(_cache_path: &Path) -> io::Result<Self> {
        Ok(Self)
    }
}

/// Applies the write path's directory and link guards before anything is
/// staged or locked: creates a missing settings tree owner-only, refuses a
/// directory writable by group or other accounts, and refuses a
/// `browse-cache.json` symlink owned by another account. Returns `Ok(false)`
/// when a guard refused the write (after reporting it) and the caller must
/// stop.
///
/// The cache write also applies the settings save's two link guards before
/// staging anything. A group- or world-writable directory can hold a
/// `browse-cache.json` symlink another account planted, and a private
/// directory can still hold one planted before it was tightened; following
/// either would replace the link's target with cache JSON. Refusing the
/// write leaves the target alone; the cache is best-effort, so a refused
/// update merely falls back to no cache for that level.
fn prepare_cache_write(path: &Path) -> io::Result<bool> {
    let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) else {
        return Ok(true);
    };
    super::file_store::create_owner_only_dir(dir)?;
    cache_location_is_safe(path)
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
fn cache_location_is_safe(path: &Path) -> io::Result<bool> {
    let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) else {
        return Ok(true);
    };
    match super::file_store::settings_directory_is_private(dir) {
        Ok(true) => {}
        Ok(false) => {
            eprintln!("{}", unsafe_cache_dir_report(dir, path));
            return Ok(false);
        }
        Err(error) => return Err(error),
    }
    match super::file_store::settings_symlink_is_foreign(path, dir) {
        Ok(false) => {}
        Ok(true) => {
            eprintln!("{}", foreign_cache_symlink_report(path));
            return Ok(false);
        }
        Err(error) => return Err(error),
    }
    Ok(true)
}

/// The diagnostic for a cache update that could not take the cross-process
/// lock: names the file, the level whose rows were being written, the OS
/// error, and what the skip costs, so a cache that stops refreshing while
/// another player holds the lock is diagnosable.
fn cache_lock_failure_report(path: &Path, level: &str, error: &io::Error) -> String {
    format!(
        "could not lock the offline browse cache at {}: {error}; the {level} rows were not \
         cached, so a later failed fetch of that level may show older rows (close any other \
         player using the same settings directory, or check that the cache directory is \
         writable, then try again)",
        path.display()
    )
}

/// The diagnostic for a cache update whose rows could not be serialized:
/// names the level and the serializer's cause, and what the skip costs, so a
/// cache that stops refreshing says why even though the cache file itself was
/// never touched. Serialization happens before any cache path is read or
/// written, so there is no path to name.
fn cache_serialize_failure_report(level: &str, error: &serde_json::Error) -> String {
    format!(
        "could not serialize the {level} rows for the offline browse cache: {error}; the {level} \
         rows were not cached, so a later failed fetch of that level may show older rows"
    )
}

/// The diagnostic for a cache update that failed for any reason other than a
/// link guard: names the file, the level whose rows were being written, the
/// OS error, what the failure costs — that level's rows may still be the older
/// cached ones — and where to look, so a cache that silently stops refreshing
/// is diagnosable.
fn cache_write_failure_report(path: &Path, level: &str, error: &io::Error) -> String {
    format!(
        "could not update the offline browse cache at {}: {error}; the {level} rows may not \
         have been cached, so a later failed fetch of that level may show older rows (check that \
         the cache file and its directory are writable and that the disk has space)",
        path.display()
    )
}

/// The diagnostic for a cache read or update refused because the settings
/// directory is writable by group or other accounts: names the directory, why
/// the read or update stopped, and the mode fix, so a cache that stops being
/// used says what to change instead of failing silently.
fn unsafe_cache_dir_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to use the offline browse cache {}: its directory {} is writable by group or \
         other accounts, which could replace the cache file with a link and feed the player \
         another file's rows or overwrite the file that link names; make that directory \
         owner-only (for example chmod 700 {}) and restart to use the cache again",
        path.display(),
        directory.display(),
        directory.display()
    )
}

/// The diagnostic for a cache read or update refused because the cache path is
/// a symlink some other account created: names the link, why the read or
/// update stopped, and the recovery, so a planted link left behind after its
/// directory was tightened cannot redirect the cache read or write.
fn foreign_cache_symlink_report(path: &Path) -> String {
    format!(
        "refusing to use the offline browse cache {}: it is a symbolic link created by another \
         account, which could feed the player another file's rows or make the cache overwrite a \
         file that account chose; remove that link (the next cache update then writes a regular \
         file) and restart to use the cache again",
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

    // Every write used to read and re-serialize the whole file, so a small
    // level update paid for every other level's rows. The cache keeps the
    // serialized levels from its first write: deleting the file in between
    // must not lose the level that first write stored.
    #[test]
    fn a_later_write_keeps_the_levels_an_earlier_write_stored() {
        let root = scratch_dir("in-memory-levels");
        let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
        cache.write_level(LEVEL_ARTISTS, &artists());
        std::fs::remove_file(root.join(CACHE_FILE_NAME)).unwrap();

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

    // Two players can run against one settings directory: the second's
    // remote-control bind fails, but it still browses and caches. Each cache
    // loads the file once and keeps its snapshot, so the first writer used to
    // clobber the level the second stored. A file rewritten since the
    // snapshot was loaded must be re-read before the new level is spliced in.
    #[test]
    fn a_write_after_another_cache_rewrote_the_file_keeps_its_levels() {
        let root = scratch_dir("two-writers");
        let settings = root.join("settings.ini");
        let first = BrowseCache::beside_settings(Some(&settings));
        let second = BrowseCache::beside_settings(Some(&settings));

        first.write_level(LEVEL_ARTISTS, &artists());

        let mut album = sample_album();
        album.title = "Second".to_string();
        second.write_level(LEVEL_ALBUMS, &[album]);

        first.write_level(LEVEL_SONGS, &songs());

        let read: Vec<Album> = first.read_level(LEVEL_ALBUMS).expect("albums kept");
        assert_eq!(
            read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
            ["Second"]
        );
        let read: Vec<Artist> = first.read_level(LEVEL_ARTISTS).expect("artists kept");
        assert_eq!(read, vec![uncached_artist_count()]);
        let read: Vec<Song> = first.read_level(LEVEL_SONGS).expect("songs written");
        assert_eq!(read, songs());
        std::fs::remove_dir_all(&root).unwrap();
    }

    // Two players can write the cache at the same instant: the stamp check
    // only notices a rewrite that already finished, so the first writer's
    // snapshot could be published over the second's level. The write holds a
    // cross-process lock from the snapshot read through the rename, so the
    // second writer waits and then merges the first's level instead.
    #[cfg(unix)]
    #[test]
    fn a_write_racing_another_cache_keeps_both_levels() {
        use std::sync::{Arc, Mutex, mpsc};

        let root = scratch_dir("racing-writers");
        let settings = root.join("settings.ini");
        let first = BrowseCache::beside_settings(Some(&settings));
        let second = Arc::new(BrowseCache::beside_settings(Some(&settings)));
        let writer = Arc::new(Mutex::new(None));
        let (reached, reached_rx) = mpsc::channel();
        let writer_for_hook = Arc::clone(&writer);

        first.write_level_with(LEVEL_ARTISTS, &artists(), move || {
            // The second writer starts only once the first holds the lock.
            // Without the lock it reaches this hook with its own (empty)
            // snapshot before the first write lands, then publishes that
            // snapshot last and drops the artists level; with the lock it is
            // still waiting, so the timeout fires and the first write wins.
            let second = Arc::clone(&second);
            let handle = std::thread::spawn(move || {
                let mut album = sample_album();
                album.title = "Second".to_string();
                second.write_level_with(LEVEL_ALBUMS, &[album], move || {
                    let _ = reached.send(());
                });
            });
            *writer_for_hook.lock().unwrap() = Some(handle);
            let _ = reached_rx.recv_timeout(std::time::Duration::from_millis(100));
        });
        let writer = writer.lock().unwrap().take().expect("the hook ran");
        writer.join().unwrap();

        let read: Vec<Artist> = first.read_level(LEVEL_ARTISTS).expect("artists kept");
        assert_eq!(read, vec![uncached_artist_count()]);
        let read: Vec<Album> = first.read_level(LEVEL_ALBUMS).expect("albums kept");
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

    // Both cache reads run on the UI thread, and the cache can sit in a
    // settings directory another account wrote while a legacy install left it
    // group-writable, or still hold a file it planted before the directory was
    // tightened. Trailing whitespace is valid JSON, so before the cap this file
    // parsed and its rows were served; the fix refuses it unread.
    #[test]
    fn read_level_refuses_a_cache_file_larger_than_the_cap() {
        use std::io::Write;

        let root = scratch_dir("oversized");
        let path = root.join(CACHE_FILE_NAME);
        let mut file = std::fs::File::create(&path).unwrap();
        let valid = format!(
            r#"{{"{}":[{{"id":"artist-1","name":"The Sample Band"}}]}}"#,
            LEVEL_ARTISTS
        );
        file.write_all(valid.as_bytes()).unwrap();
        let padding = (MAX_CACHE_BYTES as usize + 1).saturating_sub(valid.len());
        file.write_all(&vec![b' '; padding]).unwrap();
        drop(file);
        assert!(path.metadata().unwrap().len() > MAX_CACHE_BYTES);

        let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
        assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A FIFO planted at the cache path used to make `read_to_string` wait for a
    // writer forever, freezing iced's update thread on the next browse load.
    // The read must refuse the non-regular file on the opened handle instead.
    #[cfg(unix)]
    #[test]
    fn read_level_refuses_a_non_regular_cache_file_without_blocking() {
        let root = scratch_dir("fifo");
        let path = root.join(CACHE_FILE_NAME);
        rustix::fs::mkfifoat(
            rustix::fs::CWD,
            &path,
            rustix::fs::Mode::from_raw_mode(0o600),
        )
        .unwrap();
        let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(cache.read_level::<Artist>(LEVEL_ARTISTS).is_none());
        });

        assert_eq!(
            receiver.recv_timeout(std::time::Duration::from_secs(5)),
            Ok(true),
            "a non-regular cache path must be refused without waiting for a writer"
        );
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

    // A cache read must apply the write path's location guards too: a legacy
    // group-writable settings directory lets another account plant a
    // `browse-cache.json` symlink, and following it would serve that account's
    // rows from a file of its choosing. The read must refuse the link and
    // leave both the target and the link alone.
    #[cfg(unix)]
    #[test]
    fn a_group_writable_settings_directory_refuses_a_planted_cache_symlink_on_read() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let root = scratch_dir("unsafe-read");
        let config = root.join("config");
        std::fs::create_dir_all(&config).unwrap();
        let mut permissions = std::fs::metadata(&config).unwrap().permissions();
        permissions.set_mode(0o775);
        std::fs::set_permissions(&config, permissions).unwrap();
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
    fn cache_serialize_failure_report_names_the_level_the_cause_and_the_loss() {
        let mut map = BTreeMap::new();
        map.insert(vec![1_u8], 1_u8);
        let error = serde_json::to_string(&map).expect_err("a byte-vector key is not JSON");
        let report = cache_serialize_failure_report(LEVEL_SONGS, &error);
        assert!(report.contains(LEVEL_SONGS), "{report}");
        assert!(report.contains(&error.to_string()), "{report}");
        assert!(report.contains("were not cached"), "{report}");
        assert!(report.contains("may show older rows"), "{report}");
    }

    #[test]
    fn cache_write_failure_report_names_the_level_the_error_and_the_loss() {
        let report = cache_write_failure_report(
            Path::new("/cfg/nostalgia/browse-cache.json"),
            LEVEL_ARTISTS,
            &io::Error::other("no space left on device"),
        );
        assert!(
            report.contains("/cfg/nostalgia/browse-cache.json"),
            "{report}"
        );
        assert!(report.contains(LEVEL_ARTISTS), "{report}");
        assert!(report.contains("no space left on device"), "{report}");
        assert!(report.contains("may show older rows"), "{report}");
        assert!(report.contains("writable"), "{report}");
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
        assert!(report.contains("another file's rows"), "{report}");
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
        assert!(report.contains("another file's rows"), "{report}");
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
