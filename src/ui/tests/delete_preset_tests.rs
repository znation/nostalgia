use super::*;

// The panel's `Delete` button removes the saved custom matching the typed
// name — any case — and closes the panel, keeping the other customs in
// stored order.
#[test]
fn delete_preset_submitted_removes_the_named_custom_preset() {
    let (mut player, _state) = test_player();
    player.custom_eq_presets.push(CustomPreset::from_curve(
        String::from("Very Fuzzed"),
        2.5,
        [0.0; BAND_COUNT],
    ));
    player.custom_eq_presets.push(CustomPreset::from_curve(
        String::from("Morning Drive"),
        -1.0,
        [0.0; BAND_COUNT],
    ));

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Save));
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("VERY FUZZED".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);

    assert!(!player.save_preset_open);
    assert_eq!(player.save_preset_note, None);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Morning Drive");
    assert_eq!(player.custom_eq_presets[0].preamp, -1.0);
    assert_eq!(player.custom_eq_presets[0].bands, [0.0; BAND_COUNT]);
}

// Deletion is refused inline and removes nothing, exactly matching the save
// path's refusal shapes: an empty name keeps the panel open with
// `Type a name`, a colon shows `Use it without a colon`, a line break shows
// `Use one line`, a built-in's name (any case) shows `Already a preset`
// because built-ins refuse deletion, and a name no saved custom carries
// shows `No such preset`.
#[test]
fn delete_preset_submitted_refuses_empty_builtin_colon_and_unknown_names() {
    let (mut player, _state) = test_player();
    player.custom_eq_presets.push(CustomPreset::from_curve(
        String::from("Morning Drive"),
        -1.0,
        [0.0; BAND_COUNT],
    ));
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Save));

    let _ = update(&mut player, Message::SavePresetNameChanged(String::new()));
    let _ = update(&mut player, Message::DeletePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(
        player.save_preset_note,
        Some(crate::ui::naming::EMPTY_NAME_NOTE)
    );
    assert_eq!(player.custom_eq_presets.len(), 1);

    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("A:name".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(
        player.save_preset_note,
        Some(crate::ui::naming::COLON_NAME_NOTE)
    );
    assert_eq!(player.custom_eq_presets.len(), 1);

    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Fuzz\nBass".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(
        player.save_preset_note,
        Some(crate::ui::naming::LINE_BREAK_NAME_NOTE)
    );
    assert_eq!(player.custom_eq_presets.len(), 1);

    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("rock".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(player.save_preset_note, Some(views::BUILT_IN_NAME_NOTE));
    assert_eq!(player.custom_eq_presets.len(), 1);

    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Never Saved".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(player.save_preset_note, Some(views::NO_SUCH_PRESET_NOTE));
    assert_eq!(player.custom_eq_presets.len(), 1);
}

// A keystroke clears the note before the next delete, and with the panel
// closed `Delete` does nothing at all.
#[test]
fn delete_preset_submitted_is_a_no_op_with_the_panel_closed() {
    let (mut player, _state) = test_player();
    player.custom_eq_presets.push(CustomPreset::from_curve(
        String::from("Morning Drive"),
        -1.0,
        [0.0; BAND_COUNT],
    ));
    player.save_preset_name = "Morning Drive".to_string();

    let _ = update(&mut player, Message::DeletePresetSubmitted);

    assert!(!player.save_preset_open);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Morning Drive");
}

// Deleting the currently applied custom's name touches only the saved
// list: the shared state keeps the applied curve, the pick-list label keeps
// reading `Custom`, and AUTO, `eq_preset=`, and the live sliders are
// untouched.
#[test]
fn deleting_the_applied_custom_leaves_the_applied_curve_untouched() {
    let (mut player, state) = test_player();
    let mut bands: [f32; BAND_COUNT] = [0.0; BAND_COUNT];
    bands[0] = GAIN_MAX_DB;
    let custom = CustomPreset::from_curve(String::from("Very Fuzzed"), 2.5, bands);
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(custom.clone())),
    );
    player.custom_eq_presets.push(custom);
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Save));
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Very Fuzzed".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);

    assert!(!player.save_preset_open);
    assert!(player.custom_eq_presets.is_empty());
    assert_eq!(
        player.applied_custom_preset, None,
        "deleting the applied custom must drop the Rename row"
    );
    let state = state.blocking_lock();
    assert_eq!(state.eq_preamp(), 2.5);
    assert_eq!(state.eq_bands(), bands);
    assert_eq!(state.eq_preset(), None);
}

