use super::*;
use crate::ipc::Command;

// The remote `eq-bands` command runs the equalizer's dB scale label through
// `Message::EqBandsSetAll`: every band takes the one gain, the preset clears,
// and the preamp, the on/off and AUTO flags, the panel, and the drag readout
// stay put.

#[test]
fn remote_eq_bands_sets_every_band_and_leaves_the_rest_alone() {
    let (mut player, state) = test_player();
    let preset = rock_preset();
    {
        let mut state = state.blocking_lock();
        state.apply_eq_preset(preset);
        state.eq_enabled = true;
        state.eq_auto = true;
    }
    let preamp = state.blocking_lock().eq_preamp();
    let panel_visible = player.eq_panel_visible;
    assert_eq!(state.blocking_lock().eq_preset(), Some(preset));

    let _ = update(
        &mut player,
        Command::EqBands(3)
            .message()
            .expect("action commands map to a player message"),
    );

    let state = state.blocking_lock();
    assert_eq!(state.eq_bands(), [3.0; BAND_COUNT]);
    assert_eq!(state.eq_preset(), None);
    assert_eq!(state.eq_preamp(), preamp);
    assert!(state.eq_enabled);
    assert!(state.eq_auto);
    assert_eq!(player.mixer_drag, None);
    assert_eq!(player.eq_panel_visible, panel_visible);
}

#[test]
fn remote_eq_bands_zero_flattens_bands_without_the_flat_preset() {
    let (mut player, state) = test_player();
    let mut preset = rock_preset();
    preset.preamp = 4.0;
    {
        let mut state = state.blocking_lock();
        state.apply_eq_preset(preset);
    }
    assert_eq!(state.blocking_lock().eq_preset(), Some(preset));

    let _ = update(
        &mut player,
        Command::EqBands(0)
            .message()
            .expect("action commands map to a player message"),
    );

    let state = state.blocking_lock();
    assert_eq!(state.eq_bands(), [0.0; BAND_COUNT]);
    assert_eq!(state.eq_preset(), None);
    assert_eq!(state.eq_preamp(), 4.0);
}
