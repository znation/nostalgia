use super::*;

/// Builds a `KeyPressed` event for `key` with `modifiers`. The fields the
/// shortcut mapper ignores (`modified_key`, `physical_key`, `location`,
/// `text`, `repeat`) are filled with neutral values, so each mapping test
/// names only the key and modifiers it cares about.
fn key_pressed(key: Key, modifiers: Modifiers) -> Event {
    Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Code(key::Code::KeyA),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    }
}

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

/// Like `key_pressed`, but with an explicit physical key and location.
fn digit_pressed(key: Key, code: key::Code, location: Location, modifiers: Modifiers) -> Event {
    Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Code(code),
        location,
        modifiers,
        text: None,
        repeat: false,
    }
}

#[test]
fn options_shortcut_maps_alt_o_and_rejects_other_chords() {
    let physical = key::Physical::Code(key::Code::KeyO);
    assert!(matches!(
        options_shortcut(&physical, Modifiers::ALT),
        Some(Message::ToggleOptions)
    ));
    assert!(matches!(
        message_for(digit_pressed(
            Key::Character("o".into()),
            key::Code::KeyO,
            Location::Standard,
            Modifiers::ALT
        )),
        Some(Message::ToggleOptions)
    ));
    for modifiers in [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::CTRL,
        Modifiers::ALT | Modifiers::CTRL,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::ALT | Modifiers::LOGO,
    ] {
        assert!(options_shortcut(&physical, modifiers).is_none());
    }
    assert!(options_shortcut(&key::Physical::Code(key::Code::KeyP), Modifiers::ALT).is_none());
}

#[test]
fn message_for_options_maps_up_down_enter_and_falls_back() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert!(matches!(
            message_for_options(key_pressed(Key::Named(key::Named::ArrowUp), modifiers)),
            Some(Message::OptionsSelectionUp)
        ));
        assert!(matches!(
            message_for_options(key_pressed(Key::Named(key::Named::ArrowDown), modifiers)),
            Some(Message::OptionsSelectionDown)
        ));
        assert!(matches!(
            message_for_options(key_pressed(Key::Named(key::Named::Enter), modifiers)),
            Some(Message::OptionsActivate)
        ));
    }
    // Ctrl+Up and Ctrl+Down step the browse selection through the
    // fallback (`message_for`); Enter stays closed to the menu, and a
    // Logo chord is left to the OS as before.
    for named in [key::Named::ArrowUp, key::Named::ArrowDown] {
        assert!(matches!(
            message_for_options(key_pressed(Key::Named(named), Modifiers::CTRL)),
            Some(Message::MoveBrowseSelectionUp | Message::MoveBrowseSelectionDown)
        ));
    }
    for named in [
        key::Named::ArrowUp,
        key::Named::ArrowDown,
        key::Named::Enter,
    ] {
        assert!(message_for_options(key_pressed(Key::Named(named), Modifiers::LOGO)).is_none(),);
    }
    assert!(
        message_for_options(key_pressed(Key::Named(key::Named::Enter), Modifiers::CTRL)).is_none()
    );
    assert!(matches!(
        message_for_options(key_pressed(Key::Character("x".into()), Modifiers::NONE)),
        Some(Message::Play)
    ));
    assert!(matches!(
        message_for_options(digit_pressed(
            Key::Character("o".into()),
            key::Code::KeyO,
            Location::Standard,
            Modifiers::ALT
        )),
        Some(Message::ToggleOptions)
    ));
    assert!(matches!(
        message_for(key_pressed(
            Key::Named(key::Named::ArrowUp),
            Modifiers::NONE
        )),
        Some(Message::VolumeUp)
    ));
    assert!(matches!(
        message_for(key_pressed(Key::Named(key::Named::Enter), Modifiers::NONE)),
        Some(Message::OpenSelected)
    ));
}

/// Asserts that pressing `key` with `modifiers` maps to the message `pattern`.
macro_rules! assert_maps {
    ($key:expr, $modifiers:expr => $pattern:pat) => {
        assert!(matches!(
            message_for(key_pressed($key, $modifiers)),
            Some($pattern)
        ))
    };
}

