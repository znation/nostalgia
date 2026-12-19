//! Saved keymap overrides and the moved chords that swallow an action's old
//! default, plus the default Shift+B and Shift+Z album steps.

use super::*;

#[test]
fn a_saved_keymap_rebinds_and_unbinds_next_without_changing_the_default_table() {
    // No overrides keeps the classic B binding.
    assert_maps!(Key::Character("b".into()), Modifiers::NONE => Message::NextTrack);
    assert_unbound!(Key::Character("n".into()), Modifiers::NONE);

    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "j").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("j".into()), Modifiers::NONE)
        ),
        Some(Message::NextTrack)
    ));
    // The old default stops answering once the action has moved.
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("b".into()), Modifiers::NONE)
        )
        .is_none()
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("next", "").is_ok());
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("b".into()), Modifiers::NONE)
        )
        .is_none()
    );
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("n".into()), Modifiers::NONE)
        )
        .is_none(),
        "unbinding Next must not bind the letter N to something else"
    );
}

#[test]
fn a_saved_chord_replaces_its_actions_default() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("volume-up", "ctrl+shift+k").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("k".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::VolumeUp)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Named(key::Named::ArrowUp), Modifiers::NONE)
        )
        .is_none(),
        "the old arrow binding must stop after the move"
    );
}

#[test]
fn a_moved_letter_action_swallows_its_shifted_default() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("shuffle", "j").is_ok());
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("s".into()), Modifiers::SHIFT)
        )
        .is_none(),
        "Shift+S is the classic table's shifted form of Shuffle, so it must stop with plain S"
    );

    // Moving Next no longer takes Shift+B with it: that chord is next-album's
    // own exact default, not the classic table's shifted form of Next.
    let mut moved_next = Keymap::default();
    assert!(moved_next.set("next", "j").is_ok());
    assert!(matches!(
        message_for_with(
            &moved_next,
            key_pressed(Key::Character("b".into()), Modifiers::SHIFT)
        ),
        Some(Message::NextAlbum)
    ));

    // A shifted chord that the classic table sends to a different action is
    // not the moved action's old default: Shift+V still fades after Stop moves.
    let mut moved_stop = Keymap::default();
    assert!(moved_stop.set("stop", "j").is_ok());
    assert!(matches!(
        message_for_with(
            &moved_stop,
            key_pressed(Key::Character("v".into()), Modifiers::SHIFT)
        ),
        Some(Message::FadeOutAndStop)
    ));

    // When the override itself is the shifted chord, it is the binding that
    // answers rather than a suppressed default.
    let mut shifted = Keymap::default();
    assert!(shifted.set("next-album", "shift+b").is_ok());
    assert!(matches!(
        message_for_with(
            &shifted,
            key_pressed(Key::Character("b".into()), Modifiers::SHIFT)
        ),
        Some(Message::NextAlbum)
    ));
}

#[test]
fn message_for_maps_shift_b_and_shift_z_to_the_album_steps() {
    for character in ["b", "B"] {
        assert!(
            matches!(
                message_for(key_pressed(
                    Key::Character(character.into()),
                    Modifiers::SHIFT
                )),
                Some(Message::NextAlbum)
            ),
            "Shift+{character} must step to the next album"
        );
    }
    for character in ["z", "Z"] {
        assert!(
            matches!(
                message_for(key_pressed(
                    Key::Character(character.into()),
                    Modifiers::SHIFT
                )),
                Some(Message::PreviousAlbum)
            ),
            "Shift+{character} must step to the previous album"
        );
    }

    // The unshifted letters keep stepping one track.
    assert!(matches!(
        message_for(key_pressed(Key::Character("b".into()), Modifiers::NONE)),
        Some(Message::NextTrack)
    ));
    assert!(matches!(
        message_for(key_pressed(Key::Character("z".into()), Modifiers::NONE)),
        Some(Message::PreviousTrack)
    ));
}

#[test]
fn a_moved_album_action_leaves_its_shifted_chord_unbound() {
    let mut moved = Keymap::default();
    assert!(moved.set("next-album", "j").is_ok());
    assert!(
        message_for_with(
            &moved,
            key_pressed(Key::Character("b".into()), Modifiers::SHIFT)
        )
        .is_none(),
        "the album step's old shifted chord must stop with the move"
    );
    assert!(matches!(
        message_for_with(
            &moved,
            key_pressed(Key::Character("j".into()), Modifiers::NONE)
        ),
        Some(Message::NextAlbum)
    ));

    let mut unbound = Keymap::default();
    assert!(unbound.set("next-album", "").is_ok());
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("b".into()), Modifiers::SHIFT)
        )
        .is_none(),
        "an unbound album step's chord answers nothing"
    );
    // Plain B still steps one track rather than falling back to the album step.
    assert!(matches!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("b".into()), Modifiers::NONE)
        ),
        Some(Message::NextTrack)
    ));
}