// Deleting a different saved custom leaves the applied custom's name — and
// so the pick list's `Rename preset…` row — alone.
#[test]
fn deleting_another_custom_leaves_the_applied_name_alone() {
    let (mut player, _state) = test_player();
    let applied = CustomPreset::from_curve(String::from("Very Fuzzed"), 2.5, [0.0; BAND_COUNT]);
    let other = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(applied.clone());
    player.custom_eq_presets.push(other);
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(applied)),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Save));
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::DeletePresetSubmitted);

    assert!(!player.save_preset_open);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Very Fuzzed");
    assert_eq!(player.applied_custom_preset.as_deref(), Some("Very Fuzzed"));
}

// The remote command removes the saved custom matching the trimmed name in
// any case, in stored order, without opening the panel and without disturbing
// the other saved custom or a different applied custom's rename row.
#[test]
fn delete_named_preset_removes_the_matching_custom_in_place() {
    let (mut player, _state) = test_player();
    let studio = CustomPreset::from_curve(String::from("My Studio"), 2.5, [0.0; BAND_COUNT]);
    let morning = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(studio);
    player.custom_eq_presets.push(morning.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(morning)),
    );

    let _ = update(
        &mut player,
        Message::DeleteNamedPreset(String::from("  my studio  ")),
    );

    assert!(!player.save_preset_open);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Morning Drive");
    assert_eq!(player.custom_eq_presets[0].preamp, -1.0);
    assert_eq!(player.custom_eq_presets[0].bands, [0.0; BAND_COUNT]);
    assert_eq!(
        player.applied_custom_preset.as_deref(),
        Some("Morning Drive")
    );
}

// Deleting the applied custom by a different casing clears only the applied
// name (and so the `Rename preset…` row); the shared curve, preset selection,
// and live sliders stay exactly as they were.
#[test]
fn delete_named_preset_clears_only_the_applied_name() {
    let (mut player, state) = test_player();
    let mut bands: [f32; BAND_COUNT] = [0.0; BAND_COUNT];
    bands[0] = GAIN_MAX_DB;
    let custom = CustomPreset::from_curve(String::from("Very Fuzzed"), 2.5, bands);
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(custom.clone())),
    );
    player.custom_eq_presets.push(custom);

    let _ = update(
        &mut player,
        Message::DeleteNamedPreset(String::from("very fuzzed")),
    );

    assert!(player.custom_eq_presets.is_empty());
    assert_eq!(player.applied_custom_preset, None);
    let state = state.blocking_lock();
    assert_eq!(state.eq_preamp(), 2.5);
    assert_eq!(state.eq_bands(), bands);
    assert_eq!(state.eq_preset(), None);
}

// An unknown, built-in, blank, or colon-bearing name removes nothing and
// leaves every saved custom and every panel field exactly as they were.
#[test]
fn delete_named_preset_is_a_no_op_for_neither_entry_nor_panel() {
    let (mut player, _state) = test_player();
    let morning = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(morning.clone());
    player.applied_custom_preset = Some(String::from("Morning Drive"));
    player.save_preset_open = true;
    player.save_preset_name = String::from("Typed name");
    player.save_preset_note = Some(views::NO_SUCH_PRESET_NOTE);
    player.rename_preset_target = Some(String::from("Morning Drive"));

    for name in ["Never Saved", "Rock", "   ", "Morning:Drive"] {
        let _ = update(&mut player, Message::DeleteNamedPreset(name.to_string()));
        assert_eq!(player.custom_eq_presets.len(), 1, "{name:?}");
        assert_eq!(
            player.custom_eq_presets[0].name, "Morning Drive",
            "{name:?}"
        );
        assert_eq!(player.custom_eq_presets[0].preamp, -1.0, "{name:?}");
        assert_eq!(
            player.custom_eq_presets[0].bands, [0.0; BAND_COUNT],
            "{name:?}"
        );
        assert!(player.save_preset_open, "{name:?}");
        assert_eq!(player.save_preset_name, "Typed name", "{name:?}");
        assert_eq!(
            player.save_preset_note,
            Some(views::NO_SUCH_PRESET_NOTE),
            "{name:?}"
        );
        assert_eq!(
            player.rename_preset_target.as_deref(),
            Some("Morning Drive"),
            "{name:?}"
        );
        assert_eq!(
            player.applied_custom_preset.as_deref(),
            Some("Morning Drive"),
            "{name:?}"
        );
    }
}

