//! Equalizer preset menu navigation driven through `update`: the opening
//! highlight on the applied preset's row, the Up/Down clamp over the menu's
//! rebuilt rows, the activation parity of every row with the row's own mouse
//! message, the menu's place among the mutually exclusive transient panels,
//! and the Escape close — the same shape as the Sort panel's navigation
//! tests.

use super::*;

/// The player's preset menu rows for its current state: the same
/// `preset_choices` list the overlay draws, with the same arguments.
fn menu_rows(player: &WinampPlayer) -> Vec<PresetChoice> {
    crate::ui::views::preset_choices(
        &player.custom_eq_presets,
        player.applied_custom_preset.is_some(),
    )
}

/// A player with two saved customs, one of them applied: the menu's rows then
/// carry `Save preset…`, `Rename preset…`, `Delete preset…`, the built-ins,
/// and both customs in stored order.
fn player_with_applied_custom() -> WinampPlayer {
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
    let applied = player.custom_eq_presets[1].clone();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::Custom(applied)),
    );
    player
}

// Opening the menu — the preset field's press or Alt+P's toggle — starts the
// highlight on the applied built-in preset's row within the menu's rows, not
// on the first row.
#[test]
fn eq_preset_menu_opens_on_the_applied_built_ins_row() {
    let (mut player, _state) = test_player();
    let rock = rock_preset();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock)),
    );

    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    assert!(player.eq_preset_menu_open);
    let expected = menu_rows(&player)
        .iter()
        .position(|choice| *choice == PresetChoice::BuiltIn(rock))
        .expect("the applied built-in must be a drawn row");
    assert_eq!(
        player.eq_preset_menu_selected, expected,
        "the opening highlight must sit on the applied preset's row"
    );
}

// A hand-tuned curve and an applied saved custom both read `Custom` in the
// closed field and name no built-in row, so the opening highlight sits on the
// `Save preset…` row.
#[test]
fn eq_preset_menu_opens_on_the_save_row_for_a_custom_curve() {
    let (mut fresh, _state) = test_player();
    let _ = update(&mut fresh, Message::ToggleEqPresetMenu);
    assert!(fresh.eq_preset_menu_open);
    assert_eq!(
        fresh.eq_preset_menu_selected, 0,
        "a fresh launch opens on Save"
    );

    let mut applied = player_with_applied_custom();
    let _ = update(&mut applied, Message::ToggleEqPresetMenu);
    assert!(applied.eq_preset_menu_open);
    assert_eq!(
        applied.eq_preset_menu_selected, 0,
        "an applied custom opens on Save, not on a built-in row"
    );
}

// Closing and reopening starts the highlight over at the applied row, even
// when a previous open of a differently shaped menu left an index behind.
#[test]
fn eq_preset_menu_reopening_starts_the_highlight_at_the_applied_row() {
    let (mut player, _state) = test_player();
    let rock = rock_preset();
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock)),
    );
    let expected = menu_rows(&player)
        .iter()
        .position(|choice| *choice == PresetChoice::BuiltIn(rock))
        .expect("the applied built-in must be a drawn row");

    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    let _ = update(&mut player, Message::EqPresetSelectionDown);
    let _ = update(&mut player, Message::EqPresetSelectionDown);
    assert!(player.eq_preset_menu_selected > expected);

    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    assert!(!player.eq_preset_menu_open);
    // A stale index, as a menu with more rows could leave behind.
    player.eq_preset_menu_selected = 99;
    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    assert!(player.eq_preset_menu_open);
    assert_eq!(
        player.eq_preset_menu_selected, expected,
        "opening resets the highlight to the applied row"
    );
}

// Up holds the first row and Down walks to the last drawn row, clamping at
// both ends over the menu's current rows — which include the Rename and
// Delete rows while a saved custom is applied.
#[test]
fn eq_preset_menu_up_and_down_clamp_at_the_first_and_last_row() {
    let mut player = player_with_applied_custom();
    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    let last = menu_rows(&player).len() - 1;
    assert!(last >= 2, "the applied custom adds the Rename/Delete rows");

    let _ = update(&mut player, Message::EqPresetSelectionUp);
    assert_eq!(
        player.eq_preset_menu_selected, 0,
        "Up at the first row holds it"
    );

    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::EqPresetSelectionDown);
    }
    assert_eq!(
        player.eq_preset_menu_selected, last,
        "Down clamps at the last drawn row"
    );

    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::EqPresetSelectionUp);
    }
    assert_eq!(
        player.eq_preset_menu_selected, 0,
        "Up clamps at the first row"
    );
}

