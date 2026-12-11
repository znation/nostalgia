//! The output controls and backend queries for [`AppleMusicService`]: the
//! volume, balance, seek, and equalizer commands, and the loaded preview's
//! position, length, format, spectrum, and finished state.
//!
//! Every method is a synchronous forward to the injected
//! [`crate::audio::AudioOutput`]; the transport transitions that serialize with
//! these controls live in [`super`].

use std::time::Duration;

use crate::audio;

use super::super::validation::ensure_preview_url_is_valid;
use super::super::{AppleMusicError, AppleMusicService};

impl AppleMusicService {
    /// Forwards `volume` to the audio backend, so the volume slider reaches
    /// the output gain. Synchronous, and touches no shared state: the UI
    /// already stored the clamped value under its own lock, and
    /// [`crate::audio::AudioOutput::set_volume`] is a non-blocking channel
    /// send, so an async transition here would let a slider drag's messages
    /// race the state lock.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the audio backend cannot accept
    /// the request.
    pub(crate) fn set_output_volume(&self, volume: f32) -> Result<(), AppleMusicError> {
        self.audio.set_volume(volume)
    }

    /// Reports the audio backend's output device names, so the Preferences
    /// panel can draw its device row and a saved `audio_device=` line can be
    /// matched against the host's list. Synchronous and touches no shared
    /// state; the backend bounds the wait.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the backend cannot enumerate its
    /// devices or misses its bound.
    pub(crate) fn output_devices(&self) -> Result<Vec<String>, AppleMusicError> {
        self.audio.output_devices()
    }

    /// Forwards a device pick to the audio backend, where an empty `name`
    /// selects the host default. A successful switch reopens the sink and
    /// restarts the loaded preview from its beginning; a refused name comes
    /// back as an error, is logged on the worker, and leaves the current
    /// device playing. Synchronous, and touches no shared state, like the
    /// other output forwards.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the backend cannot accept the
    /// request, refuses the named device, or misses its bound.
    pub(crate) fn set_output_device(&self, name: &str) -> Result<(), AppleMusicError> {
        self.audio.set_output_device(name)
    }

    /// Forwards `balance` to the audio backend, so the balance slider reaches
    /// the output's stereo image. Synchronous, and touches no shared state:
    /// the UI already stored the clamped value under its own lock, and
    /// [`crate::audio::AudioOutput::set_balance`] is a non-blocking channel
    /// send, so an async transition here would let a slider drag's messages
    /// race the state lock.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the audio backend cannot accept
    /// the request.
    pub(crate) fn set_output_balance(&self, balance: f32) -> Result<(), AppleMusicError> {
        self.audio.set_balance(balance)
    }

    /// Forwards a relative seek to the audio backend, so the left and right
    /// arrow keys move the playing preview without changing the UI's own
    /// state. Positive offsets seek forward and negative offsets backward.
    /// Synchronous, and touches no shared state: the UI owns the position and
    /// [`crate::audio::AudioOutput::seek_by`] is a non-blocking channel send.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the audio backend cannot accept
    /// the request.
    pub(crate) fn seek_output(&self, offset_secs: i64) -> Result<(), AppleMusicError> {
        self.audio.seek_by(offset_secs)
    }

    /// Reports whether the audio backend still holds a preview that can be
    /// paused, resumed, or seeked — true for a playing or paused preview, and
    /// false after [`stop`](Self::stop) discarded it or before the first play.
    ///
    /// The UI's subscription builder calls this on its main thread, so it never
    /// waits: it takes the transport lock only if that lock is free. While a
    /// transport transition holds the lock it reports `true`, keeping the
    /// position poll subscribed across the transition rather than dropping it
    /// from a stale read; the transition's completion re-evaluates it.
    pub(crate) fn has_loaded_preview(&self) -> bool {
        self.transport
            .try_lock()
            .map_or(true, |transport| transport.loaded)
    }

    /// Reports whether the transport remembers a preview URL a later Play can
    /// restart a stopped preview from — the URL `stop` keeps — or `false`
    /// before the first play. The UI's Play arm reads it, beside
    /// [`Self::has_loaded_preview`], to tell a Play-after-Stop (restart the
    /// remembered URL) from a relaunch's first Play with a restored track id
    /// (resolve the id through the library seam instead). Like
    /// [`Self::has_loaded_preview`] it takes only a free lock and reports
    /// `true` across a held transition, whose completion re-evaluates it.
    pub(crate) fn has_remembered_preview(&self) -> bool {
        self.transport
            .try_lock()
            .map_or(true, |transport| transport.last_url.is_some())
    }

