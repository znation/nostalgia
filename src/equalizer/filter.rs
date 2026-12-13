//! The equalizer's signal processing: [`BandFilter`], one channel's packed
//! non-zero peaking biquads plus the preamp. The band centers it reads live in
//! the parent module's data model.

use super::{BAND_COUNT, BAND_HZ};

/// The Q (bandwidth) of every peaking filter: roughly one octave, the width
/// Winamp's ten-band equalizer uses.
const BAND_Q: f32 = 1.41;

/// One channel's ten-band equalizer: an RBJ peaking biquad per non-zero band
/// plus the preamp gain, rebuilt whenever the curve changes.
///
/// The audio output keeps one filter per channel, so each channel's filter
/// state stays independent. A disabled filter returns every sample unchanged;
/// an enabled flat curve is also a pass-through within floating-point error.
pub struct BandFilter {
    sample_rate: u32,
    enabled: bool,
    preamp_gain: f32,
    /// The active peaking sections, packed from index 0 in band order. Bands
    /// whose gain is zero are transparent by construction, so they are left
    /// out rather than spending a biquad pass on every sample.
    bands: [Biquad; BAND_COUNT],
    /// How many entries of `bands` are active sections.
    active_bands: usize,
}

impl BandFilter {
    /// Builds a disabled, flat filter for a source at `sample_rate` hertz.
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        let mut filter = Self {
            sample_rate,
            enabled: false,
            preamp_gain: 1.0,
            bands: [Biquad::flat(); BAND_COUNT],
            active_bands: 0,
        };
        filter.set_curve(false, 0.0, &[0.0; BAND_COUNT]);
        filter
    }

    /// Rebuilds the active bands' coefficients for `enabled`, the preamp gain
    /// in decibels, and the ten band gains in decibels, then clears the filter
    /// state so a changed curve starts from silence rather than carrying the
    /// old curve's ringing.
    ///
    /// A zero-gain band is a pass-through and is left out of the active chain,
    /// so `process` skips it rather than running a biquad whose output would
    /// only differ by floating-point rounding. A band whose center is at or
    /// above the source's Nyquist frequency (half its sample rate) is likewise
    /// left out: a peaking section built above Nyquist has poles outside the
    /// unit circle and would blow up the output. Sources below 32 kHz
    /// therefore lose the bands above their usable range rather than becoming
    /// unstable.
    pub fn set_curve(&mut self, enabled: bool, preamp_db: f32, bands_db: &[f32; BAND_COUNT]) {
        self.enabled = enabled;
        self.preamp_gain = 10.0_f32.powf(preamp_db / 20.0);
        let rate = self.sample_rate as f32;
        let nyquist = rate / 2.0;
        let mut active_bands = 0;
        for (frequency, gain_db) in BAND_HZ.iter().zip(bands_db.iter()) {
            // A zero-gain peaking section is a pass-through, and a band at or
            // above Nyquist must be one; neither earns a per-sample filter
            // pass. Packing the remaining sections keeps `process` walking
            // only the bands that actually shape the sound.
            if *frequency >= nyquist || *gain_db == 0.0 {
                continue;
            }
            self.bands[active_bands] = Biquad::peaking(rate, *frequency, BAND_Q, *gain_db);
            active_bands += 1;
        }
        self.active_bands = active_bands;
    }

    /// Applies the preamp and every band filter to one sample. A disabled
    /// filter returns `sample` unchanged.
    #[must_use]
    pub fn process(&mut self, sample: f32) -> f32 {
        if !self.enabled {
            return sample;
        }
        // A zero-dB preamp is a unity gain: skip the multiply as well as the
        // zero-gain bands rather than paying per-sample arithmetic that cannot
        // change the sample.
        let mut output = if self.preamp_gain == 1.0 {
            sample
        } else {
            sample * self.preamp_gain
        };
        for filter in &mut self.bands[..self.active_bands] {
            output = filter.process(output);
        }
        output
    }
}

/// A direct-form-II-transposed biquad section.
#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    /// The identity section, used before [`BandFilter::set_curve`] builds the
    /// real coefficients.
    fn flat() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    /// An RBJ peaking-EQ section centered at `frequency` with bandwidth `q`
    /// and `gain_db` decibels of boost (or cut).
    fn peaking(sample_rate: f32, frequency: f32, q: f32, gain_db: f32) -> Self {
        let amplitude = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * std::f32::consts::PI * frequency / sample_rate;
        let alpha = omega.sin() / (2.0 * q);
        let cos = omega.cos();
        let a0 = 1.0 + alpha / amplitude;
        Self {
            b0: (1.0 + alpha * amplitude) / a0,
            b1: (-2.0 * cos) / a0,
            b2: (1.0 - alpha * amplitude) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha / amplitude) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    /// Filters one sample, updating the section's state.
    fn process(&mut self, sample: f32) -> f32 {
        let output = self.b0 * sample + self.z1;
        self.z1 = self.b1 * sample - self.a1 * output + self.z2;
        self.z2 = self.b2 * sample - self.a2 * output;
        output
    }
}

#[cfg(test)]
mod tests;