/// Asserts that pressing `key` with `modifiers` maps to no message.
macro_rules! assert_unbound {
    ($key:expr, $modifiers:expr) => {{
        let (key, modifiers) = ($key, $modifiers);
        assert!(
            message_for(key_pressed(key.clone(), modifiers)).is_none(),
            "{key:?} with {modifiers:?} must stay unbound"
        )
    }};
}

/// Asserts each classic letter binding maps to its transport message, by
/// driving `map` with every letter. The tests below pass different mappers:
/// one wraps the letter in a `KeyPressed` event for `message_for`, the other
/// feeds `shortcut` an uppercase letter with Shift held.
fn assert_letter_bindings(map: impl Fn(&str) -> Option<Message>) {
    assert!(matches!(map("z"), Some(Message::PreviousTrack)));
    assert!(matches!(map("x"), Some(Message::Play)));
    assert!(matches!(map("c"), Some(Message::Pause)));
    assert!(matches!(map("b"), Some(Message::NextTrack)));
    assert!(matches!(map("r"), Some(Message::ToggleRepeat)));
    assert!(matches!(map("s"), Some(Message::ToggleShuffle)));
    assert!(matches!(map("a"), Some(Message::ToggleAlwaysOnTop)));
    assert!(matches!(map("t"), Some(Message::ToggleTimeDisplay)));
    assert!(matches!(map("e"), Some(Message::ToggleEqualizerPanel)));
}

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
fn message_for_maps_each_bound_letter() {
    assert_letter_bindings(|letter| {
        message_for(key_pressed(Key::Character(letter.into()), Modifiers::NONE))
    });
    assert_maps!(Key::Character("v".into()), Modifiers::NONE => Message::Stop);
}

#[test]
fn message_for_maps_shift_v_to_fade_out_and_stop() {
    for character in ["v", "V"] {
        assert_maps!(Key::Character(character.into()), Modifiers::SHIFT => Message::FadeOutAndStop);
    }
}

#[test]
fn message_for_maps_the_arrow_keys() {
    assert_maps!(Key::Named(key::Named::ArrowUp), Modifiers::NONE => Message::VolumeUp);
    assert_maps!(Key::Named(key::Named::ArrowDown), Modifiers::NONE => Message::VolumeDown);
    assert_maps!(Key::Named(key::Named::ArrowLeft), Modifiers::NONE => Message::SeekBackward);
    assert_maps!(Key::Named(key::Named::ArrowRight), Modifiers::NONE => Message::SeekForward);
}

#[test]
fn message_for_maps_shift_arrows_to_the_balance() {
    assert_maps!(Key::Named(key::Named::ArrowLeft), Modifiers::SHIFT => Message::BalanceLeft);
    assert_maps!(Key::Named(key::Named::ArrowRight), Modifiers::SHIFT => Message::BalanceRight);
    // The plain arrows keep their seek and volume roles, and Shift+Up/Down
    // still nudge the volume.
    assert_maps!(Key::Named(key::Named::ArrowLeft), Modifiers::NONE => Message::SeekBackward);
    assert_maps!(Key::Named(key::Named::ArrowRight), Modifiers::NONE => Message::SeekForward);
    assert_maps!(Key::Named(key::Named::ArrowUp), Modifiers::SHIFT => Message::VolumeUp);
    assert_maps!(Key::Named(key::Named::ArrowDown), Modifiers::SHIFT => Message::VolumeDown);
}

#[test]
fn a_saved_balance_chord_replaces_shift_left() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("balance-left", "ctrl+shift+k").is_ok());
    assert!(matches!(
        message_for_with(
            &keymap,
            key_pressed(
                Key::Character("k".into()),
                Modifiers::CTRL | Modifiers::SHIFT
            )
        ),
        Some(Message::BalanceLeft)
    ));
    assert!(
        message_for_with(
            &keymap,
            key_pressed(Key::Named(key::Named::ArrowLeft), Modifiers::SHIFT)
        )
        .is_none(),
        "Shift+Left must stop answering after the move"
    );

    let mut unbound = Keymap::default();
    assert!(unbound.set("balance-left", "").is_ok());
    assert!(
        message_for_with(
            &unbound,
            key_pressed(Key::Named(key::Named::ArrowLeft), Modifiers::SHIFT)
        )
        .is_none(),
        "an empty value must unbind the balance-left default"
    );
}

