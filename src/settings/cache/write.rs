//! Publishing one browse level: the read-merge-rename that writes the cache
//! file atomically, the writer queue that moves it off iced's update thread,
//! and the row fingerprint that skips a level the file already holds.

use serde::Serialize;
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::Path;

use crate::settings::atomic_write::write_atomically;

use super::lock::{CACHE_LOCK_WAIT, CacheLock};
use super::reports::{
    cache_lock_failure_report, cache_oversized_write_report, cache_read_failure_report,
    cache_serialize_failure_report, cache_write_failure_report,
};
use super::safety::prepare_cache_write;
use super::writer;
use super::{BrowseCache, MAX_CACHE_BYTES};

impl BrowseCache {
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
    /// newest rows queued. If the OS refused that thread, or the worker has
    /// since died, the update is skipped instead of running on this caller: a
    /// synchronous write here could freeze iced's update thread on a wedged
    /// filesystem, and the cache is best-effort, so the previous file stays as
    /// it is and the spawn refusal or the worker's panic reports why.
    pub fn write_level<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
    ) {
        self.queue_write(level, rows, Box::new(write_atomically));
    }

    /// Queues `rows` for the writer. When no worker is available the update is
    /// dropped rather than written on this caller: [`Self::write_level`]'s
    /// caller runs on iced's update thread, and a wedged filesystem there must
    /// not freeze the player. The spawn refusal was reported when the cache was
    /// built; a worker that died left its panic on stderr.
    fn queue_write<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
        write: writer::CacheWrite,
    ) {
        let _ = self.writer.as_ref().is_some_and(|writer| {
            writer.enqueue(writer::Job::Write {
                level: level.to_string(),
                rows: Box::new(rows.to_vec()),
                write,
            })
        });
    }

    /// Waits until every write queued before this call has finished, returning
    /// whether that happened within the writer's bound. Test-only apart from
    /// the clear, which uses it to drain in-flight rows first.
    pub(crate) fn flush(&self) -> bool {
        self.writer.as_ref().is_none_or(|writer| writer.flush())
    }

    /// [`Self::write_level`] followed by [`Self::flush`], so a test that is
    /// about the merge (not about which thread runs it) can assert the file
    /// as soon as the call returns.
    #[cfg(test)]
    pub(super) fn write_level_blocking<T: Serialize + Hash + Send + Clone + 'static>(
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
    pub(super) fn write_level_with_writer<T: Serialize + Hash + Send + Clone + 'static>(
        &self,
        level: &str,
        rows: &[T],
        write: impl FnOnce(&Path, &str) -> io::Result<()> + Send + 'static,
    ) {
        self.queue_write(level, rows, Box::new(write));
    }

    /// A write the worker took from its queue: the same merge the synchronous
    /// path performs, with the production cap, lock wait, and no test hook.
    pub(super) fn write_level_queued(
        &self,
        level: &str,
        rows: &dyn CachedRows,
        write: writer::CacheWrite,
    ) {
        self.write_level_using(level, rows, MAX_CACHE_BYTES, CACHE_LOCK_WAIT, || {}, write);
    }

    /// [`Self::write_level`] with a hook run after the cache lock and the
    /// loaded snapshot are in hand and before the level is spliced in, so a
    /// test can make another writer arrive at the one point the lock is meant
    /// to serialize.
    #[cfg(test)]
    pub(super) fn write_level_with<T: Serialize + Hash + Send + Clone>(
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
    pub(super) fn write_level_within<T: Serialize + Hash + Send + Clone>(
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
    pub(super) fn write_level_waiting<T: Serialize + Hash + Send + Clone>(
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
    pub(super) fn write_level_using(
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
}

/// The typed rows a queued write carries. Erasing them behind this trait
/// lets one mailbox hold every browse level's rows while the worker still
/// fingerprints and serializes them only if the level is actually written.
pub(super) trait CachedRows: Send {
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
