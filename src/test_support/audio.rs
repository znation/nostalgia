//! The recording `AudioOutput` fake, its call log, and its assertion helpers.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::apple_music::AppleMusicError;
use crate::audio::{ANALYZER_BINS, AudioOutput, EqSnapshot, PlaybackFormat, Spectrum};
use crate::equalizer::BAND_COUNT;

use super::PREVIEW_URL;

/// The commands a [`RecordingAudio`] recorded, in order, so a test can pin
/// exactly what the service handed the audio backend. The derive drops `Eq`
/// because [`AudioCall::SetVolume`], [`AudioCall::SetBalance`], and
/// [`AudioCall::SetEqualizer`] carry an `f32`, which is only `PartialEq`; the
/// only uses compare whole `Vec<AudioCall>`s with `assert_eq!`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AudioCall {
    /// `play` was called with this URL.
    Play(String),
    /// `preload` was called with this URL.
    Preload(String),
    /// `pause` was called.
    Pause,
    /// `resume` was called.
    Resume,
    /// `stop` was called.
    Stop,
    /// `set_volume` was called with this gain.
    SetVolume(f32),
    /// `set_balance` was called with this balance.
    SetBalance(f32),
    /// `seek_by` was called with this signed offset in seconds.
    SeekBy(i64),
    /// `seek_to` was called with this absolute position.
    SeekTo(Duration),
    /// `set_equalizer` was called with this curve.
    SetEqualizer(EqSnapshot),
    /// `set_output_device` was called with this name (empty is the default).
    SetDevice(String),
}

/// The [`AudioCall::SetVolume`] gains `recording` captured, in order, for the
/// fade tests' step-by-step volume assertions.
pub(crate) fn volumes(recording: &RecordingAudio) -> Vec<f32> {
    recording
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            AudioCall::SetVolume(volume) => Some(volume),
            _ => None,
        })
        .collect()
}

/// Asserts `calls` recorded the four [`AudioCall`]s that starting a preview
/// always emits — the play-time volume set to the default `0.5`, the balance
/// set to the default `0.0`, the default flat/disabled equalizer, then
/// [`PREVIEW_URL`] — followed by `expected`, the calls under test. The
/// `apple_music` service tests and the `ui` transport, stepping and flat-list
/// tests need that prefix, so it lives here once.
pub(crate) fn assert_preview_calls(calls: &[AudioCall], expected: &[AudioCall]) {
    let mut wanted = vec![
        AudioCall::SetVolume(0.5),
        AudioCall::SetBalance(0.0),
        AudioCall::SetEqualizer(EqSnapshot::default()),
        AudioCall::Play(PREVIEW_URL.to_string()),
    ];
    wanted.extend_from_slice(expected);
    assert_eq!(calls, wanted);
}

/// The fixed spectrum [`RecordingAudio`] reports: one distinctive nonzero
/// band and a half-height analyzer field, so a test can pin that the UI draws
/// what the backend's loaded preview reports rather than an all-zero fallback.
pub(crate) fn recording_spectrum() -> Spectrum {
    let mut bands = [0.0; BAND_COUNT];
    bands[2] = 0.5;
    Spectrum {
        bands,
        bars: [1.0; ANALYZER_BINS],
        ..Spectrum::default()
    }
}

/// Appends `call` to a fake backend's recorded calls and reports success. The
/// recording [`AudioOutput`] fakes in this module and the `apple_music` tests
/// all share this lock-and-push body, so a change to how a command is logged
/// happens once.
pub(crate) fn record_call(
    calls: &Mutex<Vec<AudioCall>>,
    call: AudioCall,
) -> Result<(), AppleMusicError> {
    calls.lock().unwrap().push(call);
    Ok(())
}

/// A recording [`AudioOutput`] so a test observes the commands issued to the
/// backend without touching an audio device. The `apple_music`, `ui`, and
/// `audio` suites all need one, so the fake lives here once.
#[derive(Debug, Default)]
pub(crate) struct RecordingAudio {
    calls: Mutex<Vec<AudioCall>>,
    finished: AtomicBool,
    /// The names `output_devices` reports; empty is the trait's default.
    devices: Mutex<Vec<String>>,
    /// The failure `output_devices` reports instead of a list, so a UI test
    /// can drive the Preferences panel's failed-enumeration arm.
    devices_error: Mutex<Option<String>>,
    /// Whether `set_output_device` reports the bounded-wait timeout instead of
    /// an accepted switch, so a test can pin what a pick queued behind a
    /// preview download does.
    device_timeout: AtomicBool,
}

impl RecordingAudio {
    /// A snapshot of the recorded calls, cloned out from under the mutex.
    pub(crate) fn calls(&self) -> Vec<AudioCall> {
        self.calls.lock().unwrap().clone()
    }

