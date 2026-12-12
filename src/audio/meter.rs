//! The preview spectrum meter: a mono ring of the samples the worker pulls,
//! the pure ten-band and fine-analyzer Goertzel analyses, and the source
//! adapter that feeds it.
//!
//! The LCD's visualizer draws the fine analyzer amplitudes this module
//! reports; the ten-band amplitudes stay beside them. The meter is
//! observational only: [`MeterSource`] hands every sample to its inner source
//! unchanged, so the equalizer, balance, and output hear exactly what they
//! would without it.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{Sample, Source};

use super::delegate::{forward_size_hint, forward_source_reads};
use crate::clamp::clamp_with_nan_fallback;
use crate::equalizer::{BAND_COUNT, BAND_HZ};

/// The number of mono samples the meter analyzes, about 46 ms at 44.1 kHz.
///
/// A fixed window keeps the analysis length (and so the Goertzel cost) bounded
/// no matter how long the preview runs, and the ring only analyzes the newest
/// audio, so the bars follow the live signal rather than the whole track.
pub const SPECTRUM_WINDOW: usize = 2048;

/// The number of analyzer columns the LCD draws: one per column of the
/// reference capture's analyzer field, each one pixel wide at one-pixel
/// pitch. Derived from the measured field in
/// `winamp-screenshots/winamp-2.x-stack.png`, so a wider or narrower field
/// changes this one constant.
pub const ANALYZER_BINS: usize = 78;

/// The analyzer's lowest band edge, in hertz. Below it the analyzer has fewer
/// than one window bin of resolution, and the reference field shows no bars.
const ANALYZER_MIN_HZ: f32 = 40.0;

/// The analyzer's highest band edge, in hertz: the top of the audio band the
/// reference field reaches. Bands at or above Nyquist read zero.
const ANALYZER_MAX_HZ: f32 = 20_000.0;

/// The loaded preview's live spectrum: the ten equalizer amplitudes plus the
/// fine analyzer amplitudes the LCD draws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spectrum {
    /// The per-band amplitudes, each in `0.0..=1.0` and in
    /// [`crate::equalizer::BAND_HZ`] order.
    pub bands: [f32; BAND_COUNT],
    /// The per-analyzer-bin amplitudes, each in `0.0..=1.0`, low frequency
    /// first, one entry per analyzer column the LCD draws.
    pub bars: [f32; ANALYZER_BINS],
    /// The oscilloscope's waveform, oldest sample first: one sample per
    /// analyzer column, each in `-1.0..=1.0` around silence's zero.
    pub wave: [f32; ANALYZER_BINS],
}

impl Default for Spectrum {
    /// A silent spectrum: every band and every analyzer bin at zero. Lets a
    /// test or caller state only the levels it cares about.
    fn default() -> Self {
        Self {
            bands: [0.0; BAND_COUNT],
            bars: [0.0; ANALYZER_BINS],
            wave: [0.0; ANALYZER_BINS],
        }
    }
}

/// The shared window the audio thread writes and the UI poll reads.
///
/// The ring is behind a `Mutex` and the sample rate in an atomic: the audio
/// thread pushes one sample at a time, while a query copies the ring under
/// the lock and runs the Goertzel analysis after releasing it. A poisoned
/// lock is recovered rather than panicking, matching the rest of the audio
/// seam.
#[derive(Debug)]
pub(super) struct SpectrumMeter {
    window: Mutex<SpectrumWindow>,
    sample_rate: AtomicU32,
}

impl Default for SpectrumMeter {
    fn default() -> Self {
        Self {
            window: Mutex::new(SpectrumWindow::default()),
            sample_rate: AtomicU32::new(0),
        }
    }
}

impl SpectrumMeter {
    /// Records the rate the next [`spectrum_bands`] and
    /// [`spectrum_analyzer_bars`] calls analyze at.
    pub(super) fn set_sample_rate(&self, sample_rate: u32) {
        self.sample_rate.store(sample_rate, Ordering::Relaxed);
    }

