//! The seam to the Apple Music API.
//!
//! This is the narrow integration point through which the rest of the app
//! reaches Apple Music: `AppleMusicService` answers a browse query from the
//! signed-in user's Apple Music library through the REST client when a session
//! is stored, and from the shared in-memory sample library
//! ([`crate::sample_library::sample_library`]) otherwise; it plays the
//! selected track's preview through an injected [`crate::audio::AudioOutput`],
//! committing the shared-state transition: `play_track` records the selected
//! track and marks it playing, `pause` pauses a playing preview and resumes a
//! paused one (or stops the track when no preview is loaded), `stop` stops the
//! audio and clears both the playing and paused flags, and `resume` resumes
//! (or restarts) the preview and marks it playing. The still-unimplemented stubs
//! (`next_track` and `previous_track`) stay so a real implementation has a
//! surface to land on. Inside, `browse` holds the queries (over `rest` or the
//! `sample` fallbacks), `playback` the transport transitions, output controls,
//! and play path, `validation` the id and preview-URL guards, `address` the
//! host-address classification behind them, `session` the `MusicKit` sign-in and
//! stored-session seam, and `threads` the background sign-in and REST seams.
//!
//! The service also holds the authenticated `MusicKit` session
//! ([`crate::music_kit_auth::MusicKitSession`]) obtained by [`init_service`]
//! from `APPLE_MUSIC_DEVELOPER_TOKEN`; [`AppleMusicService::authenticate`]
//! stores it and [`AppleMusicService::session`] hands it to the browse
//! queries, which route through the REST client while it is stored, and report
//! the sign-in failures, startup skips, and transport dead ends through an
//! injectable [`Reporter`] so a test can record what production only prints.
//! [`init_service`] returns the one service the app shares, so the session
//! stored at startup is the session the UI later reads. Because the startup
//! sign-in runs on a background thread, the first browse query can land before
//! the session exists and answer from the sample library;
//! [`AppleMusicService::wait_for_session`] resolves when a session is stored so
//! the UI can re-issue that query against the real library.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use tokio::sync::Mutex;

use crate::audio;
use crate::music_kit_auth::MusicKitSession;
use crate::settings::cache::BrowseCache;
use crate::settings::file_store::FileStore;
use crate::state::AppState;
use playback::TransportState;
use threads::{start_sign_in, startup_token};

pub use crate::music_error::{AppleMusicError, AppleMusicErrorKind};

/// Where in production a service report goes. Reporting kept two destinations
/// before the seam existed — `println!` for operator-visible progress and
/// `eprintln!` for failures — and the default reporter preserves both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReportChannel {
    /// Operator progress: `println!`.
    Stdout,
    /// Operator failure: `eprintln!`.
    Stderr,
}

/// The seam a service report (a sign-in failure, a startup skip, or a
/// transport dead end) is handed to at the point it is raised, so a failure
/// that once left no trace any check could read (`no-observability`) is now
/// test-visible. The production [`StdReporter`] writes to the operator's
/// stdout or stderr exactly like the direct calls it replaced; a test stub
/// records the lines instead.
pub(crate) trait Reporter: Send + Sync {
    /// Hands `line` to `channel`.
    fn report(&self, channel: ReportChannel, line: String);
}

/// The production [`Reporter`]: stdout or stderr, exactly like the
/// `println!`/`eprintln!` calls this seam replaced.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct StdReporter;

impl Reporter for StdReporter {
    fn report(&self, channel: ReportChannel, line: String) {
        match channel {
            ReportChannel::Stdout => println!("{line}"),
            ReportChannel::Stderr => eprintln!("{line}"),
        }
    }
}

