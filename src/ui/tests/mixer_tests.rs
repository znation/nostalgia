use super::*;
use crate::ipc::Command;

#[test]
fn toggle_equalizer_flips_shared_state() {
    assert_toggles_shared_state(Message::ToggleEqualizer, |state| state.eq_enabled);
}

// The remote eq commands map to the equalizer panel's own two buttons: each
// flips only its flag and leaves the docked panel's shown/hidden state alone.
#[test]
fn remote_eq_commands_toggle_processing_and_auto() {
    use crate::ipc::Command;

    let (mut player, state) = test_player();
    let panel_visible = player.eq_panel_visible;

    let _ = update(
        &mut player,
        Command::EqProcessing
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(state.blocking_lock().eq_enabled);
    assert_eq!(player.eq_panel_visible, panel_visible);

    let _ = update(
        &mut player,
        Command::EqProcessing
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!state.blocking_lock().eq_enabled);
    assert_eq!(player.eq_panel_visible, panel_visible);

    let _ = update(
        &mut player,
        Command::EqAuto
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(state.blocking_lock().eq_auto);
    assert_eq!(player.eq_panel_visible, panel_visible);

    let _ = update(
        &mut player,
        Command::EqAuto
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!state.blocking_lock().eq_auto);
    assert_eq!(player.eq_panel_visible, panel_visible);
}

#[test]
fn eq_preamp_change_clamps_value_before_storing() {
    assert_message_clamps(
        Message::EqPreampChange(99.0),
        |state| state.eq_preamp(),
        GAIN_MAX_DB,
    );
    assert_message_clamps(
        Message::EqPreampChange(-99.0),
        |state| state.eq_preamp(),
        GAIN_MIN_DB,
    );
}

#[test]
fn eq_band_change_clamps_value_before_storing() {
    assert_message_clamps(
        Message::EqBandChange(0, 99.0),
        |state| state.eq_bands()[0],
        GAIN_MAX_DB,
    );
    assert_message_clamps(
        Message::EqBandChange(1, -99.0),
        |state| state.eq_bands()[1],
        GAIN_MIN_DB,
    );
}

// The EqPresetSelected arm writes a whole curve and records the selection,
// which the one-value slider-arm tests above do not cover. Drive a preset
// through `update` and read all three shared-state fields back.
#[test]
fn eq_preset_selected_applies_the_curve_and_selection() {
    let (mut player, state) = test_player();
    let preset = rock_preset();

    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(preset)),
    );

    let state = state.blocking_lock();
    assert_curve_applied(&state, preset);
    assert_eq!(state.eq_preset(), Some(preset));
}

#[test]
fn eq_scale_click_sets_every_band_and_keeps_the_preamp() {
    let (mut player, state) = test_player();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );

    let _ = update(&mut player, Message::EqBandsSetAll(GAIN_MIN_DB));

    let state = state.blocking_lock();
    assert_eq!(state.eq_bands(), [GAIN_MIN_DB; BAND_COUNT]);
    assert_eq!(state.eq_preamp(), rock_preset().preamp);
    assert_eq!(state.eq_preset(), None);
    assert_eq!(player.mixer_drag, None);
}