#[test]
fn message_for_maps_enter_to_open_selected() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::Enter), modifiers => Message::OpenSelected);
    }
}

#[test]
fn message_for_maps_backspace_to_back() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::Backspace), modifiers => Message::Back);
    }
}

#[test]
fn message_for_maps_delete_to_remove_selected() {
    // Only plain Delete maps in the plain-key match: Shift+Delete is
    // unbound, Ctrl+Shift+Delete is the Control block's clear (see
    // `message_for_maps_ctrl_shift_delete_to_remove_all`), and every other
    // chord modifier is a window-manager key on this gate.
    assert_maps!(Key::Named(key::Named::Delete), Modifiers::NONE => Message::RemoveSelectedBrowse);
    for modifiers in [
        Modifiers::SHIFT,
        Modifiers::CTRL,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::LOGO | Modifiers::SHIFT,
    ] {
        assert_unbound!(Key::Named(key::Named::Delete), modifiers);
    }
}

#[test]
fn message_for_maps_ctrl_shift_delete_to_remove_all() {
    // Ctrl+Shift+Delete is the clear (Winamp's playlist editor's Remove
    // all): it rides the Control block's no-Alt, no-Logo gate like
    // Ctrl+R, and claims the Delete chord the plain-key gate withholds.
    assert_maps!(
        Key::Named(key::Named::Delete),
        Modifiers::CTRL | Modifiers::SHIFT => Message::RemoveAllBrowse
    );
    // Every other modifier combination on Delete stays where Delete's own
    // mapping or the gate put it: plain is Remove selected, and the rest
    // (including a Control without Shift) is left to the window manager.
    assert_maps!(Key::Named(key::Named::Delete), Modifiers::NONE => Message::RemoveSelectedBrowse);
    for modifiers in [
        Modifiers::SHIFT,
        Modifiers::CTRL,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::ALT | Modifiers::SHIFT,
        Modifiers::LOGO | Modifiers::SHIFT,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT | Modifiers::SHIFT,
    ] {
        assert_unbound!(Key::Named(key::Named::Delete), modifiers);
    }
}

#[test]
fn message_for_maps_home_and_end_to_browse_scroll() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::Home), modifiers => Message::ScrollBrowseToTop);
        assert_maps!(Key::Named(key::Named::End), modifiers => Message::ScrollBrowseToBottom);
    }
}

#[test]
fn message_for_maps_page_keys_to_browse_paging() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::PageDown), modifiers => Message::ScrollBrowsePageDown);
        assert_maps!(Key::Named(key::Named::PageUp), modifiers => Message::ScrollBrowsePageUp);
    }
}

#[test]
fn message_for_maps_f5_to_reload() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::F5), modifiers => Message::ReloadLibrary);
    }
}

#[test]
fn message_for_maps_media_keys_to_the_transport() {
    // The system media keys drive the same explicit Play, Pause, Stop,
    // Next, and Previous messages as the on-screen controls and classic
    // letters, plus their own Play/Pause toggle, plain or with Shift held.
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::MediaPlayPause), modifiers => Message::PlayPause);
        assert_maps!(Key::Named(key::Named::MediaPlay), modifiers => Message::Play);
        assert_maps!(Key::Named(key::Named::MediaPause), modifiers => Message::Pause);
        assert_maps!(Key::Named(key::Named::MediaStop), modifiers => Message::Stop);
        assert_maps!(Key::Named(key::Named::MediaTrackNext), modifiers => Message::NextTrack);
        assert_maps!(Key::Named(key::Named::MediaTrackPrevious), modifiers => Message::PreviousTrack);
    }
}

