//! Coverage for the spectrum meter and its source adapter: the ten-band
//! Goertzel analysis, the fine analyzer's log-spaced bins, the per-column
//! waveform decimation, and `MeterSource`'s batching, downmix, seek, and
//! clear behavior on the recording ring.

use super::*;

// A 1 kHz tone must win the band centered on 1 kHz, with every other band
// lower, and silence must read all zeros.
#[test]
fn spectrum_bands_peak_at_the_matching_band_for_a_sine() {
    let bands = spectrum_bands(&sine_samples(1_000.0, 44_100, SPECTRUM_WINDOW), 44_100);
    let peak = bands[4];
    assert!(peak > 0.9, "the 1K band must read the tone, got {peak}");
    for (index, band) in bands.iter().enumerate() {
        if index != 4 {
            assert!(
                *band < peak,
                "band {index} ({band}) must stay below the 1K band ({peak})"
            );
        }
    }

    assert_eq!(
        spectrum_bands(&[0.0; SPECTRUM_WINDOW], 44_100),
        [0.0; BAND_COUNT]
    );
}

// An empty window has nothing to analyze, so the bands read zero rather than
// dividing by zero into NaN. An unreported (zero) sample rate reads zero too:
// every band sits at or above its Nyquist.
#[test]
fn spectrum_bands_read_zero_without_samples_or_a_sample_rate() {
    assert_eq!(spectrum_bands(&[], 44_100), [0.0; BAND_COUNT]);
    let tone = sine_samples(1_000.0, 44_100, SPECTRUM_WINDOW);
    assert_eq!(spectrum_bands(&tone, 0), [0.0; BAND_COUNT]);
}

// The fine analyzer divides 40 Hz..=20 kHz into ANALYZER_BINS log-spaced bins,
// so bin i spans 40 * r^i .. 40 * r^(i+1) with r = (20000/40)^(1/78) ~ 1.0829:
// its center is 40 * r^(i+0.5). A 1 kHz tone therefore lights bin 40 (center
// 1008 Hz) and an 8 kHz tone bin 66 (center 8000 Hz), each a tall bar, while
// every other column stays low — the fine, sharp field the reference capture's
// analyzer shows.
#[test]
fn spectrum_analyzer_bars_light_the_bin_matching_the_sine() {
    for (frequency, bin) in [(1_000.0, 40), (8_000.0, 66)] {
        let bars =
            spectrum_analyzer_bars(&sine_samples(frequency, 44_100, SPECTRUM_WINDOW), 44_100);
        assert_eq!(
            bars.iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.total_cmp(y))
                .unwrap()
                .0,
            bin,
            "a {frequency} Hz tone must light bin {bin} of {bars:?}"
        );
        assert!(
            bars[bin] > 0.7,
            "bin {bin} must read a {frequency} Hz tone, got {}",
            bars[bin]
        );
        for (index, bar) in bars.iter().enumerate() {
            if index != bin {
                assert!(
                    *bar < 0.2,
                    "bin {index} must stay low for a {frequency} Hz tone: {bars:?}"
                );
            }
        }
    }
}

// Silence, an empty window, and an unreported sample rate leave the analyzer
// field blank rather than dividing by zero into NaN, and a bin centered at or
// above Nyquist has no representable tone so it reads zero while a lower bin
// still detects the tone the source does carry.
#[test]
fn spectrum_analyzer_bars_read_zero_without_a_representable_tone() {
    assert_eq!(
        spectrum_analyzer_bars(&[0.0; SPECTRUM_WINDOW], 44_100),
        [0.0; ANALYZER_BINS]
    );
    assert_eq!(spectrum_analyzer_bars(&[], 44_100), [0.0; ANALYZER_BINS]);
    let tone = sine_samples(1_000.0, 44_100, SPECTRUM_WINDOW);
    assert_eq!(
        spectrum_analyzer_bars(&tone, 0),
        [0.0; ANALYZER_BINS],
        "an unreported sample rate must leave the field blank"
    );

    // The top bins' centers run up to 20 kHz, well above Nyquist at 22.05 kHz:
    // bin 71 centers at about 11.7 kHz, above the 11.025 kHz Nyquist there.
    let bars = spectrum_analyzer_bars(&sine_samples(1_000.0, 22_050, SPECTRUM_WINDOW), 22_050);
    for (index, bar) in bars.iter().enumerate() {
        if index >= 71 {
            assert_eq!(
                *bar, 0.0,
                "bin {index} is centered above Nyquist at 22050 Hz"
            );
        }
    }
    // Bin 40's center (1008 Hz) sits about 0.74 window bins off the 1 kHz tone,
    // so it reads roughly the sinc's 0.31 there rather than a full-scale bar,
    // and it is still the loudest column in the field.
    assert!(
        bars[40] > 0.25,
        "the 1 kHz bin must still detect a tone below Nyquist at 22050 Hz: {bars:?}"
    );
    assert_eq!(
        bars.iter()
            .enumerate()
            .max_by(|(_, x), (_, y)| x.total_cmp(y))
            .unwrap()
            .0,
        40,
        "the 1 kHz bin must stay the loudest column at 22050 Hz: {bars:?}"
    );
}