// A remote `eq-preamp` sets only the preamp through the slider's clamped
// setter and backend forward: the ten band gains keep the selected preset's
// values, the pick list's selection clears, and neither the applied custom,
// the ON/AUTO flags, the panel's visibility, `mixer_drag`, nor a readout flash
// changes.
#[test]
fn remote_eq_preamp_sets_and_forwards_the_curve_without_a_drag() {
    let (recording, mut player, state) = player_with_recording();
    let preset = rock_preset();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(preset)),
    );
    let panel_visible = player.eq_panel_visible;
    let (eq_enabled, eq_auto) = {
        let state = state.blocking_lock();
        (state.eq_enabled, state.eq_auto)
    };
    player.applied_custom_preset = Some("My Studio".to_string());
    let before = recording.calls().len();

    let _ = update(
        &mut player,
        Command::EqPreamp(-3)
            .message()
            .expect("action commands map to a player message"),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(state.eq_preamp(), -3.0);
        assert_eq!(state.eq_bands(), preset.bands);
        assert_eq!(state.eq_preset(), None);
        assert_eq!(state.eq_enabled, eq_enabled);
        assert_eq!(state.eq_auto, eq_auto);
    }
    assert_eq!(player.applied_custom_preset, Some("My Studio".to_string()));
    assert_eq!(player.eq_panel_visible, panel_visible);
    assert_eq!(player.mixer_drag, None);
    assert_eq!(player.mixer_flash_ticks, 0);
    let calls = recording.calls();
    assert_eq!(
        calls.len(),
        before + 1,
        "the new curve is forwarded to the backend once"
    );
    match calls.last() {
        Some(AudioCall::SetEqualizer(snapshot)) => {
            assert_eq!(snapshot.preamp_db, -3.0);
            assert_eq!(snapshot.bands_db, preset.bands);
        }
        other => panic!("expected the new curve to reach the backend, got {other:?}"),
    }
}

// A remote `eq-band` sets only that band through the slider's clamped setter
// and backend forward: the preamp and the other nine bands keep the selected
// preset's values, the pick list's selection clears, and neither the applied
// custom, the ON/AUTO flags, the panel's visibility, `mixer_drag`, nor a
// readout flash changes.
#[test]
fn remote_eq_band_sets_only_that_band_and_forwards_the_curve_without_a_drag() {
    let (recording, mut player, state) = player_with_recording();
    let preset = rock_preset();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(preset)),
    );
    let panel_visible = player.eq_panel_visible;
    let (eq_enabled, eq_auto) = {
        let state = state.blocking_lock();
        (state.eq_enabled, state.eq_auto)
    };
    // Index 3 is the wire's band 4, the `600HZ` slider.
    let mut expected = preset.bands;
    expected[3] = -6.0;
    let before = recording.calls().len();

    let _ = update(
        &mut player,
        Command::EqBand(3, -6)
            .message()
            .expect("action commands map to a player message"),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(state.eq_preamp(), preset.preamp);
        assert_eq!(state.eq_bands(), expected);
        assert_eq!(state.eq_preset(), None);
        assert_eq!(state.eq_enabled, eq_enabled);
        assert_eq!(state.eq_auto, eq_auto);
    }
    assert_eq!(player.applied_custom_preset, None);
    assert_eq!(player.eq_panel_visible, panel_visible);
    assert_eq!(player.mixer_drag, None);
    assert_eq!(player.mixer_flash_ticks, 0);
    let calls = recording.calls();
    assert_eq!(
        calls.len(),
        before + 1,
        "the new curve is forwarded to the backend once"
    );
    match calls.last() {
        Some(AudioCall::SetEqualizer(snapshot)) => {
            assert_eq!(snapshot.preamp_db, preset.preamp);
            assert_eq!(snapshot.bands_db, expected);
        }
        other => panic!("expected the new curve to reach the backend, got {other:?}"),
    }
}

#[test]
fn volume_change_clamps_value_before_storing() {
    // Out-of-range slider values are clamped by the update arm.
    assert_message_clamps(Message::VolumeChange(1.5), |state| state.volume(), 1.0);
    assert_message_clamps(Message::VolumeChange(-0.2), |state| state.volume(), 0.0);

    // An in-range value is stored as-is.
    assert_message_clamps(Message::VolumeChange(0.3), |state| state.volume(), 0.3);
}

#[test]
fn balance_change_clamps_value_before_storing() {
    // Out-of-range slider values are clamped by the update arm.
    assert_message_clamps(Message::BalanceChange(1.5), |state| state.balance(), 1.0);
    assert_message_clamps(Message::BalanceChange(-2.0), |state| state.balance(), -1.0);

    // An in-range value is stored as-is.
    assert_message_clamps(Message::BalanceChange(-0.4), |state| state.balance(), -0.4);
}
