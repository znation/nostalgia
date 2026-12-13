//! Reading one level back out of the cache: the in-memory snapshot and its
//! file stamp, the direct file read that fills it, and the bounded read that
//! refuses an oversized or planted file.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::regular_file::{open_regular_file, read_bounded};
use crate::settings::file_store::effective_uid;

use super::reports::{
    cache_read_busy_report, cache_read_thread_failure_report, cache_read_timeout_report,
};
use super::safety::cache_location_is_safe;
use super::{BrowseCache, FileStamp, Levels, MAX_CACHE_BYTES};

/// How long a browse-cache read may run before its caller gives up and serves
/// no cached rows.
///
/// The read is capped and opens nonblocking, but a regular file on a wedged
/// mount (an unresponsive network home directory, say) can still hold a
/// filesystem read or a metadata call forever. `read_level` runs on iced's
/// update thread when a failed fetch falls back to the cache, so it owns a
/// deadline rather than waiting on such a call without a bound.
const CACHE_READ_TIMEOUT: Duration = Duration::from_secs(5);

/// How many abandoned cache-read helpers for one cache file may still be
/// blocked on the filesystem before another read of that file is refused.
///
/// A blocking read cannot be cancelled: a helper that hits the deadline keeps
/// its thread and open file until the filesystem call finally returns. A
/// server or mount that wedges every read would otherwise leave one thread per
/// failed fetch behind, so the cap bounds that accumulation; the cache is
/// best-effort, so refusing a read only means no cached rows for that level.
/// The count belongs to the cache (shared by its clones), not to the process:
/// a wedged file must not spend another cache's read capacity.
pub(super) const MAX_CACHE_READ_THREADS: usize = 4;

/// The name a bounded cache-read helper carries, so a panic there is attributed
/// to `nostalgia-browse-cache-read` rather than to an unnamed thread.
const CACHE_READ_THREAD_NAME: &str = "nostalgia-browse-cache-read";

impl BrowseCache {
    /// The cache's serialized levels, reading and parsing the file on the
    /// first call and again when the file has been rewritten since. A
    /// missing or corrupt (non-object) file loads as empty, so one corrupt
    /// cache degrades to a rewrite instead of never updating again. A present
    /// file that cannot be read at all keeps its error, and is re-read on the
    /// next write rather than cached as empty. A file that disappeared since
    /// the snapshot was loaded keeps the snapshot: the earlier write's levels
    /// are still this process's best copy, as pinned by
    /// `a_later_write_keeps_the_levels_an_earlier_write_stored`.
    pub(super) fn loaded_levels(&self) -> MutexGuard<'_, Option<Levels>> {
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
        match raw_level_texts(&bytes) {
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
    pub(super) fn file_stamp(&self) -> Option<FileStamp> {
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
    ///
    /// The whole read, including the snapshot's stamp check, runs on a named
    /// helper thread and is waited on at most [`CACHE_READ_TIMEOUT`]. A wedged
    /// mount can hold `metadata` or the file read forever, and this call runs
    /// on iced's update thread when a failed fetch falls back to the cache; at
    /// the deadline the call serves no rows instead of freezing the player.
    /// At most [`MAX_CACHE_READ_THREADS`] such helpers for this cache file may
    /// still be blocked on the filesystem; a read beyond that cap is refused
    /// immediately rather than spawning another thread that may never end. A
    /// wedged file spends only its own cache's cap, not another's.
    #[must_use]
    pub fn read_level<T: DeserializeOwned + Send + 'static>(&self, level: &str) -> Option<Vec<T>> {
        if self.pending_clears.load(Ordering::SeqCst) > 0 {
            return None;
        }
        self.path.as_ref()?;
        self.read_level_within(
            level,
            CACHE_READ_TIMEOUT,
            MAX_CACHE_READ_THREADS,
            Arc::clone(&self.blocked_reads),
            || {},
        )
    }

    /// [`Self::read_level`] with the deadline, cap, counter, and a hook run on
    /// the helper before it reads injected, so a test can stall the read and
    /// prove it is abandoned and counted without wedging a real filesystem.
    pub(super) fn read_level_within<T: DeserializeOwned + Send + 'static>(
        &self,
        level: &str,
        timeout: Duration,
        cap: usize,
        active: Arc<AtomicUsize>,
        before_read: impl FnOnce() + Send + 'static,
    ) -> Option<Vec<T>> {
        let path = self.path.as_ref()?;
        let cache = self.clone();
        let level = level.to_string();
        run_read_within(path, timeout, cap, active, move || {
            before_read();
            cache.read_level_now(&level)
        })
    }