    /// Adds one interleaved sample, downmixing every complete frame to mono
    /// and overwriting the oldest mono sample once the ring is full.
    ///
    /// Production audio reaches the ring through [`Self::push_batch`]; this
    /// single-sample form is what the meter's own tests drive, so the downmix
    /// and ring rules stay testable without a source.
    #[cfg(test)]
    pub(super) fn push(&self, sample: f32, channels: u16) {
        if channels == 0 {
            return;
        }
        self.window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(sample, channels);
    }

    /// Adds `samples`, every one an interleaved sample at `channels` channels,
    /// under one lock. [`MeterSource`] hands its audio over in batches so the
    /// audio thread does not take the window's mutex once per sample; the
    /// ring's contents are the same as downmixing and recording each sample in
    /// order, including a frame split across two batches.
    pub(super) fn push_batch(&self, samples: &[f32], channels: u16) {
        if channels == 0 || samples.is_empty() {
            return;
        }
        let mut window = self
            .window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for &sample in samples {
            window.push(sample, channels);
        }
    }

    /// Copies the window in chronological order, then analyzes it outside the
    /// lock so the audio thread never waits on the Goertzel work.
    pub(super) fn take(&self) -> Spectrum {
        let sample_rate = self.sample_rate.load(Ordering::Relaxed);
        let samples = self
            .window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .chronological();
        Spectrum {
            bands: spectrum_bands(&samples, sample_rate),
            bars: spectrum_analyzer_bars(&samples, sample_rate),
            wave: spectrum_waveform(&samples),
        }
    }

    /// Empties the ring, so audio from before a seek is not analyzed with
    /// the position the seek landed on, while keeping the current interleaved
    /// frame's partial downmix: rodio leaves the next sample on the same
    /// channel after a seek, so resetting it would shift the frame's phase.
    pub(super) fn clear(&self) {
        self.window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    /// Copies the recorded mono window in chronological order, for tests.
    #[cfg(test)]
    pub(super) fn recorded(&self) -> Vec<f32> {
        self.window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .chronological()
    }
}

/// The ring plus the partial frame being downmixed into the next mono sample.
#[derive(Debug)]
struct SpectrumWindow {
    /// The mono samples, oldest overwritten once `len` reaches its capacity.
    samples: [f32; SPECTRUM_WINDOW],
    /// The slot the next mono sample overwrites.
    next: usize,
    /// How many slots hold audio: the window length once the ring has wrapped.
    len: usize,
    /// The running sum of the current interleaved frame's channels.
    downmix_sum: f32,
    /// How many of the current frame's channels have been summed.
    downmix_len: u16,
}

impl Default for SpectrumWindow {
    fn default() -> Self {
        Self {
            samples: [0.0; SPECTRUM_WINDOW],
            next: 0,
            len: 0,
            downmix_sum: 0.0,
            downmix_len: 0,
        }
    }
}

impl SpectrumWindow {
    fn push(&mut self, sample: f32, channels: u16) {
        self.downmix_sum += sample;
        self.downmix_len += 1;
        if self.downmix_len < channels {
            return;
        }
        let mono = self.downmix_sum / f32::from(channels);
        self.samples[self.next] = mono;
        self.next = (self.next + 1) % SPECTRUM_WINDOW;
        self.len = (self.len + 1).min(SPECTRUM_WINDOW);
        self.downmix_sum = 0.0;
        self.downmix_len = 0;
    }

    fn chronological(&self) -> Vec<f32> {
        let mut ordered = Vec::with_capacity(self.len);
        if self.len < SPECTRUM_WINDOW {
            ordered.extend_from_slice(&self.samples[..self.len]);
        } else {
            ordered.extend_from_slice(&self.samples[self.next..]);
            ordered.extend_from_slice(&self.samples[..self.next]);
        }
        ordered
    }

