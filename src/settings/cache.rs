//! The offline browse cache: the last successful fetch's rows per browse
//! level, written beside the settings file as JSON and served when the same
//! level's fetch later fails, so a dead network or expired token still shows
//! the library's shape instead of only an error report. Stale rows are never
//! presented as live ones: the serving handler appends
//! [`CACHED_LIBRARY_NOTE`], which the view renders beside the rows, and a
//! level whose cached rows are missing, empty, or unreadable falls back to
//! the plain failure report. The cross-process lock lives in the `lock`
//! submodule, the path guards in `safety`, and the stderr diagnostics in
//! `reports`.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use serde::{Serialize, de::DeserializeOwned};

use crate::regular_file::{open_regular_file, read_bounded};

use super::atomic_write::write_atomically;

mod lock;
mod reports;
mod safety;
mod writer;

use lock::{CACHE_LOCK_WAIT, CacheLock};
use reports::{
    cache_clear_failure_report, cache_clear_lock_failure_report, cache_lock_failure_report,
    cache_oversized_write_report, cache_read_failure_report, cache_serialize_failure_report,
    cache_write_failure_report,
};
use safety::{cache_location_is_safe, prepare_cache_write};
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
/// serialized levels kept in memory after the first write.
///
/// The file holds a JSON object mapping each level's key to that level's row
/// array; `write_level` rewrites it atomically through
/// [`write_atomically`], and `read_level` parses that level back out — from the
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

    /// How many times [`Self::read_level`] fell back to reading the file
    /// instead of its in-memory snapshot. Test-only.
    #[cfg(test)]
    fn file_read_count(&self) -> usize {
        self.counts
            .file_reads
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Drops every level this cache holds, in memory and on disk, so rows
    /// fetched under one `MusicKit` account cannot be served to another
    /// account that signs in on the same settings profile. The caller runs
    /// this before a sign-in flow: that flow can end in a different account
    /// than the file's rows came from, and serving them after the new
    /// account's fetch fails would show the previous account's library.
    /// Callers clear before the new session is stored, since a later
    /// successful write would otherwise splice the dropped levels back in
    /// from this cache's snapshot. The location guards run first, so a
    /// planted cache file is left alone; an absent file is fine.
    ///
    /// The clear publishes an empty cache file under the same cross-process
    /// lock a write takes, rather than removing the file. Another player that
    /// wrote earlier keeps this cache's levels in memory; a missing file is
    /// deliberately treated as "keep the snapshot" by the next write, so a
    /// removal would let that player publish the previous account's levels
    /// again. An empty file changes the file stamp, which makes that player
    /// reload the cleared file before it writes, and the lock keeps a write
    /// already in flight from renaming its older snapshot over the clear. A
    /// clear that cannot take the lock still publishes the empty file (the
    /// sign-in must not keep the old rows) and reports that another writer
    /// may restore the rows it already read; a failed write is reported with
    /// the rows the old file may still serve. The clear is queued on the same
    /// writer after every write already queued, so a fetch that landed before
    /// the sign-in cannot publish its rows after the empty file, and the
    /// update thread does not wait for a wedged write first. Until the queued
    /// clear finishes, [`Self::read_level`] answers nothing, so the previous
    /// account's rows cannot be served from the file in the meantime. If the
    /// writer cannot take the clear, it runs on this caller as before.
    pub fn clear(&self) {
        if self.path.is_none() {
            return;
        }
        self.pending_clears.fetch_add(1, Ordering::SeqCst);
        let queued = self
            .writer
            .as_ref()
            .is_some_and(|writer| writer.enqueue(writer::Job::Clear));
        if !queued {
            self.clear_with(|| {});
            self.finish_clear();
        }
    }

    /// A clear that runs on the caller's thread and finishes before it
    /// returns, used by the launch sign-in flow before the UI exists. It
    /// waits for the writes already queued (none at launch) and publishes
    /// the empty file itself, so the flow cannot start while the previous
    /// account's rows are still on disk. The panel's sign-in uses the queued
    /// [`Self::clear`] instead, so a wedged write cannot freeze iced's update
    /// thread.
    pub(crate) fn clear_blocking(&self) {
        if self.path.is_none() {
            return;
        }
        self.pending_clears.fetch_add(1, Ordering::SeqCst);
        self.flush();
        self.clear_with(|| {});
        self.finish_clear();
    }

    /// A queued clear finished (or ran synchronously when no writer was
    /// available), so reads may consult the file again.
    fn finish_clear(&self) {
        self.pending_clears.fetch_sub(1, Ordering::SeqCst);
    }

    /// [`Self::clear`] with a hook run after the location guards and before
    /// the lock is taken, so a test can hold a writer at that point.
    fn clear_with(&self, after_guards: impl FnOnce()) {
        let Some(path) = &self.path else { return };
        match prepare_cache_write(path) {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                eprintln!("{}", cache_clear_failure_report(path, &error));
                return;
            }
        }
        after_guards();
        // Hold the cache lock across the snapshot drop and the empty-file
        // write, so a writer that is between its read and its rename cannot
        // publish the rows being cleared after this clear finishes.
        let _lock = match CacheLock::acquire(path, CACHE_LOCK_WAIT) {
            Ok(lock) => Some(lock),
            Err(error) => {
                eprintln!("{}", cache_clear_lock_failure_report(path, &error));
                None
            }
        };
        // Drop the snapshot before publishing the empty file, so the next
        // write cannot splice the rows being dropped back into what it
        // publishes.
        *self.levels.lock().unwrap_or_else(PoisonError::into_inner) = None;
        if let Err(error) = write_atomically(path, "{}") {
            eprintln!("{}", cache_clear_failure_report(path, &error));
        }
    }

    /// Replaces `level`'s cached rows with `rows`, preserving the other
    /// levels', and writes the file atomically so a crash mid-write leaves
    /// the previous cache intact. A corrupt (unparsable) file counts as
    /// empty, so one corrupt cache degrades to a rewrite instead of never
    /// updating again. A file that is present but cannot be read at all
    /// (over the read cap, a permission failure, or an I/O error) is left
    /// alone and reported, so the levels it may still hold are not dropped.
    /// Rows that cannot be serialized report the level and cause on stderr
    /// and skip the update, leaving the file alone.
    ///
    /// Only the level being replaced is serialized; the others are the texts
    /// loaded from the file, so an update's cost follows its own rows plus
    /// the file's bytes, not every level's rows again. Rows identical to the
    /// ones this process last published for `level` are recognized by a
    /// fingerprint of the typed rows, so re-fetching an unchanged level skips
    /// both its serialization and the rewrite. The whole read-merge-rename
    /// runs under a cross-process lock, so two players writing the cache at
    /// the same instant cannot publish snapshots that each drop the other's
    /// level. A lock held past the bounded wait skips this update and reports
    /// it rather than racing the holder's write. The whole file operation runs
    /// on the cache's writer thread, so neither the lock wait nor the file's
    /// syncs block iced's update thread; a burst for one level leaves only its
    /// newest rows queued. If the OS refused that thread, the write runs on
    /// this caller instead, as it did before the writer existed.
    pub fn write_level<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
    ) {
        self.queue_write(level, rows, Box::new(write_atomically));
    }

    /// Queues `rows` for the writer, falling back to a write on this thread
    /// when no worker is available.
    fn queue_write<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
        write: writer::CacheWrite,
    ) {
        let queued = self.writer.as_ref().is_some_and(|writer| {
            writer.enqueue(writer::Job::Write {
                level: level.to_string(),
                rows: Box::new(rows.to_vec()),
                write,
            })
        });
        if !queued {
            let rows = rows.to_vec();
            self.write_level_using(
                level,
                &rows,
                MAX_CACHE_BYTES,
                CACHE_LOCK_WAIT,
                || {},
                write_atomically,
            );
        }
    }

    /// Waits until every write queued before this call has finished. Test-only
    /// apart from the clear, which uses it to drain in-flight rows first.
    pub(crate) fn flush(&self) {
        if let Some(writer) = &self.writer {
            writer.flush();
        }
    }

    /// [`Self::write_level`] followed by [`Self::flush`], so a test that is
    /// about the merge (not about which thread runs it) can assert the file
    /// as soon as the call returns.
    #[cfg(test)]
    fn write_level_blocking<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
    ) {
        self.write_level(level, rows);
        self.flush();
    }

    /// [`Self::queue_write`] with the file write injected, so a test can hold
    /// the worker inside its write and prove the calling thread does not wait.
    #[cfg(test)]
    fn write_level_with_writer<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
        write: impl FnOnce(&Path, &str) -> io::Result<()> + Send + 'static,
    ) {
        self.queue_write(level, rows, Box::new(write));
    }

    /// A write the worker took from its queue: the same merge the synchronous
    /// path performs, with the production cap, lock wait, and no test hook.
    fn write_level_queued(&self, level: &str, rows: &dyn CachedRows, write: writer::CacheWrite) {
        self.write_level_using(level, rows, MAX_CACHE_BYTES, CACHE_LOCK_WAIT, || {}, write);
    }

    /// [`Self::write_level`] with a hook run after the cache lock and the
    /// loaded snapshot are in hand and before the level is spliced in, so a
    /// test can make another writer arrive at the one point the lock is meant
    /// to serialize.
    #[cfg(test)]
    fn write_level_with<T: Serialize + Hash + Send + Clone>(
        &self,
        level: &str,
        rows: &[T],
        after_snapshot: impl FnOnce(),
    ) {
        self.write_level_within(level, rows, MAX_CACHE_BYTES, after_snapshot);
    }

    /// [`Self::write_level_with`] with the write's size cap injected, so a
    /// test can drive the oversized-write refusal without building a 16 MiB
    /// level. Production passes [`MAX_CACHE_BYTES`].
    #[cfg(test)]
    fn write_level_within<T: Serialize + Hash + Send + Clone>(
        &self,
        level: &str,
        rows: &[T],
        cap: u64,
        after_snapshot: impl FnOnce(),
    ) {
        let rows = rows.to_vec();
        self.write_level_using(
            level,
            &rows,
            cap,
            CACHE_LOCK_WAIT,
            after_snapshot,
            write_atomically,
        );
    }

    /// [`Self::write_level_with`] with the cache-lock wait injected, so the
    /// race test can give its waiting writer more time than production allows
    /// and hold the lock past the production wait.
    #[cfg(test)]
    fn write_level_waiting<T: Serialize + Hash + Send + Clone>(
        &self,
        level: &str,
        rows: &[T],
        wait: std::time::Duration,
        after_snapshot: impl FnOnce(),
    ) {
        let rows = rows.to_vec();
        self.write_level_using(
            level,
            &rows,
            MAX_CACHE_BYTES,
            wait,
            after_snapshot,
            write_atomically,
        );
    }

    /// The read-merge-rename every write path shares, with the file write and
    /// cache-lock wait injected, so a test can drive a failed write without
    /// making the filesystem refuse one, and the race test can widen its
    /// waiting writer's lock wait. Production passes [`write_atomically`] and
    /// [`CACHE_LOCK_WAIT`].
    fn write_level_using(
        &self,
        level: &str,
        rows: &dyn CachedRows,
        cap: u64,
        lock_wait: std::time::Duration,
        after_snapshot: impl FnOnce(),
        write: impl FnOnce(&Path, &str) -> io::Result<()>,
    ) {
        let Some(path) = &self.path else { return };
        let fingerprint = rows.fingerprint(level);
        match prepare_cache_write(path) {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                eprintln!("{}", cache_write_failure_report(path, level, &error));
                return;
            }
        }
        let _lock = match CacheLock::acquire(path, lock_wait) {
            Ok(lock) => lock,
            Err(error) => {
                eprintln!("{}", cache_lock_failure_report(path, level, &error));
                return;
            }
        };
        let mut levels_guard = self.loaded_levels();
        let Some(levels) = levels_guard.as_mut() else {
            return;
        };
        if let Some(error) = levels.read_error.as_ref() {
            eprintln!("{}", cache_read_failure_report(path, level, error));
            return;
        }
        after_snapshot();
        // `texts` already holds the rendering of the rows this process last
        // serialized for `level`, and the file still carries that write, so
        // identical rows need neither a fresh serialization nor a rewrite
        // (and its syncs) on the update thread. A browse level is fetched
        // again on every navigation, and the library usually answers with the
        // rows the cache already holds, so this is the common case; the stamp
        // keeps the skip honest when another process rewrote or removed the
        // file since the snapshot was taken (`loaded_levels` already reloaded
        // a rewrite, and a removed file fails the stamp check).
        if levels.file.is_some()
            && self.file_stamp() == levels.file
            && levels
                .fingerprints
                .get(level)
                .is_some_and(|stored| *stored == fingerprint)
        {
            return;
        }
        #[cfg(test)]
        self.counts
            .serializations
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let rows = match rows.serialize() {
            Ok(rows) => rows,
            Err(error) => {
                eprintln!("{}", cache_serialize_failure_report(level, &error));
                return;
            }
        };
        // The file may already carry these rows even though this process has
        // not fingerprinted them yet (the snapshot was loaded from disk, or a
        // failed write dropped it). Comparing the rendering keeps the rewrite
        // skipped in that case, and records the fingerprint for the next
        // identical write.
        if levels.file.is_some()
            && self.file_stamp() == levels.file
            && levels
                .texts
                .get(level)
                .is_some_and(|stored| stored == &rows)
        {
            levels.fingerprints.insert(level.to_string(), fingerprint);
            return;
        }
        let previous = levels.texts.insert(level.to_string(), rows);
        let text = levels_text(&levels.texts);
        // The reader refuses a file over `MAX_CACHE_BYTES`, so publishing one
        // would make every level unreadable; the next process to write would
        // also see an empty snapshot and drop the other levels. Refuse the
        // update and put the earlier rows back instead, leaving both the file
        // and the snapshot as they were.
        if u64::try_from(text.len()).unwrap_or(u64::MAX) > cap {
            match previous {
                Some(previous) => {
                    levels.texts.insert(level.to_string(), previous);
                }
                None => {
                    levels.texts.remove(level);
                }
            }
            eprintln!(
                "{}",
                cache_oversized_write_report(path, level, text.len(), cap)
            );
            return;
        }
        #[cfg(test)]
        self.counts
            .writes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        match write(path, &text) {
            // The write may have failed after publishing the file (the
            // directory sync is the last step), so stamp whatever is there now
            // rather than assuming the old stamp still names it.
            Ok(()) => {
                levels.file = self.file_stamp();
                levels.fingerprints.insert(level.to_string(), fingerprint);
            }
            Err(error) => {
                eprintln!("{}", cache_write_failure_report(path, level, &error));
                // The snapshot no longer describes a file this process
                // published — the failed write may have published nothing or
                // only part of the file — so drop it and let the next write
                // re-read the file instead of skipping against text the cache
                // never stored.
                *levels_guard = None;
            }
        }
    }

    /// The cache's serialized levels, reading and parsing the file on the
    /// first call and again when the file has been rewritten since. A
    /// missing or corrupt (non-object) file loads as empty, so one corrupt
    /// cache degrades to a rewrite instead of never updating again. A present
    /// file that cannot be read at all keeps its error, and is re-read on the
    /// next write rather than cached as empty. A file that disappeared since
    /// the snapshot was loaded keeps the snapshot: the earlier write's levels
    /// are still this process's best copy, as pinned by
    /// `a_later_write_keeps_the_levels_an_earlier_write_stored`.
    fn loaded_levels(&self) -> MutexGuard<'_, Option<Levels>> {
        let mut levels = self.levels.lock().unwrap_or_else(PoisonError::into_inner);
        let reload = match levels.as_ref() {
            None => true,
            // An unreadable file is retried on each write instead of being
            // cached as empty, so a transient failure can clear and a file
            // that disappeared after the failed read lets the write proceed.
            Some(current) if current.read_error.is_some() => true,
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

    /// The file's levels now. A missing or corrupt file loads as an empty map
    /// (a corrupt one may be rewritten); a file that is present but cannot be
    /// read keeps its read error so a write can skip instead of dropping the
    /// levels it still holds.
    fn read_snapshot(&self) -> Levels {
        let Some(path) = &self.path else {
            return Levels::empty(None);
        };
        let (bytes, file) = match read_cache_file(path) {
            Ok(read) => read,
            // Only an absent file is a normal empty cache. Over the cap, a
            // permission failure, or an I/O error means the file may still
            // hold every other level, so a write must not replace it from an
            // empty snapshot.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Levels::empty(self.file_stamp());
            }
            Err(error) => return Levels::unreadable(self.file_stamp(), error),
        };
        match levels_from_bytes(&bytes) {
            Some(texts) => Levels {
                texts,
                file: Some(file),
                fingerprints: BTreeMap::new(),
                read_error: None,
            },
            None => Levels::empty(self.file_stamp()),
        }
    }

    /// The current cache file's stamp, or `None` when it cannot be read.
    fn file_stamp(&self) -> Option<FileStamp> {
        let path = self.path.as_ref()?;
        std::fs::metadata(path)
            .ok()
            .map(|metadata| FileStamp::of(&metadata))
    }

    /// The rows cached for `level`, or `None` when the cache is disabled,
    /// the file is missing or corrupt, the level is absent, or its rows do
    /// not parse as the expected type.
    ///
    /// The in-memory snapshot is the fast path: when it is loaded and its file
    /// stamp still names the file on disk, the level's own serialized text is
    /// parsed instead of re-reading and re-parsing the whole file. A session
    /// that has written or read any level holds the whole file's snapshot, so
    /// its later offline navigation parses only the level it opens; the direct
    /// read below fills that snapshot with the per-level texts it just read.
    ///
    /// The snapshot lock is only tried, never waited on: the writer holds it
    /// across its file write and sync, and a read must not stall iced's update
    /// thread behind that. A busy or stat-mismatched snapshot falls through to
    /// the direct read, which sees whatever the file holds now.
    #[must_use]
    pub fn read_level<T: DeserializeOwned>(&self, level: &str) -> Option<Vec<T>> {
        if self.pending_clears.load(Ordering::SeqCst) > 0 {
            return None;
        }
        let path = self.path.as_ref()?;
        if let Some(text) = self.fresh_level_text(level) {
            return text.and_then(|text| serde_json::from_str(&text).ok());
        }
        #[cfg(test)]
        self.counts
            .file_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let (bytes, file) = read_cache_file(path).ok()?;
        let texts = raw_level_texts(&bytes)?;
        let rows = texts
            .get(level)
            .and_then(|text| serde_json::from_str(text).ok());
        self.remember_read_levels(texts, file);
        rows
    }

    /// Stores the levels a direct [`Self::read_level`] just read, so the next
    /// level open parses only its own text. The lock is tried, never waited
    /// on, like [`Self::fresh_level_text`]: a writer still holding it keeps its
    /// snapshot, and the next read re-reads the file. A snapshot that already
    /// names this same file is kept as it is, fingerprints included.
    fn remember_read_levels(&self, texts: BTreeMap<String, String>, file: FileStamp) {
        let Ok(mut levels) = self.levels.try_lock() else {
            return;
        };
        if levels
            .as_ref()
            .is_some_and(|current| current.file == Some(file) && current.read_error.is_none())
        {
            return;
        }
        *levels = Some(Levels {
            texts,
            file: Some(file),
            fingerprints: BTreeMap::new(),
            read_error: None,
        });
    }

    /// `level`'s serialized rows from the in-memory snapshot, when that
    /// snapshot still describes the file on disk: `None` means the snapshot
    /// cannot answer (not loaded, a read error, a busy lock, or a file that
    /// was removed or rewritten since) and the caller must read the file;
    /// `Some(None)` means the snapshot is current and the level is absent.
    fn fresh_level_text(&self, level: &str) -> Option<Option<String>> {
        let levels = self.levels.try_lock().ok()?;
        let current = levels.as_ref()?;
        if current.read_error.is_some() {
            return None;
        }
        let on_disk = self.file_stamp();
        if on_disk.is_none() || on_disk != current.file {
            return None;
        }
        Some(current.texts.get(level).cloned())
    }
}

