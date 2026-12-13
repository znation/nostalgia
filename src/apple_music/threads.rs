//! Background-thread seams for sign-in and blocking REST work.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use super::{AppleMusicError, AppleMusicService, ReportChannel};
use crate::music_kit_auth::{MusicKitSession, authorize, open_in_browser};

/// The name the startup sign-in thread gets, so a panic in the blocking
/// sign-in is attributed to `nostalgia-signin` rather than `<unnamed>`.
///
/// The name is the guarantee, not this constant: the test that pins the
/// thread's name asserts the literal `nostalgia-signin`, so renaming the
/// constant fails that test instead of silently renaming the thread and
/// leaving the name the docs promise out of date.
pub(super) const SIGN_IN_THREAD_NAME: &str = "nostalgia-signin";

/// The sign-in worker's identity: [`SIGN_IN_THREAD_NAME`] and the operation
/// its thread-creation failure names.
pub(super) const SIGN_IN_THREAD: AppleMusicThread = AppleMusicThread {
    name: SIGN_IN_THREAD_NAME,
    operation: "sign-in thread",
};

/// A named Apple Music worker's identity: the name the OS reports for it and
/// the operation its thread-creation failure names.
///
/// The two travel together so a caller cannot pair one worker's name with the
/// other's wording; the test that pins the literal name a caller gives its
/// thread therefore also pins the operation its failure line names.
pub(super) struct AppleMusicThread {
    name: &'static str,
    operation: &'static str,
}

impl AppleMusicThread {
    /// The line a refused thread reports, naming the operation so the operator
    /// can tell a refused sign-in thread from a refused library request.
    pub(super) fn spawn_failure(self, error: &std::io::Error) -> AppleMusicError {
        AppleMusicError::new(format!("spawning the {} failed: {error}", self.operation))
    }
}

/// Starts `work` on `thread`'s name, giving a thread-creation failure that
/// thread's operation-specific context.
fn spawn_apple_music_thread(
    thread: AppleMusicThread,
    work: Box<dyn FnOnce() + Send>,
) -> Result<(), AppleMusicError> {
    crate::threads::spawn_named(thread.name, work).map_err(|error| thread.spawn_failure(&error))
}

/// Starts the blocking sign-in for `developer_token` on `service` in the
/// background, logging a thread-creation failure rather than aborting the
/// player.
///
/// `std::thread::spawn` panics when the OS refuses a thread; a background
/// sign-in is not worth crashing the player for, so [`spawn_sign_in_thread`]
/// uses the fallible `Builder::spawn` and this reports the refusal and returns.
/// The player then keeps the sample library, as it does when no token is set.
pub(super) fn start_sign_in(service: AppleMusicService, developer_token: String) {
    let _ = start_sign_in_with(service, developer_token, spawn_sign_in_thread);
}

/// [`start_sign_in`] with an injectable spawner, so a test can drive the
/// thread-creation-failure branch without making the OS refuse a thread. The
/// service's reporter — the same one the production default routes through —
/// carries the failure line, so a test records what a direct `eprintln!` would
/// only leave on stderr. A refused spawn also retains the developer token, so
/// the Preferences panel's `Sign in` row can retry the flow. The work is boxed
/// because the seam carries a `FnOnce` value rather than a generic type the
/// caller and the test stub would share.
pub(super) fn start_sign_in_with(
    service: AppleMusicService,
    developer_token: String,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> Result<(), AppleMusicError>,
) -> Result<(), AppleMusicError> {
    // A clone holds the reporter outside the closure, which takes the service;
    // the token is cloned so a refused spawn can retain it for a Preferences
    // `Sign in` retry, like a failed flow does.
    let reported = service.clone();
    let retained = developer_token.clone();
    let result = spawn(Box::new(move || {
        service.sign_in(&developer_token, &browser_sign_in);
    }));
    if let Err(error) = &result {
        reported.retain_developer_token(&retained);
        reported.report(
            ReportChannel::Stderr,
            format!(
                "Apple Music sign-in could not start: {error}; \
                 the sample library stays in use"
            ),
        );
    }
    result
}

