//! Playing a URL: [`AppleMusicService::play_url`], the entry point for a
//! URL the caller passes directly (an internet radio / stream URL). It
//! validates the URL through the same seam an invalid preview URL fails, then
//! commits the synthetic current track `url:<url>` and plays it through the
//! backend.

use super::super::validation::ensure_preview_url_is_valid;
use super::super::{AppleMusicError, AppleMusicService};

impl AppleMusicService {
    /// Plays a URL directly through the audio backend. `url` is validated
    /// through the same `https`/non-internal-host seam an invalid preview
    /// URL fails, so a blank or non-https URL is rejected with the same
    /// report wording an invalid preview would give, before shared state is
    /// touched. On success the shared state names the synthetic track
    /// `url:<url>`, the playback log line is the same shape as [`Self::play_track`],
    /// and the backend is started at the sliders' values.
    ///
    /// This is a plain "play", not a selection: no history recording — a new
    /// URL is not a new row. `is_current` guards the commit the same way
    /// `play_track`'s does: two submits' tasks can reach the transport lock in
    /// either order, so an older URL whose task is polled late must not commit
    /// over the newer one the user submitted after it. On backend failure the
    /// playing flag is rolled back, mirroring `play_track`: only when no newer
    /// play has replaced this one.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `url` is blank/non-https/internal
    /// or the backend cannot start the URL.
    pub async fn play_url(
        &self,
        url: &str,
        is_current: impl Fn() -> bool,
    ) -> Result<(), AppleMusicError> {
        ensure_preview_url_is_valid(Some(url))?;

        let track_id = format!("url:{url}");

        // The shared commit-and-start carries the URL's whole play: the
        // commit, the start values read under its lock, the backend start at
        // the sliders' values, and the rollback of a refused start. A URL
        // always starts a preview, so this route never seeks and ignores the
        // returned resume position; the guard drops at once — this route's
        // lock is held only through the backend call, as before.
        let (_transport, _resume_from) = self
            .commit_and_start_preview(&track_id, Some(url), &is_current)
            .await?;
        Ok(())
    }
}