/// The cache file's serialized level texts, copied from the raw JSON each
/// level's value occupies, or `None` when its bytes are not a JSON object.
/// Every value is kept exactly as written, so serving one level never pays to
/// re-serialize the others.
fn raw_level_texts(bytes: &[u8]) -> Option<BTreeMap<String, String>> {
    let raw: BTreeMap<String, &serde_json::value::RawValue> = serde_json::from_slice(bytes).ok()?;
    Some(
        raw.into_iter()
            .map(|(level, value)| (level, value.get().to_string()))
            .collect(),
    )
}

/// The cache file's serialized levels, or `None` when its bytes are not a
/// JSON object of levels whose values can be re-serialized.
fn levels_from_bytes(bytes: &[u8]) -> Option<BTreeMap<String, String>> {
    let value: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(bytes).ok()?;
    let mut levels = BTreeMap::new();
    for (level, rows) in value {
        levels.insert(level, serde_json::to_string(&rows).ok()?);
    }
    Some(levels)
}

/// The typed rows a queued write carries. Erasing them behind this trait
/// lets one mailbox hold every browse level's rows while the worker still
/// fingerprints and serializes them only if the level is actually written.
trait CachedRows: Send {
    fn fingerprint(&self, level: &str) -> u64;
    fn serialize(&self) -> Result<String, serde_json::Error>;
}

