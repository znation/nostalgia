//! The crate-wide named-thread spawner.
//!
//! Every background worker the player starts goes through [`spawn_named`] or
//! [`spawn_named_joined`], so each gets a name for panic attribution and each
//! takes the fallible [`std::thread::Builder`] form rather than
//! [`std::thread::spawn`], which panics when the OS refuses a thread. A caller
//! that must wait for its worker (the settings writer) uses the joined form;
//! every other caller detaches. A caller whose wait must be bounded at
//! shutdown polls the handle through [`finishes_within`], since a
//! [`std::thread::JoinHandle`] has no timed join. A caller that abandons a
//! wedged worker at a deadline without cancelling it goes through
//! [`run_bounded`], which also caps how many abandoned helpers may pile up.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How often [`finishes_within`] checks the worker while it waits.
const FINISH_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Spawns `work` on a new detached thread named `name`.
///
/// Uses [`std::thread::Builder`]'s fallible `spawn`, so a refused thread is
/// returned as an [`std::io::Error`] instead of panicking the caller. The
/// handle is dropped because every caller starts a detached worker; `name` is
/// the `nostalgia-*` name a panic report attributes the thread to.
///
/// # Errors
///
/// Returns the [`std::io::Error`] from [`std::thread::Builder::spawn`] when the
/// OS cannot start the thread.
pub fn spawn_named(name: &str, work: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
    spawn_named_joined(name, work).map(|_handle| ())
}

/// [`spawn_named`] for a worker whose caller must wait for it to finish, such
/// as the settings writer, which flushes its last snapshot when it is joined.
/// The returned handle detaches the thread if it is dropped without a
/// [`std::thread::JoinHandle::join`].
///
/// # Errors
///
/// Returns the [`std::io::Error`] from [`std::thread::Builder::spawn`] when the
/// OS cannot start the thread.
pub fn spawn_named_joined(
    name: &str,
    work: impl FnOnce() + Send + 'static,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name(name.to_string())
        .spawn(work)
}

/// Whether `worker` has ended within `wait`, polled because a `JoinHandle`
/// cannot be joined with a deadline. A finished worker is joined by the
/// caller, so this only reports the end; a panic still surfaces from the
/// later `join`.
pub(crate) fn finishes_within(worker: &JoinHandle<()>, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    while !worker.is_finished() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(FINISH_POLL_INTERVAL);
    }
    true
}

/// Why [`run_bounded`] returned no value: the helper never ran, never
/// finished, or never sent one.
#[derive(Debug)]
pub(crate) enum BoundedCallFailure {
    /// Every one of the `cap` slots was still held by an abandoned helper.
    AllStalled { cap: usize },
    /// The spawner could not start the helper thread.
    SpawnFailed(std::io::Error),
    /// The helper was still running at the deadline and was abandoned.
    TimedOut,
    /// The helper ended without sending a value.
    Disconnected,
}

/// Runs `work` on the helper thread `spawn` starts and waits at most `timeout`
/// for its value, abandoning the helper at the deadline.
///
/// A blocking platform or filesystem call cannot be cancelled, so a call that
/// misses the deadline keeps its helper thread (and the resource that call
/// holds) until it finally returns. `active` counts those helpers: once `cap`
/// of them are stalled, another call is refused before it spawns, rather than
/// adding a thread that may never end. The slot is taken before the spawn and
/// freed by a guard inside the helper, so a refused spawn, a panic, or a late
/// return all release it.
///
/// # Errors
///
/// Returns [`BoundedCallFailure::AllStalled`] with the cap when every slot is
/// taken, [`BoundedCallFailure::SpawnFailed`] when `spawn` refuses the thread,
/// [`BoundedCallFailure::TimedOut`] when the deadline passes, and
/// [`BoundedCallFailure::Disconnected`] when the helper ends without sending
/// its value. Each caller maps a failure to the wording its subsystem reports.
pub(crate) fn run_bounded<T: Send + 'static>(
    timeout: Duration,
    cap: usize,
    active: &'static AtomicUsize,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, BoundedCallFailure> {
    if active.fetch_add(1, Ordering::SeqCst) >= cap {
        active.fetch_sub(1, Ordering::SeqCst);
        return Err(BoundedCallFailure::AllStalled { cap });
    }
    let slot = StalledCallSlot(active);
    let (sender, receiver) = mpsc::channel();
    let work = Box::new(move || {
        let _slot = slot;
        let _ = sender.send(work());
    });
    if let Err(error) = spawn(work) {
        return Err(BoundedCallFailure::SpawnFailed(error));
    }
    match receiver.recv_timeout(timeout) {
        Ok(value) => Ok(value),
        Err(RecvTimeoutError::Timeout) => Err(BoundedCallFailure::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(BoundedCallFailure::Disconnected),
    }
}

/// Frees one stalled-call slot when its helper ends, whether the call returns
/// a value, fails, or unwinds. The spawn-failure path drops the closure before
/// any thread runs, and this guard with it.
struct StalledCallSlot(&'static AtomicUsize);

impl Drop for StalledCallSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use super::{finishes_within, spawn_named, spawn_named_joined};

    #[test]
    fn spawn_named_runs_the_work_on_a_thread_with_that_name() {
        let (sender, receiver) = mpsc::channel();
        spawn_named("nostalgia-named-thread-test", move || {
            let _ = sender.send(std::thread::current().name().map(str::to_string));
        })
        .expect("the test thread should start");

        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(5)).unwrap(),
            Some("nostalgia-named-thread-test".to_string())
        );
    }

    #[test]
    fn spawn_named_joined_returns_a_joinable_handle() {
        let handle = spawn_named_joined("nostalgia-joined-thread-test", || {})
            .expect("the test thread should start");

        handle.join().expect("the test thread should finish");
    }

    #[test]
    fn finishes_within_reports_a_blocked_worker_and_then_its_end() {
        let (release, blocked) = mpsc::channel();
        let handle = spawn_named_joined("nostalgia-bounded-wait-test", move || {
            let _ = blocked.recv();
        })
        .expect("the test thread should start");

        assert!(!finishes_within(&handle, Duration::from_millis(20)));
        release.send(()).expect("the worker should still wait");
        assert!(finishes_within(&handle, Duration::from_secs(5)));
        handle.join().expect("the test thread should finish");
    }
}