    fn clear(&mut self) {
        self.next = 0;
        self.len = 0;
        // Keep `downmix_sum`/`downmix_len`: rodio's seek leaves the next
        // sample on the same channel, so the partial frame stays in phase.
    }
}

/// How many interleaved samples [`MeterSource`] gathers before it hands them
/// to [`SpectrumMeter`] under one lock. The audio thread otherwise takes the
/// window's mutex once per sample — 88,200 times a second on a stereo 44.1 kHz
/// preview — while the ring only needs to be current within a few milliseconds
/// for the quarter-second spectrum poll. A batch of 64 is about 0.7 ms of
/// stereo audio, so a poll can lag the live signal by at most 63 of the
/// `2048`-sample analysis window's samples.
pub(super) const METER_PUSH_BATCH: usize = 64;

/// A [`Source`] adapter that records every sample into `meter` and returns it
/// unchanged, so the spectrum reflects the audio the worker actually pulls.
///
/// The samples are handed to the meter in [`METER_PUSH_BATCH`] batches, one
/// lock each, instead of one lock per sample; a partial batch is flushed when
/// the source ends or before a seek, so no pulled sample is dropped from the
/// window except the ones a successful seek discards with the rest of it.
pub(super) struct MeterSource<S> {
    inner: S,
    meter: Arc<SpectrumMeter>,
    pending: [f32; METER_PUSH_BATCH],
    pending_len: usize,
}

impl<S: Source> MeterSource<S> {
    /// Wraps `inner`, recording its sample rate for the analysis.
    pub(super) fn new(inner: S, meter: Arc<SpectrumMeter>) -> Self {
        meter.set_sample_rate(inner.sample_rate().get());
        Self {
            inner,
            meter,
            pending: [0.0; METER_PUSH_BATCH],
            pending_len: 0,
        }
    }

    /// Hands the gathered samples to the meter under one lock and empties the
    /// batch. Does nothing when no sample is waiting.
    fn flush(&mut self) {
        if self.pending_len == 0 {
            return;
        }
        self.meter.push_batch(
            &self.pending[..self.pending_len],
            self.inner.channels().get(),
        );
        self.pending_len = 0;
    }
}

impl<S: Source> Iterator for MeterSource<S> {
    type Item = Sample;

    fn next(&mut self) -> Option<Self::Item> {
        let Some(sample) = self.inner.next() else {
            // The preview ended: give the meter the samples still waiting so
            // the final window is complete for a poll after the last pull.
            self.flush();
            return None;
        };
        self.pending[self.pending_len] = sample;
        self.pending_len += 1;
        if self.pending_len == METER_PUSH_BATCH {
            self.flush();
        }
        Some(sample)
    }

    forward_size_hint!();
}

impl<S: Source> Source for MeterSource<S> {
    forward_source_reads!();

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        // Record the samples pulled before the seek first: their partial
        // interleaved frame must survive the seek (rodio leaves the next
        // sample on the same channel), and the meter's `clear` already keeps
        // that partial frame while discarding the analyzed window. Flushing
        // only after a successful seek would lose the pre-seek downmix when
        // the seek is refused.
        self.flush();
        self.inner.try_seek(pos)?;
        self.meter.clear();
        Ok(())
    }
}

/// Analyzes a mono window into one normalized amplitude per
/// [`crate::equalizer::BAND_HZ`] band.
///
/// Each band runs a Goertzel magnitude at its center frequency and normalizes
/// a full-scale sine to about `1.0` (`2 * magnitude / window length`). Bands
/// at or above Nyquist have no representable tone and read zero, as does
/// silence and an empty window. Pure, so the frequency mapping is testable
/// without an audio device.
pub(super) fn spectrum_bands(samples: &[f32], sample_rate: u32) -> [f32; BAND_COUNT] {
    let mut bands = [0.0; BAND_COUNT];
    if samples.is_empty() || sample_rate == 0 {
        return bands;
    }
    let nyquist = sample_rate as f32 / 2.0;
    // The band list and the amplitudes come from the same frequencies in the
    // same order, so zipping the bands that clear Nyquist onto them lines each
    // amplitude up with the band it was computed at.
    let below_nyquist = (0..BAND_COUNT).filter(move |index| BAND_HZ[*index] < nyquist);
    let centers = BAND_HZ
        .into_iter()
        .filter(move |frequency| *frequency < nyquist);
    for (index, amplitude) in below_nyquist.zip(goertzel_amplitudes(samples, centers, sample_rate))
    {
        bands[index] = amplitude.clamp(0.0, 1.0);
    }
    bands
}

