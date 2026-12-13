//! The named writer thread that performs browse-cache file writes off iced's
//! update thread.
//!
//! A cache write can wait for another player's cross-process lock and then
//! sync a multi-megabyte file and its directory. Running that on the update
//! thread froze the whole player on a contested lock or a stalled mount, so
//! [`BrowseCache::write_level`] serializes nothing but hands the level's typed
//! rows to this one worker, which performs the read-merge-rename in arrival
//! order. A burst of writes for the same level keeps only the newest pending
//! rows; different levels stay queued independently, so neither is dropped.

use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use super::BrowseCache;
use crate::threads::finishes_within;

/// The worker thread's name, so a panic report attributes it.
const WRITER_THREAD_NAME: &str = "nostalgia-browse-cache-writer";

/// How long dropping the cache waits for its worker to finish the writes it
/// already has. A wedged mount can hold an fsync forever, so the wait is
/// bounded: the cache is best-effort and the atomic write leaves the previous
/// file intact, but a quit must not keep the process alive.
const WRITER_CLOSE_WAIT: Duration = Duration::from_secs(5);

/// How long a flush waits for the writer to finish the work queued before it.
///
/// The launch's sign-in clear calls [`CacheWriter::flush`] before publishing
/// its empty file, so a write still held by a wedged filesystem must not keep
/// that helper waiting forever after the launch has already given up. The
/// bound is below the clear's own `CLEAR_TIMEOUT` so the helper can report the
/// failed flush and end instead of being abandoned; a healthy write (the
/// cache-lock wait plus its syncs) finishes well within it.
const WRITER_FLUSH_WAIT: Duration = Duration::from_secs(5);

/// The file write a job performs. Production passes
/// [`crate::settings::atomic_write::write_atomically`];
/// a test injects one that blocks so it can prove the caller does not wait.
pub(super) type CacheWrite = Box<dyn FnOnce(&Path, &str) -> io::Result<()> + Send>;

/// The work a clear job performs. Production passes one that calls
/// [`BrowseCache::clear_with`](super::BrowseCache::clear_with); a test can
/// inject a clear that panics or fails at its file write. The bool says
/// whether the empty file was published: only then may the pending-clear gate
/// be lowered.
pub(super) type CacheClear = Box<dyn FnOnce(&BrowseCache) -> bool + Send>;

/// One unit of work for the cache writer: a level's rows to publish, the
/// empty file a sign-in clear publishes, or a barrier a test (or a shutdown)
/// can wait on.
pub(super) enum Job {
    /// Publish one level's rows to the cache file.
    Write {
        level: String,
        rows: Box<dyn super::write::CachedRows>,
        write: CacheWrite,
    },
    /// Publish the empty file a sign-in clear leaves.
    Clear(CacheClear),
    /// Report on the sender once every queued job has run: the barrier a test
    /// or the shutdown waits on.
    Flush(mpsc::Sender<()>),
}

/// The one worker that serializes a cache's file work off the update thread.
pub(super) struct CacheWriter {
    mailbox: Arc<Mailbox>,
    worker: Option<JoinHandle<()>>,
    /// How long dropping the writer waits for the worker, normally
    /// [`WRITER_CLOSE_WAIT`]. A test lowers it so a wedged job proves the
    /// bound without waiting out the production deadline; the field is
    /// private, so only this module's constructor sets it.
    close_wait: Duration,
}

impl CacheWriter {
    /// Starts the worker for `driver`, a clone of the cache that shares its
    /// path, snapshot, and test counters but not this writer.
    pub(super) fn new(driver: BrowseCache) -> io::Result<Arc<Self>> {
        Self::with_close_wait(driver, WRITER_CLOSE_WAIT)
    }

    /// [`Self::new`] with the drop bound injected, so a test can prove a
    /// wedged worker does not hold shutdown past the production deadline
    /// without waiting it out.
    #[cfg(test)]
    pub(super) fn new_with_close_wait(
        driver: BrowseCache,
        close_wait: Duration,
    ) -> io::Result<Arc<Self>> {
        Self::with_close_wait(driver, close_wait)
    }

    fn with_close_wait(driver: BrowseCache, close_wait: Duration) -> io::Result<Arc<Self>> {
        let mailbox = Arc::new(Mailbox::default());
        let worker_mailbox = Arc::clone(&mailbox);
        let worker = crate::threads::spawn_named_joined(WRITER_THREAD_NAME, move || {
            persist_forever(&worker_mailbox, &driver);
        })?;
        Ok(Arc::new(Self {
            mailbox,
            worker: Some(worker),
            close_wait,
        }))
    }

    /// Queues `job` unless the worker is gone or the writer has closed.
    /// Returns whether it was queued, so a caller can fall back to writing on
    /// its own thread rather than losing the update.
    pub(super) fn enqueue(&self, job: Job) -> bool {
        let mut state = self.mailbox.lock();
        if state.closed || self.worker_finished() {
            return false;
        }
        if let Job::Write { level, .. } = &job {
            // Only the newest pending rows for a level matter: an older queued
            // write would be overwritten by this one anyway. Keeping just the
            // newest bounds a burst of navigations to one job per level.
            if let Some(index) = state.queued.iter().position(
                |queued| matches!(queued, Job::Write { level: queued_level, .. } if queued_level == level),
            ) {
                state.queued.remove(index);
            }
        }
        state.queued.push_back(job);
        self.mailbox.ready.notify_one();
        true
    }

