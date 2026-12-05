//! The app model's subscription predicates: whether each iced timer in
//! `crate::ui::subscriptions` must run for what [`WinampPlayer`] currently
//! holds. They read the model's fields and the shared playback state and
//! mutate nothing; the timers themselves are built in `super::super::subscriptions`.

use super::WinampPlayer;
use crate::ui::views;

impl WinampPlayer {
    /// Whether the LCD timer must run: a mixer flash or a fade-out is counting
    /// down, or the title has to scroll ([`Self::needs_marquee`]).
    pub(in crate::ui) fn needs_lcd_tick(&self) -> bool {
        self.mixer_flash_ticks > 0 || self.fade_out_ticks > 0 || self.needs_marquee()
    }

    /// Whether the Now Playing line is too long for the LCD's character
    /// budget and so has to scroll: the playlist number prefix plus the
    /// combined artist and title exceed `views::MARQUEE_WIDTH` characters.
    ///
    /// The marquee timer is subscribed only while this holds (see
    /// [`crate::ui::subscriptions::subscriptions`]), so the bar is not rebuilt four times a second
    /// for a line that fits whole. The label, artist, and number are resolved exactly as `view`
    /// resolves them, so the timer scrolls precisely the lines the bar windows.
    pub(in crate::ui) fn needs_marquee(&self) -> bool {
        if self.mixer_drag.is_some() || self.seek_preview.is_some() || self.title_drag.is_some() {
            return false;
        }
        // Autoscroll off leaves the timer out for a too-long line as well;
        // the roller keeps its stopped offset so turning the row back on
        // resumes from there.
        if !self.marquee_autoscroll {
            return false;
        }
        let state = self.state.blocking_lock();
        let label = self.now_playing_label(state.current_track.as_deref());
        let artist = self.now_playing_artist(state.current_track.as_deref());
        let number = self.now_playing_number(state.current_track.as_deref());
        views::needs_marquee(&label, &artist, &number)
    }

    /// Whether the position poll is needed: playback is running, the audio
    /// backend still holds a preview (paused, even before its first position
    /// reply, so a seek can still move it), or a stored position is still shown
    /// because Pause kept it. A stopped player's view clears the current
    /// track's time readout (except the `--:--` placeholder), so the poll stays
    /// unsubscribed and the UI does not rebuild the whole visible screen, the
    /// library panel included while it shows, twice a second to re-render an
    /// unchanged readout (see [`crate::ui::subscriptions::subscriptions`]).
    pub(in crate::ui) fn needs_position_poll(&self) -> bool {
        if self.playback_position.is_some() || self.apple_music_service.has_loaded_preview() {
            return true;
        }
        self.state.blocking_lock().is_playing
    }

    /// Whether the spectrum poll is needed: only while playback is running.
    /// Pause and Stop drop the timer, so the bars freeze at their last levels
    /// instead of repainting the whole screen four times a second for an
    /// unchanged strip (see [`crate::ui::subscriptions::subscriptions`]).
    pub(in crate::ui) fn needs_spectrum_poll(&self) -> bool {
        self.state.blocking_lock().is_playing
    }
}