// A zero channel count cannot form a frame: the push is dropped, leaving the
// ring empty and the spectrum silent, and a later valid push still records.
#[test]
fn meter_push_ignores_a_zero_channel_count() {
    let meter = SpectrumMeter::default();
    meter.set_sample_rate(44_100);
    meter.push(0.8, 0);
    assert!(meter.recorded().is_empty());
    assert_eq!(meter.take().bands, [0.0; BAND_COUNT]);

    meter.push(0.5, 1);
    assert_eq!(meter.recorded(), vec![0.5]);
}

// A band at or above Nyquist has no representable tone, so it reads zero even
// while a lower tone the source does carry is still detected.
#[test]
fn spectrum_bands_zero_a_band_at_or_above_nyquist() {
    for sample_rate in [22_050, 32_000] {
        let bands = spectrum_bands(
            &sine_samples(1_000.0, sample_rate, SPECTRUM_WINDOW),
            sample_rate,
        );
        assert_eq!(
            bands[9], 0.0,
            "the 16K band is at or above Nyquist at {sample_rate} Hz"
        );
        assert!(
            bands[4] > 0.0,
            "the 1K band must still detect a tone below Nyquist at {sample_rate} Hz"
        );
    }
}

// The analysis walks the window once while carrying a state pair per
// frequency, so every frequency still reads its own tone: three tones at once
// each light the band they are centered on and barely register anywhere else,
// the same readings the tones would get one at a time.
#[test]
fn spectrum_bands_read_every_tone_in_a_mixed_window() {
    // 1 kHz, 3 kHz and 12 kHz at a third amplitude each, so a full-scale band
    // reading is 1/3.
    let samples: Vec<f32> = (0..SPECTRUM_WINDOW)
        .map(|index| {
            [1_000.0, 3_000.0, 12_000.0]
                .iter()
                .map(|frequency| {
                    (std::f32::consts::TAU * frequency * index as f32 / 44_100.0).sin() / 3.0
                })
                .sum()
        })
        .collect();
    let bands = spectrum_bands(&samples, 44_100);
    for band in [4, 5, 7] {
        assert!(
            bands[band] > 0.30,
            "band {band} must read its tone in a mixed window, got {}",
            bands[band]
        );
    }
    for (index, band) in bands.iter().enumerate() {
        if !matches!(index, 4 | 5 | 7) {
            assert!(
                *band < 0.05,
                "band {index} must stay quiet in a mixed window, got {band}"
            );
        }
    }

    // The fine field resolves the same way: 1 kHz lands in bin 40 and 8 kHz in
    // bin 66, each reading its own half-amplitude tone.
    let both: Vec<f32> = (0..SPECTRUM_WINDOW)
        .map(|index| {
            [1_000.0, 8_000.0]
                .iter()
                .map(|frequency| {
                    (std::f32::consts::TAU * frequency * index as f32 / 44_100.0).sin() / 2.0
                })
                .sum()
        })
        .collect();
    let bars = spectrum_analyzer_bars(&both, 44_100);
    // At 44.1 kHz a window bin is about 21.5 Hz, so bin 40's center (1008 Hz)
    // sits about 0.37 window bins off the 1 kHz tone and reads about 0.39 of
    // its 0.5 amplitude rather than 0.5.
    assert!(bars[40] > 0.35, "bin 40 must read the 1 kHz tone: {bars:?}");
    assert!(bars[66] > 0.45, "bin 66 must read the 8 kHz tone: {bars:?}");
    for (index, bar) in bars.iter().enumerate() {
        if index != 40 && index != 66 {
            assert!(
                *bar < 0.10,
                "bin {index} must stay quiet with two tones present, got {bar}"
            );
        }
    }
}