/// The music-library service. It answers a browse query from the signed-in
/// user's Apple Music library through the REST client once
/// [`AppleMusicService::authenticate`] has stored a session, and from the
/// shared [`crate::sample_library::sample_library`] otherwise, so the UI and
/// its tests agree on the same stub data before sign-in. It plays audio
/// through the injected [`crate::audio::AudioOutput`], so the production
/// `rodio` backend can be swapped for a silent or recording fake.
#[derive(Clone)]
pub struct AppleMusicService {
    session: Arc<std::sync::Mutex<Option<MusicKitSession>>>,
    /// The developer token the last cleared session carried, so the
    /// Preferences panel's `Sign in again` row can reopen the browser flow
    /// after [`AppleMusicService::sign_out`] emptied the session. It is an
    /// in-memory copy only — never persisted and never logged — and
    /// [`AppleMusicService::sign_in_again_with`] prefers a stored session's
    /// token over it.
    retained_developer_token: Arc<std::sync::Mutex<Option<String>>>,
    /// Fires when [`AppleMusicService::authenticate_with`] stores a session.
    /// [`AppleMusicService::wait_for_session`] awaits it, so a session that
    /// lands after the UI's first browse fetch still triggers a re-fetch.
    session_ready: Arc<tokio::sync::Notify>,
    /// Counts stored-session replacements. A browse fetch captures this when
    /// it is issued, and its reply is applied only while the value is still
    /// current, so a reply read under the previous account cannot write its
    /// rows after a re-sign-in stored the next one.
    session_generation: Arc<AtomicU64>,
    rest: Arc<rest::RestLibrary>,
    state: Arc<Mutex<AppState>>,
    audio: Arc<dyn audio::AudioOutput>,
    /// The playback the audio backend currently holds, plus the most recent
    /// preview URL, so a transport transition can tell a paused player
    /// (`loaded`) from a discarded one and restart the latter. Guarded by its
    /// own async mutex: every transport method holds it across the read,
    /// the backend call, and the state write, so two concurrent transitions
    /// (a double-clicked Play/Pause) serialize instead of both reading the
    /// same flag.
    transport: Arc<tokio::sync::Mutex<TransportState>>,
    /// The reporter every failure-path line the service or its threads raise
    /// is handed to. The production [`StdReporter`] keeps the operator's
    /// stdout and stderr; a test stub records what it is given.
    reporter: Arc<dyn Reporter>,
}

/// Initializes the service, reseeding a session from the saved sign-in when
/// one is available and otherwise starting the `MusicKit` sign-in when a
/// developer token is available.
///
/// Builds the one [`AppleMusicService`] the app shares, reads
/// `APPLE_MUSIC_DEVELOPER_TOKEN`, and when it is set and non-blank:
///
/// - with a saved user token from a previous successful sign-in
///   (`saved_user_token`, read from the settings file by `main`), tries to reseed
///   a session through [`AppleMusicService::seed_session`] instead of launching
///   the browser flow. On success the sign-in is skipped — no thread, no loopback
///   server, no browser — the skip line says the saved sign-in was reused, and
///   because the seed lands before `init_ui` the boot fetch is the first
///   signed-in one with no sample-library flash. On `Err` (a blank, malformed,
///   or absent saved value) the flow falls back to the browser, leaving the
///   saved value alone for a later success to overwrite; and
/// - after the fallback, or when no saved token exists, starts a named
///   background thread that runs the blocking sign-in on a clone, so the UI
///   thread never blocks.
///
/// Returns the service so the caller hands that same instance to the UI: a
/// clone shares the session handle, so the session stored at startup is
/// visible through [`AppleMusicService::session`] on the UI's service. When
/// the variable is unset, blank, or not valid UTF-8, sign-in is skipped, the
/// saved token is left inert, and the sample library stays in use; the skip
/// line names which of those three cases applies (see [`startup_token`]). A
/// saved token the seed refuses (malformed; a blank settings line parses as
/// no saved token) is reported before the browser flow starts, so the launch
/// does not look like a first run (see [`saved_seed_refusal_line`]). A thread
/// the OS refuses to start is logged rather than aborting the player, which
/// then keeps the sample library (see [`start_sign_in`]).
///
/// The browser-flow branch also clears the offline browse cache beside the
/// settings file before it starts. That flow can end in a different account
/// than the cached rows came from, so a later fetch that fails must not serve
/// the previous account's library as the new one's. A reused saved sign-in
/// keeps the cache, because it names the same account the rows belong to. A
/// clear that misses its bound, cannot start its helper, or ends without
/// finishing is reported by the cache and this function skips the browser
/// flow, so a new account's session is never stored beside the old rows.
pub fn init_service(
    state: Arc<Mutex<AppState>>,
    saved_user_token: Option<&str>,
) -> AppleMusicService {
    let output = audio::audio_with_fallback(|| {
        audio::RodioOutput::new().map(|output| Arc::new(output) as Arc<dyn audio::AudioOutput>)
    });
    let settings_path = FileStore::environment_path();
    // Hand the resolved settings path to the artwork disk store so the fetch
    // path can resolve `artwork-cache.bin` beside the settings file; the browse
    // cache resolves its file from the same path.
    crate::artwork::disk::configure(settings_path.as_deref());
    let browse_cache = BrowseCache::beside_settings(settings_path.as_deref());
    init_service_with(
        state,
        output,
        Arc::new(StdReporter),
        std::env::var("APPLE_MUSIC_DEVELOPER_TOKEN"),
        saved_user_token,
        start_sign_in,
        &browse_cache,
    )
}

