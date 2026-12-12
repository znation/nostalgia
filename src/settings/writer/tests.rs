//! Tests for the background settings writer in [`super`]: the one-slot mailbox, the worker
//! loop, the fallback to the calling thread, and the drop flush.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::{
    BackgroundWriter, CoalesceWindow, SettingsWriter, writer_close_timeout_report,
    writer_death_report, writer_flush_timeout_report, writer_save_panic_report,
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
    threads: Arc<Mutex<Vec<String>>>,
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

    /// The name of the thread each save after the panic ran on, in save order.
    fn threads(&self) -> Vec<String> {
        self.threads.lock().expect("the panic store mutex").clone()
    }

    /// Waits until the worker is inside its first save, then lets it reach
    /// the panic and waits until it has panicked.
    fn wait_for_the_first_save_to_panic(&self) {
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
            self.threads.lock().expect("the panic store mutex").push(
                std::thread::current()
                    .name()
                    .unwrap_or_default()
                    .to_string(),
            );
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
    let writer = BackgroundWriter::with_spawn(store.clone(), CoalesceWindow::default(), |_work| {
        Err(std::io::Error::other("the OS refused another thread"))
    });
    let settings = with_volume(0.75);
    writer.save(&settings);
    drop(writer);

    assert_eq!(store.snapshots(), vec![settings]);
}

// A save whose store panics used to unwind the worker, and every later
// snapshot then fell back to a synchronous write on the update thread. The
// panic is contained to its snapshot instead: the worker survives and writes
// the later snapshot, so a settings change cannot block the UI on a wedged
// filesystem or the cross-process lock. The panicking snapshot is not retried.
#[test]
fn a_panicking_save_does_not_kill_the_settings_writer() {
    let store = FirstSavePanics::default();
    let writer = BackgroundWriter::new(store.clone());
    writer.save(&with_volume(0.5));
    store.wait_for_the_first_save_to_panic();
    assert!(
        writer.worker_running(),
        "a contained panic must leave the settings writer running"
    );

    let later = with_volume(0.9);
    writer.save(&later);
    drop(writer);

    assert_eq!(
        store.snapshots(),
        vec![later.clone()],
        "the snapshot after the panic must still reach the store"
    );
    assert_eq!(
        store.threads(),
        vec!["nostalgia-settings-writer".to_string()],
        "the surviving worker must write it, not the update thread"
    );
}

// A snapshot queued behind a panicking save is still in the mailbox when the
// panic is contained, so the same worker writes it next. Dropping the writer
// must not retry the snapshot whose save panicked, and must not lose the one
// that was queued behind it.
#[test]
fn a_snapshot_queued_behind_a_panicking_save_is_still_written() {
    let store = FirstSavePanics::default();
    let writer = BackgroundWriter::new(store.clone());
    let settings = with_volume(0.4);
    writer.save(&settings);
    store.wait_for_the_first_save_to_panic();
    drop(writer);

    assert_eq!(
        store.snapshots(),
        Vec::new(),
        "the snapshot whose save panicked is not retried"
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
        "the snapshot queued behind the panic still reaches the store"
    );
}

// A panic contained to one save must not let an older queued snapshot
// overwrite a newer one later. The worker writes the queued snapshot, then the
// newest save, in that order, on its own thread.
#[test]
fn the_newest_save_still_wins_after_a_contained_panic() {
    let store = FirstSavePanics::default();
    let writer = BackgroundWriter::new(store.clone());
    // The worker takes this snapshot and blocks inside the store's save.
    writer.save(&with_volume(0.1));
    store.wait_until_inside_a_save();
    // This one can only wait in the mailbox: the worker is busy.
    let queued = with_volume(0.2);
    writer.save(&queued);
    store.release_the_worker();

    let deadline = Instant::now() + Duration::from_secs(5);
    while store.snapshots().is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        store.snapshots(),
        vec![queued.clone()],
        "the snapshot queued behind the panic must be written by the worker"
    );

    let newest = with_volume(0.3);
    writer.save(&newest);
    drop(writer);

    assert_eq!(
        store.snapshots(),
        vec![queued, newest],
        "the newest save must be written last, not overwritten by the queued one"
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
fn the_writer_save_panic_report_names_the_loss_and_continuation() {
    let report = writer_save_panic_report();
    assert!(
        report.contains("panic"),
        "the report names the contained panic: {report}"
    );
    assert!(
        report.contains("may not have been written"),
        "the report names the possible loss: {report}"
    );
    assert!(
        report.contains("continues"),
        "the report says the writer keeps running: {report}"
    );
}

#[test]
fn the_writer_death_report_names_the_fallback() {
    assert_eq!(
        writer_death_report(),
        "nostalgia: the settings writer thread is gone; saving settings on the calling thread instead"
    );
}

// A drag's changes arrive faster than the file can be rewritten, so the
// worker waits for the burst to settle. With the settling window long enough
// that it cannot end during the test, the queued snapshot must stay unwritten
// until the writer is dropped, which then flushes only the newest one.
#[test]
fn a_settling_burst_stays_queued_until_the_window_ends() {
    let store = RecordingStore::default();
    let writer = BackgroundWriter::with_spawn(
        store.clone(),
        CoalesceWindow {
            quiet: Duration::from_secs(5),
            longest: Duration::from_secs(10),
        },
        |work| crate::threads::spawn_named_joined(super::WRITER_THREAD_NAME, work),
    );
    let mut last = with_volume(0.0);
    for step in 1..=20 {
        last = with_volume(step as f32 / 20.0);
        writer.save(&last);
    }
    // Give a wrongly immediate worker time to reach the store.
    std::thread::sleep(Duration::from_millis(100));
    assert!(
        store.snapshots().is_empty(),
        "a settled burst must not write before its window ends"
    );

    drop(writer);

    assert_eq!(
        store.snapshots(),
        vec![last],
        "the burst must reach the store as one write of its newest snapshot"
    );
}

// The settling window must not hold a lone change until shutdown: the worker
// writes it once the production quiet window passes, without the writer being
// dropped.
#[test]
fn a_lone_save_is_written_without_dropping_the_writer() {
    let store = RecordingStore::default();
    let writer = BackgroundWriter::new(store.clone());
    let settings = with_volume(0.4);
    writer.save(&settings);

    let deadline = Instant::now() + Duration::from_secs(5);
    while store.snapshots().is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }

    assert_eq!(store.snapshots(), vec![settings]);
    drop(writer);
}

