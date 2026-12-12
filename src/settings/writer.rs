//! A settings writer that persists snapshots on one background thread.
//!
//! The production file store stages a temp file, fsyncs it, renames it over
//! the target, and fsyncs the containing directory (see [`super::file_store`]).
//! The update loop calls the writer after every message whose snapshot
//! changed, and a slider drag changes the volume, the balance, or a band gain
//! on every movement, so writing on that thread would block it on two fsyncs
//! per movement. [`BackgroundWriter`] hands the snapshot to a worker instead
//! and lets a burst of saves collapse to its newest value.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::Settings;
use super::seam::SettingsWriter;

/// The name the worker thread carries, so a panic report attributes it.
const WRITER_THREAD_NAME: &str = "nostalgia-settings-writer";

/// How long dropping the writer waits for its worker to finish a save.
///
/// The worker's `save` can block on a filesystem or on the cross-process
/// settings lock, and a wedged mount (an unresponsive network home directory,
/// say) can hold an fsync forever. `JoinHandle` has no timed join, so the drop
/// polls for the worker's end and gives up after this bound, reporting the
/// loss instead of keeping the whole process alive at shutdown. The bound is
/// above the save's own worst case (the 2s settings-lock wait plus its fsyncs)
/// so a healthy but slow save still finishes.
const WRITER_CLOSE_WAIT: Duration = Duration::from_secs(5);

/// How often the drop checks whether the worker has finished.
const WRITER_CLOSE_POLL: Duration = Duration::from_millis(10);

/// Wraps a [`SettingsWriter`] so its blocking write runs on one background
/// thread.
///
/// `save` stores the snapshot in a one-slot mailbox and wakes the worker, so
/// the update thread does not wait on the file's fsyncs; the fallback below is
/// the one exception. The mailbox holds only
/// the newest snapshot: a burst of saves (a slider drag, or key repeat) skips
/// the snapshots in between and writes the latest one. Snapshots are whole
/// values, so a skipped one costs nothing that the latest does not already
/// carry.
///
/// The writer is attached once by `ui::init_ui` and dropped with the
/// application state. Dropping it closes the mailbox and waits a bounded
/// time ([`WRITER_CLOSE_WAIT`]) for the worker to write whatever snapshot is
/// pending; a worker wedged in a save past that bound is reported and left
/// running, so a hung filesystem or lock cannot keep the process from
/// exiting. If the OS refuses the worker thread, `new` logs it and the writer
/// saves on the calling thread instead, which is the behavior before this
/// wrapper existed rather than a silent loss.
///
/// A worker that dies after it started — a [`SettingsWriter::save`] that
/// panics is the way it can happen — is treated the same way as one that never
/// started: [`SettingsWriter::save`] notices the finished thread and writes on
/// the calling thread, reporting once, and `Drop` writes the snapshot a dead
/// worker left in the mailbox rather than losing it. Nothing is queued to a
/// thread that will never read it.
pub struct BackgroundWriter<W: SettingsWriter + Clone> {
    mailbox: Arc<Mailbox>,
    worker: Option<JoinHandle<()>>,
    /// A clone of the store, used to save on the calling thread when no worker
    /// runs — the spawn was refused, or the worker died. The running worker
    /// owns its own clone, so the two never write at the same time: only the
    /// owner of the writer saves, and it does so only while no worker runs.
    store: W,
    /// Whether losing the worker was already reported. Reported once per
    /// writer, not once per save, so a dead worker cannot fill stderr.
    reported: AtomicBool,
    /// How long the drop waits for the worker, normally [`WRITER_CLOSE_WAIT`].
    /// A test lowers it so a wedged save proves the bound without waiting out
    /// the production deadline; the field is private, so only this module sets
    /// it.
    close_wait: Duration,
}

impl<W: SettingsWriter + Clone + 'static> BackgroundWriter<W> {
    /// Starts the writer for `store`, or falls back to saving synchronously
    /// when the thread cannot start.
    pub fn new(store: W) -> Self {
        Self::with_spawn(store, |work| {
            crate::threads::spawn_named_joined(WRITER_THREAD_NAME, work)
        })
    }

    /// [`Self::new`] with an injectable spawner, so a test can drive the
    /// thread-creation failure without making the OS refuse a thread. The
    /// work is boxed because the seam carries a `FnOnce` value rather than a
    /// generic type the caller and the test stub would have to share.
    fn with_spawn(
        store: W,
        spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<JoinHandle<()>>,
    ) -> Self {
        let mailbox = Arc::new(Mailbox::default());
        let worker_mailbox = Arc::clone(&mailbox);
        let worker_store = store.clone();
        let work: Box<dyn FnOnce() + Send> =
            Box::new(move || persist_forever(&worker_mailbox, &worker_store));
        match spawn(work) {
            Ok(worker) => Self {
                mailbox,
                worker: Some(worker),
                store,
                // Nothing to report yet: the worker is running.
                reported: AtomicBool::new(false),
                close_wait: WRITER_CLOSE_WAIT,
            },
            Err(error) => {
                eprintln!("{}", writer_spawn_failure_report(&error));
                Self {
                    mailbox,
                    worker: None,
                    store,
                    // `new` reported this loss already, so `save` stays quiet.
                    reported: AtomicBool::new(true),
                    close_wait: WRITER_CLOSE_WAIT,
                }
            }
        }
    }
}

