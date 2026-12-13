use super::*;

// The status row's values come from the decoded source itself: a mono and a
// stereo preview must report their own channel counts and sample rates, and a
// source whose length is known also reports the bitrate computed from the
// encoded byte count.
#[test]
fn format_for_source_reads_sample_rate_and_channels() {
    let mono = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        vec![0.0_f32; 4],
    );
    assert_eq!(
        format_for_source(&mono, 0),
        PlaybackFormat {
            sample_rate_hz: 44_100,
            channels: 1,
            bitrate_kbps: None,
        }
    );

    let stereo = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(2).unwrap(),
        SampleRate::new(48_000).unwrap(),
        vec![0.0_f32; 4],
    );
    assert_eq!(
        format_for_source(&stereo, 0),
        PlaybackFormat {
            sample_rate_hz: 48_000,
            channels: 2,
            bitrate_kbps: None,
        }
    );

    // Two hertz, two channels, and 120 samples last 30 seconds; 960,000
    // encoded bytes over that span is 256 kbit/s.
    let known_length = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(2).unwrap(),
        SampleRate::new(2).unwrap(),
        vec![0.0_f32; 120],
    );
    assert_eq!(
        format_for_source(&known_length, 960_000).bitrate_kbps,
        Some(256)
    );
}

// 960,000 bytes is 7,680,000 bits; over 30 seconds that is 256 kbit/s, while
// a zero-length preview has no span to divide by.
#[test]
fn preview_bitrate_kbps_computes_encoded_bits_over_the_preview_length() {
    assert_eq!(
        preview_bitrate_kbps(960_000, Duration::from_secs(30)),
        Some(256)
    );
    assert_eq!(preview_bitrate_kbps(960_000, Duration::ZERO), None);
}

// The doc comment promises the nearest kilobit, not a truncation: 1000 bytes
// (8000 bits) over 3 ms is 2666.67 kbit/s and over 6 ms is 1333.33. A result
// wider than a u32 is reported as unknown rather than wrapped or truncated.
#[test]
fn preview_bitrate_kbps_rounds_to_the_nearest_kilobit_and_rejects_overflow() {
    assert_eq!(
        preview_bitrate_kbps(1_000, Duration::from_millis(3)),
        Some(2_667)
    );
    assert_eq!(
        preview_bitrate_kbps(1_000, Duration::from_millis(6)),
        Some(1_333)
    );
    // 536,870,911 bytes is 4,294,967,288 bits over 1 ms: still a u32.
    assert_eq!(
        preview_bitrate_kbps(536_870_911, Duration::from_millis(1)),
        Some(4_294_967_288)
    );
    // One more byte crosses u32::MAX, so the guard reports no bitrate.
    assert_eq!(
        preview_bitrate_kbps(536_870_912, Duration::from_millis(1)),
        None
    );
}

/// Runs `samples` through a `BalanceSource` set to `balance` and returns the output.
fn balanced(channels: u16, samples: Vec<f32>, balance: f32) -> Vec<f32> {
    let raw = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(channels).unwrap(),
        SampleRate::new(44_100).unwrap(),
        samples,
    );
    let balance = Arc::new(AtomicU32::new(balance.to_bits()));
    BalanceSource::new(raw, balance).collect()
}

#[test]
fn balance_source_centered_leaves_samples_unchanged() {
    let channels = ChannelCount::new(2).unwrap();
    let rate = SampleRate::new(44_100).unwrap();
    let raw = rodio::buffer::SamplesBuffer::new(channels, rate, vec![0.5_f32, -0.25]);
    let balance = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
    let mut source = BalanceSource::new(raw, balance);

    assert_eq!(source.channels(), channels);
    assert_eq!(source.sample_rate(), rate);
    assert_eq!(source.current_span_len(), Some(2));
    assert!(source.total_duration().is_some());
    assert_eq!(source.by_ref().collect::<Vec<_>>(), vec![0.5, -0.25]);
}

#[test]
fn balance_source_hard_left_silences_the_right_channel() {
    assert_eq!(balanced(2, vec![0.5_f32, 0.25], -1.0_f32), vec![0.5, 0.0]);
}

#[test]
fn balance_source_hard_right_silences_the_left_channel() {
    assert_eq!(balanced(2, vec![0.5_f32, 0.25], 1.0_f32), vec![0.0, 0.25]);
}

#[test]
fn balance_source_partial_right_attenuates_the_left_channel() {
    assert_eq!(balanced(2, vec![0.5_f32, 0.25], 0.5_f32), vec![0.25, 0.25]);
}

#[test]
fn balance_source_partial_left_attenuates_the_right_channel() {
    assert_eq!(balanced(2, vec![0.5_f32, 0.25], -0.5_f32), vec![0.5, 0.125]);
}

#[test]
fn balance_source_attenuates_a_mono_source() {
    assert_eq!(balanced(1, vec![0.5_f32, -0.5], 0.5_f32), vec![0.25, -0.25]);
}

