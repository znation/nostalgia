use super::*;

#[test]
fn keysyms_parse_and_render_canonically() {
    for (text, expected) in [
        (
            "j",
            KeyChord {
                key: ChordKey::Character('j'),
                shift: false,
                control: false,
                alt: false,
                logo: false,
            },
        ),
        (
            "Shift+Alt+up",
            KeyChord {
                key: ChordKey::Named(NamedKey::Up),
                shift: true,
                control: false,
                alt: true,
                logo: false,
            },
        ),
        (
            "ctrl+shift+delete",
            KeyChord {
                key: ChordKey::Named(NamedKey::Delete),
                shift: true,
                control: true,
                alt: false,
                logo: false,
            },
        ),
    ] {
        let parsed = KeyChord::parse(text).expect("the keysym must parse");
        assert_eq!(parsed, expected);
    }
    assert_eq!(
        KeyChord::parse("shift+alt+up").unwrap().to_string(),
        "shift+alt+up"
    );
    assert_eq!(KeyChord::parse("J").unwrap().to_string(), "j");
}

#[test]
fn a_character_keysym_is_folded_to_lowercase() {
    // `J` and `j` are the same chord, so storing one when another action
    // already claims the other is refused rather than producing two
    // overrides the same key event matches (and a saved file reload would
    // then reject).
    assert_eq!(KeyChord::parse("J"), KeyChord::parse("j"));
    assert_eq!(KeyChord::parse("Shift+J"), KeyChord::parse("shift+j"));
    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "J").is_ok());
    assert_eq!(
        keymap.override_for("next"),
        Some(&Some(KeyChord::parse("j").unwrap()))
    );
    assert_eq!(
        keymap.set("play", "j"),
        Err(KeyBindingProblem::AlreadyClaimed { action: "next" })
    );
}

#[test]
fn every_parsed_keysym_renders_back_to_itself() {
    for text in [
        "j",
        "J",
        "ctrl+shift+delete",
        "Shift+Alt+up",
        "cmd+a",
        "control+f12",
        "arrowleft",
        "logo+ß",
    ] {
        let chord = KeyChord::parse(text).expect("the keysym must parse");
        assert_eq!(
            KeyChord::parse(&chord.to_string()),
            Some(chord),
            "{text:?} must render as a keysym that parses back to itself"
        );
    }
}

#[test]
fn every_named_key_uses_one_canonical_spelling() {
    // `NamedKey::parse` and `Display` are two separate matches over the same
    // table, and the keysym grammar in `docs/invariants.md` names each
    // spelling. A typo in either match would make a saved binding fail to
    // reload (or render a keysym the parser rejects) for that key alone, which
    // the round-trip samples above would not catch.
    for (name, key) in [
        ("enter", NamedKey::Enter),
        ("backspace", NamedKey::Backspace),
        ("delete", NamedKey::Delete),
        ("home", NamedKey::Home),
        ("end", NamedKey::End),
        ("pageup", NamedKey::PageUp),
        ("pagedown", NamedKey::PageDown),
        ("up", NamedKey::Up),
        ("down", NamedKey::Down),
        ("left", NamedKey::Left),
        ("right", NamedKey::Right),
        ("f1", NamedKey::F1),
        ("f2", NamedKey::F2),
        ("f3", NamedKey::F3),
        ("f4", NamedKey::F4),
        ("f5", NamedKey::F5),
        ("f6", NamedKey::F6),
        ("f7", NamedKey::F7),
        ("f8", NamedKey::F8),
        ("f9", NamedKey::F9),
        ("f10", NamedKey::F10),
        ("f11", NamedKey::F11),
        ("f12", NamedKey::F12),
    ] {
        assert_eq!(NamedKey::parse(name), Some(key), "{name} must parse");
        assert_eq!(key.name(), name, "{name} must render as itself");
        let chord = KeyChord::parse(&format!("ctrl+{name}"))
            .unwrap_or_else(|| panic!("ctrl+{name} must parse"));
        assert_eq!(chord.key, ChordKey::Named(key));
        assert_eq!(chord.to_string(), format!("ctrl+{name}"));
        assert_eq!(KeyChord::parse(&chord.to_string()), Some(chord));
    }
}

#[test]
fn the_arrow_aliases_render_as_the_canonical_arrow_names() {
    for (alias, key) in [
        ("arrowup", NamedKey::Up),
        ("arrowdown", NamedKey::Down),
        ("arrowleft", NamedKey::Left),
        ("arrowright", NamedKey::Right),
    ] {
        let parsed = KeyChord::parse(alias).unwrap_or_else(|| panic!("{alias} must parse"));
        assert_eq!(parsed.key, ChordKey::Named(key));
        assert_eq!(parsed.to_string(), key.name());
    }
}

#[test]
fn rebinding_an_action_releases_its_old_chord() {
    let k = KeyChord {
        key: ChordKey::Character('k'),
        shift: false,
        control: false,
        alt: false,
        logo: false,
    };
    let j = KeyChord {
        key: ChordKey::Character('j'),
        shift: false,
        control: false,
        alt: false,
        logo: false,
    };
    let mut keymap = Keymap::default();
    assert_eq!(keymap.set("next", "j"), Ok(()));
    assert_eq!(keymap.set("next", "k"), Ok(()));
    assert_eq!(
        keymap.override_for("next"),
        Some(&Some(k)),
        "the newer binding replaces the older one"
    );
    assert_eq!(
        keymap.set("play", "j"),
        Ok(()),
        "the chord the action gave up must be free for another action"
    );
    assert_eq!(keymap.override_for("play"), Some(&Some(j)));
}

