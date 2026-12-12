//! The crate-wide named-thread spawner.
//!
//! Every background worker the player starts goes through [`spawn_named`] or
//! [`spawn_named_joined`], so each gets a name for panic attribution and each
//! takes the fallible [`std::thread::Builder`] form rather than
//! [`std::thread::spawn`], which panics when the OS refuses a thread. A caller
//! that must wait for its worker (the settings writer) uses the joined form;
//! every other caller detaches. A caller whose wait must be bounded at
//! shutdown polls the handle through [`finishes_within`], since a
//! [`std::thread::JoinHandle`] has no timed join.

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