    /// Reports the loaded preview's playback position, or `None` when no
    /// preview is loaded or the audio backend cannot answer.
    ///
    /// Synchronous and touches no shared state. The backend bounds the wait
    /// (see [`crate::audio::AudioOutput::position`]), so callers on the UI
    /// thread should still run it as a task rather than blocking `update`.
    /// The Now Playing readout polls it once per second.
    pub(crate) fn playback_position(&self) -> Option<Duration> {
        self.audio.position()
    }

    /// Forwards an absolute seek to the audio backend, so releasing the seek
    /// bar moves the playing preview to the dragged position. Synchronous, and
    /// touches no shared state: the UI owns the position and
    /// [`crate::audio::AudioOutput::seek_to`] is a non-blocking channel send.
    /// The backend clamps the target to the loaded preview's length.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the audio backend cannot accept
    /// the request.
    pub(crate) fn seek_output_to(&self, position: Duration) -> Result<(), AppleMusicError> {
        self.audio.seek_to(position)
    }

    /// Asks the audio backend to download and decode `url`'s preview now and
    /// hold it, so the next [`play_track`](Self::play_track) of the same URL
    /// starts without the download-and-decode wait. The UI calls it right
    /// after a play commits, naming the successor the next advance would
    /// select, so the advance appends an already-decoded preview instead of
    /// stalling on a fetch. Advisory only: a preload the UI never plays is
    /// dropped by the next play or stop, a failed preload is logged on the
    /// worker (the caller cannot observe the asynchronous fetch), and the
    /// next play downloads normally either way.
    ///
    /// `url` is validated exactly as a play's preview URL is: it reaches the
    /// backend's network fetch, so a blank or cleartext URL, an internal
    /// address literal, a numeric host, or a value carrying a control
    /// character is rejected before it can be queued, and the caller logs the
    /// rejection without touching shared state.
    ///
    /// Synchronous, and touches no shared state:
    /// [`crate::audio::AudioOutput::preload`] is a non-blocking channel send.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `url` is not an `https` URL with
    /// an acceptable host or the audio backend cannot accept the request.
    pub(crate) fn preload_preview(&self, url: &str) -> Result<(), AppleMusicError> {
        ensure_preview_url_is_valid(Some(url))?;
        self.audio.preload(url)
    }

    /// Reports the loaded preview's own length, or `None` when no preview is
    /// loaded or the audio backend cannot answer.
    ///
    /// Synchronous and touches no shared state. The backend bounds the wait
    /// (see [`crate::audio::AudioOutput::duration`]), so callers on the UI
    /// thread should still run it as a task rather than blocking `update`.
    /// The Now Playing seek bar polls it beside the position.
    pub(crate) fn playback_duration(&self) -> Option<Duration> {
        self.audio.duration()
    }

    /// Reports the loaded preview's sample rate and channel mode in the
    /// backend's own format, or `None` when no preview is loaded or the
    /// audio backend cannot answer.
    ///
    /// Synchronous and touches no shared state. The backend bounds the wait
    /// (see [`crate::audio::AudioOutput::playback_format`]), so callers on
    /// the UI thread should still run it as a task rather than blocking
    /// `update`. The Now Playing LCD polls it beside the position.
    pub(crate) fn playback_format(&self) -> Option<audio::PlaybackFormat> {
        self.audio.playback_format()
    }

    /// Reports the loaded preview's live ten-band spectrum, or `None` when no
    /// preview is loaded or the audio backend cannot answer.
    ///
    /// Synchronous and touches no shared state. The backend bounds the wait
    /// (see [`crate::audio::AudioOutput::spectrum`]), so callers on the UI
    /// thread should still run it as a task rather than blocking `update`.
    /// The Now Playing LCD polls it while playback runs.
    pub(crate) fn playback_spectrum(&self) -> Option<audio::Spectrum> {
        self.audio.spectrum()
    }

    /// Reports whether the loaded preview has played to its end.
    ///
    /// Synchronous and touches no shared state: it forwards the backend's own
    /// finished state (see [`crate::audio::AudioOutput::is_finished`]). The
    /// backend bounds the wait, so callers on the UI thread should run it as a
    /// task rather than blocking `update`. The position poll consumes it to
    /// advance the transport when a preview reaches its end.
    pub(crate) fn preview_finished(&self) -> bool {
        self.audio.is_finished()
    }

    /// Forwards `equalizer` to the audio backend, so a preview starts at the
    /// curve the equalizer panel shows. Synchronous, and touches no shared
    /// state: the UI already stored the clamped curve under its own lock, and
    /// [`crate::audio::AudioOutput::set_equalizer`] is a non-blocking channel
    /// send, so an async transition here would let a slider drag's messages
    /// race the state lock.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the audio backend cannot accept
    /// the request.
    pub(crate) fn set_output_equalizer(
        &self,
        equalizer: audio::EqSnapshot,
    ) -> Result<(), AppleMusicError> {
        self.audio.set_equalizer(equalizer)
    }
}
