//! The offline browse cache: the last successful fetch's rows per browse
//! level, written beside the settings file as JSON and served when the same
//! level's fetch later fails, so a dead network or expired token still shows
//! the library's shape instead of only an error report. Stale rows are never
//! presented as live ones: the serving handler appends
//! [`CACHED_LIBRARY_NOTE`], which the view renders beside the rows, and a
//! level whose cached rows are missing, empty, or unreadable falls back to
//! the plain failure report. The cross-process lock lives in the `lock`
//! submodule, the path guards in `safety`, the stderr diagnostics in
//! `reports`, the sign-in clear in `clear`, the row reads in `read`, and the
//! atomic level writes in `write`.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

mod clear;
mod lock;
mod read;
mod reports;
mod safety;
mod write;
mod writer;

use writer::CacheWriter;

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

// Count the cache file writes and level serializations a cache performs, so a
// test can prove an unchanged level skips both the rewrite and the
// serialization that used to run before the skip was known. The counts live on
// the cache because the writer thread, not the test thread, performs them.
#[cfg(test)]
#[derive(Default)]
struct Counts {
    writes: std::sync::atomic::AtomicUsize,
    serializations: std::sync::atomic::AtomicUsize,
    file_reads: std::sync::atomic::AtomicUsize,
}

/// One JSON file holding every browse level's last successful fetch, with the
/// serialized levels kept in memory after the first write or read.
///
/// The file holds a JSON object mapping each level's key to that level's row
/// array; `write_level` rewrites it atomically through
/// [`crate::settings::atomic_write::write_atomically`], and `read_level` parses
/// that level back out — from the
/// in-memory snapshot while it still names the file on disk, and from a direct
/// file read otherwise. A direct read fills that snapshot too, so a cache that
/// has served one level parses only each later level's own text instead of the
/// whole file. Every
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
    /// The serialized levels, loaded from the file by the first write or
    /// direct read and shared by clones. `None` until then; a missing or
    /// corrupt file loads as an empty map.
    levels: Arc<Mutex<Option<Levels>>>,
    /// The worker that performs file writes off the update thread. `None`
    /// when the cache is disabled or the OS refused the thread, in which case
    /// a write runs on its caller's thread as before.
    writer: Option<Arc<CacheWriter>>,
    /// How many clears are queued on the writer but not finished. While it is
    /// nonzero, [`Self::read_level`] answers `None`, so a sign-in cannot serve
    /// the previous account's rows from the file before the queued empty file
    /// lands. Shared by clones and the writer driver.
    pending_clears: Arc<AtomicUsize>,
    /// How many of this cache's read helpers are still blocked on the
    /// filesystem after their caller gave up. Shared by clones and the writer
    /// driver, and bounded by the read cap so one wedged file cannot spend
    /// another cache's read capacity.
    blocked_reads: Arc<AtomicUsize>,
    #[cfg(test)]
    counts: Arc<Counts>,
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
    /// A fingerprint of the typed rows this process last serialized for each
    /// level. A write whose rows fingerprint to the same value can skip
    /// serializing the level altogether, since the text in `texts` is already
    /// the rendering of those rows. Entries are dropped with the snapshot
    /// whenever the file is re-read, so a fingerprint is only trusted for
    /// rows this process itself put in the file.
    fingerprints: BTreeMap<String, u64>,
    /// The error that stopped this snapshot from reading an existing cache
    /// file, when that failure must skip an update instead of treating the
    /// file as empty. `None` for a missing, parsed, or corrupt file (a corrupt
    /// one may still be rewritten).
    read_error: Option<io::Error>,
}

impl Levels {
    fn empty(file: Option<FileStamp>) -> Self {
        Self {
            texts: BTreeMap::new(),
            file,
            fingerprints: BTreeMap::new(),
            read_error: None,
        }
    }

    fn unreadable(file: Option<FileStamp>, error: io::Error) -> Self {
        Self {
            texts: BTreeMap::new(),
            file,
            fingerprints: BTreeMap::new(),
            read_error: Some(error),
        }
    }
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
        Self::with_path(None)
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
        Self::with_path(path)
    }

    /// A cache for `path` with its background writer already running, or a
    /// synchronous cache when the OS refuses the worker thread (reported, so
    /// the loss of background writing is visible rather than silent).
    fn with_path(path: Option<PathBuf>) -> Self {
        let cache = Self {
            path,
            levels: Arc::new(Mutex::new(None)),
            writer: None,
            pending_clears: Arc::new(AtomicUsize::new(0)),
            blocked_reads: Arc::new(AtomicUsize::new(0)),
            #[cfg(test)]
            counts: Arc::new(Counts::default()),
        };
        if cache.path.is_none() {
            return cache;
        }
        let driver = cache.worker_driver();
        match CacheWriter::new(driver) {
            Ok(writer) => Self {
                writer: Some(writer),
                ..cache
            },
            Err(error) => {
                eprintln!("{}", reports::cache_writer_spawn_failure_report(&error));
                cache
            }
        }
    }

    /// A clone for the writer thread: it shares the path, snapshot, and test
    /// counters, but not the writer itself, so there is no cycle to drop.
    fn worker_driver(&self) -> Self {
        Self {
            path: self.path.clone(),
            levels: Arc::clone(&self.levels),
            writer: None,
            pending_clears: Arc::clone(&self.pending_clears),
            blocked_reads: Arc::clone(&self.blocked_reads),
            #[cfg(test)]
            counts: Arc::clone(&self.counts),
        }
    }

    /// How many cache file writes this cache has attempted. Test-only.
    #[cfg(test)]
    fn write_count(&self) -> usize {
        self.counts.writes.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// How many browse levels this cache has serialized. Test-only.
    #[cfg(test)]
    fn serialize_count(&self) -> usize {
        self.counts
            .serializations
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// This cache's read-cap counter, shared by its clones. Test-only.
    #[cfg(test)]
    pub(super) fn read_cap_counter(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.blocked_reads)
    }

    /// How many times [`Self::read_level`] fell back to reading the file
    /// instead of its in-memory snapshot. Test-only.
    #[cfg(test)]
    fn file_read_count(&self) -> usize {
        self.counts
            .file_reads
            .load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// The largest browse-cache file either read path will take.
///
/// The cache holds the last successful rows for every level, so a large
/// library is a real multi-megabyte file; a cap with room for that still bounds
/// an accidental or hostile path. Both reads run on iced's update thread, so a
/// huge file must not be read into memory there.
const MAX_CACHE_BYTES: u64 = 16 * 1024 * 1024;

#[cfg(test)]
mod tests;