    /// Appends `call` to the recorded calls and reports success, the body every
    /// accepted [`AudioOutput`] command shares.
    fn record(&self, call: AudioCall) -> Result<(), AppleMusicError> {
        record_call(&self.calls, call)
    }

    /// Sets the finished state [`AudioOutput::is_finished`] reports, so a test
    /// can drive both values of a preview's completion without a real player.
    pub(crate) fn set_finished(&self, finished: bool) {
        self.finished.store(finished, Ordering::Relaxed);
    }

    /// Sets the names [`AudioOutput::output_devices`] reports, so a UI test
    /// can fill the Preferences device row from a fixed list. Clears any
    /// previously set enumeration failure, so a test can model a backend whose
    /// enumeration recovers after an error.
    pub(crate) fn set_output_devices(&self, devices: Vec<String>) {
        *self.devices.lock().unwrap() = devices;
        *self.devices_error.lock().unwrap() = None;
    }

    /// Makes [`AudioOutput::output_devices`] report `message` as a failure
    /// instead of a list, so a UI test can pin the Preferences panel's
    /// failed-enumeration note without a host device query.
    pub(crate) fn set_output_devices_error(&self, message: &str) {
        *self.devices_error.lock().unwrap() = Some(message.to_string());
    }

    /// Makes [`AudioOutput::set_output_device`] report the bounded-wait timeout
    /// instead of an accepted switch, so a UI test can pin the pending-pick
    /// path a slow preview download reaches.
    pub(crate) fn set_device_timeout(&self, timed_out: bool) {
        self.device_timeout.store(timed_out, Ordering::Relaxed);
    }
}

impl AudioOutput for RecordingAudio {
    fn play(&self, url: &str) -> Result<(), AppleMusicError> {
        self.record(AudioCall::Play(url.to_string()))
    }

    fn preload(&self, url: &str) -> Result<(), AppleMusicError> {
        self.record(AudioCall::Preload(url.to_string()))
    }

    fn pause(&self) -> Result<(), AppleMusicError> {
        self.record(AudioCall::Pause)
    }

    fn resume(&self) -> Result<(), AppleMusicError> {
        self.record(AudioCall::Resume)
    }

    fn stop(&self) -> Result<(), AppleMusicError> {
        self.record(AudioCall::Stop)
    }

    fn set_volume(&self, volume: f32) -> Result<(), AppleMusicError> {
        self.record(AudioCall::SetVolume(volume))
    }

    fn set_balance(&self, balance: f32) -> Result<(), AppleMusicError> {
        self.record(AudioCall::SetBalance(balance))
    }

    fn seek_by(&self, offset_secs: i64) -> Result<(), AppleMusicError> {
        self.record(AudioCall::SeekBy(offset_secs))
    }

    fn seek_to(&self, position: Duration) -> Result<(), AppleMusicError> {
        self.record(AudioCall::SeekTo(position))
    }

    /// Reports a fixed stub position; the recording fake models no real
    /// playback clock, so tests that need a known elapsed value use this one.
    fn position(&self) -> Option<Duration> {
        Some(Duration::from_secs(7))
    }

    /// Reports a fixed stub format, so a test can pin that the UI displays
    /// what the backend's loaded preview reports.
    fn playback_format(&self) -> Option<PlaybackFormat> {
        Some(PlaybackFormat {
            sample_rate_hz: 44_100,
            channels: 2,
            bitrate_kbps: Some(256),
        })
    }

    /// Reports a fixed stub spectrum, so the LCD visualizer has known bands
    /// and a test can pin what the backend's loaded preview reports.
    fn spectrum(&self) -> Option<Spectrum> {
        Some(recording_spectrum())
    }

    /// Reports a fixed stub preview length, so the seek bar has a scale and a
    /// test can pin what the backend's loaded preview reports.
    fn duration(&self) -> Option<Duration> {
        Some(Duration::from_secs(30))
    }

    /// Reports the settable finished state, so a test can drive a preview's
    /// natural end without a real player.
    fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }

    fn set_equalizer(&self, equalizer: EqSnapshot) -> Result<(), AppleMusicError> {
        self.record(AudioCall::SetEqualizer(equalizer))
    }

    fn output_devices(&self) -> Result<Vec<String>, AppleMusicError> {
        if let Some(message) = self.devices_error.lock().unwrap().clone() {
            return Err(AppleMusicError::new(message));
        }
        Ok(self.devices.lock().unwrap().clone())
    }

    fn set_output_device(&self, name: &str) -> Result<(), AppleMusicError> {
        let call = AudioCall::SetDevice(name.to_string());
        if self.device_timeout.load(Ordering::Relaxed) {
            self.calls.lock().unwrap().push(call);
            return Err(AppleMusicError::new_timeout(
                "switching the output device timed out",
            ));
        }
        self.record(call)
    }
}