/// [`start_sign_in`]'s production spawner: the named [`SIGN_IN_THREAD_NAME`]
/// thread, started through [`crate::threads::spawn_named`]. Maps a
/// thread-creation failure to an [`AppleMusicError`] naming the cause.
pub(super) fn spawn_sign_in_thread(work: Box<dyn FnOnce() + Send>) -> Result<(), AppleMusicError> {
    spawn_apple_music_thread(SIGN_IN_THREAD, work)
}

/// Runs blocking sign-in work on the named sign-in thread and awaits its
/// result — [`off_thread`] with [`spawn_sign_in_thread`]'s thread name and
/// sign-in wording, for the re-authentication flow: opening the browser and
/// waiting for the loopback callback blocks like a REST query, so it cannot
/// run on iced's executor, and a thread the OS refuses (or one that panics
/// mid-flow) must surface as an error rather than hang the await or abort the
/// player.
pub(super) async fn sign_in_on_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppleMusicError> + Send + 'static,
) -> Result<T, AppleMusicError> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    spawn_sign_in_thread(Box::new(move || {
        let _ = sender.send(work());
    }))?;
    receiver
        .await
        .map_err(|_| AppleMusicError::new("the sign-in thread ended without a result"))?
}

/// Classifies the `APPLE_MUSIC_DEVELOPER_TOKEN` read: the token to sign in
/// with, or the reason startup sign-in is skipped.
///
/// `std::env::var` collapses three distinct situations into values a single
/// blank check cannot tell apart: the variable is absent (`Err(NotPresent)`),
/// it is present but not valid UTF-8 (`Err(NotUnicode)`), or it is present and
/// blank (`Ok` of only whitespace). The startup line should name the case that
/// applies, so a user who exported a blank token is not told the variable is
/// unset. A present, non-blank value is returned untouched — [`authorize`]
/// trims it — so a token read from a file with a trailing newline still signs
/// in. Pure and injectable so the three skip cases are testable without
/// mutating the process environment, which is global.
pub(super) fn startup_token(
    token: Result<String, std::env::VarError>,
) -> Result<String, &'static str> {
    match token {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        Ok(_) => Err("APPLE_MUSIC_DEVELOPER_TOKEN is set but blank"),
        Err(std::env::VarError::NotPresent) => Err("APPLE_MUSIC_DEVELOPER_TOKEN is not set"),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err("APPLE_MUSIC_DEVELOPER_TOKEN is not valid UTF-8")
        }
    }
}

/// The production sign-in flow: opens the system browser and waits for the
/// loopback callback. Single-sourced so [`AppleMusicService::authenticate`]
/// and [`crate::apple_music::init_service`] run the same flow.
pub(super) fn browser_sign_in(developer_token: &str) -> Result<MusicKitSession, AppleMusicError> {
    authorize(developer_token, &open_in_browser)
}

/// The name [`off_thread`] gives the thread it runs blocking library work on.
///
/// Naming the thread (like the audio worker's `nostalgia-audio`) means a panic
/// there is attributed to `nostalgia-rest` in its message rather than to
/// `<unnamed>`, so a crashed request is traceable to this seam.
///
/// The name is the guarantee, not this constant: the test that pins the
/// thread's name asserts the literal `nostalgia-rest`, so renaming the
/// constant fails that test instead of silently renaming the thread and
/// leaving the name the docs promise out of date.
pub(super) const REST_THREAD_NAME: &str = "nostalgia-rest";

/// The REST worker's identity: [`REST_THREAD_NAME`] and the operation its
/// thread-creation failure names.
pub(super) const REST_THREAD: AppleMusicThread = AppleMusicThread {
    name: REST_THREAD_NAME,
    operation: "library request thread",
};

/// The most library-request helper threads that may still be running at once.
///
/// A request's shared-agent timeout bounds a server that accepts a connection
/// and then stalls, but it cannot interrupt a blocking resolver call that
/// never returns (the artwork fetches document the same limit). A query whose
/// future the UI replaced keeps its detached thread running too, so repeated
/// browses against a wedged resolver would otherwise leave one abandoned
/// `nostalgia-rest` thread per request for the life of the process. Past this
/// many live requests a new one is refused at once with a named error instead
/// of starting another helper; a slot frees when one returns, panics, or its
/// spawn fails. The bound is well above
/// [`browse::RESOLVE_CONCURRENCY`](super::browse::RESOLVE_CONCURRENCY), which
/// one saved-list resolve keeps in flight, so normal browsing never draws near
/// it.
const MAX_IN_FLIGHT_REST_REQUESTS: usize = 64;

