use super::*;

// A remote `eq-preset` name selects a built-in through the pick list's own
// path: the whole curve lands in shared state, the preset becomes the
// selection (so a settings write records it), no applied custom remains, and
// one equalizer snapshot reaches the audio backend.
#[test]
fn apply_named_preset_applies_a_builtin_curve_and_selects_it() {
    let (recording, mut player, state) = player_with_recording();
    let rock = rock_preset();

    let _ = update(
        &mut player,
        Message::ApplyNamedEqPreset("  rOcK  ".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(state.eq_preamp(), rock.preamp);
        assert_eq!(state.eq_bands(), rock.bands);
        assert_eq!(state.eq_preset(), Some(rock));
    }
    assert_eq!(player.applied_custom_preset, None);
    let calls = recording.calls();
    assert_eq!(
        calls.len(),
        1,
        "the built-in curve is forwarded to the backend once"
    );
    match calls.last() {
        Some(AudioCall::SetEqualizer(snapshot)) => {
            assert_eq!(snapshot.preamp_db, rock.preamp);
            assert_eq!(snapshot.bands_db, rock.bands);
        }
        other => panic!("expected the Rock curve to reach the backend, got {other:?}"),
    }
}

// A saved custom matches ignoring case and surrounding whitespace: its clamped
// curve lands in shared state, the closed pick list keeps reading `Custom`
// (no built-in selection), the applied-custom record names it, and the
// backend sees the same curve.
#[test]
fn apply_named_preset_applies_a_saved_custom_and_records_it() {
    let (recording, mut player, state) = player_with_recording();
    let custom = CustomPreset::from_curve(
        "My Studio".to_string(),
        3.0,
        [15.0, -15.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
    );
    player.custom_eq_presets.push(custom.clone());

    let _ = update(
        &mut player,
        Message::ApplyNamedEqPreset("my studio".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(state.eq_preamp(), custom.preamp);
        assert_eq!(state.eq_bands(), custom.bands);
        assert_eq!(state.eq_preset(), None);
    }
    assert_eq!(player.applied_custom_preset, Some("My Studio".to_string()));
    let calls = recording.calls();
    assert_eq!(
        calls.len(),
        1,
        "the custom curve is forwarded to the backend once"
    );
    match calls.last() {
        Some(AudioCall::SetEqualizer(snapshot)) => {
            assert_eq!(snapshot.preamp_db, custom.preamp);
            assert_eq!(snapshot.bands_db, custom.bands);
        }
        other => panic!("expected the custom curve to reach the backend, got {other:?}"),
    }
}

// An unknown name changes nothing: the previously selected built-in curve,
// its pick-list selection, the applied-custom record, and the backend calls
// all stay as they were.
#[test]
fn apply_named_preset_ignores_an_unknown_name() {
    let (recording, mut player, state) = player_with_recording();
    let rock = rock_preset();
    let _ = update(&mut player, Message::ApplyNamedEqPreset("Rock".to_string()));
    let calls = recording.calls();

    let _ = update(
        &mut player,
        Message::ApplyNamedEqPreset("No Such Preset".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(state.eq_preamp(), rock.preamp);
        assert_eq!(state.eq_bands(), rock.bands);
        assert_eq!(state.eq_preset(), Some(rock));
    }
    assert_eq!(player.applied_custom_preset, None);
    assert!(player.custom_eq_presets.is_empty());
    assert_eq!(recording.calls().len(), calls.len());
}
