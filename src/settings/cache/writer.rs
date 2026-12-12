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
use std::time::{Duration, Instant};

use super::BrowseCache;

/// The worker thread's name, so a panic report attributes it.
const WRITER_THREAD_NAME: &str = "nostalgia-browse-cache-writer";

/// How long dropping the cache waits for its worker to finish the writes it
/// already has. A wedged mount can hold an fsync forever, so the wait is
/// bounded: the cache is best-effort and the atomic write leaves the previous
/// file intact, but a quit must not keep the process alive.
const WRITER_CLOSE_WAIT: Duration = Duration::from_secs(5);

/// How often the drop checks whether the worker has finished.
const WRITER_CLOSE_POLL: Duration = Duration::from_millis(10);

/// The file write a job performs. Production passes [`super::write_atomically`];
/// a test injects one that blocks so it can prove the caller does not wait.
pub(super) type CacheWrite = Box<dyn FnOnce(&Path, &str) -> io::Result<()> + Send>;

/// One unit of work for the cache writer: a level's rows to publish, the
/// empty file a sign-in clear publishes, or a barrier a test (or a shutdown)
/// can wait on.
pub(super) enum Job {
    Write {
        level: String,
        rows: Box<dyn super::CachedRows>,
        write: CacheWrite,
    },
    Clear,
    Flush(mpsc::Sender<()>),
}

/// The one worker that serializes a cache's file work off the update thread.
pub(super) struct CacheWriter {
    mailbox: Arc<Mailbox>,
    worker: Option<JoinHandle<()>>,
}

impl CacheWriter {
    /// Starts the worker for `driver`, a clone of the cache that shares its
    /// path, snapshot, and test counters but not this writer.
    pub(super) fn new(driver: BrowseCache) -> io::Result<Arc<Self>> {
        let mailbox = Arc::new(Mailbox::default());
        let worker_mailbox = Arc::clone(&mailbox);
        let worker = crate::threads::spawn_named_joined(WRITER_THREAD_NAME, move || {
            persist_forever(&worker_mailbox, &driver);
        })?;
        Ok(Arc::new(Self {
            mailbox,
            worker: Some(worker),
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

    /// Waits until every write queued before this call has finished. Used by
    /// the sign-in clear and by tests, never by a browse fetch.
    pub(super) fn flush(&self) {
        let (done, finished) = mpsc::channel();
        if self.enqueue(Job::Flush(done)) {
            let _ = finished.recv();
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
        if !worker_finishes_within(&worker, WRITER_CLOSE_WAIT) {
            eprintln!(
                "{}",
                super::reports::cache_writer_close_timeout_report(WRITER_CLOSE_WAIT)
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

/// Writes each queued job until the mailbox closes with nothing pending.
fn persist_forever(mailbox: &Mailbox, driver: &BrowseCache) {
    loop {
        let job = {
            let mut state = mailbox.lock();
            loop {
                if let Some(job) = state.queued.pop_front() {
                    break job;
                }
                if state.closed {
                    return;
                }
                state = mailbox
                    .ready
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        };
        match job {
            Job::Write { level, rows, write } => {
                driver.write_level_queued(&level, rows.as_ref(), write);
            }
            Job::Clear => {
                driver.clear_with(|| {});
                driver.finish_clear();
            }
            Job::Flush(done) => {
                let _ = done.send(());
            }
        }
    }
}

/// Whether `worker` has ended within `wait`, polled because a `JoinHandle`
/// cannot be joined with a deadline.
fn worker_finishes_within(worker: &JoinHandle<()>, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    while !worker.is_finished() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(WRITER_CLOSE_POLL);
    }
    true
}
