use super::*;

// A spectrum reply advances the bars through their falloff and the peaks
// through their slower hold-and-fall, and a later `None` reply clears the
// visualizer instead of keeping the old bars.
#[test]
fn spectrum_reply_stores_the_bars_and_lets_a_quieter_band_fall() {
    let (mut player, _state) = test_player();
    let epoch = player.position_epoch;
    let spectrum = recording_spectrum();

    let _ = update(
        &mut player,
        Message::Spectrum {
            epoch,
            spectrum: Some(Box::new(spectrum)),
        },
    );
    assert_eq!(player.spectrum, Some(spectrum));
    assert_eq!(player.spectrum_peaks, Some(spectrum));

    // A lower band leaves its peak to fall one step.
    let mut lower = spectrum;
    lower.bands[2] = 0.0;
    let _ = update(
        &mut player,
        Message::Spectrum {
            epoch,
            spectrum: Some(Box::new(lower)),
        },
    );
    assert_eq!(player.spectrum.unwrap().bands[2], 0.25);
    assert_eq!(player.spectrum_peaks.unwrap().bands[2], 0.375);

    let _ = update(
        &mut player,
        Message::Spectrum {
            epoch,
            spectrum: None,
        },
    );
    assert_eq!(player.spectrum, None);
    assert_eq!(player.spectrum_peaks, None);
}

// A reply from before a Stop leaves the stored peaks where they were.
#[test]
fn a_stale_spectrum_reply_leaves_the_peaks_alone() {
    let (mut player, _state) = test_player();
    let held = recording_spectrum();
    player.spectrum_peaks = Some(held);
    let stale = player.position_epoch.wrapping_sub(1);

    let _ = update(
        &mut player,
        Message::Spectrum {
            epoch: stale,
            spectrum: None,
        },
    );
    assert_eq!(player.spectrum_peaks, Some(held));
}

// A spectrum reply is dropped when it was issued before a Stop, or when it
// lands while a transport transition is still reaching the backend: either
// way it could describe the previous player. A reply at the current epoch
// with no transition pending is stored, so the drops above come from the
// guards and not from the message being ignored entirely.
#[test]
fn spectrum_reply_with_a_stale_epoch_or_a_pending_transition_is_dropped() {
    assert_reply_dropped_while_stale_or_pending(
        |epoch, value| Message::Spectrum {
            epoch,
            spectrum: Some(Box::new(value)),
        },
        |player| player.spectrum,
        |player, value| player.spectrum = Some(value),
        // The handler stores a reply through the bar falloff, so a stored reply
        // reads as the falloff-resolved levels, not the raw ones. Held at
        // `recording_spectrum()` (band 2 at 0.5, every analyzer bin at 1.0), a
        // reply of 0.25 bands and 0.75 bins stores exactly as reported: each is
        // the higher of what was reported and the held level less a quarter.
        Spectrum {
            bands: [0.25; BAND_COUNT],
            bars: [0.75; ANALYZER_BINS],
            ..Spectrum::default()
        },
        recording_spectrum(),
    );
}

// Pause keeps the loaded preview's bars frozen, while Stop clears them
// immediately, like the elapsed readout and the status row's format.
#[test]
fn stop_clears_the_spectrum_while_pause_keeps_it() {
    let (mut player, _current_track) = play_song_1_then_browse_to_album_2();
    let spectrum = recording_spectrum();
    player.spectrum = Some(spectrum);
    player.spectrum_peaks = Some(spectrum);

    let _ = update(&mut player, Message::Pause);
    assert_eq!(player.spectrum, Some(spectrum));
    assert_eq!(player.spectrum_peaks, Some(spectrum));

    let _ = update(&mut player, Message::Stop);
    assert_eq!(player.spectrum, None);
    assert_eq!(player.spectrum_peaks, None);
}