// The meter adapter must not alter the audio: every sample it records is also
// returned, it delegates its source's format and length, and a seek clears the
// window so pre-seek audio is not analyzed at the new position.
#[test]
fn meter_source_passes_samples_through_and_records_their_spectrum() {
    let sine = sine_samples(1_000.0, 44_100, SPECTRUM_WINDOW);
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        sine.clone(),
    );
    let expected_channels = buffer.channels().get();
    let expected_rate = buffer.sample_rate().get();
    let expected_duration = buffer.total_duration();
    let expected_hint = buffer.size_hint();
    let meter = Arc::new(SpectrumMeter::default());
    let mut source = MeterSource::new(buffer, Arc::clone(&meter));

    assert_eq!(source.channels().get(), expected_channels);
    assert_eq!(source.sample_rate().get(), expected_rate);
    assert_eq!(source.total_duration(), expected_duration);
    assert_eq!(source.size_hint(), expected_hint);

    let pulled: Vec<f32> = source.by_ref().collect();
    assert_eq!(pulled, sine, "the meter must return every sample unchanged");
    let recorded = meter.take();
    assert!(
        recorded.bands[4] > 0.9,
        "the recorded samples must peak at the sine's band"
    );
    assert!(
        recorded.bars[40] > 0.7,
        "the same window must light the analyzer's 1 kHz column, got {:?}",
        recorded.bars
    );

    source.try_seek(Duration::ZERO).unwrap();
    let cleared = meter.take();
    assert_eq!(
        cleared.bands, [0.0; BAND_COUNT],
        "a seek must clear the recorded window"
    );
    assert_eq!(
        cleared.bars, [0.0; ANALYZER_BINS],
        "a seek must clear the analyzer field too"
    );
}

// A failed seek leaves playback where it was, so the meter must not clear the
// window it recorded from the audio still playing. The source above always
// seeks successfully, so nothing reached `try_seek`'s `?` and this pins that
// the clear follows a successful inner seek rather than running first.
#[test]
fn meter_source_failed_seek_keeps_the_recorded_window() {
    let samples = vec![0.5, -0.5, 0.25, -0.25];
    let meter = Arc::new(SpectrumMeter::default());
    let mut source = MeterSource::new(SeekableSource::failing(samples), Arc::clone(&meter));

    // Reading to the end flushes the source's pending batch, the same way the
    // last pull before a preview ends does.
    let _: Vec<f32> = source.by_ref().collect();
    let before = meter.recorded();
    assert!(
        !before.is_empty(),
        "the meter must record the samples it pulled"
    );

    assert!(
        source.try_seek(Duration::ZERO).is_err(),
        "a failed inner seek must be reported to the caller"
    );
    assert_eq!(
        meter.recorded(),
        before,
        "a failed seek must leave the recorded window intact"
    );
}

// A full batch reaches the ring before the source ends, so a live preview's
// spectrum poll sees recent audio instead of only what a finished source
// flushed. The batch size is the meter's own, and the first batch's samples
// are mono (one channel), so each one is recorded as itself.
#[test]
fn meter_source_flushes_each_full_batch() {
    let total = METER_PUSH_BATCH * 2;
    let samples: Vec<f32> = (0..total).map(|index| index as f32).collect();
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        samples.clone(),
    );
    let meter = Arc::new(SpectrumMeter::default());
    let mut source = MeterSource::new(buffer, Arc::clone(&meter));

    source.by_ref().take(METER_PUSH_BATCH).for_each(drop);
    assert_eq!(
        meter.recorded(),
        samples[..METER_PUSH_BATCH].to_vec(),
        "a full batch must be recorded before the source ends"
    );

    let _: Vec<f32> = source.by_ref().collect();
    assert_eq!(
        meter.recorded(),
        samples,
        "the final partial batch must be flushed when the source ends"
    );
}

// A batch boundary can fall inside an interleaved frame (the last of the 64
// samples fills only part of it), so the downmix state must carry across the
// flush instead of restarting: a 3-channel source's mono window has one value
// per completed frame, each the average of that frame's samples.
#[test]
fn meter_source_batches_carry_a_split_frame_across_the_boundary() {
    let total = METER_PUSH_BATCH + 2;
    let samples: Vec<f32> = (0..total).map(|index| index as f32).collect();
    let expected: Vec<f32> = samples
        .chunks(3)
        .map(|frame| frame.iter().sum::<f32>() / 3.0)
        .collect();
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(3).unwrap(),
        SampleRate::new(44_100).unwrap(),
        samples,
    );
    let meter = Arc::new(SpectrumMeter::default());
    let mut source = MeterSource::new(buffer, Arc::clone(&meter));

    let _: Vec<f32> = source.by_ref().collect();
    assert_eq!(
        meter.recorded(),
        expected,
        "each frame must be downmixed once, even when a batch splits it"
    );
}

