//! The `MusicKit` sign-in and stored-session seam for [`AppleMusicService`].
//!
//! [`AppleMusicService::authenticate`] runs the browser flow and stores the
//! session; [`AppleMusicService::seed_session`] wraps a saved token pair into
//! the same session at launch; [`AppleMusicService::sign_in_again`] repeats
//! the flow after an auth rejection. Both session-arrival paths store through
//! [`AppleMusicService::store_session`], the single insert site that wakes
//! [`AppleMusicService::wait_for_session`], and [`AppleMusicService::session`]
//! is the read the browse queries and save path use. The Preferences panel's
//! sign-out clears the session through [`AppleMusicService::sign_out`], the
//! single clear site and the inverse of the insert site; it first copies the
//! session's developer token into the service's in-memory
//! `retained_developer_token`, so the panel's `Sign in again` row can reopen
//! the browser flow with it. A launch sign-in that fails keeps the token it
//! tried in the same field, so Preferences can offer a `Sign in` row and
//! rerun the flow without a relaunch.

use std::sync::atomic::Ordering;

use crate::music_kit_auth::MusicKitSession;
use crate::music_kit_auth::{validate_developer_token, validate_user_token};

use super::threads::{self, browser_sign_in};
use super::{AppleMusicError, AppleMusicService, ReportChannel};

impl AppleMusicService {
    /// Runs the blocking `MusicKit` sign-in flow and stores the resulting
    /// session.
    ///
    /// This is synchronous and blocks the calling thread — it opens the system
    /// browser and waits for the callback — so callers run it off the UI
    /// thread. [`super::init_service`] runs the same flow through [`Self::sign_in`],
    /// which also logs the outcome. On error the previously stored session, if
    /// any, is left in place.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the developer token is malformed,
    /// the browser cannot be opened, the callback is rejected, or no callback
    /// arrives before the flow times out.
    pub fn authenticate(&self, developer_token: &str) -> Result<(), AppleMusicError> {
        self.authenticate_with(developer_token, &browser_sign_in)
    }

    /// [`authenticate`](Self::authenticate) with an injectable sign-in flow,
    /// so tests can store a session without a browser. A flow that returns
    /// `Err` propagates it and leaves any previously stored session unchanged;
    /// a success is stored through [`Self::store_session`], so the two
    /// session-arrival paths — the browser flow and the saved-token reseed —
    /// share one insert site.
    pub(crate) fn authenticate_with(
        &self,
        developer_token: &str,
        authorize: &dyn Fn(&str) -> Result<MusicKitSession, AppleMusicError>,
    ) -> Result<(), AppleMusicError> {
        let session = authorize(developer_token)?;
        self.store_session(session);
        Ok(())
    }

    /// Stores `session` under the mutex and wakes the UI's boot task, which
    /// awaits `wait_for_session` to re-issue its artists fetch once the startup
    /// sign-in completes — or resolves immediately when a seeded launch stored
    /// its session before `init_ui` started. Notified only after the session
    /// is stored, so a woken waiter always observes it. Both session-arrival
    /// paths ([`authenticate_with`](Self::authenticate_with) and
    /// [`seed_session`](Self::seed_session)) store through this method, so the
    /// insert site and the wake-up stay single-sourced.
    pub(crate) fn store_session(&self, session: MusicKitSession) {
        // Drop rows read with the previous session before the new one becomes
        // visible: the UI refetches the artists list and any flat list showing
        // as separate tasks, and a flat list's whole-library songs read could
        // otherwise answer from the cache of the account that just signed out.
        self.rest.clear_library_caches();
        let mut stored = self
            .session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *stored = Some(session);
        // Advance after the new session is visible, so a browse fetch issued
        // in the window between the two steps may be dropped as stale but can
        // never capture the new generation while still reading the old
        // session. A reply issued under the old generation is dropped before
        // it stores rows or writes the offline cache.
        self.session_generation.fetch_add(1, Ordering::SeqCst);
        self.session_ready.notify_one();
    }

    /// The generation of the currently stored session (or of the signed-out
    /// state). A browse fetch captures this when it is issued; its reply is
    /// applied only while [`Self::session_is_current`] still answers true.
    pub(crate) fn session_generation(&self) -> u64 {
        self.session_generation.load(Ordering::SeqCst)
    }

    /// Whether `generation` is still the generation of the current session.
    /// `false` after [`Self::store_session`] or [`Self::sign_out`] replaced
    /// the session a fetch was issued under.
    pub(crate) fn session_is_current(&self, generation: u64) -> bool {
        self.session_generation.load(Ordering::SeqCst) == generation
    }

