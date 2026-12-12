//! The equalizer's auto toggle and custom presets reaching the saved
//! snapshot, restore at launch, and the naming panel's save behavior.

use super::*;

#[test]
fn toggle_eq_auto_reaches_the_saved_snapshot() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleEqAuto);
    let on = {
        let state = state.blocking_lock();
        assert!(state.eq_auto);
        Settings::from_state(&state)
    };
    assert_eq!(store.snapshots(), vec![on.clone()]);

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleEqAuto);
    let off = {
        let state = state.blocking_lock();
        assert!(!state.eq_auto);
        Settings::from_state(&state)
    };
    assert_eq!(store.snapshots().len(), 2);
    assert_eq!(store.snapshots()[1], off);
    assert_ne!(store.snapshots()[0], store.snapshots()[1]);
}

#[test]
fn saved_eq_auto_is_restored_through_apply_to() {
    let mut auto = AppState::default();
    auto.eq_auto = true;
    let saved = Settings::from_state(&auto);
    let mut restored = AppState::default();
    saved.apply_to(&mut restored);
    assert!(restored.eq_auto);

    Settings::from_state(&AppState::default()).apply_to(&mut restored);
    assert!(!restored.eq_auto);
}
// Saving a preset through the naming panel reaches the saved snapshot as an
// `eq_custom_preset=` row: the player carries its `custom_eq_presets` list
// onto the snapshot before `to_text`, so one save writes exactly one new
// snapshot and the panel open/close and typing alone write none.
#[test]
fn saving_a_preset_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleSavePreset);
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Very Fuzzed".to_string()),
    );
    let _ = update(&mut player, Message::SavePresetSubmitted);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    let saved = &snapshots[1];
    assert!(
        saved.to_text().contains("eq_custom_preset=Very Fuzzed:"),
        "the saved snapshot must carry the custom preset line: {}",
        saved.to_text()
    );
    assert_eq!(saved.eq_custom_presets().len(), 1);
    let preset = &saved.eq_custom_presets()[0];
    assert_eq!(preset.name, "Very Fuzzed");
    assert_eq!(preset.preamp, rock_preset().preamp);
    assert_eq!(preset.bands, rock_preset().bands);

    // Opening and closing the panel alone writes nothing.
    let _ = update(&mut player, Message::ToggleSavePreset);
    let _ = update(&mut player, Message::ToggleSavePreset);
    assert_eq!(store.snapshots().len(), 2);
}
// A relaunch adopts the saved custom curves: `adopt_saved_settings` reads
// them off the loaded snapshot, so the pick list offers them again.
#[test]
fn the_saved_custom_presets_are_adopted_at_launch() {
    let (mut player, _state) = test_player();
    let mut bands: [f32; BAND_COUNT] = [0.0; BAND_COUNT];
    bands[0] = GAIN_MAX_DB;
    let mut saved = Settings::default();
    saved.set_eq_custom_presets(vec![CustomPreset::from_curve(
        String::from("Very Fuzzed"),
        2.5,
        bands,
    )]);

    player.adopt_saved_settings(saved);

    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Very Fuzzed");
    assert_eq!(player.custom_eq_presets[0].preamp, 2.5);
    assert_eq!(player.custom_eq_presets[0].bands, bands);
}
