//! A settings writer that persists snapshots on one background thread.
//!
//! The production file store stages a temp file, fsyncs it, renames it over
//! the target, and fsyncs the containing directory (see [`super::file_store`]).
//! The update loop calls the writer after every message whose snapshot
//! changed, and a slider drag changes the volume, the balance, or a band gain
//! on every movement, so writing on that thread would block it on two fsyncs
//! per movement. [`BackgroundWriter`] hands the snapshot to a worker instead,
//! and the worker lets a burst of saves settle for a short quiet window before
//! writing the newest one, so one user gesture costs one whole-file rewrite
//! instead of one per pointer movement.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::Settings;
use super::seam::SettingsWriter;
use crate::threads::finishes_within;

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

/// How long a durable flush waits for the pending snapshot to reach the store.
///
/// A sign-out asks for the save that removes the token to be written before
/// the update returns, so a process killed before the writer's coalescing
/// window ends cannot leave the token in the file. The wait is bounded like
/// the drop's: a save wedged on a hung filesystem is reported and the flush
/// fails rather than blocking the UI thread forever.
const WRITER_FLUSH_WAIT: Duration = Duration::from_secs(5);

/// How long the writer waits for a burst of saves to go quiet before it
/// writes the newest one.
///
/// Each save rewrites and syncs the whole settings file, and a slider or
/// window drag changes the snapshot on every pointer movement, so writing
/// every change as it arrives means many whole-file rewrites a second for one
/// gesture. The worker waits this long after the newest save arrives and
/// writes only when no newer one followed, so a drag's burst becomes one
/// write.
const WRITER_COALESCE_QUIET: Duration = Duration::from_millis(50);

/// The longest a pending change waits for a burst to go quiet before it is
/// written anyway.
///
/// A continuous stream of changes — a long drag, or key repeat — leaves no
/// quiet gap, so the quiet window alone would hold the settings in memory for
/// the whole gesture. This bound makes the worker write at least this often
/// while changes keep arriving, so a crash loses at most this window's
/// changes.
const WRITER_COALESCE_LONGEST: Duration = Duration::from_millis(500);

/// The quiet window and the longest wait [`next_snapshot`] uses to collapse a
/// burst. A test replaces them so it can prove the settling without racing the
/// production window.
#[derive(Clone, Copy)]
struct CoalesceWindow {
    quiet: Duration,
    longest: Duration,
}

impl Default for CoalesceWindow {
    fn default() -> Self {
        Self {
            quiet: WRITER_COALESCE_QUIET,
            longest: WRITER_COALESCE_LONGEST,
        }
    }
}

/// Wraps a [`SettingsWriter`] so its blocking write runs on one background
/// thread.
///
/// `save` stores the snapshot in a one-slot mailbox and wakes the worker, so
/// the update thread does not wait on the file's fsyncs; the fallback below is
/// the one exception. The mailbox holds only
/// the newest snapshot: a burst of saves (a slider drag, or key repeat) skips
/// the snapshots in between, and the worker lets the burst settle for a short
/// quiet window (bounded so a continuous stream still writes) before writing
/// the latest one, so the burst costs one whole-file rewrite instead of one
/// per change. Snapshots are whole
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
    /// How long [`SettingsWriter::flush`] waits for the pending snapshot,
    /// normally [`WRITER_FLUSH_WAIT`]. A test lowers it for the same reason as
    /// `close_wait`.
    flush_wait: Duration,
}