    /// Clears the stored session — the Preferences panel's `Sign out`, the
    /// inverse of [`Self::store_session`]: it takes the same session mutex
    /// with the same poison handling and stores `None`, so every later
    /// [`Self::session`] and [`Self::session_user_token`] read answers none
    /// and the save path stops writing the saved token. Before clearing, the
    /// session's developer token is copied into `retained_developer_token`
    /// through [`Self::retain_developer_token`], so [`Self::sign_in_again_with`]
    /// can reopen the browser flow from the panel afterwards; the user token
    /// is not retained, so the saved sign-in stays cleared. It notifies
    /// nothing: [`Self::wait_for_session`] waits for a session to arrive, and
    /// a waiter outliving a sign-out has no library to load.
    pub(crate) fn sign_out(&self) {
        let mut stored = self
            .session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(session) = stored.as_ref() {
            self.retain_developer_token(&session.developer_token);
        }
        *stored = None;
        // A fetch issued under the cleared session must not store or cache its
        // rows after the sign-out, exactly as a reply from before a re-sign-in
        // is dropped by the generation bump in [`Self::store_session`].
        self.session_generation.fetch_add(1, Ordering::SeqCst);
    }

    /// Copies `token` into the in-memory `retained_developer_token`, so
    /// [`Self::sign_in_again_with`] can reopen the browser flow with it. Both
    /// routes that leave the user signed out write through this method: a
    /// sign-out ([`Self::sign_out`]) retains the cleared session's developer
    /// token, and a failed startup sign-in ([`Self::sign_in`]) retains the
    /// token it tried. The copy is never persisted and never logged.
    pub(crate) fn retain_developer_token(&self, token: &str) {
        let mut retained = self
            .retained_developer_token
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *retained = Some(token.to_string());
    }

    /// Whether a developer token is held in memory for a later
    /// [`Self::sign_in_again`]. The Preferences panel draws its `Sign in` row
    /// from this when no session is stored and the sign-out latch does not
    /// hold, so a launch whose sign-in failed still leaves a way back in.
    pub(crate) fn has_retained_developer_token(&self) -> bool {
        self.retained_developer_token
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_some()
    }

    /// Wraps a developer token and a saved user token into a
    /// [`MusicKitSession`] — the same struct shape the browser flow returns —
    /// validates both, and stores the session when both are valid.
    ///
    /// `init_service` calls this with the settings file's saved user token at
    /// every launch that has `APPLE_MUSIC_DEVELOPER_TOKEN` set, so a run whose
    /// previous sign-in succeeded boots straight into the signed-in library
    /// with no browser detour. The developer token is trimmed here — the same
    /// trim [`crate::music_kit_auth::authorize`] applies at its boundary — so
    /// a value read from the environment with stray whitespace still seeds.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when either token fails its shape check
    /// (see [`validate_developer_token`] and [`validate_user_token`] for the
    /// defects each names). An `Err` stores and notifies nothing, leaving any
    /// previously stored session unchanged, so a malformed saved value falls
    /// back to the browser flow rather than poisoning the session seam.
    pub fn seed_session(
        &self,
        developer_token: &str,
        user_token: &str,
    ) -> Result<(), AppleMusicError> {
        let developer_token = developer_token.trim();
        validate_developer_token(developer_token)?;
        validate_user_token(user_token)?;
        self.store_session(MusicKitSession {
            developer_token: developer_token.to_string(),
            user_token: user_token.to_string(),
        });
        Ok(())
    }

    /// The line a completed-but-failed sign-in reports: the sign-in run's
    /// name and the underlying cause. Shared by the startup sign-in
    /// ([`Self::sign_in`]) and the re-authentication flow
    /// ([`Self::sign_in_again`]) so the two paths cannot word their failures
    /// differently.
    pub(crate) fn sign_in_failure_line(error: &AppleMusicError) -> String {
        format!("Apple Music sign-in failed: {error}")
    }

    /// Runs `authorize` for `developer_token` on this service and logs whether
    /// the session was stored — through the [`super::Reporter`] seam, so a test can
    /// record the failure line a direct `eprintln!` would leave on stderr only.
    /// The success progress line stays a plain `println!`: it is not a failure
    /// the seam exists for. A failed flow first retains `developer_token`
    /// through [`Self::retain_developer_token`], so the Preferences panel can
    /// retry from its `Sign in` row instead of making the user relaunch.
    ///
    /// This is the blocking body [`super::init_service`] runs on its own thread. It is
    /// kept synchronous and separate from the thread spawn so a test can drive
    /// the startup path with a stub flow and observe the stored session.
    pub(super) fn sign_in(
        &self,
        developer_token: &str,
        authorize: &dyn Fn(&str) -> Result<MusicKitSession, AppleMusicError>,
    ) {
        match self.authenticate_with(developer_token, authorize) {
            Ok(()) => println!("Apple Music session stored"),
            Err(error) => {
                self.retain_developer_token(developer_token);
                self.report(ReportChannel::Stderr, Self::sign_in_failure_line(&error));
            }
        }
    }

