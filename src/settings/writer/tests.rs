//! Tests for the background settings writer in [`super`]: the one-slot mailbox, the worker
//! loop, the fallback to the calling thread, and the drop flush.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::{
    BackgroundWriter, SettingsWriter, writer_close_timeout_report, writer_death_report,
    writer_spawn_failure_report,
};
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

// A save can wedge in the worker (an fsync on a hung network mount, or the
// cross-process settings lock), and `Drop` used to join that worker with no
// bound, so closing the player never returned. The drop must give up at its
// bound, report the possible loss, and let shutdown proceed; the still-running
// worker finishes its atomic write on its own after the gate opens.
#[test]
fn a_wedged_save_does_not_hold_up_shutdown() {
    let gate = Gate::default();
    let store = RecordingStore {
        gate: Some(gate.clone()),
        ..RecordingStore::default()
    };
    let mut writer = BackgroundWriter::new(store.clone());
    // The production deadline (5s) would make this test slow; the bound's
    // behavior is the same at any value.
    writer.close_wait = Duration::from_millis(100);
    writer.save(&with_volume(0.1));
    gate.wait_until_entered();
    // A newer snapshot is queued behind the wedged one, so a drop that waited
    // would have something to wait for.
    writer.save(&with_volume(0.2));

    let (done_sender, done_receiver) = std::sync::mpsc::channel();
    let dropper = std::thread::spawn(move || {
        drop(writer);
        done_sender.send(()).expect("the test receiver is open");
    });

    let returned = done_receiver.recv_timeout(Duration::from_secs(2)).is_ok();
    // Release the worker either way, so the pre-fix failure still ends with
    // the test thread joined rather than a leaking worker.
    gate.release();
    dropper.join().expect("the dropping thread finishes");

    assert!(
        returned,
        "dropping the writer must not wait forever on a wedged save"
    );
}

#[test]
fn the_writer_close_timeout_report_names_the_wait_and_the_possible_loss() {
    let report = writer_close_timeout_report(Duration::from_secs(5));
    assert!(
        report.contains("still saving"),
        "the report names the wedged save: {report}"
    );
    assert!(
        report.contains("5s"),
        "the report names the bound it gave up at: {report}"
    );
    assert!(
        report.contains("may not have been written"),
        "the report names the possible loss: {report}"
    );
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
// nothing printed, so the writer must keep saving them itself. The save
// after the death writes on this thread, before any drop, and the drop does
// not write it a second time; before the fix neither happened.
#[test]
fn a_worker_that_panics_in_a_save_still_saves_later_changes() {
    let store = FirstSavePanics::default();
    let writer = BackgroundWriter::new(store.clone());
    writer.save(&with_volume(0.5));
    store.wait_for_the_worker_to_die();
    let deadline = Instant::now() + Duration::from_secs(5);
    while writer.worker_running() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        !writer.worker_running(),
        "the panicking save must end the worker thread"
    );

    let later = with_volume(0.9);
    writer.save(&later);
    assert_eq!(
        store.snapshots(),
        vec![later.clone()],
        "a save after the worker died must write on the calling thread, not wait for the drop"
    );
    drop(writer);
    assert_eq!(
        store.snapshots(),
        vec![later],
        "the calling-thread save must not be written again by the drop"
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
    // The worker takes this snapshot and blocks inside the store's save.
    writer.save(&with_volume(0.5));
    store.wait_until_inside_a_save();
    // This one can only wait in the mailbox; the worker panics before
    // reading it.
    let later = with_volume(0.6);
    writer.save(&later);
    store.release_the_worker();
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
    assert_eq!(
        store.snapshots(),
        vec![newest.clone()],
        "the newer snapshot is written on this thread, not queued"
    );
    drop(writer);

    assert_eq!(
        store.snapshots(),
        vec![newest],
        "the newer snapshot must be the only one written after the worker died"
    );
}

#[test]
fn the_writer_spawn_failure_report_names_the_cause_and_fallback() {
    let report = writer_spawn_failure_report(&std::io::Error::other("thread limit reached"));
    assert!(
        report.contains("thread limit reached"),
        "the report names the OS cause: {report}"
    );
    assert!(
        report.contains("calling thread"),
        "the report says where the write happens now: {report}"
    );
    assert!(
        report.contains("block the UI"),
        "the report names the consequence of saving synchronously: {report}"
    );
}

#[test]
fn the_writer_death_report_names_the_fallback() {
    assert_eq!(
        writer_death_report(),
        "nostalgia: the settings writer thread is gone; saving settings on the calling thread instead"
    );
}
