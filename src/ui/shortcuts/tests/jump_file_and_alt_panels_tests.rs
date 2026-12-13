//! Jump to File panel and Alt panel/file-info keys: its Up, Down, Page Up,
//! and Page Down navigation mapper, the J open chord, and the Alt+E, Alt+G,
//! and Alt+3 panel and file-info chords.

use super::*;

#[test]
fn message_for_jump_file_maps_up_and_down_and_falls_back() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert!(matches!(
            message_for_jump_file(key_pressed(Key::Named(key::Named::ArrowUp), modifiers)),
            Some(Message::JumpFileSelectionUp)
        ));
        assert!(matches!(
            message_for_jump_file(key_pressed(Key::Named(key::Named::ArrowDown), modifiers)),
            Some(Message::JumpFileSelectionDown)
        ));
        assert!(matches!(
            message_for_jump_file(key_pressed(Key::Named(key::Named::PageUp), modifiers)),
            Some(Message::JumpFileSelectionPageUp)
        ));
        assert!(matches!(
            message_for_jump_file(key_pressed(Key::Named(key::Named::PageDown), modifiers)),
            Some(Message::JumpFileSelectionPageDown)
        ));
    }
    // Everything else keeps `message_for`'s mapping: a plain J still opens
    // the panel, and Alt+Up still moves a browse row.
    assert!(matches!(
        message_for_jump_file(key_pressed(Key::Character("j".into()), Modifiers::NONE)),
        Some(Message::ToggleJumpFile)
    ));
    assert!(matches!(
        message_for_jump_file(key_pressed(Key::Named(key::Named::ArrowUp), Modifiers::ALT)),
        Some(Message::MoveSelectedRowUp)
    ));
    // Ctrl+Up and Ctrl+Down step the browse selection through the
    // fallback (`message_for`); a Logo chord is left to the OS as before.
    assert!(matches!(
        message_for_jump_file(key_pressed(
            Key::Named(key::Named::ArrowUp),
            Modifiers::CTRL
        )),
        Some(Message::MoveBrowseSelectionUp)
    ));
    assert!(
        message_for_jump_file(key_pressed(
            Key::Named(key::Named::ArrowUp),
            Modifiers::LOGO
        ))
        .is_none()
    );
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        for key in [key::Named::PageUp, key::Named::PageDown] {
            assert!(
                message_for_jump_file(key_pressed(Key::Named(key), modifiers)).is_none(),
                "{key:?} with {modifiers:?}"
            );
        }
    }
}

#[test]
fn message_for_maps_j_to_jump_file() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        for character in ["j", "J"] {
            let event = key_pressed(Key::Character(character.into()), modifiers);
            assert!(
                matches!(message_for(event), Some(Message::ToggleJumpFile)),
                "{modifiers:?}+{character} must open Jump to File"
            );
        }
    }
}

#[test]
fn message_for_maps_alt_e_and_alt_g_to_the_panel_toggles() {
    for logical in ["e", "\u{b4}"] {
        let event = digit_pressed(
            Key::Character(logical.into()),
            key::Code::KeyE,
            Location::Standard,
            Modifiers::ALT,
        );
        assert!(matches!(
            message_for(event),
            Some(Message::TogglePlaylistWindow)
        ));
    }
    for logical in ["g", "\u{a9}"] {
        let event = digit_pressed(
            Key::Character(logical.into()),
            key::Code::KeyG,
            Location::Standard,
            Modifiers::ALT,
        );
        assert!(matches!(
            message_for(event),
            Some(Message::ToggleEqualizerPanel)
        ));
    }
    for code in [key::Code::KeyE, key::Code::KeyG] {
        for modifiers in [
            Modifiers::CTRL | Modifiers::ALT,
            Modifiers::SHIFT | Modifiers::ALT,
            Modifiers::LOGO | Modifiers::ALT,
        ] {
            let event = digit_pressed(
                Key::Character("x".into()),
                code,
                Location::Standard,
                modifiers,
            );
            assert!(message_for(event).is_none(), "{code:?} with {modifiers:?}");
        }
    }
    assert_maps!(Key::Character("e".into()), Modifiers::NONE => Message::ToggleEqualizerPanel);
    assert!(message_for(key_pressed(Key::Character("g".into()), Modifiers::NONE)).is_none());
}

#[test]
fn message_for_maps_alt_3_to_file_info() {
    let three = || Key::Character("3".into());
    let event = digit_pressed(
        three(),
        key::Code::Digit3,
        Location::Standard,
        Modifiers::ALT,
    );
    assert!(matches!(message_for(event), Some(Message::ToggleFileInfo)));

    for modifiers in [
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::SHIFT | Modifiers::ALT,
        Modifiers::LOGO | Modifiers::ALT,
    ] {
        let event = digit_pressed(three(), key::Code::Digit3, Location::Standard, modifiers);
        assert!(message_for(event).is_none(), "3 with {modifiers:?}");
    }
    let keypad = digit_pressed(
        three(),
        key::Code::Numpad3,
        Location::Numpad,
        Modifiers::ALT,
    );
    assert!(message_for(keypad).is_none());
}