/// [`init_service`] with the audio backend, the reporter, the environment read,
/// the sign-in starter, and the browse cache injected, so a test records the
/// skip, reuse, and saved-sign-in-refusal lines the startup wiring raises
/// without touching the process environment or opening a browser.
fn init_service_with(
    state: Arc<Mutex<AppState>>,
    audio: Arc<dyn audio::AudioOutput>,
    reporter: Arc<dyn Reporter>,
    developer_token: Result<String, std::env::VarError>,
    saved_user_token: Option<&str>,
    start: impl FnOnce(AppleMusicService, String),
    browse_cache: &BrowseCache,
) -> AppleMusicService {
    init_service_with_clear(
        state,
        audio,
        reporter,
        developer_token,
        saved_user_token,
        start,
        browse_cache,
        BrowseCache::clear_blocking,
    )
}

/// [`init_service_with`] with the cache clear injected as well, so a test can
/// model a clear that did not finish and prove the browser flow is skipped.
#[allow(clippy::too_many_arguments)]
fn init_service_with_clear(
    state: Arc<Mutex<AppState>>,
    audio: Arc<dyn audio::AudioOutput>,
    reporter: Arc<dyn Reporter>,
    developer_token: Result<String, std::env::VarError>,
    saved_user_token: Option<&str>,
    start: impl FnOnce(AppleMusicService, String),
    browse_cache: &BrowseCache,
    clear: impl FnOnce(&BrowseCache) -> bool,
) -> AppleMusicService {
    let service = AppleMusicService::with_reporter(
        state,
        Box::new(rest::UreqTransport::new()),
        audio,
        reporter,
    );
    let developer_token = match startup_token(developer_token) {
        Ok(token) => token,
        Err(reason) => {
            service.report(
                ReportChannel::Stdout,
                format!("Apple Music sign-in skipped: {reason}"),
            );
            return service;
        }
    };
    if let Some(saved) = saved_user_token {
        match service.seed_session(&developer_token, saved) {
            Ok(()) => {
                service.report(
                    ReportChannel::Stdout,
                    "Apple Music sign-in skipped: the saved sign-in was reused",
                );
                return service;
            }
            Err(error) => service.report(ReportChannel::Stdout, saved_seed_refusal_line(&error)),
        }
    }
    // This flow can end in a different account than the cached rows came
    // from; drop them before it starts, exactly as the panel's `Sign in
    // again` flow does. The saved-token reseed above returns early, because
    // its token names the same account the cache belongs to. This runs before
    // the UI starts, so the clear publishes the empty file before the flow
    // starts instead of queueing it behind iced's update thread. A clear that
    // cannot finish within its bound is reported by the cache, and the flow is
    // not started: the previous account's rows may still be on disk, so a
    // session for a different account must not be stored beside them.
    if !clear(browse_cache) {
        service.report(
            ReportChannel::Stderr,
            "Apple Music sign-in skipped: the offline browse cache could not be cleared, so \
             the browser flow was not started (the previous account's cached rows must not be \
             served to a new account; try again later, or quit and relaunch)"
                .to_string(),
        );
        return service;
    }
    start(service.clone(), developer_token);
    service
}

/// The startup line naming why a saved sign-in could not be reused and that
/// the browser flow runs instead. The seed error already names the offending
/// field and what is wrong with it, so the line only adds the consequence and
/// the fix; without it the launch looks like a first run and the user has no
/// way to know the settings file's `music_kit_user_token=` line is at fault.
fn saved_seed_refusal_line(error: &AppleMusicError) -> String {
    format!(
        "Apple Music could not reuse the saved sign-in: {error}; \
         the sign-in page will open again"
    )
}