#[test]
fn message_for_maps_a_and_t_to_the_classic_toggles() {
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        assert_maps!(Key::Character("a".into()), modifiers => Message::ToggleAlwaysOnTop);
        assert_maps!(Key::Character("t".into()), modifiers => Message::ToggleTimeDisplay);
    }
}

#[test]
fn message_for_maps_ctrl_v_to_stop_after_current() {
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        for character in ["v", "V"] {
            assert_maps!(Key::Character(character.into()), modifiers => Message::ToggleStopAfterCurrent);
        }
    }
    for modifiers in [
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("v".into()), modifiers);
    }
}

#[test]
fn message_for_maps_ctrl_a_and_ctrl_t_to_the_classic_toggles() {
    // Winamp's Ctrl+A and Ctrl+T repeat the plain A and T toggles, with or
    // without Shift and regardless of the character's case.
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        for character in ["a", "A"] {
            assert_maps!(Key::Character(character.into()), modifiers => Message::ToggleAlwaysOnTop);
        }
        for character in ["t", "T"] {
            assert_maps!(Key::Character(character.into()), modifiers => Message::ToggleTimeDisplay);
        }
    }

    // Alt or Logo held with Control stays a window-manager chord.
    for modifiers in [
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        for character in ["a", "t"] {
            assert_unbound!(Key::Character(character.into()), modifiers);
        }
    }
}

#[test]
fn message_for_maps_ctrl_f1_to_about() {
    // Winamp's Ctrl+F1 opens the About box, with or without Shift.
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        assert_maps!(Key::Named(key::Named::F1), modifiers => Message::ToggleAbout);
    }

    // Plain F1 and the Alt/Logo chords stay unbound, as do Control+Alt and
    // Control+Logo.
    for modifiers in [
        Modifiers::NONE,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Named(key::Named::F1), modifiers);
    }
}

#[test]
fn message_for_maps_ctrl_f_to_focus_search() {
    // Control plus F focuses the search box, with or without Shift and
    // regardless of the character's case.
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        for character in ["f", "F"] {
            assert!(
                matches!(
                    message_for(key_pressed(Key::Character(character.into()), modifiers)),
                    Some(Message::FocusSearch)
                ),
                "Ctrl+F ({character}) must focus the search box"
            );
        }
    }

    // Plain F and the Alt/Logo chords keep their old behavior: unbound.
    for modifiers in [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("f".into()), modifiers);
    }
}

#[test]
fn shortcut_matches_letters_case_insensitively() {
    // Uppercase characters map the same as lowercase, whether the case comes
    // from the character itself or the Shift modifier held over a lowercase
    // one; Shift is allowed, unlike the chord modifiers below.
    assert_letter_bindings(|letter| {
        shortcut(
            &Key::Character(letter.to_uppercase().into()),
            Modifiers::SHIFT,
        )
    });
}

#[test]
fn message_for_maps_ctrl_z_and_ctrl_b_to_the_list_edges() {
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        for letter in ["z", "Z"] {
            assert_maps!(Key::Character(letter.into()), modifiers => Message::FirstTrack);
        }
        for letter in ["b", "B"] {
            assert_maps!(Key::Character(letter.into()), modifiers => Message::LastTrack);
        }
    }
    for modifiers in [
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        for letter in ["z", "b"] {
            assert_unbound!(Key::Character(letter.into()), modifiers);
        }
    }
}