// Every drawn row — `Save preset…`, the rename and delete rows, each
// built-in, and each saved custom — activated by keyboard lands on exactly
// the state the row's own mouse message produces, on an identically prepared
// player, and closes the menu.
#[test]
fn eq_preset_menu_activate_runs_each_row_exactly_like_its_mouse_click() {
    for index in 0..menu_rows(&player_with_applied_custom()).len() {
        let mut keyboard = player_with_applied_custom();
        let rows = menu_rows(&keyboard);
        let choice = rows[index].clone();
        let _ = update(&mut keyboard, Message::ToggleEqPresetMenu);
        keyboard.eq_preset_menu_selected = index;
        let _ = update(&mut keyboard, Message::EqPresetSelectionActivate);
        assert!(
            !keyboard.eq_preset_menu_open,
            "row {index} ({choice}) must close the menu"
        );

        let mut mouse = player_with_applied_custom();
        let _ = update(&mut mouse, Message::EqPresetSelected(choice.clone()));

        let keyboard_state = applied_curve_state(&keyboard);
        let mouse_state = applied_curve_state(&mouse);
        assert_eq!(
            keyboard_state, mouse_state,
            "row {index} ({choice}) must land like its click"
        );
        assert_eq!(
            keyboard.save_preset_open, mouse.save_preset_open,
            "row {index} ({choice}) must open the naming panel like its click"
        );
        assert_eq!(
            keyboard.rename_preset_target, mouse.rename_preset_target,
            "row {index} ({choice}) must open rename mode like its click"
        );
        assert_eq!(
            keyboard.delete_preset_open, mouse.delete_preset_open,
            "row {index} ({choice}) must open delete mode like its click"
        );
    }
}

/// The shared equalizer state a preset row writes: the applied built-in's
/// name, the stored curve, and the applied custom's name.
fn applied_curve_state(
    player: &WinampPlayer,
) -> (Option<&'static str>, [f32; BAND_COUNT], Option<String>) {
    let state = player.state.blocking_lock();
    (
        state.eq_preset().map(|preset| preset.name),
        state.eq_bands(),
        player.applied_custom_preset.clone(),
    )
}

// An index past the drawn rows — a stale one a differently shaped menu left
// behind — runs nothing and leaves the menu open.
#[test]
fn eq_preset_menu_activate_with_a_stale_index_runs_nothing() {
    let mut player = player_with_applied_custom();
    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    player.eq_preset_menu_selected = menu_rows(&player).len() + 3;
    let _ = update(&mut player, Message::EqPresetSelectionActivate);
    assert!(
        player.eq_preset_menu_open,
        "a stale index must leave the menu open"
    );
    assert!(
        !player.save_preset_open && player.rename_preset_target.is_none(),
        "a stale index must run no row"
    );
}

// A row picked by mouse — the same `EqPresetSelected` the keyboard route
// dispatches — closes the menu too, so both routes close it exactly once.
#[test]
fn eq_preset_menu_a_mouse_row_pick_closes_the_menu() {
    let (mut player, _state) = test_player();
    let rock = rock_preset();
    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock)),
    );
    assert!(!player.eq_preset_menu_open);
    let state = player.state.blocking_lock();
    assert_eq!(state.eq_preset(), Some(rock));
}

// Opening the preset menu closes every other transient panel, exactly as the
// other panels' openings close it: the two are mutually exclusive.
#[test]
fn eq_preset_menu_and_other_transient_panels_are_mutually_exclusive() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);

    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    assert!(player.eq_preset_menu_open);
    assert!(
        !player.sort_menu_open,
        "opening the menu closes the Sort panel"
    );

    let _ = update(&mut player, Message::ToggleOptions);
    assert!(player.options_visible);
    assert!(
        !player.eq_preset_menu_open,
        "opening another panel closes the preset menu"
    );
}

// Escape closes the menu through the shared transient-panel closer, applying
// no preset.
#[test]
fn escape_closes_the_eq_preset_menu() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    let _ = update(&mut player, Message::EscapePressed);
    assert!(!player.eq_preset_menu_open);
    assert!(!player.save_preset_open, "Escape applies nothing");
}

// Alt+P and the field's press open the menu from a shaded window only after
// restoring it, like every other transient panel's opening.
#[test]
fn eq_preset_menu_opens_from_a_shaded_window_after_restoring_it() {
    let (mut player, _state) = test_player();
    player.shaded = true;
    let _ = update(&mut player, Message::ToggleEqPresetMenu);
    assert!(player.eq_preset_menu_open);
    assert!(!player.shaded, "opening restores a shaded window first");
}