impl<W: SettingsWriter + Clone> BackgroundWriter<W> {
    /// Whether a worker thread is still running its loop: a handle whose
    /// thread has ended (it returns only when the mailbox closes, or dies in a
    /// panicking save) names no writer to hand work to.
    fn worker_running(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|worker| !worker.is_finished())
    }

    /// Writes `settings` here rather than queueing it, because no worker is
    /// left to write it, and reports that once.
    fn save_on_caller(&self, settings: &Settings) {
        // A dead worker can leave an older snapshot queued. Clear it: the
        // value written now is newer, and `Drop` must not flush the older one
        // over it. (The mutex may be poisoned by the worker's panic, and its
        // contents are still the slot's.)
        self.mailbox.lock().latest = None;
        if !self.reported.swap(true, Ordering::SeqCst) {
            eprintln!("{}", writer_death_report());
        }
        self.store.save(settings);
    }
}

impl<W: SettingsWriter + Clone> SettingsWriter for BackgroundWriter<W> {
    fn save(&self, settings: &Settings) {
        if !self.worker_running() {
            self.save_on_caller(settings);
            return;
        }
        {
            let mut slot = self.mailbox.lock();
            slot.latest = Some(settings.clone());
        }
        self.mailbox.ready.notify_one();
    }
}

impl<W: SettingsWriter + Clone> Drop for BackgroundWriter<W> {
    fn drop(&mut self) {
        let Some(worker) = self.worker.take() else {
            return;
        };
        // Close the mailbox, then let the worker write whatever snapshot is
        // pending and exit; waiting for it is what makes that write finish
        // before the application does. The wait is bounded because the
        // worker may be wedged in a save (an fsync on a hung mount, or the
        // cross-process settings lock): waiting forever there would keep the
        // process alive after the user asked it to quit. A worker still busy
        // at the deadline is reported and left running; the process exits
        // without it, and the atomic write leaves the previous file intact.
        self.mailbox.lock().closed = true;
        self.mailbox.ready.notify_all();
        if !worker_finishes_within(&worker, self.close_wait) {
            eprintln!("{}", writer_close_timeout_report(self.close_wait));
            return;
        }
        if worker.join().is_err() {
            // The worker died in a panicking save rather than exiting at the
            // closed mailbox, so the snapshot it left queued is unwritten and
            // no later save reached it either. Say so (once per writer: a save
            // that already fell back to this thread reported it) and write what
            // is pending here instead of ending the application on a silent
            // loss. A snapshot `save` wrote on this thread after the worker died
            // is no longer pending — it replaced the queued one — so this
            // cannot write an older value over a newer one.
            if !self.reported.swap(true, Ordering::SeqCst) {
                eprintln!("{}", writer_death_report());
            }
            let pending = self.mailbox.lock().latest.take();
            if let Some(settings) = pending {
                self.store.save(&settings);
            }
        }
    }
}

/// The line for a writer whose worker thread could not start: it names the
/// cause and the fallback, including that later saves on the calling thread
/// can block the UI.
pub(super) fn writer_spawn_failure_report(error: &impl std::fmt::Display) -> String {
    format!(
        "starting the settings writer thread failed: {error}; later settings saves will \
         block the UI on the calling thread"
    )
}

/// Whether `worker` has ended within `wait`, polled because a `JoinHandle`
/// cannot be joined with a deadline. A finished worker is joined by the
/// caller, so this only reports the end; a panic still surfaces from the
/// later `join`.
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

/// The line for a worker still saving past the drop's bound: it names the
/// wait, that shutdown did not wait longer, and that the newest snapshot may
/// not reach the file. A hung save must not turn a quit into a process that
/// never exits, but the loss is said out loud rather than hidden.
pub(super) fn writer_close_timeout_report(wait: Duration) -> String {
    format!(
        "the settings writer was still saving after {wait:?} at shutdown; exiting without \
         waiting for it, so the newest settings snapshot may not have been written"
    )
}

/// The line naming that the settings writer thread is gone, that its queued
/// snapshot is not lost, and that later saves happen on the calling thread
/// where they can block the UI.
pub(super) fn writer_death_report() -> String {
    "the settings writer thread is not running; writing the pending settings on \
     the calling thread, and later settings saves will block the UI"
        .to_string()
}

/// The worker's one-slot mailbox: the newest snapshot and whether the writer
/// has been dropped.
#[derive(Default)]
struct Mailbox {
    slot: Mutex<Slot>,
    ready: Condvar,
}

impl Mailbox {
    fn lock(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Default)]
struct Slot {
    latest: Option<Settings>,
    closed: bool,
}

/// Writes each snapshot the mailbox holds, skipping any a newer save
/// overwrote while the previous write was running, until the mailbox closes.
fn persist_forever<W: SettingsWriter>(mailbox: &Mailbox, store: &W) {
    while let Some(settings) = next_snapshot(mailbox) {
        store.save(&settings);
    }
}

/// Takes the newest snapshot the mailbox holds, waiting on its condvar for
/// one. `None` means the mailbox is closed with nothing pending, so the worker
/// may exit; the lock is released either way, before the caller writes.
fn next_snapshot(mailbox: &Mailbox) -> Option<Settings> {
    let mut slot = mailbox.lock();
    loop {
        // A pending snapshot is written even when the writer was
        // dropped: the drop only says no more will arrive.
        if let Some(settings) = slot.latest.take() {
            return Some(settings);
        }
        if slot.closed {
            return None;
        }
        slot = mailbox
            .ready
            .wait(slot)
            .unwrap_or_else(PoisonError::into_inner);
    }
}

#[cfg(test)]
mod tests;
