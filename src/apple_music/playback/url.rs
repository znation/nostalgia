//! Playing a URL: [`AppleMusicService::play_url`], the entry point for a
//! URL the caller passes directly (an internet radio / stream URL). It
//! validates the URL through the same seam an invalid preview URL fails, then
//! commits the synthetic current track `url:<url>` and plays it through the
//! backend.

use super::super::validation::ensure_preview_url_is_valid;
use super::super::{AppleMusicError, AppleMusicService};
use super::play::play_log_line;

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

        // Serialize with the transport transitions, so a Stop cannot land
        // between this play's state commit and its backend call.
        let mut transport = self.transport.lock().await;
        let mut state = self.state.lock().await;
        if !is_current() {
            return Ok(());
        }
        state.current_track = Some(track_id.clone());
        state.play();
        // The gain, balance, and equalizer curve to start at, read before the
        // lock drops. A URL starts at the sliders' values and the panel's
        // curve rather than rodio's defaults.
        let volume = state.volume();
        let balance = state.balance();
        let equalizer = state.eq_snapshot();
        drop(state);

        println!("{}", play_log_line(&track_id));

        transport.last_url = Some(url.to_string());
        transport.loaded = false;
        let started = self
            .audio
            .set_volume(volume)
            .and_then(|()| self.audio.set_balance(balance))
            .and_then(|()| self.set_output_equalizer(equalizer))
            .and_then(|()| self.audio.play(url));
        if let Err(error) = started {
            // Roll the flag back only when no newer play has replaced this
            // one: a newer play owns the state now, and clearing it here
            // would make that track look stopped. `current_track` is left in
            // place, as `stop` leaves it.
            let mut state = self.state.lock().await;
            if is_current() {
                state.stop();
            }
            transport.last_url = None;
            return Err(error);
        }
        transport.loaded = true;
        Ok(())
    }
}
