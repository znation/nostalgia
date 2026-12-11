//! The silent stand-in for the audio-output seam: [`SilentOutput`] and the
//! [`audio_with_fallback`] opener that substitutes it when no device opens.

use std::fmt::Display;
use std::sync::Arc;
use std::time::Duration;

use super::{AudioOutput, EqSnapshot};
use crate::music_error::AppleMusicError;

/// An [`AudioOutput`] that produces no sound: it logs each command and reports
/// success, except a device switch, which it refuses because it has no open
/// output device to switch to.
///
/// This is the stand-in when no output device opens (see
/// [`audio_with_fallback`]) and the backend the browse-only tests use, so the
/// service can be driven end to end without touching an audio device.
#[derive(Debug, Default, Clone, Copy)]
pub struct SilentOutput;

impl AudioOutput for SilentOutput {
    fn play(&self, url: &str) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; not playing {url:?}");
        Ok(())
    }

    fn preload(&self, url: &str) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; not preloading {url:?}");
        Ok(())
    }

    fn pause(&self) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; nothing to pause");
        Ok(())
    }

    fn resume(&self) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; nothing to resume");
        Ok(())
    }

    fn stop(&self) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; nothing to stop");
        Ok(())
    }

    fn set_volume(&self, volume: f32) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; volume set to {volume}");
        Ok(())
    }

    fn set_balance(&self, balance: f32) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; balance set to {balance}");
        Ok(())
    }

    fn seek_by(&self, offset_secs: i64) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; nothing to seek by {offset_secs}s");
        Ok(())
    }

    fn seek_to(&self, position: Duration) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; nothing to seek to {position:?}");
        Ok(())
    }

    fn set_equalizer(&self, equalizer: EqSnapshot) -> Result<(), AppleMusicError> {
        println!("Audio output is silent; equalizer set to {equalizer:?}");
        Ok(())
    }

    /// Refuses the switch: the silent fallback has no worker and no device, so
    /// reporting success would let the Preferences row save a pick while the
    /// player stays silent. The caller names the device it tried.
    fn set_output_device(&self, _name: &str) -> Result<(), AppleMusicError> {
        Err(AppleMusicError::new(
            "no output device is available: the player fell back to silence at startup, so it \
             cannot switch output devices; check the audio device and restart",
        ))
    }
}

/// Runs `open` and returns its output, or a [`SilentOutput`] when it fails.
///
/// The service builds its [`super::RodioOutput`] through this so a machine with no
/// audio device still starts and browses; the failed opener is logged once.
/// Pure and injectable — the opener is a parameter — so the fallback is
/// testable without a device.
pub(crate) fn audio_with_fallback(
    open: impl FnOnce() -> Result<Arc<dyn AudioOutput>, AppleMusicError>,
) -> Arc<dyn AudioOutput> {
    match open() {
        Ok(output) => output,
        Err(error) => {
            eprintln!("{}", fallback_report(&error));
            Arc::new(SilentOutput)
        }
    }
}

/// The one-line stderr report for a startup that fell back to [`SilentOutput`]:
/// the opener's cause, that playback will be silent, and the recovery (check
/// the audio device and restart). Pure, like the other report helpers, so the
/// wording is testable without capturing stderr.
pub(crate) fn fallback_report(error: &impl Display) -> String {
    format!(
        "audio output unavailable, falling back to silence: {error}; playback will be silent \
         until you check the audio device and restart"
    )
}
