//! Panel-opening shortcuts and their saved-chord overrides: Jump to time,
//! Preferences, the visualization window, Play URL, the library panel, Save
//! list, Bookmarks, and the saved chords that replace their defaults.

use super::*;

#[test]
fn message_for_maps_ctrl_j_to_jump_time() {
    for character in ["j", "J"] {
        let event = key_pressed(Key::Character(character.into()), Modifiers::CTRL);
        assert!(matches!(message_for(event), Some(Message::ToggleJumpTime)));
    }
    for modifiers in [
        Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        let event = key_pressed(Key::Character("j".into()), modifiers);
        assert!(message_for(event).is_none(), "{modifiers:?}");
    }
}

#[test]
fn a_saved_save_list_chord_replaces_ctrl_s() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("save-list", "ctrl+shift+y").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("y".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::ToggleSaveList)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("s".into()), Modifiers::CTRL)
        )
        .is_none(),
        "Ctrl+S must stop answering after the move"
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("save-list", "").is_ok());
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Character("s".into()), Modifiers::CTRL)
        )
        .is_none(),
        "an empty value must unbind Ctrl+S"
    );
}

#[test]
fn message_for_maps_ctrl_p_to_preferences() {
    for character in ["p", "P"] {
        assert_maps!(
            Key::Character(character.into()),
            Modifiers::CTRL => Message::TogglePreferences
        );
    }
    for modifiers in [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("p".into()), modifiers);
    }
}

#[test]
fn message_for_maps_ctrl_shift_e_to_the_visualization_window() {
    for character in ["e", "E"] {
        assert_maps!(
            Key::Character(character.into()),
            Modifiers::CTRL | Modifiers::SHIFT => Message::ToggleVisualizationWindow
        );
    }
    for modifiers in [
        Modifiers::CTRL,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::SHIFT | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::SHIFT | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("e".into()), modifiers);
    }
    assert_maps!(Key::Character("e".into()), Modifiers::NONE => Message::ToggleEqualizerPanel);
    assert_maps!(Key::Character("e".into()), Modifiers::SHIFT => Message::ToggleEqualizerPanel);
    let alt_e = digit_pressed(
        Key::Character("e".into()),
        key::Code::KeyE,
        Location::Standard,
        Modifiers::ALT,
    );
    assert!(matches!(
        message_for(alt_e),
        Some(Message::TogglePlaylistWindow)
    ));
}

#[test]
fn message_for_maps_ctrl_l_to_play_url() {
    for character in ["l", "L"] {
        assert_maps!(
            Key::Character(character.into()),
            Modifiers::CTRL => Message::TogglePlayUrl
        );
    }
    for modifiers in [
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("l".into()), modifiers);
    }
}

#[test]
fn message_for_maps_l_to_the_library_panel() {
    for character in ["l", "L"] {
        for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
            assert_maps!(
                Key::Character(character.into()),
                modifiers => Message::ToggleLibraryPanel
            );
        }
        assert_maps!(
            Key::Character(character.into()),
            Modifiers::CTRL => Message::TogglePlayUrl
        );
    }
    for modifiers in [
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("l".into()), modifiers);
    }
}

#[test]
fn a_saved_library_panel_chord_replaces_l() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("library-panel", "ctrl+shift+u").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("u".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::ToggleLibraryPanel)
    ));
    for (key, modifiers) in [
        (Key::Character("l".into()), Modifiers::NONE),
        (Key::Character("L".into()), Modifiers::SHIFT),
    ] {
        assert!(
            message_for_with(&keymap, key_pressed(key, modifiers)).is_none(),
            "plain and Shift-held L must stop answering after the move"
        );
    }

    let mut unbound = Keymap::default();
    assert!(unbound.set("library-panel", "").is_ok());
    for (key, modifiers) in [
        (Key::Character("l".into()), Modifiers::NONE),
        (Key::Character("L".into()), Modifiers::SHIFT),
        (
            Key::Character("u".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
        ),
    ] {
        assert!(
            message_for_with(&unbound, key_pressed(key, modifiers)).is_none(),
            "an empty value must unbind every library-panel chord"
        );
    }
}

#[test]
fn message_for_maps_ctrl_s_to_save_list() {
    for character in ["s", "S"] {
        assert_maps!(
            Key::Character(character.into()),
            Modifiers::CTRL => Message::ToggleSaveList
        );
    }
    for modifiers in [
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("s".into()), modifiers);
    }
    assert_maps!(Key::Character("s".into()), Modifiers::NONE => Message::ToggleShuffle);
    assert_maps!(Key::Character("s".into()), Modifiers::SHIFT => Message::ToggleShuffle);
}

#[test]
fn message_for_maps_ctrl_d_to_the_bookmarks_panel() {
    for character in ["d", "D"] {
        assert_maps!(
            Key::Character(character.into()),
            Modifiers::CTRL => Message::ToggleBookmarks
        );
    }
    for modifiers in [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("d".into()), modifiers);
    }
}

#[test]
fn a_saved_bookmarks_chord_replaces_ctrl_d() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("bookmarks", "ctrl+shift+k").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("k".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::ToggleBookmarks)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Character("d".into()), Modifiers::CTRL)
        )
        .is_none(),
        "Ctrl+D must stop answering after the move"
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("bookmarks", "").is_ok());
    for key in [Key::Character("d".into()), Key::Character("k".into())] {
        for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
            assert!(
                message_for_with(&unbound, key_pressed(key.clone(), modifiers)).is_none(),
                "an empty value must unbind the bookmarks chords"
            );
        }
    }
}