    /// The synchronous read body [`Self::read_level`] runs on its bounded
    /// helper thread: serve from the snapshot when its stamp still matches,
    /// otherwise read the file and refill the snapshot.
    fn read_level_now<T: DeserializeOwned>(&self, level: &str) -> Option<Vec<T>> {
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

/// Frees one read-cap slot when its helper thread ends, whether it returns
/// rows, finds none, or unwinds. The spawn-failure path drops the closure
/// before any thread runs, and this guard with it.
struct CacheReadSlot(Arc<AtomicUsize>);

impl Drop for CacheReadSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Runs `read` on a named helper thread and waits at most `timeout` for its
/// rows, refusing a new helper once `cap` earlier ones are still blocked.
///
/// A blocking filesystem read cannot be cancelled, so a helper that hits the
/// deadline is abandoned — it frees its slot whenever the call finally returns
/// — and the caller serves no cached rows. The counter is incremented before
/// the spawn and freed by a guard inside the helper, so a spawn failure or a
/// panic also frees it. The failure paths report; the caller only sees `None`,
/// because the cache is best-effort and the fetch's own failure report is the
/// user-visible fallback.
fn run_read_within<T: Send + 'static>(
    path: &Path,
    timeout: Duration,
    cap: usize,
    active: Arc<AtomicUsize>,
    read: impl FnOnce() -> Option<T> + Send + 'static,
) -> Option<T> {
    if active.fetch_add(1, Ordering::SeqCst) >= cap {
        active.fetch_sub(1, Ordering::SeqCst);
        eprintln!("{}", cache_read_busy_report(path, cap));
        return None;
    }
    let slot = CacheReadSlot(active);
    let (sender, receiver) = std::sync::mpsc::channel();
    let work = Box::new(move || {
        let _slot = slot;
        let _ = sender.send(read());
    });
    if let Err(error) = crate::threads::spawn_named(CACHE_READ_THREAD_NAME, work) {
        eprintln!("{}", cache_read_thread_failure_report(path, &error));
        return None;
    }
    match receiver.recv_timeout(timeout) {
        Ok(rows) => rows,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            eprintln!("{}", cache_read_timeout_report(path, timeout));
            None
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            eprintln!(
                "{}",
                cache_read_thread_failure_report(path, &"the read thread ended without a result")
            );
            None
        }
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

/// Reads the cache file without trusting its path or reported length.
///
/// The one file read the first [`BrowseCache::write_level`] does can happen on
/// iced's update thread when the writer thread could not start, and the
/// settings directory beside the file can be one another account wrote while a
/// legacy install left it group-writable (or can still hold a file it planted
/// before the directory was tightened). A plain `read_to_string` there would
/// block the UI forever on a planted FIFO and read a device such as
/// `/dev/zero` — or any oversized file — until memory ran out. The open is
/// nonblocking on Unix and
/// the metadata comes from the opened handle, so a path swapped between naming
/// and opening still cannot make the read block; the length check and the
/// bounded read then refuse an oversized file even when its reported length is
/// unreliable. The opened file's owner is checked too, because the directory
/// and symlink guards cannot see the owner of a regular cache file planted
/// before the directory was tightened.
fn read_cache_file(path: &Path) -> io::Result<(Vec<u8>, FileStamp)> {
    read_cache_file_with(path, effective_uid())
}

/// [`read_cache_file`] with the reader's effective user injected, so a test
/// can prove a cache file owned by another account is refused without owning a
/// second account it could chown a scratch file to.
pub(super) fn read_cache_file_with(
    path: &Path,
    effective_uid: u32,
) -> io::Result<(Vec<u8>, FileStamp)> {
    if !cache_location_is_safe(path)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the browse cache location is not private",
        ));
    }
    let (file, metadata) = open_regular_file(path, "the cache path is not a regular file")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;

        if !crate::settings::file_store::settings_file_owner_is_trusted(
            metadata.uid(),
            effective_uid,
        ) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "it is owned by another account, so its rows are not this account's saved \
                 library; remove it and restart so this account can rebuild the cache",
            ));
        }
    }
    #[cfg(not(unix))]
    let _ = effective_uid;
    let bytes = read_bounded(file, metadata.len(), MAX_CACHE_BYTES, oversized_cache_error)?;
    Ok((bytes, FileStamp::of(&metadata)))
}

/// The error for a cache file larger than [`MAX_CACHE_BYTES`]; the read paths
/// treat it like any other unreadable cache and fall back to no cache. When
/// `observed` carries the opened file's reported length the report names that
/// size too, matching the write-side oversized report.
pub(super) fn oversized_cache_error(observed: Option<u64>) -> io::Error {
    let cap_mib = MAX_CACHE_BYTES / (1024 * 1024);
    let reason = match observed {
        Some(bytes) => {
            format!("the cache file is {bytes} bytes, larger than the {cap_mib} MiB cap")
        }
        None => format!("the cache file is larger than the {cap_mib} MiB cap"),
    };
    io::Error::new(io::ErrorKind::InvalidData, reason)
}