impl AppleMusicService {
    /// Wraps the shared [`AppState`] in a new service over the production
    /// [`rest::UreqTransport`] and [`audio::RodioOutput`]; the session starts
    /// unset until [`AppleMusicService::authenticate`] stores one. When no
    /// audio device opens, the service falls back to a silent
    /// [`audio::SilentOutput`] rather than failing to start.
    #[must_use]
    pub fn new(state: Arc<Mutex<AppState>>) -> Self {
        let output = audio::audio_with_fallback(|| {
            audio::RodioOutput::new().map(|output| Arc::new(output) as Arc<dyn audio::AudioOutput>)
        });
        Self::with_audio(state, Box::new(rest::UreqTransport::new()), output)
    }

    /// [`new`](Self::new) with an injectable [`rest::HttpTransport`], so a
    /// test drives the browse queries with a stub instead of the network. The
    /// audio backend is a silent [`audio::SilentOutput`], so a browse test
    /// never touches an audio device; use [`with_audio`](Self::with_audio) to
    /// inject a recording backend for playback tests.
    #[must_use]
    pub fn with_transport(
        state: Arc<Mutex<AppState>>,
        transport: Box<dyn rest::HttpTransport>,
    ) -> Self {
        Self::with_audio(state, transport, Arc::new(audio::SilentOutput))
    }

    /// [`with_transport`](Self::with_transport) with an injectable
    /// [`audio::AudioOutput`], so a playback test records what the service
    /// hands the backend.
    #[must_use]
    pub fn with_audio(
        state: Arc<Mutex<AppState>>,
        transport: Box<dyn rest::HttpTransport>,
        audio: Arc<dyn audio::AudioOutput>,
    ) -> Self {
        Self::with_reporter(state, transport, audio, Arc::new(StdReporter))
    }

    /// [`with_audio`](Self::with_audio) with an injectable [`Reporter`], so a
    /// test drives a failure path and records the line its default would only
    /// print.
    #[must_use]
    pub(crate) fn with_reporter(
        state: Arc<Mutex<AppState>>,
        transport: Box<dyn rest::HttpTransport>,
        audio: Arc<dyn audio::AudioOutput>,
        reporter: Arc<dyn Reporter>,
    ) -> Self {
        Self {
            session: Arc::new(std::sync::Mutex::new(None)),
            retained_developer_token: Arc::new(std::sync::Mutex::new(None)),
            session_ready: Arc::new(tokio::sync::Notify::new()),
            session_generation: Arc::new(AtomicU64::new(0)),
            rest: Arc::new(rest::RestLibrary::new(transport)),
            state,
            audio,
            reporter,
            transport: Arc::new(tokio::sync::Mutex::new(TransportState {
                loaded: false,
                last_url: None,
            })),
        }
    }

    /// Hands a service report (a failure, a skip, or a dead end) to the
    /// injected [`Reporter`] — the production default prints it, a test stub
    /// records it — instead of a direct `println!`/`eprintln!` only the
    /// operator would see.
    pub(crate) fn report(&self, channel: ReportChannel, line: impl Into<String>) {
        self.reporter.report(channel, line.into());
    }

    /// The stored `MusicKit` session, or the auth failure the four playlist
    /// writes below report when the player is signed out. Keeps their refusal
    /// to one message, so its kind and wording cannot drift between them.
    fn signed_in_session(&self) -> Result<MusicKitSession, AppleMusicError> {
        self.session().ok_or_else(|| {
            AppleMusicError::new_auth("no Apple Music session is stored; sign in first")
        })
    }

    /// Creates a playlist named `name` holding `song_ids` in the signed-in
    /// user's Apple Music library — the create half of the service's writes —
    /// and returns the created playlist's id.
    ///
    /// The UI's Save list panel calls this after it has already committed the
    /// save to the settings file, so a failure here changes no local state.
    /// Like the browse reads, the blocking REST write runs on a worker thread
    /// through [`threads::off_thread`]; it is bounded by the shared agent's
    /// request timeout, not by any UI deadline.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when no session is stored (the caller
    /// normally checks [`Self::session`] first and skips the call — signed
    /// out there is no library to write to), when the create request fails,
    /// including the `Auth` kind a developer token without the write scope
    /// draws, or when a successful reply names no playlist id.
    pub async fn create_playlist(
        &self,
        name: &str,
        song_ids: &[String],
    ) -> Result<String, AppleMusicError> {
        let session = self.signed_in_session()?;
        let rest = Arc::clone(&self.rest);
        let name = name.to_string();
        let song_ids = song_ids.to_vec();
        threads::off_thread(move || rest.create_playlist(&session, &name, &song_ids)).await
    }

