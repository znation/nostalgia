//! The production [`WorkerPlayer`]: a `rodio::Player` plus the source adapters
//! that meter and equalize each appended preview.
//!
//! The player reads its format and length from the decoded source through
//! [`super::format`] and composes relative and absolute seeks through
//! [`super::seek`]. Its test-only constructors let the source adapters and
//! query gates be exercised without an output device.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rodio::{MixerDeviceSink, Source};

use super::super::balance::BalanceSource;
use super::super::equalizer::{EqSettings, EqSnapshot, EqSource};
use super::super::meter::{MeterSource, SpectrumMeter};
use super::super::preview::{DecodedPreview, FetchedAudio};
use super::super::{PlaybackFormat, Spectrum};
use super::format::{duration_for_source, format_for_source};
use super::seek::{clamp_seek, seek_failure_report, seek_player};
use super::worker::WorkerPlayer;

/// Reports `meter`'s live spectrum only once the player holds a preview.
///
/// `loaded` is the player's format cell: it is set only after a preview is
/// appended, so an unloaded player (before its append, or after a stop)
/// reports nothing rather than a window that still holds older audio.
pub(in crate::audio) fn spectrum_for_loaded_player(
    loaded: bool,
    meter: &SpectrumMeter,
) -> Option<Spectrum> {
    loaded.then(|| meter.take())
}

/// The production [`WorkerPlayer`]: a `rodio::Player` plus the balance and
/// equalizer shared with the source adapters wrapping each preview it appends.
pub(in crate::audio) struct RodioPlayer {
    player: rodio::Player,
    /// The sink the player's mixer feeds, when this player opened one. The
    /// cpal stream stops when its sink drops, so the player keeps it alive
    /// beside the mixer; the device-less test constructor leaves it absent.
    _sink: Option<MixerDeviceSink>,
    balance: Arc<AtomicU32>,
    equalizer: Arc<EqSettings>,
    /// The format of the preview appended to this player, set by the latest
    /// append. Each played track builds a fresh player, but a gapless advance
    /// appends the next preview to the live one, so the cell updates with
    /// every append instead of being set once. The outer option says a
    /// preview is loaded; the inner one is absent for a streaming append,
    /// which has no sample rate, channel count, or bitrate to report.
    format: Mutex<Option<Option<PlaybackFormat>>>,
    /// The appended preview's own length, set beside the format by the latest
    /// append. The outer option says a preview is loaded; the inner one can
    /// be absent even then, when the source cannot report a length.
    duration: Mutex<Option<Option<Duration>>>,
    /// The mono window every sample this player pulls is recorded into for
    /// the LCD visualizer.
    spectrum: Arc<SpectrumMeter>,
}

impl RodioPlayer {
    /// Builds a player around an already opened `rodio::Player` and keeps
    /// `sink` alive beside it, so the device's stream stays open as long as
    /// the player does. Production builds every player through here.
    pub(in crate::audio) fn with_device(player: rodio::Player, sink: MixerDeviceSink) -> Self {
        Self {
            player,
            _sink: Some(sink),
            balance: Arc::new(AtomicU32::new(0.0_f32.to_bits())),
            equalizer: Arc::new(EqSettings::default()),
            format: Mutex::new(None),
            duration: Mutex::new(None),
            spectrum: Arc::new(SpectrumMeter::default()),
        }
    }

    /// Overwrites `cell` with `value`, so a gapless advance's second append
    /// reports the new preview's own format and length. A poisoned lock keeps
    /// the guard value, matching the seam's other mutex reads.
    fn store_cell<T>(cell: &Mutex<Option<T>>, value: Option<T>) {
        *cell.lock().unwrap_or_else(PoisonError::into_inner) = value;
    }