#[test]
fn shortcut_ignores_chord_modifiers() {
    // Control, Alt, and Logo chords belong to the OS and window manager;
    // Ctrl+F, Ctrl+Z, Ctrl+B, Ctrl+R, and the Ctrl+arrow selection steps
    // are the Control exceptions, pinned by their own tests; Z and B stay
    // unbound with Alt or Logo.
    for modifiers in [Modifiers::ALT, Modifiers::LOGO] {
        for key in [Key::Character("z".into()), Key::Character("b".into())] {
            assert!(
                shortcut(&key, modifiers).is_none(),
                "{key:?} with {modifiers:?} must not map"
            );
        }
    }
    for modifiers in [Modifiers::CTRL, Modifiers::ALT, Modifiers::LOGO] {
        for key in [
            Key::Character("x".into()),
            Key::Character("s".into()),
            Key::Character("e".into()),
            Key::Named(key::Named::Enter),
            Key::Named(key::Named::Backspace),
            Key::Named(key::Named::Home),
            Key::Named(key::Named::End),
            Key::Named(key::Named::PageUp),
            Key::Named(key::Named::PageDown),
            Key::Named(key::Named::F5),
            // The up and down arrows are lifted out: Ctrl+Up and
            // Ctrl+Down now step the browse selection under plain Ctrl
            // (see the Ctrl-arrows test). ArrowLeft and ArrowRight, and
            // the arrows under Alt or Logo, stay OS territory.
            Key::Named(key::Named::ArrowLeft),
            Key::Named(key::Named::ArrowRight),
            Key::Named(key::Named::MediaPlayPause),
            Key::Named(key::Named::MediaPlay),
            Key::Named(key::Named::MediaPause),
            Key::Named(key::Named::MediaStop),
            Key::Named(key::Named::MediaTrackNext),
            Key::Named(key::Named::MediaTrackPrevious),
        ] {
            assert!(
                shortcut(&key, modifiers).is_none(),
                "{key:?} with {modifiers:?} must not map"
            );
        }
    }
    // The up and down arrows under Alt or Logo stay OS chord territory
    // in `shortcut` (the Alt arrows map in `move_row_shortcut`, pinned by
    // `message_for_maps_alt_arrows_to_move_the_selected_row`); their Ctrl
    // chords are pinned by the selection-step test.
    for modifiers in [Modifiers::ALT, Modifiers::LOGO] {
        for named in [key::Named::ArrowUp, key::Named::ArrowDown] {
            assert!(
                shortcut(&Key::Named(named), modifiers).is_none(),
                "Named({named:?}) with {modifiers:?} must stay unbound"
            );
        }
    }
    // A and T are also bound with Control alone (see the Ctrl+A/Ctrl+T
    // test), so only Alt and Logo are checked here.
    for modifiers in [Modifiers::ALT, Modifiers::LOGO] {
        for key in [Key::Character("a".into()), Key::Character("t".into())] {
            assert!(
                shortcut(&key, modifiers).is_none(),
                "{key:?} with {modifiers:?} must not map"
            );
        }
    }
    // R is also bound with Control alone (see the Ctrl+R test), so only
    // Alt and Logo are checked here.
    for modifiers in [Modifiers::ALT, Modifiers::LOGO] {
        assert!(shortcut(&Key::Character("r".into()), modifiers).is_none());
    }
}

#[test]
fn message_for_maps_ctrl_shift_1_to_sort() {
    for character in ["!", "1", "&"] {
        let event = digit_pressed(
            Key::Character(character.into()),
            key::Code::Digit1,
            Location::Standard,
            Modifiers::CTRL | Modifiers::SHIFT,
        );
        assert!(matches!(message_for(event), Some(Message::SortBrowse)));
    }
}

#[test]
fn ctrl_shift_1_needs_exactly_control_and_shift() {
    let one = || Key::Character("1".into());
    for modifiers in [
        Modifiers::CTRL,
        Modifiers::CTRL | Modifiers::SHIFT | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::SHIFT | Modifiers::LOGO,
    ] {
        let event = digit_pressed(one(), key::Code::Digit1, Location::Standard, modifiers);
        assert!(message_for(event).is_none(), "1 with {modifiers:?}");
    }
    let both = Modifiers::CTRL | Modifiers::SHIFT;
    let digit2 = digit_pressed(
        Key::Character("2".into()),
        key::Code::Digit2,
        Location::Standard,
        both,
    );
    assert!(message_for(digit2).is_none());
    let keypad = digit_pressed(one(), key::Code::Numpad1, Location::Numpad, both);
    assert!(message_for(keypad).is_none());
}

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

#[test]
fn message_for_maps_ctrl_r_to_reverse_the_list() {
    for letter in ["r", "R"] {
        assert_maps!(Key::Character(letter.into()), Modifiers::CTRL => Message::ReverseBrowse);
    }
    for modifiers in [
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("r".into()), modifiers);
    }
}

