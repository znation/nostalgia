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

use super::Settings;
use super::seam::SettingsWriter;

/// The name the worker thread carries, so a panic report attributes it.
const WRITER_THREAD_NAME: &str = "nostalgia-settings-writer";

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
/// application state. Dropping it closes the mailbox and joins the worker, so
/// a pending snapshot reaches the underlying store before the drop returns.
/// If the OS refuses the worker thread, `new` logs it and the writer saves on
/// the calling thread instead, which is the behavior before this wrapper
/// existed rather than a silent loss.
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
            },
            Err(error) => {
                eprintln!(
                    "starting the settings writer thread failed: {error}; \
                     saving on the calling thread"
                );
                Self {
                    mailbox,
                    worker: None,
                    store,
                    // `new` reported this loss already, so `save` stays quiet.
                    reported: AtomicBool::new(true),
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
        // pending and exit; joining is what makes that write finish before the
        // application does.
        self.mailbox.lock().closed = true;
        self.mailbox.ready.notify_all();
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
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use super::{BackgroundWriter, SettingsWriter, writer_death_report};
    use crate::settings::Settings;

    /// A gate that blocks the worker inside its first `save`, so a test can
    /// enqueue a burst while no write is in progress.
    #[derive(Clone, Default)]
    struct Gate {
        state: Arc<(Mutex<GateState>, Condvar)>,
    }

    #[derive(Default)]
    struct GateState {
        entered: bool,
        released: bool,
    }

    impl Gate {
        fn block_first_save(&self) {
            let (lock, ready) = &*self.state;
            let mut state = lock.lock().expect("the gate mutex");
            state.entered = true;
            ready.notify_all();
            while !state.released {
                state = ready.wait(state).expect("the gate mutex");
            }
        }

        fn wait_until_entered(&self) {
            let (lock, ready) = &*self.state;
            let mut state = lock.lock().expect("the gate mutex");
            while !state.entered {
                let (next, timeout) = ready
                    .wait_timeout(state, Duration::from_secs(5))
                    .expect("the gate mutex");
                state = next;
                assert!(
                    !timeout.timed_out(),
                    "the worker did not reach its first save"
                );
            }
        }

        fn release(&self) {
            let (lock, ready) = &*self.state;
            lock.lock().expect("the gate mutex").released = true;
            ready.notify_all();
        }
    }

    /// A [`SettingsWriter`] that records what it was asked to write, optionally
    /// blocking on `gate` so a test controls when its saves run.
    #[derive(Clone, Default)]
    struct RecordingStore {
        snapshots: Arc<Mutex<Vec<Settings>>>,
        threads: Arc<Mutex<Vec<String>>>,
        gate: Option<Gate>,
    }

    impl RecordingStore {
        fn snapshots(&self) -> Vec<Settings> {
            self.snapshots.lock().expect("the recording mutex").clone()
        }

        /// The name of the thread each save ran on, in save order.
        fn threads(&self) -> Vec<String> {
            self.threads.lock().expect("the recording mutex").clone()
        }
    }

    impl SettingsWriter for RecordingStore {
        fn save(&self, settings: &Settings) {
            if let Some(gate) = &self.gate {
                gate.block_first_save();
            }
            self.snapshots
                .lock()
                .expect("the recording mutex")
                .push(settings.clone());
            self.threads.lock().expect("the recording mutex").push(
                std::thread::current()
                    .name()
                    .unwrap_or_default()
                    .to_string(),
            );
        }
    }

    fn with_volume(volume: f32) -> Settings {
        Settings {
            volume,
            ..Settings::default()
        }
    }

    /// A [`SettingsWriter`] whose first save panics, which is how the worker
    /// thread can die while the writer is still attached: the panic unwinds the
    /// worker's loop and takes the thread down, and every later snapshot the
    /// writer queues would sit in the mailbox unread. Later saves record what
    /// they were asked to write, so a test can tell a fallback write from a
    /// lost one.
    #[derive(Clone, Default)]
    struct FirstSavePanics {
        snapshots: Arc<Mutex<Vec<Settings>>>,
        state: Arc<(Mutex<GateState>, Condvar)>,
        panicked: Arc<AtomicBool>,
    }

    impl FirstSavePanics {
        /// The snapshots this store was asked to write after its first save
        /// panicked.
        fn snapshots(&self) -> Vec<Settings> {
            self.snapshots
                .lock()
                .expect("the panic store mutex")
                .clone()
        }

        /// Waits until the worker is inside its first save, then lets it reach
        /// the panic and waits until it has panicked.
        fn wait_for_the_worker_to_die(&self) {
            self.wait_until_inside_a_save();
            self.release_the_worker();
            while !self.panicked.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        /// Waits until the worker has entered its first save and is holding it.
        fn wait_until_inside_a_save(&self) {
            let (lock, ready) = &*self.state;
            let mut state = lock.lock().expect("the panic store mutex");
            while !state.entered {
                let (next, timed_out) = ready
                    .wait_timeout(state, Duration::from_secs(5))
                    .expect("the panic store mutex");
                state = next;
                assert!(!timed_out.timed_out(), "the worker never reached a save");
            }
        }

        /// Lets the worker leave the save it is holding and reach the panic.
        fn release_the_worker(&self) {
            let (lock, ready) = &*self.state;
            let mut state = lock.lock().expect("the panic store mutex");
            state.released = true;
            ready.notify_all();
        }
    }

    impl SettingsWriter for FirstSavePanics {
        fn save(&self, settings: &Settings) {
            if self.panicked.load(Ordering::SeqCst) {
                self.snapshots
                    .lock()
                    .expect("the panic store mutex")
                    .push(settings.clone());
                return;
            }
            let (lock, ready) = &*self.state;
            let mut state = lock.lock().expect("the panic store mutex");
            state.entered = true;
            ready.notify_all();
            while !state.released {
                state = ready.wait(state).expect("the panic store mutex");
            }
            drop(state);
            self.panicked.store(true, Ordering::SeqCst);
            panic!("the settings store refused a save");
        }
    }

    #[test]
    fn a_burst_of_saves_collapses_to_the_latest_snapshot() {
        let gate = Gate::default();
        let store = RecordingStore {
            gate: Some(gate.clone()),
            ..RecordingStore::default()
        };
        let writer = BackgroundWriter::new(store.clone());

        let first = with_volume(0.1);
        writer.save(&first);
        // The worker is now blocked inside the first save, so the next two
        // saves can only wait in the mailbox.
        gate.wait_until_entered();
        writer.save(&with_volume(0.2));
        let last = with_volume(0.3);
        writer.save(&last);
        gate.release();
        drop(writer);

        assert_eq!(store.snapshots(), vec![first, last]);
    }

    #[test]
    fn dropping_the_writer_flushes_the_pending_snapshot() {
        let store = RecordingStore::default();
        let writer = BackgroundWriter::new(store.clone());
        let settings = with_volume(0.9);
        writer.save(&settings);
        drop(writer);

        assert_eq!(store.snapshots(), vec![settings]);
    }

    // The worker carries a name, like every other worker thread in the app, so
    // a panic inside it is attributable. The name is spelled out here rather
    // than read back from `WRITER_THREAD_NAME`, so renaming the constant fails
    // this test instead of renaming the thread and its assertion together, and
    // the production spawner is what starts it.
    #[test]
    fn the_settings_writer_thread_is_named_nostalgia_settings_writer() {
        let store = RecordingStore::default();
        let writer = BackgroundWriter::new(store.clone());
        writer.save(&with_volume(0.5));
        drop(writer);

        assert_eq!(
            store.threads(),
            vec!["nostalgia-settings-writer".to_string()]
        );
    }

    #[test]
    fn a_refused_writer_thread_falls_back_to_saving_on_the_caller() {
        let store = RecordingStore::default();
        let writer = BackgroundWriter::with_spawn(store.clone(), |_work| {
            Err(std::io::Error::other("the OS refused another thread"))
        });
        let settings = with_volume(0.75);
        writer.save(&settings);
        drop(writer);

        assert_eq!(store.snapshots(), vec![settings]);
    }

    // The worker can die rather than merely fail to start: a store whose save
    // panics takes the thread down with it. Queuing later snapshots to a thread
    // that will never read them loses every setting changed after that, with
    // nothing printed, so the writer must keep saving them itself. Asserted
    // after the drop, whichever path wrote them: the follow-up save either
    // writes on this thread or leaves the snapshot for `Drop` to flush, and
    // before the fix neither happened.
    #[test]
    fn a_worker_that_panics_in_a_save_still_saves_later_changes() {
        let store = FirstSavePanics::default();
        let writer = BackgroundWriter::new(store.clone());
        writer.save(&with_volume(0.5));
        store.wait_for_the_worker_to_die();

        let later = with_volume(0.9);
        writer.save(&later);
        drop(writer);

        assert_eq!(
            store.snapshots(),
            vec![later],
            "a save after the worker died must still reach the store"
        );
    }

    // The same fault with the pending snapshot left in the mailbox at shutdown:
    // the worker is gone, so nothing drains it and the application would exit
    // on a silently unwritten change.
    #[test]
    fn dropping_the_writer_flushes_a_snapshot_a_dead_worker_left_behind() {
        let store = FirstSavePanics::default();
        let writer = BackgroundWriter::new(store.clone());
        let settings = with_volume(0.4);
        writer.save(&settings);
        store.wait_for_the_worker_to_die();
        drop(writer);

        assert_eq!(
            store.snapshots(),
            Vec::new(),
            "the snapshot that panicked the worker is not retried"
        );

        let store = FirstSavePanics::default();
        let writer = BackgroundWriter::new(store.clone());
        writer.save(&with_volume(0.5));
        store.wait_for_the_worker_to_die();
        // A snapshot taken after the worker is gone is written, not queued to
        // the dead thread.
        let later = with_volume(0.6);
        writer.save(&later);
        drop(writer);

        assert_eq!(
            store.snapshots(),
            vec![later],
            "the snapshot a dead worker left behind reaches the store on the drop"
        );
    }

    // The fault this pins: a snapshot queued while the worker was dying stays
    // in the mailbox after it dies, and a later save writes a newer one on this
    // thread. Dropping the writer must not then flush the older queued snapshot
    // over the newer value it already wrote. The spawner wraps the worker's work
    // in a guard the panicking save unwinds through, so the test can wait for
    // the thread to be gone before the later save — which is what makes the
    // older snapshot's presence in the mailbox deterministic.
    #[test]
    fn a_newer_save_is_not_overwritten_by_an_older_one_a_dead_worker_queued() {
        let finished = Arc::new(AtomicBool::new(false));
        let guard_flag = Arc::clone(&finished);
        let store = FirstSavePanics::default();
        let writer = BackgroundWriter::with_spawn(store.clone(), move |work| {
            let wrapped: Box<dyn FnOnce() + Send> = Box::new(move || {
                struct Flag(Arc<AtomicBool>);
                impl Drop for Flag {
                    fn drop(&mut self) {
                        self.0.store(true, Ordering::SeqCst);
                    }
                }
                let _flag = Flag(guard_flag);
                work();
            });
            std::thread::Builder::new()
                .name("nostalgia-settings-writer-test".to_string())
                .spawn(wrapped)
        });

        // The worker takes this snapshot and blocks inside the store's save.
        writer.save(&with_volume(0.1));
        store.wait_until_inside_a_save();
        // This one can only wait in the mailbox — the worker is busy.
        writer.save(&with_volume(0.2));
        store.release_the_worker();

        let deadline = Instant::now() + Duration::from_secs(5);
        while !finished.load(Ordering::SeqCst) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(
            finished.load(Ordering::SeqCst),
            "the panicking save must end the worker thread"
        );

        let newest = with_volume(0.3);
        writer.save(&newest);
        drop(writer);

        assert_eq!(
            store.snapshots(),
            vec![newest],
            "the newer snapshot must be the only one written after the worker died"
        );
    }

    #[test]
    fn the_writer_death_report_names_the_fallback() {
        let report = writer_death_report();
        assert!(
            report.contains("settings writer thread"),
            "the report names the thread that is gone: {report}"
        );
        assert!(
            report.contains("calling thread"),
            "the report says where the write happens now: {report}"
        );
    }
}
