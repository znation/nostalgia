use super::*;

fn saved_custom(name: &str, preamp: f32, first_band: f32) -> CustomPreset {
    let mut bands = [0.0; BAND_COUNT];
    bands[0] = first_band;
    CustomPreset::from_curve(name.to_string(), preamp, bands)
}

// Choosing `Rename preset…` opens the naming panel in rename mode for the
// saved custom the pick list last applied: the stored name is in the box, the
// target names it, no note is shown, and any other transient panel closes.
#[test]
fn the_rename_row_opens_the_prefilled_panel_for_an_applied_custom() {
    let (mut player, _state) = test_player();
    let saved = saved_custom("Very Fuzzed", 2.5, GAIN_MAX_DB);
    player.custom_eq_presets.push(saved.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(saved)),
    );
    player.jump_time_visible = true;

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));

    assert!(player.save_preset_open);
    assert!(!player.jump_time_visible);
    assert_eq!(player.rename_preset_target.as_deref(), Some("Very Fuzzed"));
    assert_eq!(player.save_preset_name, "Very Fuzzed");
    assert_eq!(player.save_preset_note, None);
    assert_eq!(player.applied_custom_preset.as_deref(), Some("Very Fuzzed"));
}

// Without an applied saved custom — a fresh launch or after a built-in pick —
// the rename row is not offered and dispatching its message changes nothing.
#[test]
fn the_rename_row_is_a_noop_without_an_applied_custom() {
    let (mut player, _state) = test_player();
    player
        .custom_eq_presets
        .push(saved_custom("Very Fuzzed", 0.0, 0.0));

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));
    assert!(!player.save_preset_open);
    assert_eq!(player.rename_preset_target, None);

    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));
    assert!(!player.save_preset_open);
    assert_eq!(player.rename_preset_target, None);
    assert_eq!(player.applied_custom_preset, None);
}

// Enter renames exactly the target saved custom in place: the new name keeps
// the target's stored position, preamp, and band gains, the panel closes, and
// the applied name follows without touching the live curve.
#[test]
fn rename_preset_submitted_renames_in_place_keeping_curve_and_order() {
    let (mut player, state) = test_player();
    let first = saved_custom("Very Fuzzed", 2.5, GAIN_MAX_DB);
    let second = saved_custom("Morning Drive", -1.0, GAIN_MIN_DB);
    player.custom_eq_presets.push(first.clone());
    player.custom_eq_presets.push(second.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(first.clone())),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("  Fuzz Supreme  ".to_string()),
    );

    let _ = update(&mut player, Message::RenamePresetSubmitted);

    assert!(!player.save_preset_open);
    assert_eq!(player.rename_preset_target, None);
    assert_eq!(player.save_preset_note, None);
    assert_eq!(player.custom_eq_presets.len(), 2);
    assert_eq!(player.custom_eq_presets[0].name, "Fuzz Supreme");
    assert_eq!(player.custom_eq_presets[0].preamp, first.preamp);
    assert_eq!(player.custom_eq_presets[0].bands, first.bands);
    assert_eq!(player.custom_eq_presets[1].name, "Morning Drive");
    assert_eq!(player.custom_eq_presets[1].preamp, second.preamp);
    assert_eq!(player.custom_eq_presets[1].bands, second.bands);
    assert_eq!(
        player.applied_custom_preset.as_deref(),
        Some("Fuzz Supreme")
    );
    let state = state.blocking_lock();
    assert_eq!(state.eq_preamp(), first.preamp);
    assert_eq!(state.eq_bands(), first.bands);
}

// Renaming a preset to its own name in different casing is accepted: one row
// stays and it stores the new casing.
#[test]
fn rename_preset_submitted_accepts_the_same_name_in_new_casing() {
    let (mut player, _state) = test_player();
    let saved = saved_custom("Very Fuzzed", 0.0, 0.0);
    player.custom_eq_presets.push(saved.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(saved)),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("very fuzzed".to_string()),
    );

    let _ = update(&mut player, Message::RenamePresetSubmitted);

    assert!(!player.save_preset_open);
    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "very fuzzed");
    assert_eq!(player.applied_custom_preset.as_deref(), Some("very fuzzed"));
}