#[test]
fn message_for_maps_ctrl_w_to_toggle_window_shade() {
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        assert_maps!(Key::Character("w".into()), modifiers => Message::ToggleWindowShade);
    }
    assert_maps!(Key::Character("W".into()), Modifiers::CTRL => Message::ToggleWindowShade);
    for modifiers in [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::ALT,
        Modifiers::LOGO,
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("w".into()), modifiers);
    }
}

#[test]
fn message_for_maps_ctrl_shift_r_to_randomize_the_list() {
    for letter in ["r", "R"] {
        assert_maps!(
            Key::Character(letter.into()),
            Modifiers::CTRL | Modifiers::SHIFT => Message::RandomizeBrowse
        );
    }
    for modifiers in [
        Modifiers::CTRL | Modifiers::SHIFT | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::SHIFT | Modifiers::LOGO,
    ] {
        assert_unbound!(Key::Character("r".into()), modifiers);
    }
    // Shift alone still toggles Repeat.
    assert!(!matches!(
        message_for(key_pressed(Key::Character("R".into()), Modifiers::SHIFT)),
        Some(Message::RandomizeBrowse)
    ));
}

#[test]
fn message_for_maps_alt_arrows_to_move_the_selected_row() {
    assert_maps!(Key::Named(key::Named::ArrowUp), Modifiers::ALT => Message::MoveSelectedRowUp);
    assert_maps!(
        Key::Named(key::Named::ArrowDown), Modifiers::ALT => Message::MoveSelectedRowDown
    );
    // Shift held too widens the one-place move to the list's edge.
    assert_maps!(
        Key::Named(key::Named::ArrowUp), Modifiers::ALT | Modifiers::SHIFT => Message::MoveSelectedRowToTop
    );
    assert_maps!(
        Key::Named(key::Named::ArrowDown), Modifiers::ALT | Modifiers::SHIFT => Message::MoveSelectedRowToBottom
    );
    // Shift+Alt+Left/Right stays unbound so a plain Shift+arrow keeps the
    // volume and seek arms unclaimed.
    for named in [key::Named::ArrowLeft, key::Named::ArrowRight] {
        assert_unbound!(Key::Named(named), Modifiers::ALT | Modifiers::SHIFT);
    }
    // Control+Alt and Alt+Logo remain OS-chord territory, with or without
    // Shift.
    for modifiers in [
        Modifiers::ALT | Modifiers::CTRL,
        Modifiers::ALT | Modifiers::CTRL | Modifiers::SHIFT,
        Modifiers::ALT | Modifiers::LOGO,
    ] {
        for named in [key::Named::ArrowUp, key::Named::ArrowDown] {
            assert_unbound!(Key::Named(named), modifiers);
        }
    }
    assert_maps!(Key::Named(key::Named::ArrowUp), Modifiers::NONE => Message::VolumeUp);
    assert_maps!(Key::Named(key::Named::ArrowDown), Modifiers::NONE => Message::VolumeDown);
}