    /// Whether the worker thread has ended (or was never started, which only
    /// a test's default path builds). [`Self::enqueue`] refuses a job then, so
    /// the caller falls back to its own thread instead of losing the update.
    pub(super) fn worker_finished(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Waits until every write queued before this call has finished, returning
    /// whether that happened within [`WRITER_FLUSH_WAIT`]. Used by the
    /// sign-in clear and by tests, never by a browse fetch.
    ///
    /// A worker wedged in a file operation cannot be waited on forever: the
    /// bound is reported and `false` is returned, so the clear helper ends and
    /// leaves the pending-clear gate raised instead of hanging after the
    /// launch has stopped waiting for it. A missing or finished worker has no
    /// queued write left to wait for, so it answers `true`.
    pub(super) fn flush(&self) -> bool {
        self.flush_within(WRITER_FLUSH_WAIT)
    }

    /// [`Self::flush`] with an injectable bound, so a test can prove a wedged
    /// write is reported at the bound without waiting out the production one.
    pub(super) fn flush_within(&self, wait: Duration) -> bool {
        let (done, finished) = mpsc::channel();
        if !self.enqueue(Job::Flush(done)) {
            return true;
        }
        match finished.recv_timeout(wait) {
            Ok(()) => true,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                eprintln!(
                    "{}",
                    super::reports::cache_writer_flush_timeout_report(wait)
                );
                false
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                eprintln!(
                    "{}",
                    super::reports::cache_writer_flush_timeout_report(wait)
                );
                false
            }
        }
    }
}

impl Drop for CacheWriter {
    fn drop(&mut self) {
        {
            let mut state = self.mailbox.lock();
            state.closed = true;
        }
        self.mailbox.ready.notify_all();
        let Some(worker) = self.worker.take() else {
            return;
        };
        if !finishes_within(&worker, self.close_wait) {
            eprintln!(
                "{}",
                super::reports::cache_writer_close_timeout_report(self.close_wait)
            );
            return;
        }
        let _ = worker.join();
    }
}

/// The worker's mailbox: the jobs not yet taken, and whether the writer closed.
#[derive(Default)]
struct Mailbox {
    state: Mutex<State>,
    ready: Condvar,
}

#[derive(Default)]
struct State {
    queued: VecDeque<Job>,
    closed: bool,
}

impl Mailbox {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The next queued job, waiting for one to arrive; `None` once the mailbox
/// closes with nothing queued.
fn next_job(mailbox: &Mailbox) -> Option<Job> {
    let mut state = mailbox.lock();
    loop {
        if let Some(job) = state.queued.pop_front() {
            return Some(job);
        }
        if state.closed {
            return None;
        }
        state = mailbox
            .ready
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner);
    }
}

/// Writes each queued job until the mailbox closes with nothing pending.
///
/// A panicking write is contained to that job: unwinding the worker would
/// leave every job queued behind it unrun, including a sign-in clear whose
/// pending count gates all later cached reads. The in-memory snapshot is
/// dropped because the failed write may have spliced a level into it that the
/// file never took, so the next update re-reads the file and reports why it
/// could not cache the level.
///
/// A panicking clear is contained the same way, but its pending-clear count
/// stays raised: the empty file was not published, and serving the previous
/// account's rows is worse than serving none. A clear that returns `false`
/// (its empty-file write failed, or its location guard refused it) is also
/// left gated; the clear reported the failure itself. The writer keeps
/// running, so later cache updates are still written instead of being
/// silently dropped with the dead worker's queue.
fn persist_forever(mailbox: &Mailbox, driver: &BrowseCache) {
    while let Some(job) = next_job(mailbox) {
        match job {
            Job::Write { level, rows, write } => {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    driver.write_level_queued(&level, rows.as_ref(), write);
                }));
                if outcome.is_err() {
                    report_panic(driver, super::reports::cache_write_panic_report);
                }
            }
            Job::Clear(clear) => {
                let outcome =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| clear(driver)));
                match outcome {
                    Ok(true) => driver.finish_clear(),
                    // The clear reported why it could not publish the empty
                    // file; leave the gate raised so no cached read can serve
                    // the previous account's rows.
                    Ok(false) => {}
                    Err(_) => report_panic(driver, super::reports::cache_clear_panic_report),
                }
            }
            Job::Flush(done) => {
                let _ = done.send(());
            }
        }
    }
}

/// Drops the in-memory snapshot after a contained panic and, when the cache has
/// a path, reports that panic through `report` — the write or clear report,
/// which names the failed operation differently.
fn report_panic(driver: &BrowseCache, report: fn(&Path) -> String) {
    *driver.levels.lock().unwrap_or_else(PoisonError::into_inner) = None;
    if let Some(path) = driver.path.as_deref() {
        eprintln!("{}", report(path));
    }
}