/// The process-wide count of library-request helpers still inside their work.
static IN_FLIGHT_REST_REQUESTS: OnceLock<Arc<AtomicUsize>> = OnceLock::new();

fn in_flight_rest_requests() -> Arc<AtomicUsize> {
    Arc::clone(IN_FLIGHT_REST_REQUESTS.get_or_init(|| Arc::new(AtomicUsize::new(0))))
}

/// Frees a library request's slot when its helper returns, panics, or is
/// dropped after the spawn fails.
struct InFlightRestRequest(Arc<AtomicUsize>);

impl Drop for InFlightRestRequest {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Runs `work` on a `std::thread` and awaits its result, so a blocking HTTP
/// call never stalls iced's executor.
///
/// The browse queries call this when a session is stored: the REST client is
/// synchronous, and iced's executor has no tokio runtime for
/// `tokio::task::spawn_blocking`, so the work moves to an ordinary thread and
/// reports back through a `tokio::sync::oneshot`. A sender dropped without a
/// value — the thread panicked — becomes an [`AppleMusicError`] rather than
/// hanging the await. The thread is named [`REST_THREAD_NAME`], and a
/// thread-creation failure is reported as an [`AppleMusicError`] naming the
/// cause instead of letting `std::thread::spawn`'s panic abort the player.
/// At most [`MAX_IN_FLIGHT_REST_REQUESTS`] requests may be alive at once; a
/// request past that cap is refused at once with an [`AppleMusicError`] naming
/// the cap, so a wedged resolver cannot accumulate abandoned helper threads.
pub(super) async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppleMusicError> + Send + 'static,
) -> Result<T, AppleMusicError> {
    off_thread_with(work, spawn_rest_thread).await
}

/// Spawns `work` on the named REST thread, started through
/// [`crate::threads::spawn_named`], mapping a thread-creation failure to an
/// [`AppleMusicError`] naming the cause.
fn spawn_rest_thread(work: Box<dyn FnOnce() + Send>) -> Result<(), AppleMusicError> {
    spawn_apple_music_thread(REST_THREAD, work)
}

/// [`off_thread`] with an injectable spawner, so a test can drive the
/// thread-creation-failure branch without making the OS refuse a thread. The
/// work is boxed because the seam carries a `FnOnce` value rather than a
/// generic type the caller and the test stub would have to share.
pub(super) async fn off_thread_with<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppleMusicError> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> Result<(), AppleMusicError>,
) -> Result<T, AppleMusicError> {
    off_thread_with_cap(
        work,
        MAX_IN_FLIGHT_REST_REQUESTS,
        in_flight_rest_requests(),
        spawn,
    )
    .await
}

/// [`off_thread_with`] with its cap and live-request counter injected, so a
/// test can prove a stalled request spends a slot, the next request is refused
/// without waiting out the cap, and a refused spawn or a panicking request
/// frees the slot it took.
pub(super) async fn off_thread_with_cap<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppleMusicError> + Send + 'static,
    cap: usize,
    in_flight: Arc<AtomicUsize>,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> Result<(), AppleMusicError>,
) -> Result<T, AppleMusicError> {
    if in_flight.fetch_add(1, Ordering::SeqCst) >= cap {
        in_flight.fetch_sub(1, Ordering::SeqCst);
        return Err(AppleMusicError::new(format!(
            "all {cap} library requests are still in flight; refusing another until one finishes"
        )));
    }
    let slot = InFlightRestRequest(in_flight);
    let (sender, receiver) = tokio::sync::oneshot::channel();
    spawn(Box::new(move || {
        let _slot = slot;
        let _ = sender.send(work());
    }))?;
    receiver
        .await
        .map_err(|_| AppleMusicError::new("the library request thread ended without a result"))?
}