    /// Reads one of the two cells above, poisoned locks keeping the guard.
    fn load_cell<T: Clone>(cell: &Mutex<Option<T>>) -> Option<T> {
        cell.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Wraps `source` in the meter and equalizer chain and appends it, setting
    /// the format and length cells from the source itself. Production appends
    /// a decoded preview through here; keeping the chain generic lets a test
    /// drive the same wiring with an in-memory source.
    pub(in crate::audio) fn append_source<S>(&self, source: S, encoded_bytes: u64)
    where
        S: Source<Item = f32> + Send + 'static,
    {
        Self::store_cell(
            &self.format,
            Some(Some(format_for_source(&source, encoded_bytes))),
        );
        Self::store_cell(&self.duration, Some(duration_for_source(&source)));
        self.append_wrapped(source);
    }

    /// Appends `source` behind the meter, equalizer, and balance adapters
    /// without touching the cells, so the two append kinds share the wiring
    /// and differ only in what they report.
    fn append_wrapped<S>(&self, source: S)
    where
        S: Source<Item = f32> + Send + 'static,
    {
        let metered = MeterSource::new(source, Arc::clone(&self.spectrum));
        let equalized = EqSource::new(metered, Arc::clone(&self.equalizer));
        self.player
            .append(BalanceSource::new(equalized, Arc::clone(&self.balance)));
    }
}

#[cfg(test)]
impl RodioPlayer {
    /// Builds a player without an output device, sharing `spectrum` with the
    /// caller and returning the queue its appended audio is pulled from. The
    /// format cell stays empty until an append, as it does in production.
    pub(in crate::audio) fn without_device(
        spectrum: Arc<SpectrumMeter>,
    ) -> (Self, rodio::queue::SourcesQueueOutput) {
        let (player, queue) = rodio::Player::new();
        (
            Self {
                player,
                _sink: None,
                balance: Arc::new(AtomicU32::new(0.0_f32.to_bits())),
                equalizer: Arc::new(EqSettings::default()),
                format: Mutex::new(None),
                duration: Mutex::new(None),
                spectrum,
            },
            queue,
        )
    }

    /// Sets the format cell the way an append does, without needing a decoded
    /// preview.
    pub(in crate::audio) fn mark_loaded_for_test(&self) {
        Self::store_cell(
            &self.format,
            Some(Some(PlaybackFormat {
                sample_rate_hz: 44_100,
                channels: 1,
                bitrate_kbps: None,
            })),
        );
    }
}

impl WorkerPlayer for RodioPlayer {
    type Preview = FetchedAudio;

    fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume);
    }

    fn set_balance(&self, balance: f32) {
        self.balance.store(balance.to_bits(), Ordering::Relaxed);
    }

    fn seek_by(&self, offset_secs: i64) {
        seek_player(&self.player, offset_secs);
    }

    fn seek_to(&self, position: Duration) {
        let target = clamp_seek(position, self.duration());
        if let Err(error) = self.player.try_seek(target) {
            eprintln!("{}", seek_failure_report(target, &error));
        }
    }

    fn position(&self) -> Duration {
        self.player.get_pos()
    }

    fn duration(&self) -> Option<Duration> {
        Self::load_cell(&self.duration).flatten()
    }

    fn playback_format(&self) -> Option<PlaybackFormat> {
        Self::load_cell(&self.format).flatten()
    }

    fn spectrum(&self) -> Option<Spectrum> {
        // The format cell is set only after a preview is appended, so a player
        // without one (before its append, or after a stop) reports nothing
        // rather than a window that still holds older audio.
        spectrum_for_loaded_player(Self::load_cell(&self.format).is_some(), &self.spectrum)
    }

    fn is_finished(&self) -> bool {
        // `empty` also holds before a preview is ever appended, so the format
        // gate keeps a fresh player from reporting a finished preview.
        Self::load_cell(&self.format).is_some() && self.player.empty()
    }

    fn set_equalizer(&self, equalizer: EqSnapshot) {
        self.equalizer.store(equalizer);
    }

    fn append(&self, preview: Self::Preview) {
        match preview {
            // Read the format and length from the decoded source before moving
            // it into the adapter chain; the encoded length comes from the
            // download so the format can report the bitrate. A fresh player
            // per track sets each cell once.
            FetchedAudio::Decoded(DecodedPreview {
                source,
                encoded_bytes,
                ..
            }) => self.append_source(source, encoded_bytes),
            // A stream has no known length and no encoded size to divide by,
            // so the length cell reports none and the format cell is left
            // empty inside the loaded flag. The spectrum still flows from the
            // appended source, and the stream ends only when the server
            // closes, which is when the finished gate may answer true.
            FetchedAudio::Streaming(stream) => {
                Self::store_cell(&self.format, Some(None));
                Self::store_cell(&self.duration, Some(None));
                self.append_wrapped(stream.source);
            }
        }
    }

    fn pause(&self) {
        self.player.pause();
    }

    fn play(&self) {
        self.player.play();
    }

    fn stop(&self) {
        self.player.stop();
    }
}