#[test]
fn a_moved_named_key_action_swallows_its_shifted_default() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("move-browse-selection-up", "ctrl+k").is_ok());
    assert!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Named(key::Named::ArrowUp),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        )
        .is_none(),
        "Ctrl+Shift+Up is the classic table's shifted form of MoveBrowseSelectionUp"
    );

    // Ctrl+Shift+R keeps its own RandomizeBrowse action after Ctrl+R moves.
    let mut moved_reverse = Keymap::default();
    assert!(moved_reverse.set("reverse-browse", "ctrl+k").is_ok());
    assert!(matches!(
        message_for_with(
            &moved_reverse,
            key_pressed(
                Key::Character("r".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::RandomizeBrowse)
    ));
}

#[test]
fn a_saved_preferences_chord_replaces_ctrl_p() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("preferences", "ctrl+shift+k").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("k".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::TogglePreferences)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("p".into()), Modifiers::CTRL)
        )
        .is_none(),
        "Ctrl+P must stop answering after the move"
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("preferences", "").is_ok());
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("p".into()), Modifiers::CTRL)
        )
        .is_none(),
        "an empty value must unbind Ctrl+P"
    );
}

#[test]
fn a_saved_play_url_chord_replaces_ctrl_l() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("play-url", "ctrl+shift+u").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("u".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::TogglePlayUrl)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("l".into()), Modifiers::CTRL)
        )
        .is_none(),
        "Ctrl+L must stop answering after the move"
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("play-url", "").is_ok());
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("l".into()), Modifiers::CTRL)
        )
        .is_none(),
        "an empty value must unbind Ctrl+L"
    );
}

#[test]
fn a_saved_visualization_window_chord_replaces_ctrl_shift_e() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("visualization-window", "ctrl+shift+u").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("u".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::ToggleVisualizationWindow)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("e".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        )
        .is_none(),
        "Ctrl+Shift+E must stop answering after the move"
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("visualization-window", "").is_ok());
    for character in ["e", "u"] {
        assert!(
            message_for_with(
                &unbound,
                key_pressed(
                    Key::Character(character.into()),
                    Modifiers::CTRL | Modifiers::SHIFT
                )
            )
            .is_none(),
            "an empty value must unbind Ctrl+Shift+{character}"
        );
    }
}

#[test]
fn each_transient_menu_mapper_routes_a_saved_override_and_swallows_its_old_chord() {
    // Moving Next from its classic B chord to J must hold in each transient
    // menu mapper's fallthrough, not only in the general mapper: a chord that
    // is not the menu's own Up, Down, or Enter keeps its normal binding under
    // the saved keymap, so J routes NextTrack and B answers nothing once the
    // action has moved.
    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "j").is_ok());
    let press = |chord: &str| key_pressed(Key::Character(chord.into()), Modifiers::NONE);

    assert!(
        matches!(
            message_for_options_with(&keymap, press("j")),
            Some(Message::NextTrack)
        ),
        "the options mapper must route the saved Next chord"
    );
    assert!(
        message_for_options_with(&keymap, press("b")).is_none(),
        "B is Next's old default and must stop answering after the move"
    );

    assert!(
        matches!(
            message_for_sort_menu_with(&keymap, press("j")),
            Some(Message::NextTrack)
        ),
        "the sort panel mapper must route the saved Next chord"
    );
    assert!(
        message_for_sort_menu_with(&keymap, press("b")).is_none(),
        "B is Next's old default and must stop answering after the move"
    );

    assert!(
        matches!(
            message_for_browse_context_with(&keymap, press("j")),
            Some(Message::NextTrack)
        ),
        "the BROWSE context mapper must route the saved Next chord"
    );
    assert!(
        message_for_browse_context_with(&keymap, press("b")).is_none(),
        "B is Next's old default and must stop answering after the move"
    );
}

