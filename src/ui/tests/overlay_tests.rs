//! `apply_overlays`' About-over-Options precedence through the root view.
//!
//! The overlays themselves are pinned at the direct-call level in
//! `views::tests::chrome`; `file_info` ahead of `jump_time` is pinned by
//! `jump_time_tests`; and the options menu's root-view draw and shade
//! suppression are pinned by `screen_tests`'
//! `options_panel_draws_over_the_player_and_drops_out_in_shade_mode`. What
//! those miss is the About-vs-Options order: the handlers clear one flag
//! before setting the other, so no other test sets both and reaches
//! `apply_overlays`.

use super::*;

fn player_showing_options() -> WinampPlayer {
    let (mut player, _state) = test_player();
    player.options_visible = true;
    player
}

// The Sort panel's own view is pinned in `views::tests::sort_menu`; this pin
// is the root view's `apply_overlays` branch that draws it when the button's
// flag is set. The default Artists level offers the single Name field.
#[test]
fn the_root_view_draws_the_sort_panel_when_its_flag_is_set() {
    let (mut player, _state) = test_player();
    player.sort_menu_open = true;

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["SORT", "Name: Asc", "Name: Desc", "Close"] {
        assert!(texts.contains(&expected), "{expected:?} missing: {texts:?}");
    }
}

// The handler that opens About while the options menu is open clears its
// flag (window_tests pins that), so these flags are set directly to isolate
// `apply_overlays`' own order: whichever pair of flags ends up set together,
// both About and Options visible must still draw only the About panel.
#[test]
fn the_about_overlay_wins_over_the_options_menu() {
    let mut player = player_showing_options();
    player.about_visible = true;

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"ABOUT NOSTALGIA"), "{texts:?}");
    assert!(!texts.contains(&"OPTIONS"), "{texts:?}");
}

/// A player with both naming panels open at once — the pair the overlay
/// precedence has to pick between.
pub(super) fn player_showing_save_panels() -> WinampPlayer {
    let (mut player, _state) = test_player();
    player.save_list_open = true;
    player.save_preset_open = true;
    player
}

// The handler that opens one of the save panels closes the other (and every
// other panel), so the flags are set directly to isolate `apply_overlays`'
// own order: whichever pair ends up set together, the Save list panel must
// still win, as it sits ahead of the Save preset panel in `apply_overlays`.
#[test]
fn the_save_list_panel_wins_over_the_save_preset_panel() {
    let player = player_showing_save_panels();

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"SAVE LIST"), "{texts:?}");
    assert!(!texts.contains(&"SAVE PRESET"), "{texts:?}");
}

#[test]
fn the_root_view_draws_the_rename_panel_for_a_rename_target() {
    let (mut player, _state) = test_player();
    player.save_list_open = true;
    player.save_list_name = "Morning Drive".to_string();
    player.rename_list_target = Some("Morning Drive".to_string());

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"RENAME LIST"), "{texts:?}");
    assert!(!texts.contains(&"SAVE LIST"), "{texts:?}");
}

#[test]
fn the_root_view_draws_the_save_preset_panel_when_only_its_flag_is_set() {
    let (mut player, _state) = test_player();
    player.save_preset_open = true;

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"SAVE PRESET"), "{texts:?}");
    assert!(!texts.contains(&"SAVE LIST"), "{texts:?}");
}

#[test]
fn the_root_view_draws_no_save_panels_while_shaded() {
    let mut player = player_showing_save_panels();
    player.shaded = true;

    let capture = captured_root_view_text_bounds(&player);
    assert!(!capture.texts().any(|t| t == "SAVE LIST"));
    assert!(!capture.texts().any(|t| t == "SAVE PRESET"));
}