impl<W: SettingsWriter + Clone + 'static> BackgroundWriter<W> {
    /// Starts the writer for `store`, or falls back to saving synchronously
    /// when the thread cannot start.
    pub fn new(store: W) -> Self {
        Self::with_spawn(store, CoalesceWindow::default(), |work| {
            crate::threads::spawn_named_joined(WRITER_THREAD_NAME, work)
        })
    }

    /// [`Self::new`] with an injectable spawner and coalescing window, so a
    /// test can drive the thread-creation failure without making the OS refuse
    /// a thread, and can watch a burst settle without waiting out the
    /// production window. The work is boxed because the seam carries a
    /// `FnOnce` value rather than a generic type the caller and the test stub
    /// would have to share.
    fn with_spawn(
        store: W,
        coalesce: CoalesceWindow,
        spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<JoinHandle<()>>,
    ) -> Self {
        let mailbox = Arc::new(Mailbox::default());
        let worker_mailbox = Arc::clone(&mailbox);
        let worker_store = store.clone();
        let work: Box<dyn FnOnce() + Send> =
            Box::new(move || persist_forever(&worker_mailbox, &worker_store, coalesce));
        match spawn(work) {
            Ok(worker) => Self {
                mailbox,
                worker: Some(worker),
                store,
                // Nothing to report yet: the worker is running.
                reported: AtomicBool::new(false),
                close_wait: WRITER_CLOSE_WAIT,
                flush_wait: WRITER_FLUSH_WAIT,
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
                    flush_wait: WRITER_FLUSH_WAIT,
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

impl<W: SettingsWriter + Clone> BackgroundWriter<W> {
    /// Writes the pending snapshot now instead of waiting out the coalescing
    /// window, then waits up to [`Self::flush_wait`] for the newest save
    /// called before it (and any write already in flight) to finish. `true`
    /// means that save reached the store, either directly or as the content
    /// of a newer successful write. A panicking write for that save, a
    /// snapshot lost inside a dead worker's save, or an expired bound returns
    /// `false`, and a failed wait is reported rather than turned into a
    /// silent success.
    fn flush_within(&self, wait: Duration) -> bool {
        let deadline = Instant::now() + wait;
        let mut slot = self.mailbox.lock();
        // The newest save called before this flush is the one it must wait
        // for: either still in the mailbox, or already taken by the worker
        // and in flight. A save whose write panicked before this leaves
        // `last_panicked_id` naming it, so an idle mailbox still reports that
        // loss instead of claiming durability.
        let target = slot.pending_id.or(slot.in_progress_id).or_else(|| {
            (slot.last_panicked_id == Some(slot.written_id)).then_some(slot.written_id)
        });
        let Some(target) = target else {
            return true;
        };
        slot.flush_urgent = true;
        self.mailbox.ready.notify_all();
        loop {
            if slot.written_id >= target {
                slot.flush_urgent = false;
                // A newer snapshot that reached the store supersedes this
                // one's content, so a panic on an older id no longer counts.
                return slot.last_panicked_id != Some(target);
            }
            // A worker that died with a save in flight or a snapshot still
            // queued cannot confirm either. Write the pending snapshot here,
            // as `save` does for a dead worker, so the sign-out still reaches
            // the file; a snapshot lost inside the dead worker's save is
            // reported as not durable.
            if !self.worker_running() {
                let pending = slot.latest.take();
                slot.pending_id = None;
                slot.flush_urgent = false;
                let lost_in_flight = slot.in_progress_id.take().is_some();
                drop(slot);
                if let Some(settings) = pending {
                    self.store.save(&settings);
                    return true;
                }
                if lost_in_flight {
                    eprintln!("{}", writer_flush_timeout_report(wait));
                }
                return !lost_in_flight;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                slot.flush_urgent = false;
                drop(slot);
                eprintln!("{}", writer_flush_timeout_report(wait));
                return false;
            }
            let (next, _) = self
                .mailbox
                .ready
                .wait_timeout(slot, remaining)
                .unwrap_or_else(PoisonError::into_inner);
            slot = next;
        }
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
            slot.next_save_id += 1;
            slot.pending_id = Some(slot.next_save_id);
            slot.latest = Some(settings.clone());
        }
        self.mailbox.ready.notify_one();
    }

    fn flush(&self) -> bool {
        self.flush_within(self.flush_wait)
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
        if !finishes_within(&worker, self.close_wait) {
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

/// The line for a flush whose save was still running at its bound: it names
/// the wait and the possible loss, so a save that asked for durability is not
/// silently treated as written.
pub(super) fn writer_flush_timeout_report(wait: Duration) -> String {
    format!(
        "nostalgia: the settings save did not finish within {wait:?}; the change it carried \
         may not have been written"
    )
}

/// The line for a settings save that panicked on the worker thread: names
/// the possible loss and says the writer continues, so a contained panic is
/// not mistaken for a dead writer whose later saves run on the caller.
pub(super) fn writer_save_panic_report() -> String {
    "nostalgia: the settings writer caught a panic during a save; that snapshot may not have \
     been written, and the writer continues with the snapshots queued behind it"
        .to_string()
}

/// The line naming that the settings writer thread is gone, that its queued
/// snapshot is not lost, and that later saves happen on the calling thread
/// where they can block the UI.
pub(super) fn writer_death_report() -> String {
    "nostalgia: the settings writer thread is gone; saving settings on the \
     calling thread instead"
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
    /// A flush asked for the pending snapshot to skip the rest of the
    /// coalescing window.
    flush_urgent: bool,
    /// The id of the save sitting in `latest`, or `None` when the mailbox is
    /// empty. Ids increase with every queued save, so a flush can name the
    /// newest save it must wait for even when coalescing skipped older ones.
    pending_id: Option<u64>,
    /// The id of the save the worker has taken and is writing now, if any. A
    /// flush waits for this write too, not only for a snapshot still queued.
    in_progress_id: Option<u64>,
    /// The id the next queued save gets.
    next_save_id: u64,
    /// The newest save id the worker has finished attempting to write.
    written_id: u64,
    /// The id of the last attempted write when it panicked, or `None` when it
    /// succeeded. A flush for that id reports failure instead of durability.
    last_panicked_id: Option<u64>,
}

/// Writes each snapshot the mailbox holds, skipping any a newer save
/// overwrote while the previous write was running, until the mailbox closes.
///
/// A panicking save is contained to its snapshot: unwinding the worker would
/// leave every later snapshot in the mailbox unread, so the next change would
/// fall back to a synchronous write on the update thread — where a wedged
/// filesystem or the cross-process settings lock can block it. The snapshot
/// whose save panicked may be lost (the write is atomic, so the previous file
/// remains intact), and the report says so; the writer then continues with
/// the snapshots queued behind it.
fn persist_forever<W: SettingsWriter>(mailbox: &Mailbox, store: &W, coalesce: CoalesceWindow) {
    while let Some(settings) = next_snapshot(mailbox, coalesce) {
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| store.save(&settings)));
        {
            let mut slot = mailbox.lock();
            let written = slot.in_progress_id.take().unwrap_or(slot.written_id);
            slot.written_id = written;
            slot.last_panicked_id = outcome.is_err().then_some(written);
            mailbox.ready.notify_all();
        }
        if outcome.is_err() {
            eprintln!("{}", writer_save_panic_report());
        }
    }
}

/// Takes the newest pending snapshot for the worker to write, recording that
/// a write is now in progress and ending a flush's urgency with it.
fn take_latest(slot: &mut Slot) -> Option<Settings> {
    let settings = slot.latest.take();
    if settings.is_some() {
        slot.flush_urgent = false;
        slot.in_progress_id = slot.pending_id.take();
    }
    settings
}

/// Takes the newest snapshot the mailbox holds, waiting on its condvar for
/// one and then for that snapshot's burst to settle. `None` means the mailbox
/// is closed with nothing pending, so the worker may exit; the lock is
/// released either way, before the caller writes.
///
/// A pending snapshot is written once no newer one has arrived for
/// [`CoalesceWindow::quiet`], or once [`CoalesceWindow::longest`] has passed
/// since it became pending, whichever comes first, so a burst of changes
/// costs one write and a continuous stream still writes periodically. Closing
/// the mailbox ends the wait at once, so a drop flushes the pending snapshot
/// without waiting out the window.
fn next_snapshot(mailbox: &Mailbox, coalesce: CoalesceWindow) -> Option<Settings> {
    let mut slot = mailbox.lock();
    // When the pending snapshot first arrived, and so when its longest wait
    // ends. Only set while a snapshot is pending, and the wait's end is
    // recomputed for each snapshot taken.
    let mut longest_wait: Option<Instant> = None;
    loop {
        // A pending snapshot is written even when the writer was dropped: the
        // drop only says no more will arrive.
        if slot.closed {
            return take_latest(&mut slot);
        }
        if slot.latest.is_none() {
            slot = mailbox
                .ready
                .wait(slot)
                .unwrap_or_else(PoisonError::into_inner);
            continue;
        }
        // A flush asked for this snapshot now, so the quiet window does not
        // apply; the worker writes it on the next turn.
        if slot.flush_urgent {
            return take_latest(&mut slot);
        }
        let longest = *longest_wait.get_or_insert_with(|| Instant::now() + coalesce.longest);
        let now = Instant::now();
        let wake = (now + coalesce.quiet).min(longest);
        if now >= wake {
            return take_latest(&mut slot);
        }
        let (next, timeout) = mailbox
            .ready
            .wait_timeout(slot, wake - now)
            .unwrap_or_else(PoisonError::into_inner);
        slot = next;
        // A serve wakeup from a newer save loops and restarts the quiet
        // window; a timeout is the window ending, so the newest pending
        // snapshot is written.
        if timeout.timed_out() {
            return take_latest(&mut slot);
        }
    }
}

#[cfg(test)]
mod tests;