    /// Runs the blocking `MusicKit` sign-in flow again with the developer
    /// token the stored session carries, or the retained copy when no session
    /// is stored — the token a `Sign out` left behind, or the token a failed
    /// launch sign-in tried — the recovery the browse panel's and the
    /// Preferences panel's `Sign in again` and `Sign in` rows offer after a
    /// mid-run auth rejection
    /// ([`super::AppleMusicErrorKind::Auth`]: the user token went stale or was
    /// revoked, while the developer token is long-lived, so repeating it is
    /// correct), after a sign-out, and after a launch sign-in whose browser
    /// flow failed or could not start.
    ///
    /// Opening the browser and waiting for the loopback callback blocks like a
    /// REST query, so the flow runs on [`threads::sign_in_on_thread`]'s named
    /// thread and is awaited rather than run on iced's executor. On success
    /// the fresh session is stored through [`Self::store_session`] — replacing
    /// the stale one and waking [`Self::wait_for_session`] — and the success
    /// line prints like the startup sign-in's; on error the report goes
    /// through the [`super::Reporter`] seam with [`Self::sign_in_failure_line`]'s
    /// wording and the stored session is left in place, so a failed
    /// re-authentication cannot widen the failure into a signed-out state.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when neither a session is stored nor a
    /// developer token was retained (there is no token to repeat the flow
    /// with) or when the flow itself fails (see [`Self::authenticate`]).
    pub async fn sign_in_again(self) -> Result<(), AppleMusicError> {
        self.sign_in_again_with(browser_sign_in).await
    }

    /// [`sign_in_again`](Self::sign_in_again) with an injectable sign-in flow,
    /// so a test drives the re-authentication without a browser and without
    /// the real thread timing. The developer token is read before the flow
    /// runs, so the flow that replaces it cannot run against a token it just
    /// invalidated; a stored session's token wins over the retained copy,
    /// which `sign_out` and a failed startup sign-in fill.
    pub(crate) async fn sign_in_again_with(
        self,
        authorize: impl Fn(&str) -> Result<MusicKitSession, AppleMusicError> + Send + Sync + 'static,
    ) -> Result<(), AppleMusicError> {
        let developer_token = match self.session() {
            Some(stored) => Some(stored.developer_token),
            None => self
                .retained_developer_token
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        };
        let Some(developer_token) = developer_token else {
            return Err(AppleMusicError::new(
                "cannot sign in again: no developer token is stored",
            ));
        };
        let fresh = threads::sign_in_on_thread(move || authorize(&developer_token)).await;
        match &fresh {
            Ok(_) => println!("Apple Music session stored"),
            Err(error) => self.report(ReportChannel::Stderr, Self::sign_in_failure_line(error)),
        }
        self.store_session(fresh?);
        Ok(())
    }

    /// The stored `MusicKit` session, or `None` before a successful sign-in.
    ///
    /// Clones the session out from under the mutex so the caller owns it; the
    /// browse queries are the caller this seam is kept for.
    pub fn session(&self) -> Option<MusicKitSession> {
        self.session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The saved sign-in's user token, when a session is stored.
    ///
    /// The player reads this at save time to persist the token in the settings
    /// file, so the next launch can reseed the session through
    /// [`seed_session`](Self::seed_session) without the browser flow. It clones
    /// the token out from under the mutex like [`session`](Self::session), and
    /// nothing else ever reads it — the token is a secret, so no log line or
    /// error message may carry it.
    pub fn session_user_token(&self) -> Option<String> {
        self.session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|session| session.user_token.clone())
    }

    /// Resolves once a `MusicKit` session has been stored.
    ///
    /// [`super::init_service`] runs the blocking sign-in on a background thread and
    /// returns immediately, so the UI's first artists fetch can answer from
    /// the sample library before the session exists. The UI's boot task awaits
    /// this future and sends `Message::SessionReady` when it resolves, which refetches the
    /// artists list and any flat list showing, so a signed-in user's real
    /// library replaces the sample rows. Returns
    /// immediately when a session is already stored (the sign-in finished
    /// first); when sign-in is skipped or fails, no session is ever stored and
    /// this never resolves — there is no library to load from.
    pub async fn wait_for_session(&self) {
        if self.session().is_some() {
            return;
        }
        self.session_ready.notified().await;
    }
}