    /// Deletes the signed-in user's Apple Music playlist `playlist_id` — the
    /// cleanup half of a save that replaced that list's remote copy.
    ///
    /// The UI calls this only after a new create succeeded, so a failure here
    /// leaves the new playlist recorded and the old one still in the library;
    /// the caller reports it rather than rolling either save back. Like the
    /// create, the blocking REST write runs on a worker thread through
    /// [`threads::off_thread`].
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when no session is stored, when the
    /// delete request fails (including the `Auth` kind), or when the transport
    /// reports a failure.
    pub async fn delete_playlist(&self, playlist_id: &str) -> Result<(), AppleMusicError> {
        let session = self.signed_in_session()?;
        let rest = Arc::clone(&self.rest);
        let playlist_id = playlist_id.to_string();
        threads::off_thread(move || rest.delete_playlist(&session, &playlist_id)).await
    }

    /// Adds `song_ids` to the signed-in user's Apple Music playlist
    /// `playlist_id`, keeping their order — the append half of a saved list's
    /// mirrored copy, so an `ADD TO LIST` does not replace the whole remote
    /// playlist.
    ///
    /// The UI calls this only when the target saved list has a recorded remote
    /// id and a session is stored; a failure is logged and changes no local
    /// state. Like the other writes, the blocking REST request runs on a
    /// worker thread through [`threads::off_thread`].
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when no session is stored, when the
    /// append request fails (including the `Auth` kind), or when the transport
    /// reports a failure. The request is never retried.
    pub async fn add_playlist_tracks(
        &self,
        playlist_id: &str,
        song_ids: &[String],
    ) -> Result<(), AppleMusicError> {
        let session = self.signed_in_session()?;
        let rest = Arc::clone(&self.rest);
        let playlist_id = playlist_id.to_string();
        let song_ids = song_ids.to_vec();
        threads::off_thread(move || rest.add_playlist_tracks(&session, &playlist_id, &song_ids))
            .await
    }

    /// Renames the signed-in user's Apple Music playlist `playlist_id` to
    /// `name` — the remote half of renaming a mirrored saved list.
    ///
    /// The local rename is committed by the caller first, so a failure here
    /// leaves the saved list renamed locally and its Apple Music copy under
    /// the old name; the caller reports it rather than rolling the local
    /// rename back. Like the other writes, the blocking REST request runs on a
    /// worker thread through [`threads::off_thread`].
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when no session is stored, when the
    /// request fails (including the `Auth` and `Throttled` kinds), or when the
    /// transport reports a failure.
    pub async fn rename_playlist(
        &self,
        playlist_id: &str,
        name: &str,
    ) -> Result<(), AppleMusicError> {
        let session = self.signed_in_session()?;
        let rest = Arc::clone(&self.rest);
        let playlist_id = playlist_id.to_string();
        let name = name.to_string();
        threads::off_thread(move || rest.rename_playlist(&session, &playlist_id, &name)).await
    }
}

pub mod rest;

mod address;
mod browse;
mod playback;
mod sample;
mod session;
mod threads;
mod validation;

pub(crate) use address::PublicAddressResolver;
pub(crate) use validation::artwork_url_problem;

/// The refusal a `play_url` call would report for `url`, or `None` when the
/// seam would accept it. The Play URL panel's `Bookmark` button uses this so a
/// saved stream URL is held to exactly the rule a play is: the same
/// `ensure_preview_url_is_valid` call and the same `Display` wording a refused
/// play shows. An empty URL is the panel's own blank-box case, not this
/// seam's: `ensure_preview_url_is_valid(Some(""))` would refuse it with the
/// seam's blank wording instead of the panel's `Type a URL` note.
pub(crate) fn playable_url_refusal(url: &str) -> Option<String> {
    validation::ensure_preview_url_is_valid(Some(url))
        .err()
        .map(|error| error.to_string())
}

#[cfg(test)]
mod tests;