impl<T: Serialize + Hash + Send> CachedRows for Vec<T> {
    fn fingerprint(&self, level: &str) -> u64 {
        rows_fingerprint(level, self)
    }

    fn serialize(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// A fingerprint of `level`'s typed rows, used to recognize a re-fetched
/// level whose rows this process already serialized. The fingerprint covers
/// every field the derived `Hash` includes, so equal fingerprints imply equal
/// rows (barring a 64-bit collision, which would only leave this level's
/// offline cache at the rows it already holds until the rows change again);
/// `serde_json` renders equal rows identically, so the stored text is still
/// the rendering of these rows.
fn rows_fingerprint<T: Hash>(level: &str, rows: &[T]) -> u64 {
    let mut hasher = DefaultHasher::new();
    level.hash(&mut hasher);
    rows.hash(&mut hasher);
    hasher.finish()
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
    let (file, metadata) = open_regular_file(path, "the cache path is not a regular file")?;
    let bytes = read_bounded(file, metadata.len(), MAX_CACHE_BYTES, oversized_cache_error)?;
    Ok((bytes, FileStamp::of(&metadata)))
}

/// The error for a cache file larger than [`MAX_CACHE_BYTES`]; the read paths
/// treat it like any other unreadable cache and fall back to no cache. When
/// `observed` carries the opened file's reported length the report names that
/// size too, matching the write-side oversized report.
fn oversized_cache_error(observed: Option<u64>) -> io::Error {
    let cap_mib = MAX_CACHE_BYTES / (1024 * 1024);
    let reason = match observed {
        Some(bytes) => {
            format!("the cache file is {bytes} bytes, larger than the {cap_mib} MiB cap")
        }
        None => format!("the cache file is larger than the {cap_mib} MiB cap"),
    };
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[cfg(test)]
mod tests;