#[test]
fn malformed_keysyms_are_rejected() {
    for text in [
        "",
        "+",
        "ctrl+",
        "hyper+j",
        "ctrl+j+",
        "ctrl+jj",
        "f13",
        "ctrl+ctrl+j",
        "control+ctrl+j",
        "shift+Shift+j",
        "cmd+logo+j",
        "\u{7}",
        "\u{1b}",
        "\u{7f}",
        "ctrl+\u{1b}",
    ] {
        assert!(KeyChord::parse(text).is_none(), "{text:?} must not parse");
    }
}

#[test]
fn an_empty_value_unbinds_and_a_bad_action_is_rejected() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "").is_ok());
    assert_eq!(keymap.override_for("next"), Some(&None));
    assert!(keymap.set("not-an-action", "j").is_err());
    assert!(keymap.set("next", "hyper+j").is_err());
}

#[test]
fn a_second_override_for_the_same_keysym_is_rejected() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "j").is_ok());
    assert!(keymap.set("play", "j").is_err());
    assert_eq!(keymap.override_for("play"), None);
    assert!(keymap.set("play", "k").is_ok());
}

#[test]
fn set_reports_which_rule_refused_the_binding() {
    let mut keymap = Keymap::default();
    assert_eq!(
        keymap.set("not-an-action", "j"),
        Err(KeyBindingProblem::UnknownAction)
    );
    assert_eq!(
        keymap.set("next", "hyper+j"),
        Err(KeyBindingProblem::MalformedKeysym)
    );
    assert_eq!(keymap.set("next", "j"), Ok(()));
    assert_eq!(
        keymap.set("play", "j"),
        Err(KeyBindingProblem::AlreadyClaimed { action: "next" })
    );
}

#[test]
fn binding_text_names_a_saved_chord_an_unbind_and_the_classic_default() {
    let mut keymap = Keymap::default();
    assert_eq!(keymap.binding_text("next"), "b (default)");
    assert_eq!(
        keymap.binding_text("always-on-top"),
        "a or ctrl+a (default)"
    );
    assert_eq!(keymap.binding_text("bookmarks"), "ctrl+d (default)");

    assert!(keymap.set("next", "j").is_ok());
    assert_eq!(keymap.binding_text("next"), "j");

    assert!(keymap.set("play", "").is_ok());
    assert_eq!(keymap.binding_text("play"), "Unbound");

    assert_eq!(keymap.binding_text("not-an-action"), "Unbound");
}

#[test]
fn the_album_actions_render_their_defaults_and_round_trip_overrides() {
    let mut keymap = Keymap::default();
    assert_eq!(keymap.binding_text("next-album"), "shift+b (default)");
    assert_eq!(keymap.binding_text("previous-album"), "shift+z (default)");

    assert!(keymap.set("next-album", "shift+j").is_ok());
    assert_eq!(keymap.binding_text("next-album"), "shift+j");
    assert_eq!(
        keymap.override_for("next-album"),
        Some(&Some(KeyChord::parse("shift+j").unwrap()))
    );

    assert!(keymap.set("previous-album", "").is_ok());
    assert_eq!(keymap.binding_text("previous-album"), "Unbound");
    assert_eq!(keymap.override_for("previous-album"), Some(&None));
}

#[test]
fn clear_override_restores_one_action_and_clear_overrides_restores_every_action() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("next", "j").is_ok());
    assert!(keymap.set("play", "k").is_ok());

    keymap.clear_override("next");
    assert_eq!(keymap.override_for("next"), None);
    assert_eq!(keymap.binding_text("play"), "k");

    keymap.clear_overrides();
    assert!(keymap.overrides().next().is_none());
    assert_eq!(keymap.binding_text("play"), "x (default)");
}

// `Keymap::overrides` promises action-name order, which the settings writer
// relies on so a rewritten file keeps one stable layout. Only the empty
// iterator was asserted, so a map that listed overrides in insertion or hash
// order would reorder the `key-` rows between saves without failing a test.
#[test]
fn overrides_are_listed_in_action_name_order() {
    let mut keymap = Keymap::default();
    assert!(keymap.set("stop", "k").is_ok());
    assert!(keymap.set("next", "j").is_ok());
    assert!(keymap.set("play", "").is_ok());

    let j = KeyChord {
        key: ChordKey::Character('j'),
        shift: false,
        control: false,
        alt: false,
        logo: false,
    };
    let k = KeyChord {
        key: ChordKey::Character('k'),
        shift: false,
        control: false,
        alt: false,
        logo: false,
    };
    let listed: Vec<_> = keymap
        .overrides()
        .map(|(action, binding)| (*action, *binding))
        .collect();
    assert_eq!(
        listed,
        [("next", Some(j)), ("play", None), ("stop", Some(k))]
    );
}

#[test]
fn an_already_claimed_refusal_names_the_claiming_action() {
    let mut keymap = Keymap::default();
    assert_eq!(keymap.set("next", "j"), Ok(()));
    assert_eq!(
        keymap.set("stop", "j"),
        Err(KeyBindingProblem::AlreadyClaimed { action: "next" })
    );
    assert_eq!(keymap.override_for("stop"), None);
}