#[test]
fn a_named_key_override_does_not_move_the_transient_menus_own_capture() {
    // The transient menus' own Up/Down/Enter capture stays fixed: an override
    // claiming the bare Up chord for Search leaves each mapper capturing
    // ArrowUp as its own highlight move, even though the general mapper
    // routes that chord to the overridden action.
    let mut keymap = Keymap::default();
    assert!(keymap.set("search", "up").is_ok());
    let up = || key_pressed(Key::Named(key::Named::ArrowUp), Modifiers::NONE);

    // The override is live in the general mapper ...
    assert!(
        matches!(message_for_with(&keymap, up()), Some(Message::FocusSearch)),
        "the saved Up chord must route FocusSearch outside the menus"
    );
    // ... but the menus capture first.
    assert!(
        matches!(
            message_for_options_with(&keymap, up()),
            Some(Message::OptionsSelectionUp)
        ),
        "the options mapper must keep capturing bare Up"
    );
    assert!(
        matches!(
            message_for_sort_menu_with(&keymap, up()),
            Some(Message::SortMenuSelectionUp)
        ),
        "the sort panel mapper must keep capturing bare Up"
    );
    assert!(
        matches!(
            message_for_browse_context_with(&keymap, up()),
            Some(Message::BrowseContextSelectionUp)
        ),
        "the BROWSE context mapper must keep capturing bare Up"
    );
}

#[test]
fn the_jump_file_mapper_routes_a_saved_override_and_swallows_its_old_chord() {
    // The Jump to File panel captures only its four named keys, so every other
    // press reaches `message_for_with` under the saved keymap. Moving Next from
    // its classic B chord to J must hold in that fallthrough: J — which is also
    // Jump to File's own untouched default — answers with the override's action,
    // because an override wins a collision with another action's default, and B
    // stops answering once the action has moved.
    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "j").is_ok());
    let press = |chord: &str| key_pressed(Key::Character(chord.into()), Modifiers::NONE);

    assert!(
        matches!(
            message_for_jump_file_with(&keymap, press("j")),
            Some(Message::NextTrack)
        ),
        "the jump panel's fallthrough must route the saved Next chord"
    );
    assert!(
        message_for_jump_file_with(&keymap, press("b")).is_none(),
        "B is Next's old default and must stop answering after the move"
    );
}

#[test]
fn the_jump_file_panel_keeps_capturing_its_four_keys_under_a_saved_keymap() {
    // The panel's four named captures stay fixed whatever the saved keymap says.
    // Moving the actions that own Up, Down, Page Up, and Page Down to free
    // chords leaves the panel capturing all four, while the fallthrough — what a
    // general mapper would do with those chords — now answers nothing for any of
    // them, so a capture arm that were dropped or routed through the keymap would
    // return `None` here instead of the panel's own highlight move.
    let mut keymap = Keymap::default();
    assert!(keymap.set("volume-up", "q").is_ok());
    assert!(keymap.set("volume-down", "h").is_ok());
    assert!(keymap.set("scroll-page-up", "y").is_ok());
    assert!(keymap.set("scroll-page-down", "u").is_ok());
    let press = |named: key::Named| key_pressed(Key::Named(named), Modifiers::NONE);

    assert!(
        message_for_with(&keymap, press(key::Named::ArrowUp)).is_none()
            && message_for_with(&keymap, press(key::Named::ArrowDown)).is_none(),
        "the moved volume actions' old arrows must answer nothing in the fallthrough"
    );
    assert!(
        message_for_with(&keymap, press(key::Named::PageUp)).is_none()
            && message_for_with(&keymap, press(key::Named::PageDown)).is_none(),
        "the moved paging actions' old page keys must answer nothing in the fallthrough"
    );

    assert!(
        matches!(
            message_for_jump_file_with(&keymap, press(key::Named::ArrowUp)),
            Some(Message::JumpFileSelectionUp)
        ),
        "the panel must keep capturing bare Up"
    );
    assert!(
        matches!(
            message_for_jump_file_with(&keymap, press(key::Named::ArrowDown)),
            Some(Message::JumpFileSelectionDown)
        ),
        "the panel must keep capturing bare Down"
    );
    assert!(
        matches!(
            message_for_jump_file_with(&keymap, press(key::Named::PageUp)),
            Some(Message::JumpFileSelectionPageUp)
        ),
        "the panel must keep capturing bare Page Up"
    );
    assert!(
        matches!(
            message_for_jump_file_with(&keymap, press(key::Named::PageDown)),
            Some(Message::JumpFileSelectionPageDown)
        ),
        "the panel must keep capturing bare Page Down"
    );
}