// Choosing `Delete preset…` opens the naming panel in delete mode for the
// saved custom the pick list last applied: the stored name is prefilled, no
// rename target is set, no note is shown, and any other transient panel
// closes.
#[test]
fn the_delete_row_opens_the_prefilled_delete_panel_for_an_applied_custom() {
    let (mut player, _state) = test_player();
    let saved = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(saved.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(saved)),
    );
    player.jump_time_visible = true;

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Delete));

    assert!(player.save_preset_open);
    assert!(player.delete_preset_open);
    assert!(!player.jump_time_visible);
    assert_eq!(player.rename_preset_target, None);
    assert_eq!(player.save_preset_name, "Morning Drive");
    assert_eq!(player.save_preset_note, None);
    assert_eq!(
        player.applied_custom_preset.as_deref(),
        Some("Morning Drive")
    );
    assert_eq!(player.custom_eq_presets.len(), 1);
}

// Without an applied saved custom — a fresh launch, after a built-in pick, or
// with a stale applied name — the delete row is not offered and dispatching
// its message opens nothing.
#[test]
fn the_delete_row_is_a_noop_without_an_applied_custom_or_a_stale_name() {
    let (mut player, _state) = test_player();
    player.custom_eq_presets.push(CustomPreset::from_curve(
        String::from("Morning Drive"),
        -1.0,
        [0.0; BAND_COUNT],
    ));

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Delete));
    assert!(!player.save_preset_open);
    assert!(!player.delete_preset_open);

    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Delete));
    assert!(!player.save_preset_open);
    assert!(!player.delete_preset_open);
    assert_eq!(player.applied_custom_preset, None);

    player.applied_custom_preset = Some(String::from("Gone"));
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Delete));
    assert!(!player.save_preset_open);
    assert!(!player.delete_preset_open);
    assert_eq!(player.applied_custom_preset, None);
    assert_eq!(player.custom_eq_presets.len(), 1);
}

// Confirming the delete panel removes only the prefilled name: the other
// saved custom keeps its stored position and curve, the panel closes, the
// applied name clears, the live curve and `Custom` label stay, and the next
// settings snapshot carries the shortened `eq_custom_preset=` list.
#[test]
fn confirming_the_delete_panel_removes_only_the_named_custom_and_closes() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let morning = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    let studio = CustomPreset::from_curve(String::from("My Studio"), 2.5, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(morning.clone());
    player.custom_eq_presets.push(studio.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(morning.clone())),
    );

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Delete));
    let _ = update(&mut player, Message::DeletePresetSubmitted);

    assert!(!player.save_preset_open);
    assert!(!player.delete_preset_open);
    assert_eq!(player.save_preset_note, None);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "My Studio");
    assert_eq!(player.custom_eq_presets[0].preamp, studio.preamp);
    assert_eq!(player.custom_eq_presets[0].bands, studio.bands);
    assert_eq!(player.applied_custom_preset, None);
    let state = state.blocking_lock();
    assert_eq!(state.eq_preamp(), morning.preamp);
    assert_eq!(state.eq_bands(), morning.bands);
    assert_eq!(state.eq_preset(), None);
    drop(state);
    let snapshots = store.snapshots();
    let saved = snapshots.last().expect("the delete persisted a snapshot");
    assert!(
        !saved.to_text().contains("eq_custom_preset=Morning Drive:"),
        "the saved snapshot must drop the deleted preset: {}",
        saved.to_text()
    );
    assert_eq!(saved.eq_custom_presets().len(), 1);
    assert_eq!(saved.eq_custom_presets()[0].name, "My Studio");
}

// Closing the delete panel removes nothing, and reopening the pick list's
// `Save preset…` row draws the plain panel with an empty box.
#[test]
fn closing_the_delete_panel_removes_nothing() {
    let (mut player, _state) = test_player();
    let saved = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(saved.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(saved)),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Delete));

    let _ = update(&mut player, Message::ToggleSavePreset);

    assert!(!player.save_preset_open);
    assert!(!player.delete_preset_open);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Morning Drive");
    assert_eq!(
        player.applied_custom_preset.as_deref(),
        Some("Morning Drive")
    );

    let _ = update(&mut player, Message::ToggleSavePreset);
    assert!(player.save_preset_open);
    assert!(!player.delete_preset_open);
    assert_eq!(player.rename_preset_target, None);
    assert_eq!(player.save_preset_name, "");
    assert_eq!(player.custom_eq_presets.len(), 1);
}