// A continuous stream of changes — a long drag or key repeat — never leaves the
// quiet window, so the longest bound must still write periodically. Without it
// the writer would hold every snapshot until the gesture ended, and a crash
// during the gesture would lose all of them.
#[test]
fn a_continuous_stream_of_saves_still_writes_periodically() {
    let store = RecordingStore::default();
    let writer = BackgroundWriter::with_spawn(
        store.clone(),
        CoalesceWindow {
            quiet: Duration::from_millis(50),
            longest: Duration::from_millis(100),
        },
        |work| crate::threads::spawn_named_joined(super::WRITER_THREAD_NAME, work),
    );

    let stop = AtomicBool::new(false);
    let deadline = Instant::now() + Duration::from_secs(5);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut step = 0_u32;
            while !stop.load(Ordering::SeqCst) {
                writer.save(&with_volume((step % 100) as f32 / 100.0));
                step += 1;
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        while store.snapshots().len() < 2 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        stop.store(true, Ordering::SeqCst);
    });

    assert!(
        store.snapshots().len() >= 2,
        "a continuous stream must still write periodically, not only at shutdown"
    );
    drop(writer);
}

// Without a flush, a save sits in the mailbox until the coalescing window
// ends (up to 500 ms in production). The sign-out flow asks for its token
// removal to reach the file before the update returns, so the flush must end
// that wait and confirm the write instead of returning while it is pending.
#[test]
fn a_flush_writes_the_pending_snapshot_before_the_coalesce_window_ends() {
    let store = RecordingStore::default();
    let writer = BackgroundWriter::with_spawn(
        store.clone(),
        CoalesceWindow {
            quiet: Duration::from_secs(30),
            longest: Duration::from_secs(30),
        },
        |work| crate::threads::spawn_named_joined("nostalgia-settings-writer", work),
    );
    let settings = with_volume(0.8);
    writer.save(&settings);
    assert!(
        store.snapshots().is_empty(),
        "the write must still be inside a 30s coalescing window"
    );

    assert!(
        writer.flush(),
        "a flush must confirm that the pending snapshot reached the store"
    );
    assert_eq!(store.snapshots(), vec![settings]);
}

// A save can wedge in the worker (an fsync on a hung network mount). A flush
// must not wait forever for it, and must not report durability it could not
// confirm: it returns `false` at its bound, leaving the caller's latch unset.
#[test]
fn a_flush_past_a_wedged_save_returns_false_at_its_bound() {
    let gate = Gate::default();
    let store = RecordingStore {
        gate: Some(gate.clone()),
        ..RecordingStore::default()
    };
    let mut writer = BackgroundWriter::new(store.clone());
    writer.flush_wait = Duration::from_millis(100);
    writer.save(&with_volume(0.1));
    gate.wait_until_entered();

    let started = Instant::now();
    let flushed = writer.flush();
    let elapsed = started.elapsed();
    // Release the worker either way, so the test does not leave it blocked.
    gate.release();

    assert!(!flushed, "a flush must not claim a wedged save is durable");
    assert!(
        elapsed >= Duration::from_millis(100),
        "the flush must actually wait out its bound, took {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the flush must return at its bound rather than waiting out the save, took {elapsed:?}"
    );
}

// The report for a flush that gave up names the wait and the possible loss, so
// a save that asked for durability is diagnosable instead of silently assumed
// written.
#[test]
fn the_writer_flush_timeout_report_names_the_wait_and_the_possible_loss() {
    let report = writer_flush_timeout_report(Duration::from_secs(5));
    assert!(
        report.contains("5s"),
        "the report names the bound: {report}"
    );
    assert!(
        report.contains("may not have been written"),
        "the report names the possible loss: {report}"
    );
}