/// The analyzer's band edges, low to high: [`ANALYZER_BINS`] plus one, each
/// bin spanning a constant frequency ratio.
fn analyzer_edges() -> [f32; ANALYZER_BINS + 1] {
    let ratio = (ANALYZER_MAX_HZ / ANALYZER_MIN_HZ).powf(1.0 / ANALYZER_BINS as f32);
    let mut edges = [0.0; ANALYZER_BINS + 1];
    for (index, edge) in edges.iter_mut().enumerate() {
        *edge = ANALYZER_MIN_HZ * ratio.powf(index as f32);
    }
    edges
}

/// Analyzes a mono window into one normalized amplitude per analyzer column,
/// low frequency first.
///
/// The bins divide `40 Hz..=20 kHz` into [`ANALYZER_BINS`] log-spaced bands —
/// the range the reference analyzer spans across its one-pixel columns — and
/// each bin reports the Goertzel magnitude at its band's center frequency,
/// normalized like [`spectrum_bands`]. A bin centered at or above Nyquist has
/// no representable tone and reads zero, as does silence and an empty window.
/// Pure, so the fine frequency mapping is testable without an audio device.
pub(super) fn spectrum_analyzer_bars(samples: &[f32], sample_rate: u32) -> [f32; ANALYZER_BINS] {
    let mut bars = [0.0; ANALYZER_BINS];
    if samples.is_empty() || sample_rate == 0 {
        return bars;
    }
    let nyquist = sample_rate as f32 / 2.0;
    let edges = analyzer_edges();
    // The edges are ascending, so the surviving centers are a prefix of the
    // columns and zipping them onto `bars` lines each amplitude up with its
    // column.
    let centers = edges
        .iter()
        .zip(&edges[1..])
        .map(|(low, high)| low.sqrt() * high.sqrt())
        .filter(move |center| *center < nyquist);
    for (bar, amplitude) in bars
        .iter_mut()
        .zip(goertzel_amplitudes(samples, centers, sample_rate))
    {
        *bar = amplitude.clamp(0.0, 1.0);
    }
    bars
}

/// The analyzer's oscilloscope waveform: one decimated sample per analyzer
/// column, oldest first, each clamped to `-1.0..=1.0` with NaN mapped to zero.
///
/// Each column takes the window sample at its own decimation point rather than
/// an average, so a column is a real sample's amplitude around silence's zero
/// (the scope's midline). An empty window reads all zeros. Pure, so the column
/// mapping is testable without an audio device.
pub(super) fn spectrum_waveform(samples: &[f32]) -> [f32; ANALYZER_BINS] {
    let mut wave = [0.0; ANALYZER_BINS];
    if samples.is_empty() {
        return wave;
    }
    for (column, sample) in wave.iter_mut().enumerate() {
        let index = column * samples.len() / ANALYZER_BINS;
        *sample = clamp_with_nan_fallback(samples[index], -1.0, 1.0, 0.0);
    }
    wave
}

/// The normalized Goertzel magnitude of each frequency in `frequencies` over
/// `samples`, in the order they are given.
///
/// One pass over the window carries a state pair per frequency, so analyzing
/// the meter's bands and analyzer columns costs two walks of the window per
/// poll rather than one walk per frequency — 88 walks while the analyzer spans
/// [`ANALYZER_BINS`] columns. The arithmetic per frequency is the same as running the
/// recurrence for that frequency alone, so each magnitude comes out bit for bit
/// the same.
fn goertzel_amplitudes(
    samples: &[f32],
    frequencies: impl Iterator<Item = f32>,
    sample_rate: u32,
) -> Vec<f32> {
    let scale = sample_rate as f32;
    let mut states: Vec<(f32, f32, f32)> = frequencies
        .map(|frequency| {
            let omega = 2.0 * std::f32::consts::PI * frequency / scale;
            (2.0 * omega.cos(), 0.0_f32, 0.0_f32)
        })
        .collect();
    for &sample in samples {
        for (coefficient, previous, before_previous) in states.iter_mut() {
            let current = *coefficient * *previous - *before_previous + sample;
            *before_previous = *previous;
            *previous = current;
        }
    }
    states
        .iter()
        .map(|(coefficient, previous, before_previous)| {
            let magnitude = (previous * previous + before_previous * before_previous
                - coefficient * previous * before_previous)
                .max(0.0)
                .sqrt();
            2.0 * magnitude / samples.len() as f32
        })
        .collect()
}