// Every refused name keeps the panel open with its note and changes neither
// the saved list nor the rename target: blank, colon, line break, a built-in's
// name, and another saved custom's name.
#[test]
fn rename_preset_submitted_refuses_blank_colon_line_break_builtin_and_taken_names() {
    let (mut player, _state) = test_player();
    let target = saved_custom("Very Fuzzed", 0.0, 0.0);
    player.custom_eq_presets.push(target.clone());
    player
        .custom_eq_presets
        .push(saved_custom("Morning Drive", 0.0, 0.0));
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(target)),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));

    for (typed, note) in [
        ("   ", crate::ui::naming::EMPTY_NAME_NOTE),
        ("A:name", crate::ui::naming::COLON_NAME_NOTE),
        ("Fuzz\nBass", crate::ui::naming::LINE_BREAK_NAME_NOTE),
        ("rock", views::BUILT_IN_NAME_NOTE),
        ("morning drive", views::PRESET_TAKEN_NAME_NOTE),
    ] {
        let _ = update(
            &mut player,
            Message::SavePresetNameChanged(typed.to_string()),
        );
        let _ = update(&mut player, Message::RenamePresetSubmitted);
        assert!(
            player.save_preset_open,
            "{typed:?} must keep the panel open"
        );
        assert_eq!(
            player.rename_preset_target.as_deref(),
            Some("Very Fuzzed"),
            "{typed:?} must keep the target"
        );
        assert_eq!(player.save_preset_note, Some(note), "{typed:?}");
        assert_eq!(player.custom_eq_presets.len(), 2, "{typed:?}");
        assert_eq!(player.custom_eq_presets[0].name, "Very Fuzzed", "{typed:?}");
        assert_eq!(
            player.custom_eq_presets[1].name, "Morning Drive",
            "{typed:?}"
        );
    }
}

// Closing the panel or reopening the plain Save panel drops rename mode; the
// plain Save and Delete submits no-op while it is up; and a target that has
// disappeared closes the panel without changing the list.
#[test]
fn closing_or_reopening_the_panel_drops_the_rename_mode() {
    let (mut player, _state) = test_player();
    let saved = saved_custom("Very Fuzzed", 0.0, 0.0);
    player.custom_eq_presets.push(saved.clone());
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(saved)),
    );
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));
    assert_eq!(player.rename_preset_target.as_deref(), Some("Very Fuzzed"));

    // The plain Save and Delete submits act only on their own mode.
    let _ = update(&mut player, Message::SavePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(player.rename_preset_target.as_deref(), Some("Very Fuzzed"));
    assert_eq!(player.custom_eq_presets.len(), 1);
    let _ = update(&mut player, Message::DeletePresetSubmitted);
    assert!(player.save_preset_open);
    assert_eq!(player.rename_preset_target.as_deref(), Some("Very Fuzzed"));
    assert_eq!(player.custom_eq_presets.len(), 1);

    let _ = update(&mut player, Message::ToggleSavePreset);
    assert!(!player.save_preset_open);
    assert_eq!(player.rename_preset_target, None);

    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Save));
    assert!(player.save_preset_open);
    assert_eq!(player.rename_preset_target, None);
    assert_eq!(player.save_preset_name, "");

    // Reopen rename mode, then make its target disappear before submitting.
    let _ = update(&mut player, Message::EqPresetSelected(PresetChoice::Rename));
    assert_eq!(player.rename_preset_target.as_deref(), Some("Very Fuzzed"));
    player.custom_eq_presets.clear();
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Ghost".to_string()),
    );
    let _ = update(&mut player, Message::RenamePresetSubmitted);
    assert!(!player.save_preset_open);
    assert_eq!(player.rename_preset_target, None);
    assert!(player.custom_eq_presets.is_empty());
}
