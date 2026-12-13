//! Signing in clears the browse cache: dropping the in-memory snapshot and
//! publishing an empty cache file under the same cross-process lock a write
//! takes, so one account's rows are never served to the next.

use std::io;
use std::path::Path;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{PoisonError, atomic::Ordering};
use std::time::Duration;

use crate::settings::atomic_write::write_atomically;

use super::BrowseCache;
use super::lock::{CACHE_LOCK_WAIT, CacheLock};
use super::reports::{
    cache_clear_failure_report, cache_clear_lock_failure_report, cache_clear_stall_report,
};
use super::safety::prepare_cache_write;
use super::writer;

/// How long the launch's clear of the browse cache may run before the launch
/// gives up and declines to start the browser sign-in.
///
/// The clear runs before the UI exists, on the settings directory's filesystem.
/// On a wedged mount its directory guards, stale-temp sweep, lock wait, empty
/// file write, and directory sync can each block forever, which would keep the
/// player from opening a window. A lock wait is already bounded on its own;
/// this is the bound for the whole clear. Ten seconds matches the startup
/// settings load's bound.
const CLEAR_TIMEOUT: Duration = Duration::from_secs(10);

/// The thread name the launch's clear carries, so a panic there is attributed
/// to `nostalgia-browse-cache-clear` rather than to an unnamed thread.
const CLEAR_THREAD_NAME: &str = "nostalgia-browse-cache-clear";

impl BrowseCache {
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
    /// the rows the old file may still serve, and leaves the pending-clear
    /// gate raised. The clear is queued on the same
    /// writer after every write already queued, so a fetch that landed before
    /// the sign-in cannot publish its rows after the empty file, and the
    /// update thread does not wait for a wedged write first. Until the queued
    /// clear finishes, [`Self::read_level`] answers nothing, so the previous
    /// account's rows cannot be served from the file in the meantime. If the
    /// writer cannot take the clear, it runs on this caller as before, and
    /// lowers the gate only if that run published the empty file.
    pub fn clear(&self) {
        if self.path.is_none() {
            return;
        }
        self.pending_clears.fetch_add(1, Ordering::SeqCst);
        let queued = self.writer.as_ref().is_some_and(|writer| {
            writer.enqueue(writer::Job::Clear(Box::new(|cache| {
                cache.clear_with(|| {})
            })))
        });
        if !queued {
            // Lower the gate only when the empty file was actually published:
            // a failed write leaves the previous account's rows on disk, so a
            // cached read must stay gated rather than serve them.
            if self.clear_with(|| {}) {
                self.finish_clear();
            }
        }
    }

    /// A clear that runs before the launch sign-in flow starts, before the UI
    /// exists, and reports whether it finished.
    ///
    /// It waits for the writes already queued (none at launch) and publishes
    /// the empty file on a named helper thread, so a wedged cache filesystem
    /// cannot keep the player from opening a window. The launch waits at most
    /// [`CLEAR_TIMEOUT`] for that helper. On a timeout, failed spawn, or
    /// helper that ends without finishing, this leaves the pending-clear
    /// gate raised (so a cached read cannot serve the previous account's rows)
    /// and returns `false`; the caller must not start the browser flow, which
    /// could otherwise store a session for a different account while the old
    /// rows are still on disk. The helper is abandoned at the deadline because
    /// a blocking filesystem call cannot be cancelled; it finishes the clear
    /// whenever the mount answers. There is one launch clear per process, so
    /// no cap is needed on abandoned helpers.
    ///
    /// The panel's sign-in uses the queued [`Self::clear`] instead, so a
    /// wedged write cannot freeze iced's update thread. A clear whose
    /// empty-file write fails is reported by the clear and also returns
    /// false, so the caller skips the browser flow instead of storing a new
    /// account's session beside rows that are still on disk.
    pub(crate) fn clear_blocking(&self) -> bool {
        self.clear_blocking_within(
            CLEAR_TIMEOUT,
            |cache| cache.clear_with(|| {}),
            |report| eprintln!("{report}"),
        )
    }

    /// [`Self::clear_blocking`] with its clear and reporter injected, so a
    /// test can model a filesystem call that never returns and observe the
    /// bound without wedging a real mount.
    pub(super) fn clear_blocking_within(
        &self,
        timeout: Duration,
        clear: impl FnOnce(&BrowseCache) -> bool + Send + 'static,
        report: impl FnOnce(String),
    ) -> bool {
        let Some(path) = self.path.clone() else {
            return true;
        };
        self.pending_clears.fetch_add(1, Ordering::SeqCst);
        let (finished, receiver) = channel();
        let cache = self.clone();
        let work = Box::new(move || {
            // A write still in flight after the flush bound must not be
            // published over by the clear: the empty file would race it, and
            // the old rows could land after the clear. Leave the gate raised
            // and let the caller report the failed clear.
            if !cache.flush() {
                let _ = finished.send(false);
                return;
            }
            let cleared = clear(&cache);
            if cleared {
                cache.finish_clear();
            }
            let _ = finished.send(cleared);
        });
        if let Err(error) = crate::threads::spawn_named(CLEAR_THREAD_NAME, work) {
            report(cache_clear_stall_report(
                &path,
                timeout,
                &format!("starting the clear thread failed: {error}"),
            ));
            return false;
        }
        match receiver.recv_timeout(timeout) {
            Ok(true) => true,
            // The clear reported why it could not publish the empty file; the
            // caller must not start a browser flow over the old rows.
            Ok(false) => false,
            Err(RecvTimeoutError::Timeout) => {
                report(cache_clear_stall_report(
                    &path,
                    timeout,
                    &format!("it did not finish within {timeout:?}"),
                ));
                false
            }
            Err(RecvTimeoutError::Disconnected) => {
                report(cache_clear_stall_report(
                    &path,
                    timeout,
                    "the clear thread ended without finishing",
                ));
                false
            }
        }
    }

    /// A queued clear finished (or ran synchronously when no writer was
    /// available), so reads may consult the file again.
    pub(super) fn finish_clear(&self) {
        self.pending_clears.fetch_sub(1, Ordering::SeqCst);
    }

    /// [`Self::clear`] with a hook run after the location guards and before
    /// the lock is taken, so a test can hold a writer at that point. Returns
    /// whether the empty file was published; a false result means the
    /// previous account's rows may still be on disk, so the pending-clear
    /// gate must stay raised.
    pub(super) fn clear_with(&self, after_guards: impl FnOnce()) -> bool {
        self.clear_with_write(after_guards, write_atomically)
    }

    /// [`Self::clear_with`] with the empty-file write injected, so a test can
    /// make the clear's write panic or fail and prove the writer contains it
    /// and keeps reads gated. Returns whether the empty file was published.
    pub(super) fn clear_with_write(
        &self,
        after_guards: impl FnOnce(),
        write: impl FnOnce(&Path, &str) -> io::Result<()>,
    ) -> bool {
        let Some(path) = &self.path else { return true };
        match prepare_cache_write(path) {
            Ok(true) => {}
            Ok(false) => return false,
            Err(error) => {
                eprintln!("{}", cache_clear_failure_report(path, &error));
                return false;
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
        match write(path, "{}") {
            Ok(()) => true,
            Err(error) => {
                eprintln!("{}", cache_clear_failure_report(path, &error));
                false
            }
        }
    }
}