#[test]
fn message_for_maps_ctrl_arrows_to_move_the_browse_selection() {
    // Shift held with the chord maps the same way: the arrows carry no
    // shift behavior anywhere.
    for modifiers in [Modifiers::CTRL, Modifiers::CTRL | Modifiers::SHIFT] {
        assert_maps!(
            Key::Named(key::Named::ArrowUp), modifiers => Message::MoveBrowseSelectionUp
        );
        assert_maps!(
            Key::Named(key::Named::ArrowDown), modifiers => Message::MoveBrowseSelectionDown
        );
    }
    // The chord stays a window-manager one under Alt or Logo.
    for modifiers in [
        Modifiers::CTRL | Modifiers::ALT,
        Modifiers::CTRL | Modifiers::LOGO,
    ] {
        for named in [key::Named::ArrowUp, key::Named::ArrowDown] {
            assert_unbound!(Key::Named(named), modifiers);
        }
    }
    // The plain arrows still nudge the volume and the Alt arrows still
    // move the selected row.
    assert_maps!(Key::Named(key::Named::ArrowUp), Modifiers::NONE => Message::VolumeUp);
    assert_maps!(Key::Named(key::Named::ArrowDown), Modifiers::NONE => Message::VolumeDown);
    assert_maps!(Key::Named(key::Named::ArrowUp), Modifiers::ALT => Message::MoveSelectedRowUp);
    assert_maps!(
        Key::Named(key::Named::ArrowDown), Modifiers::ALT => Message::MoveSelectedRowDown
    );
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

/// The iced key a keysym names, so a settings-keymap default chord can be
/// fed to the shortcut mapper. Mirrors the named-key vocabulary
/// [`named_matches`] accepts; the match is deliberately total over that list.
fn key_for_chord(chord: KeyChord) -> Key {
    match chord.key {
        ChordKey::Character(character) => Key::Character(character.to_string().into()),
        ChordKey::Named(name) => Key::Named(match name {
            "enter" => key::Named::Enter,
            "backspace" => key::Named::Backspace,
            "delete" => key::Named::Delete,
            "home" => key::Named::Home,
            "end" => key::Named::End,
            "pageup" => key::Named::PageUp,
            "pagedown" => key::Named::PageDown,
            "up" => key::Named::ArrowUp,
            "down" => key::Named::ArrowDown,
            "left" => key::Named::ArrowLeft,
            "right" => key::Named::ArrowRight,
            "f1" => key::Named::F1,
            "f2" => key::Named::F2,
            "f3" => key::Named::F3,
            "f4" => key::Named::F4,
            "f5" => key::Named::F5,
            "f6" => key::Named::F6,
            "f7" => key::Named::F7,
            "f8" => key::Named::F8,
            "f9" => key::Named::F9,
            "f10" => key::Named::F10,
            "f11" => key::Named::F11,
            "f12" => key::Named::F12,
            other => panic!("the shortcut mapper has no key named {other:?}"),
        }),
    }
}

/// The modifier set a keysym's chord requires.
fn modifiers_for_chord(chord: KeyChord) -> Modifiers {
    let mut modifiers = Modifiers::NONE;
    if chord.control {
        modifiers |= Modifiers::CTRL;
    }
    if chord.shift {
        modifiers |= Modifiers::SHIFT;
    }
    if chord.alt {
        modifiers |= Modifiers::ALT;
    }
    if chord.logo {
        modifiers |= Modifiers::LOGO;
    }
    modifiers
}

/// Every action the key editor offers must actually work: its name must have a
/// message, and each default chord it advertises must resolve back to that
/// action through the shortcut mapper. A new `ACTIONS` entry with no
/// `action_message` arm — or a default the mapper does not match, say because
/// of a wrong Shift bit — would otherwise leave the panel accepting a chord
/// that publishes nothing when pressed.
#[test]
fn every_configurable_default_chord_publishes_its_action() {
    for definition in ACTIONS {
        assert!(
            action_message(definition.name).is_some(),
            "{} has no message",
            definition.name
        );
        for chord in definition.defaults {
            let key = key_for_chord(*chord);
            let modifiers = modifiers_for_chord(*chord);
            assert_eq!(
                bound_action(&Keymap::default(), &key, modifiers),
                Some(definition.name),
                "{}'s default {chord} does not resolve to it",
                definition.name
            );
        }
    }
}

#[test]
fn message_for_ignores_unbound_keys_and_non_press_events() {
    // An unbound character and an unbound named key both map to nothing.
    assert!(message_for(key_pressed(Key::Character("q".into()), Modifiers::NONE)).is_none());
    assert!(message_for(key_pressed(Key::Named(key::Named::Escape), Modifiers::NONE)).is_none());

    // A key release and a modifier-only change bind nothing either.
    assert!(
        message_for(Event::KeyReleased {
            key: Key::Character("z".into()),
            modified_key: Key::Character("z".into()),
            physical_key: key::Physical::Code(key::Code::KeyZ),
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::NONE,
        })
        .is_none()
    );
    assert!(message_for(Event::ModifiersChanged(Modifiers::SHIFT)).is_none());
}
