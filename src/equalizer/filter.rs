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
mod tests {
    use super::{BAND_COUNT, BAND_Q, BandFilter, Biquad};
    // Zero-gain bands and bands at or above Nyquist are pass-throughs, so the
    // filter packs only the sections that shape the sound: a flat curve keeps
    // no active section, and a mixed one keeps exactly its non-zero, in-band
    // gains in band order. This is the per-sample work the audio thread skips,
    // while the existing curve tests pin that the kept sections still shape
    // their own frequencies.
    #[test]
    fn zero_gain_and_above_nyquist_bands_are_left_out_of_the_active_chain() {
        let mut flat = BandFilter::new(44_100);
        flat.set_curve(true, 0.0, &[0.0; BAND_COUNT]);
        assert_eq!(flat.active_bands, 0);

        let mut bands = [0.0; BAND_COUNT];
        bands[1] = 5.0;
        bands[3] = -5.0;
        bands[5] = 0.0;
        bands[9] = 8.0;
        let mut mixed = BandFilter::new(22_050);
        mixed.set_curve(true, 0.0, &bands);
        // 12 and 16 kHz sit above this source's Nyquist, so only bands 1 and 3
        // remain; band 5's zero gain was already skipped.
        assert_eq!(mixed.active_bands, 2);
        assert_eq!(
            mixed.bands[0].b0,
            Biquad::peaking(22_050.0, 170.0, BAND_Q, 5.0).b0
        );
        assert_eq!(
            mixed.bands[1].b0,
            Biquad::peaking(22_050.0, 600.0, BAND_Q, -5.0).b0
        );
    }

    #[test]
    fn band_filter_disabled_returns_samples_unchanged() {
        let mut filter = BandFilter::new(44_100);
        for sample in [0.0, 0.5, -0.25, 1.0, -1.0] {
            assert_eq!(filter.process(sample), sample);
        }
    }

    // Toggling the equalizer off must bypass the stored curve, not merely
    // skip a flat one: shared state keeps the preamp and band gains while
    // enabled is false, so a filter that applied the gain before checking
    // enabled would keep boosting a preview the user switched off. The test
    // above starts from `new`'s flat preamp, which cannot tell that order
    // apart; this one first runs the curve enabled and then disables it with
    // the same non-zero gains.
    #[test]
    fn band_filter_disabled_bypasses_a_non_zero_stored_curve() {
        let mut filter = BandFilter::new(44_100);
        filter.set_curve(true, 6.020_6, &gain_curve(4, 12.0));
        // Let the enabled filter record state, as it would during playback.
        let _ = filter.process(1.0);

        filter.set_curve(false, 6.020_6, &gain_curve(4, 12.0));
        for sample in [0.0, 0.5, -0.25, 1.0, -1.0] {
            assert_eq!(filter.process(sample), sample);
        }
    }

    #[test]
    fn band_filter_enabled_flat_curve_passes_samples_through() {
        let mut filter = BandFilter::new(44_100);
        filter.set_curve(true, 0.0, &[0.0; BAND_COUNT]);
        for sample in [0.0, 0.5, -0.25, 1.0, -1.0] {
            assert!((filter.process(sample) - sample).abs() < 1e-6);
        }
    }

    // Changing the curve while audio plays must clear the filters' internal
    // state, not just rebuild their coefficients: otherwise the old curve's
    // ringing carries into the new one. Drive an impulse through a boosted
    // band, then switch to a flat curve and prove the next output matches a
    // freshly built flat filter instead of continuing the old ringing.
    #[test]
    fn band_filter_set_curve_clears_the_previous_curves_ringing() {
        let mut filter = BandFilter::new(44_100);
        filter.set_curve(true, 0.0, &gain_curve(4, 12.0));

        let _ = filter.process(1.0);
        assert_ne!(
            filter.process(0.0),
            0.0,
            "the boosted band must leave ringing state to clear"
        );

        filter.set_curve(true, 0.0, &[0.0; BAND_COUNT]);
        let mut fresh = BandFilter::new(44_100);
        fresh.set_curve(true, 0.0, &[0.0; BAND_COUNT]);
        assert_eq!(
            filter.process(0.0),
            fresh.process(0.0),
            "a changed curve must start from silence, not the old curve's ring"
        );
    }

