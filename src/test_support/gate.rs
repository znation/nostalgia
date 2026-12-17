//! The shared entered/release gate that holds one fake operation in flight.
//!
//! The crate's in-flight, timeout, and wedge bugs were confirmed by holding
//! an operation open — a Play download, a library read, a backend transition
//! — and watching the work queue up behind it. Each of those tests rebuilt
//! the same `entered`/`release` channel plumbing by hand. This submodule gives
//! the shape one home: [`Gate::paired`] hands the fake a handle and the test
//! the two ends it drives, so the next in-flight, timeout, or wedge bug builds
//! its fake on the helper instead of rebuilding channels.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// An entered/release gate that holds one fake operation in flight.
///
/// A gated operation calls [`Gate::enter`] when it starts — the test's paired
/// receiver observes the entry — and then blocks in [`Gate::wait`] until the
/// test releases it through the paired sender. Both methods ignore a
/// disconnected peer end: a test that stopped watching, or one that already
/// released, ends the fake's wait instead of panicking inside the fake.
///
/// The `release` receiver sits behind a mutex, as the ad-hoc gates it
/// generalizes held it: the wait blocks on the channel while holding the
/// lock, so a second gated call queues behind the first instead of racing
/// it, and the gate stays `Sync` for fakes the worker drives from another
/// thread.
#[derive(Clone)]
pub(crate) struct Gate {
    entered: Sender<()>,
    release: Arc<Mutex<Receiver<()>>>,
}

impl Gate {
    /// Builds a gate and hands the test its two ends: the receiver that
    /// observes the gated operation's entry and the sender that releases it.
    pub(crate) fn paired() -> (Self, Receiver<()>, Sender<()>) {
        let (entered, entered_watch) = mpsc::channel();
        let (release_drive, release_wait) = mpsc::channel();
        (
            Self {
                entered,
                release: Arc::new(Mutex::new(release_wait)),
            },
            entered_watch,
            release_drive,
        )
    }

    /// Signals that the gated operation has entered; the test observes it on
    /// the paired receiver.
    pub(crate) fn enter(&self) {
        let _ = self.entered.send(());
    }

    /// Blocks until the test releases the gated operation.
    pub(crate) fn wait(&self) {
        let _ = self.release.lock().unwrap().recv();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    // A gated operation signals its entry, stays blocked while the test holds
    // the release, and the release unblocks it.
    #[test]
    fn a_gated_operation_signals_entry_and_stays_blocked_until_released() {
        let (gate, entered, release) = Gate::paired();
        let finished = Arc::new(Mutex::new(false));
        let worker = {
            let finished = Arc::clone(&finished);
            std::thread::spawn(move || {
                gate.enter();
                gate.wait();
                *finished.lock().unwrap() = true;
            })
        };
        entered
            .recv_timeout(Duration::from_secs(5))
            .expect("the gated operation must signal its entry");
        std::thread::sleep(Duration::from_millis(50));
        assert!(
            !*finished.lock().unwrap(),
            "the operation returned before the test released it"
        );
        release.send(()).unwrap();
        worker.join().unwrap();
        assert!(
            *finished.lock().unwrap(),
            "the test's release must unblock the operation"
        );
    }

    // A second gated call behind the same lock cannot enter while the first
    // is still held: its entry signal arrives only after the first release
    // lets it take the lock, which is how the transport-lock and worker tests
    // prove their operations serialize.
    #[test]
    fn a_second_gated_call_waits_for_the_first_release() {
        let (gate, entered, release) = Gate::paired();
        let lock = Arc::new(Mutex::new(()));

        let first = {
            let (gate, lock) = (gate.clone(), Arc::clone(&lock));
            std::thread::spawn(move || {
                let _hold = lock.lock().unwrap();
                gate.enter();
                gate.wait();
            })
        };
        entered
            .recv_timeout(Duration::from_secs(5))
            .expect("the first gated call must signal its entry");

        let second = {
            let (gate, lock) = (gate.clone(), Arc::clone(&lock));
            std::thread::spawn(move || {
                let _hold = lock.lock().unwrap();
                gate.enter();
                gate.wait();
            })
        };
        // The second call is stuck behind the lock the first one holds, so
        // within this window it must not have signalled its own entry.
        std::thread::sleep(Duration::from_millis(50));
        assert!(
            entered.try_recv().is_err(),
            "a second gated call entered while the first was still held"
        );

        release.send(()).unwrap();
        first.join().unwrap();
        // The second call now holds the lock and waits on the gate; the
        // release it needs was already sent, so dropping the sender ends its
        // wait through the disconnected channel.
        drop(release);
        second.join().unwrap();
    }
}
