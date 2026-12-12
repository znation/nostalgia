//! Signing in clears the browse cache: dropping the in-memory snapshot and
//! publishing an empty cache file under the same cross-process lock a write
//! takes, so one account's rows are never served to the next.

use std::io;
use std::path::Path;
use std::sync::{PoisonError, atomic::Ordering};

use crate::settings::atomic_write::write_atomically;

use super::BrowseCache;
use super::lock::{CACHE_LOCK_WAIT, CacheLock};
use super::reports::{cache_clear_failure_report, cache_clear_lock_failure_report};
use super::safety::prepare_cache_write;
use super::writer;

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
        let queued = self.writer.as_ref().is_some_and(|writer| {
            writer.enqueue(writer::Job::Clear(Box::new(|cache| {
                cache.clear_with(|| {});
            })))
        });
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
    pub(super) fn finish_clear(&self) {
        self.pending_clears.fetch_sub(1, Ordering::SeqCst);
    }

    /// [`Self::clear`] with a hook run after the location guards and before
    /// the lock is taken, so a test can hold a writer at that point.
    pub(super) fn clear_with(&self, after_guards: impl FnOnce()) {
        self.clear_with_write(after_guards, write_atomically);
    }

    /// [`Self::clear_with`] with the empty-file write injected, so a test can
    /// make the clear's write panic and prove the writer contains it.
    pub(super) fn clear_with_write(
        &self,
        after_guards: impl FnOnce(),
        write: impl FnOnce(&Path, &str) -> io::Result<()>,
    ) {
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
        if let Err(error) = write(path, "{}") {
            eprintln!("{}", cache_clear_failure_report(path, &error));
        }
    }
}