    // The band sliders are useless if the filters ignore their gain, and a
    // sign error would make a boost cut. Drive a 1 kHz sine through the 1 kHz
    // band with +12 dB and -12 dB and compare the settled RMS with the input's.
    #[test]
    fn band_filter_boost_and_cut_at_the_center_frequency() {
        let input_rms = settled_sine_rms(&mut BandFilter::new(44_100), 1_000.0);
        let mut boost = BandFilter::new(44_100);
        boost.set_curve(true, 0.0, &gain_curve(4, 12.0));
        let mut cut = BandFilter::new(44_100);
        cut.set_curve(true, 0.0, &gain_curve(4, -12.0));

        assert!(
            settled_sine_rms(&mut boost, 1_000.0) > input_rms * 2.0,
            "a +12 dB band must raise a centered sine's RMS"
        );
        assert!(
            settled_sine_rms(&mut cut, 1_000.0) < input_rms * 0.5,
            "a -12 dB band must lower a centered sine's RMS"
        );
    }

    // A preview decoded at 22.05 kHz has a Nyquist of 11.025 kHz, below the
    // 12, 14, and 16 kHz bands. Building peaking sections there puts their
    // poles outside the unit circle, so the output diverges. Those bands must
    // become pass-throughs instead, leaving the rest of the curve intact.
    #[test]
    fn band_filter_skips_bands_at_or_above_nyquist() {
        let mut bands = [0.0; BAND_COUNT];
        bands[7] = 12.0;
        bands[8] = 12.0;
        bands[9] = 12.0;
        let mut filter = BandFilter::new(22_050);
        filter.set_curve(true, 0.0, &bands);

        for sample in [0.0, 0.5, -0.25, 1.0, -1.0] {
            let output = filter.process(sample);
            assert!(output.is_finite(), "unstable filter produced {output}");
            assert!((output - sample).abs() < 1e-6);
        }
    }

    // The Nyquist guard is `>=`: at 24 kHz the 12 kHz band sits exactly at
    // Nyquist, where a peaking section degenerates (sin(pi) is zero), so it
    // must be a pass-through while the 6 kHz band below it still applies.
    #[test]
    fn band_filter_treats_a_band_exactly_at_nyquist_as_pass_through() {
        let mut at_nyquist = BandFilter::new(24_000);
        at_nyquist.set_curve(true, 0.0, &gain_curve(7, 12.0));
        for sample in [0.0, 0.5, -0.25, 1.0, -1.0, 0.75] {
            assert_eq!(at_nyquist.process(sample), sample);
        }

        let mut below = BandFilter::new(24_000);
        below.set_curve(true, 0.0, &gain_curve(6, 12.0));
        let _ = below.process(1.0);
        assert_ne!(below.process(0.0), 0.0, "the 6 kHz band must still apply");
    }

    // Each slider must shape its own band: boosting the 1 kHz band by 12 dB
    // must leave a 60 Hz sine nearly untouched, so a mixed-up band index
    // (or wrong center frequency) would show as a changed far-away level.
    #[test]
    fn band_filter_boost_leaves_a_distant_frequency_alone() {
        let input_rms = settled_sine_rms(&mut BandFilter::new(44_100), 60.0);
        let mut boost = BandFilter::new(44_100);
        boost.set_curve(true, 0.0, &gain_curve(4, 12.0));

        let ratio = settled_sine_rms(&mut boost, 60.0) / input_rms;
        assert!(
            (0.9..1.1).contains(&ratio),
            "60 Hz level changed by {ratio}"
        );
    }

    #[test]
    fn band_filter_preamp_is_a_flat_gain() {
        let mut filter = BandFilter::new(44_100);
        filter.set_curve(true, 6.020_6, &[0.0; BAND_COUNT]);

        assert!((filter.process(0.25) - 0.5).abs() < 1e-4);
        assert!((filter.process(-0.25) + 0.5).abs() < 1e-4);
    }

    fn gain_curve(band: usize, gain: f32) -> [f32; BAND_COUNT] {
        let mut bands = [0.0; BAND_COUNT];
        bands[band] = gain;
        bands
    }

    /// The RMS of `frequency`'s sine after the filter has settled, skipping the
    /// first half of the samples so the transient does not dominate.
    fn settled_sine_rms(filter: &mut BandFilter, frequency: f32) -> f32 {
        const SAMPLE_RATE: f32 = 44_100.0;
        const TOTAL: usize = 16_384;
        const SETTLE: usize = TOTAL / 2;
        let mut sum = 0.0;
        let mut count = 0;
        for index in 0..TOTAL {
            let sample =
                (2.0 * std::f32::consts::PI * frequency * index as f32 / SAMPLE_RATE).sin();
            let output = filter.process(sample);
            if index >= SETTLE {
                sum += output * output;
                count += 1;
            }
        }
        (sum / count as f32).sqrt()
    }
}
