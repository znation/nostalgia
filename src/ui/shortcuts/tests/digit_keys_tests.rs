//! Digit and keypad key mappings: top-row percent seeks, the numpad
//! transport digits and arrows, and the digit chords that stay unbound.

use super::*;

/// Like `key_pressed`, but at `Location::Numpad`.
fn numpad_pressed(key: Key, modifiers: Modifiers) -> Event {
    Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Code(key::Code::Numpad4),
        location: Location::Numpad,
        modifiers,
        text: None,
        repeat: false,
    }
}

#[test]
fn message_for_maps_the_numpad_transport_digits() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        let map =
            |digit: &str| message_for(numpad_pressed(Key::Character(digit.into()), modifiers));
        assert!(matches!(map("4"), Some(Message::PreviousTrack)));
        assert!(matches!(map("5"), Some(Message::Play)));
        assert!(matches!(map("6"), Some(Message::NextTrack)));
        assert!(matches!(map("7"), Some(Message::SeekBackward)));
        assert!(matches!(map("9"), Some(Message::SeekForward)));
        assert!(matches!(map("8"), Some(Message::VolumeUp)));
        assert!(matches!(map("2"), Some(Message::VolumeDown)));
        assert!(matches!(map("1"), Some(Message::JumpTracksBack)));
        assert!(matches!(map("3"), Some(Message::JumpTracksForward)));
    }
}

#[test]
fn message_for_maps_top_row_digits_to_percent_seeks() {
    let digits = [
        ("1", 10),
        ("2", 20),
        ("3", 30),
        ("4", 40),
        ("5", 50),
        ("6", 60),
        ("7", 70),
        ("8", 80),
        ("9", 90),
        ("0", 100),
    ];
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        for (digit, percent) in digits {
            let event = key_pressed(Key::Character(digit.into()), modifiers);
            assert!(
                matches!(message_for(event), Some(Message::SeekToPercent(mapped)) if mapped == percent),
                "{digit} with {modifiers:?}"
            );
        }
    }
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        for (digit, _) in digits {
            let event = key_pressed(Key::Character(digit.into()), modifiers);
            assert!(
                message_for(event).is_none(),
                "{digit} with {modifiers:?} must not map"
            );
        }
    }
}

#[test]
fn message_for_leaves_other_digits_unbound() {
    for key in ["0", "+"] {
        let event = numpad_pressed(Key::Character(key.into()), Modifiers::NONE);
        assert!(message_for(event).is_none(), "keypad {key}");
    }
}

#[test]
fn message_for_ignores_numpad_chords() {
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        let event = numpad_pressed(Key::Character("4".into()), modifiers);
        assert!(message_for(event).is_none());
    }
}

#[test]
fn message_for_maps_numpad_arrows_like_the_arrow_keys() {
    let left = numpad_pressed(Key::Named(key::Named::ArrowLeft), Modifiers::NONE);
    let up = numpad_pressed(Key::Named(key::Named::ArrowUp), Modifiers::NONE);
    assert!(matches!(message_for(left), Some(Message::SeekBackward)));
    assert!(matches!(message_for(up), Some(Message::VolumeUp)));
}