#[test]
fn balance_source_reads_the_shared_balance_on_every_sample() {
    let raw = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(2).unwrap(),
        SampleRate::new(44_100).unwrap(),
        vec![1.0_f32; 4],
    );
    let balance = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
    let mut source = BalanceSource::new(raw, Arc::clone(&balance));

    assert_eq!(source.next(), Some(1.0));
    balance.store((-1.0_f32).to_bits(), Ordering::Relaxed);
    assert_eq!(source.next(), Some(0.0));
    assert_eq!(source.next(), Some(1.0));
    assert_eq!(source.next(), Some(0.0));
}

/// An enabled equalizer snapshot with the given preamp and band gains.
fn enabled_eq_snapshot(
    preamp_db: f32,
    bands_db: [f32; crate::equalizer::BAND_COUNT],
) -> EqSnapshot {
    EqSnapshot {
        enabled: true,
        preamp_db,
        bands_db,
    }
}

/// Shared equalizer settings holding an enabled snapshot.
fn enabled_eq_settings(
    preamp_db: f32,
    bands_db: [f32; crate::equalizer::BAND_COUNT],
) -> Arc<EqSettings> {
    let settings = Arc::new(EqSettings::default());
    settings.store(enabled_eq_snapshot(preamp_db, bands_db));
    settings
}

/// Band gains with only band 4 boosted by 12 dB.
fn boosted_band_4() -> [f32; crate::equalizer::BAND_COUNT] {
    let mut bands = [0.0; crate::equalizer::BAND_COUNT];
    bands[4] = 12.0;
    bands
}

#[test]
fn eq_source_disabled_passes_samples_through() {
    let raw = stereo_source(vec![0.5, -0.25, 0.75, -0.5]);
    let mut source = EqSource::new(raw, Arc::new(EqSettings::default()));

    assert_eq!(source.channels(), ChannelCount::new(2).unwrap());
    assert_eq!(source.sample_rate(), SampleRate::new(44_100).unwrap());
    assert_eq!(source.current_span_len(), Some(4));
    assert!(source.total_duration().is_some());
    assert_eq!(
        source.by_ref().collect::<Vec<_>>(),
        vec![0.5, -0.25, 0.75, -0.5]
    );
}

#[test]
fn eq_source_reports_inner_seek_result() {
    let raw = stereo_source(vec![0.5, -0.25]);
    let mut source = EqSource::new(raw, Arc::new(EqSettings::default()));
    let mut unwrapped = stereo_source(vec![0.5, -0.25]);
    let expected = unwrapped.try_seek(Duration::from_secs(1));

    assert_eq!(
        source.try_seek(Duration::from_secs(1)).is_ok(),
        expected.is_ok()
    );
}

// The filter state is cleared only after a successful inner seek, so a seek
// the source rejects must not hide the audio still playing: the boosted band's
// ringing continues into the next sample instead of the failed seek rebuilding
// the filters. `eq_source_seek_clears_filter_state` covers the success path.
#[test]
fn eq_source_failed_seek_keeps_the_filter_state() {
    let settings = enabled_eq_settings(0.0, boosted_band_4());
    let samples = vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let mut source = EqSource::new(SeekableSource::failing(samples), settings);

    // Consume the impulse and the right channel after it, leaving the left
    // channel's boosted filter ringing.
    let _ = source.next();
    let _ = source.next();

    assert!(
        source.try_seek(Duration::ZERO).is_err(),
        "a failed inner seek must be reported to the caller"
    );
    assert_ne!(
        source.next(),
        Some(0.0),
        "a failed seek must not rebuild the filter and drop its ringing state"
    );
}

#[test]
fn eq_source_seek_clears_filter_state() {
    let settings = enabled_eq_settings(0.0, boosted_band_4());
    // An impulse followed by silence leaves the left channel's filter
    // ringing, so a seek that kept the filter state would replay the
    // impulse differently from a freshly built source. Seeking from a
    // frame boundary (two samples) must keep the channel cursor there,
    // since rodio leaves the next sample on the same channel.
    let samples = vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let mut source = EqSource::new(SeekableSource::new(samples.clone()), Arc::clone(&settings));
    let before: Vec<_> = source.by_ref().take(2).collect();
    assert!(
        before.iter().any(|sample| *sample != 0.0),
        "the impulse should leave the filter ringing: {before:?}"
    );
    assert_eq!(
        source.channel, 0,
        "the cursor should be at a frame boundary"
    );

    source.try_seek(Duration::ZERO).unwrap();
    assert_eq!(source.channel, 0, "the seek should keep the channel cursor");
    let after_seek: Vec<_> = source.collect();
    let fresh: Vec<_> = EqSource::new(SeekableSource::new(samples), settings).collect();

    assert_eq!(after_seek.len(), fresh.len());
    for (index, (replayed, expected)) in after_seek.iter().zip(&fresh).enumerate() {
        assert!(
            (replayed - expected).abs() < 1e-6,
            "sample {index} was {replayed}, expected {expected}"
        );
    }
}

