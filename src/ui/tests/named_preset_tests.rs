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

// A remote `save-preset-as` saves the live curve without the panel: the
// named custom lands with the applied preamp and bands while the panel's
// open flag, typed name, and note stay as they were, nothing is applied, no
// backend curve is forwarded, and the next settings snapshot carries the
// custom so a relaunch offers it.
#[test]
fn save_preset_as_remote_saves_the_live_curve_with_the_panel_closed() {
    let (recording, mut player, state) = player_with_recording();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    player.save_preset_open = true;
    player.save_preset_name = "Typed name".to_string();
    player.save_preset_note = Some(views::NO_SUCH_PRESET_NOTE);
    let calls = recording.calls().len();

    let _ = update(
        &mut player,
        Message::SavePresetAsRemote("  Very Fuzzed ".to_string()),
    );

    assert_eq!(player.custom_eq_presets.len(), 1);
    let saved = &player.custom_eq_presets[0];
    assert_eq!(saved.name, "Very Fuzzed");
    assert_eq!(saved.preamp, rock_preset().preamp);
    assert_eq!(saved.bands, rock_preset().bands);
    assert!(player.save_preset_open);
    assert_eq!(player.save_preset_name, "Typed name");
    assert_eq!(player.save_preset_note, Some(views::NO_SUCH_PRESET_NOTE));
    assert_eq!(player.applied_custom_preset, None);
    assert_eq!(recording.calls().len(), calls);
    {
        let state = state.blocking_lock();
        assert_eq!(state.eq_preset(), Some(rock_preset()));
    }
    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the save persisted a snapshot");
    assert!(
        last.to_text().contains("eq_custom_preset=Very Fuzzed:"),
        "the saved snapshot must carry the custom preset line: {}",
        last.to_text()
    );
}

// A matching saved custom is replaced in place: only its curve changes, its
// stored name and position stay, no duplicate is added, and the other saved
// custom's position and curve stay put.
#[test]
fn save_preset_as_remote_replaces_a_matching_custom_and_keeps_its_stored_name() {
    let (_recording, mut player, _state) = player_with_recording();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    let old = CustomPreset::from_curve(String::from("My Studio"), -1.0, [0.0; BAND_COUNT]);
    let other = CustomPreset::from_curve(String::from("Other"), 1.5, [1.0; BAND_COUNT]);
    player.custom_eq_presets.push(old);
    player.custom_eq_presets.push(other.clone());

    let _ = update(
        &mut player,
        Message::SavePresetAsRemote("my studio".to_string()),
    );

    assert_eq!(player.custom_eq_presets.len(), 2);
    let replaced = &player.custom_eq_presets[0];
    assert_eq!(replaced.name, "My Studio");
    assert_eq!(replaced.preamp, rock_preset().preamp);
    assert_eq!(replaced.bands, rock_preset().bands);
    assert_eq!(player.custom_eq_presets[1].name, "Other");
    assert_eq!(player.custom_eq_presets[1].preamp, other.preamp);
    assert_eq!(player.custom_eq_presets[1].bands, other.bands);
    assert_eq!(player.applied_custom_preset, None);
}

// Built-in names in any case and names the settings line cannot carry change
// no saved preset and leave the panel and its fields exactly as they were.
#[test]
fn save_preset_as_remote_is_a_noop_for_a_builtin_or_an_unusable_name() {
    let (recording, mut player, state) = player_with_recording();
    let existing = CustomPreset::from_curve(String::from("Morning Drive"), -1.0, [0.0; BAND_COUNT]);
    player.custom_eq_presets.push(existing.clone());
    player.save_preset_open = true;
    player.delete_preset_open = true;
    player.save_preset_name = "Typed name".to_string();
    player.save_preset_note = Some(views::NO_SUCH_PRESET_NOTE);
    player.rename_preset_target = Some(String::from("Morning Drive"));
    {
        let mut state = state.blocking_lock();
        state.set_eq_preamp(2.5);
        state.set_eq_band(0, 3.0);
    }
    let calls = recording.calls().len();

    for name in ["Rock", "rOcK", "Bad:Name", "   ", "Line\nBreak"] {
        let _ = update(&mut player, Message::SavePresetAsRemote(name.to_string()));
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
        assert!(player.delete_preset_open, "{name:?}");
        assert_eq!(player.save_preset_name, "Typed name", "{name:?}");
        assert_eq!(
            player.save_preset_note,
            Some(views::NO_SUCH_PRESET_NOTE),
            "{name:?}"
        );
        assert_eq!(
            player.rename_preset_target,
            Some(String::from("Morning Drive")),
            "{name:?}"
        );
        assert_eq!(recording.calls().len(), calls, "{name:?}");
    }
    let state = state.blocking_lock();
    assert_eq!(state.eq_preamp(), 2.5);
    assert_eq!(state.eq_bands()[0], 3.0);
    assert_eq!(state.eq_preset(), None);
}

// Saving under a new name appends it and leaves the equalizer's flags, live
// curve, applied custom, other saved customs, and the backend alone.
#[test]
fn save_preset_as_remote_leaves_the_equalizer_and_other_presets_alone() {
    let (recording, mut player, state) = player_with_recording();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    let first = CustomPreset::from_curve(String::from("My Studio"), -1.0, [0.0; BAND_COUNT]);
    let second = CustomPreset::from_curve(String::from("Other"), 1.5, [1.0; BAND_COUNT]);
    player.custom_eq_presets.push(first.clone());
    player.custom_eq_presets.push(second.clone());
    player.applied_custom_preset = Some(String::from("My Studio"));
    {
        let mut state = state.blocking_lock();
        state.eq_enabled = true;
        state.eq_auto = true;
    }
    let calls = recording.calls().len();

    let _ = update(
        &mut player,
        Message::SavePresetAsRemote("Fresh Curve".to_string()),
    );

    assert_eq!(player.custom_eq_presets.len(), 3);
    assert_eq!(player.custom_eq_presets[0].name, "My Studio");
    assert_eq!(player.custom_eq_presets[0].preamp, first.preamp);
    assert_eq!(player.custom_eq_presets[0].bands, first.bands);
    assert_eq!(player.custom_eq_presets[1].name, "Other");
    assert_eq!(player.custom_eq_presets[1].preamp, second.preamp);
    assert_eq!(player.custom_eq_presets[1].bands, second.bands);
    assert_eq!(player.custom_eq_presets[2].name, "Fresh Curve");
    assert_eq!(player.custom_eq_presets[2].preamp, rock_preset().preamp);
    assert_eq!(player.custom_eq_presets[2].bands, rock_preset().bands);
    assert_eq!(
        player.applied_custom_preset,
        Some(String::from("My Studio"))
    );
    assert_eq!(recording.calls().len(), calls);
    let state = state.blocking_lock();
    assert!(state.eq_enabled);
    assert!(state.eq_auto);
    assert_eq!(state.eq_preamp(), rock_preset().preamp);
    assert_eq!(state.eq_bands(), rock_preset().bands);
    assert_eq!(state.eq_preset(), Some(rock_preset()));
}