// The meter ring keeps only the newest `SPECTRUM_WINDOW` mono samples, in
// play order: once more samples arrive than fit, the oldest are overwritten
// and `chronological` must start at the first sample still held rather than
// serve the ring's storage order. `spectrum_bands` analyzes this order, so a
// full ring must follow the live signal instead of a rotated window.
#[test]
fn meter_window_keeps_the_newest_samples_in_play_order() {
    let total = SPECTRUM_WINDOW + 5;
    let samples: Vec<f32> = (0..total).map(|index| index as f32).collect();
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        samples.clone(),
    );
    let meter = Arc::new(SpectrumMeter::default());
    let mut source = MeterSource::new(buffer, Arc::clone(&meter));

    assert_eq!(source.by_ref().count(), total);

    assert_eq!(
        meter.recorded(),
        samples[total - SPECTRUM_WINDOW..].to_vec(),
        "a full ring must serve the newest window in play order"
    );
}

// A seek must not reset the partial downmix frame: rodio leaves the next
// sample on the same channel as before the seek, so the frame spanning the
// seek stays in phase instead of pairing a right sample with the next left.
#[test]
fn meter_source_seek_keeps_the_downmix_phase() {
    let samples = vec![0.5, 0.25, 0.9, 0.1];
    let meter = Arc::new(SpectrumMeter::default());
    let mut source = MeterSource::new(SeekableSource::new(samples), Arc::clone(&meter));

    assert_eq!(source.next(), Some(0.5), "the first sample opens a frame");
    source.try_seek(Duration::ZERO).unwrap();
    assert_eq!(
        source.by_ref().collect::<Vec<_>>(),
        vec![0.25, 0.9, 0.1],
        "the seek must leave the next sample on the right channel"
    );
    assert_eq!(
        meter.recorded(),
        vec![0.375, 0.5],
        "the partial frame must stay in phase across the seek"
    );
}

// A seek discards the recorded window but keeps the partial frame (the
// existing downmix-phase test leaves the ring empty, so it never pins that
// `clear` also resets the ring's write cursor). Three mono samples leave the
// cursor at slot 3; a clear must reset it, so the first sample recorded
// afterwards lands in slot 0 rather than leaving slot 0 holding pre-clear
// audio for `recorded` to serve.
#[test]
fn meter_clear_resets_the_ring_write_cursor() {
    let meter = SpectrumMeter::default();
    meter.set_sample_rate(44_100);
    meter.push(0.5, 1);
    meter.push(0.5, 1);
    meter.push(0.5, 1);
    assert_eq!(meter.recorded(), vec![0.5, 0.5, 0.5]);

    meter.clear();
    assert!(meter.recorded().is_empty(), "clear must empty the ring");

    meter.push(0.9, 1);
    assert_eq!(
        meter.recorded(),
        vec![0.9],
        "the first sample after a clear must overwrite slot 0"
    );
}

// The scope's waveform decimates the window to one sample per analyzer column,
// oldest first, keeping each decimation point's real amplitude around zero; it
// clamps out-of-range samples to -1.0..=1.0 and maps NaN to silence.
#[test]
fn spectrum_waveform_decimates_one_sample_per_column() {
    let samples: Vec<f32> = (0..780).map(|index| index as f32 / 1000.0).collect();
    let wave = spectrum_waveform(&samples);
    assert_eq!(wave.len(), ANALYZER_BINS);
    assert_eq!(wave[0], 0.0, "the first column takes the oldest sample");
    assert_eq!(wave[1], 0.01, "each column steps ten samples ahead");
    assert_eq!(wave[77], 0.77, "the last column takes its decimation point");

    let edge = spectrum_waveform(&[1.5, -2.0, f32::NAN]);
    assert_eq!(edge[0], 1.0, "an over-loud sample clamps to 1.0");
    assert_eq!(edge[26], -1.0, "an over-quiet sample clamps to -1.0");
    assert_eq!(edge[52], 0.0, "NaN draws silence");
    assert_eq!(edge[77], 0.0, "a short window still spreads its samples");
    assert_eq!(spectrum_waveform(&[]), [0.0; ANALYZER_BINS]);
}