#[test]
fn eq_source_seek_keeps_the_channel_cursor() {
    let samples = vec![0.25, -0.5, 0.75, -1.0];
    let mut source = EqSource::new(
        SeekableSource::new(samples.clone()),
        Arc::new(EqSettings::default()),
    );
    source.by_ref().take(3).for_each(drop);
    assert_eq!(source.channel, 1, "the cursor should be mid-frame");

    source.try_seek(Duration::ZERO).unwrap();

    assert_eq!(source.channel, 1, "the seek must keep the channel cursor");
    assert_eq!(
        source.next(),
        Some(samples[1]),
        "the next sample must still be the right channel's"
    );
}

#[test]
fn balance_source_seek_keeps_the_channel_cursor() {
    let samples = vec![0.5, 0.25, 0.5, 0.25];
    let balance = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
    let mut source = BalanceSource::new(SeekableSource::new(samples), balance);
    source.by_ref().take(3).for_each(drop);
    assert_eq!(source.channel, 1, "the cursor should be mid-frame");

    source.try_seek(Duration::ZERO).unwrap();

    assert_eq!(source.channel, 1, "the seek must keep the channel cursor");
    // Hard right leaves the odd (right) channel at unity and silences the
    // even one, so a reset cursor would turn this sample into zero.
    assert_eq!(source.next(), Some(0.25));
}

#[test]
fn eq_source_enabled_flat_curve_passes_samples_through() {
    let settings = enabled_eq_settings(0.0, [0.0; crate::equalizer::BAND_COUNT]);
    let raw = stereo_source(vec![0.5, -0.25, 0.75, -0.5]);
    let mut source = EqSource::new(raw, settings);

    for (output, input) in source.by_ref().zip([0.5, -0.25, 0.75, -0.5]) {
        assert!(
            (output - input).abs() < 1e-6,
            "flat curve changed {input} to {output}"
        );
    }
}

#[test]
fn eq_source_preamp_scales_by_the_decibel_gain() {
    let settings = enabled_eq_settings(6.020_6, [0.0; crate::equalizer::BAND_COUNT]);
    let raw = stereo_source(vec![0.25, -0.25]);
    let mut source = EqSource::new(raw, settings);

    assert!((source.next().unwrap() - 0.5).abs() < 1e-4);
    assert!((source.next().unwrap() + 0.5).abs() < 1e-4);
}

#[test]
fn eq_source_filters_each_channel_with_its_own_state() {
    let settings = enabled_eq_settings(0.0, boosted_band_4());
    // An impulse in the left channel followed by silence. A filter shared
    // between channels would ring into the right channel's samples; one
    // filter per channel keeps the right channel exactly silent.
    let raw = stereo_source(vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let samples: Vec<_> = EqSource::new(raw, settings).collect();

    assert!(
        samples[0] != 0.0,
        "the left impulse should drive its filter"
    );
    assert!(
        samples
            .iter()
            .skip(1)
            .step_by(2)
            .all(|sample| *sample == 0.0),
        "the right channel must not see the left filter's state: {samples:?}"
    );
}

#[test]
fn eq_source_follows_the_curve_changed_while_playing() {
    let settings = Arc::new(EqSettings::default());
    let raw = stereo_source(vec![1.0; 4]);
    let mut source = EqSource::new(raw, Arc::clone(&settings));

    assert_eq!(source.next(), Some(1.0));
    assert_eq!(source.next(), Some(1.0));
    settings.store(enabled_eq_snapshot(
        6.020_6,
        [0.0; crate::equalizer::BAND_COUNT],
    ));
    assert!((source.next().unwrap() - 2.0).abs() < 1e-4);
    assert!((source.next().unwrap() - 2.0).abs() < 1e-4);
}

// A rejected play download's report must name the URL it tried and the cause;
// the URL is what distinguishes one failed selection from another. `{url:?}`
// is `str`'s `Debug` form, so the URL is quoted and a value with control
// characters reads as escaped text rather than injecting them into stderr.
#[test]
fn playback_failure_report_names_the_url_and_the_cause() {
    assert_eq!(
        playback_failure_report("https://example.com/preview?u=v", &"download failed"),
        "audio playback failed for \"https://example.com/preview?u=v\": download failed"
    );
    // The second case pins the `Debug` escaping itself: a hand-quoted Display
    // echo would pass the first assertion but leak the newline here.
    assert_eq!(
        playback_failure_report("https://example.com/a\nb", &"download failed"),
        "audio playback failed for \"https://example.com/a\\nb\": download failed"
    );
}

// A rejected preload download's report must name the URL it tried and the
// cause, matching the play report's shape so the two failure lines read
// alike. `{url:?}` is `String`'s `Debug` form, so a URL with control
// characters reads as escaped text.
#[test]
fn preload_failure_report_names_the_url_and_the_cause() {
    assert_eq!(
        preload_failure_report("https://example.com/preview?u=v", &"download failed"),
        "audio preload failed for \"https://example.com/preview?u=v\": download failed"
    );
}
