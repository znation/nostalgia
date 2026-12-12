//! The user's keyboard overrides: the `key-<action>=<keysym>` settings rows
//! and the chord parser behind them.
//!
//! The classic Winamp table itself lives with the keyboard mapper in
//! `ui::shortcuts`; this module only holds the actions whose binding a user may
//! move, each action's default chord(s), and the small text form the settings
//! file stores. A missing row keeps the default table, an empty value unbinds
//! the action, and an unknown action or malformed keysym is rejected so the
//! settings loader can report the line and leave that action's default alone.

use std::collections::BTreeMap;
use std::fmt;

/// A named key the mapper binds by name rather than by its character. The
/// parser and the shortcut mapper share this type, so a name the settings file
/// accepts is one the mapper can match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum NamedKey {
    /// Enter/Return.
    Enter,
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// F1.
    F1,
    /// F2.
    F2,
    /// F3.
    F3,
    /// F4.
    F4,
    /// F5.
    F5,
    /// F6.
    F6,
    /// F7.
    F7,
    /// F8.
    F8,
    /// F9.
    F9,
    /// F10.
    F10,
    /// F11.
    F11,
    /// F12.
    F12,
}

impl NamedKey {
    /// Parse a keysym's named-key half, accepting the arrow aliases
    /// (`arrowup` and the like) the settings file may spell out.
    fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "enter" => Self::Enter,
            "backspace" => Self::Backspace,
            "delete" => Self::Delete,
            "home" => Self::Home,
            "end" => Self::End,
            "pageup" => Self::PageUp,
            "pagedown" => Self::PageDown,
            "up" | "arrowup" => Self::Up,
            "down" | "arrowdown" => Self::Down,
            "left" | "arrowleft" => Self::Left,
            "right" | "arrowright" => Self::Right,
            "f1" => Self::F1,
            "f2" => Self::F2,
            "f3" => Self::F3,
            "f4" => Self::F4,
            "f5" => Self::F5,
            "f6" => Self::F6,
            "f7" => Self::F7,
            "f8" => Self::F8,
            "f9" => Self::F9,
            "f10" => Self::F10,
            "f11" => Self::F11,
            "f12" => Self::F12,
            _ => return None,
        })
    }

    /// The canonical keysym name [`KeyChord`]'s display form writes.
    fn name(self) -> &'static str {
        match self {
            Self::Enter => "enter",
            Self::Backspace => "backspace",
            Self::Delete => "delete",
            Self::Home => "home",
            Self::End => "end",
            Self::PageUp => "pageup",
            Self::PageDown => "pagedown",
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::F1 => "f1",
            Self::F2 => "f2",
            Self::F3 => "f3",
            Self::F4 => "f4",
            Self::F5 => "f5",
            Self::F6 => "f6",
            Self::F7 => "f7",
            Self::F8 => "f8",
            Self::F9 => "f9",
            Self::F10 => "f10",
            Self::F11 => "f11",
            Self::F12 => "f12",
        }
    }
}

/// One key as a keysym can name it: a single character, or one of the named
/// keys the mapper binds by name (arrows, editing keys, function keys).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ChordKey {
    /// A key named by its single character.
    Character(char),
    /// A named key.
    Named(NamedKey),
}

/// A key plus the exact modifier set it requires. Matching is exact on
/// Control, Alt, and Logo (and on Shift), so a binding for plain `J` does not
/// also claim `Ctrl+J`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct KeyChord {
    /// The key the chord names.
    pub(crate) key: ChordKey,
    /// Whether Shift must be held.
    pub(crate) shift: bool,
    /// Whether Control must be held.
    pub(crate) control: bool,
    /// Whether Alt must be held.
    pub(crate) alt: bool,
    /// Whether the Logo (Command) key must be held.
    pub(crate) logo: bool,
}

impl KeyChord {
    /// Parse a keysym: at most one `ctrl+`, `shift+`, `alt+`, and `logo+`
    /// prefix (any order) followed by one character or a named key. Returns
    /// `None` for an empty key, an unknown modifier or key, a repeated `+`, a
    /// modifier named twice (`ctrl+ctrl+j`, and `control` or `cmd` count as
    /// the modifier they alias), or a key half that is whitespace or a control
    /// character. A character key is folded to ASCII lowercase,
    /// so `J` and `j` name the same chord (and neither can be saved while the
    /// other is claimed); every parsed chord's [`std::fmt::Display`] form
    /// parses back to the same chord.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        let mut parts = value.split('+');
        let key = parts.next_back()?;
        if key.is_empty() {
            return None;
        }
        let mut chord = Self {
            key: parse_key(key)?,
            shift: false,
            control: false,
            alt: false,
            logo: false,
        };
        for modifier in parts {
            let held = match modifier.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => &mut chord.control,
                "shift" => &mut chord.shift,
                "alt" => &mut chord.alt,
                "logo" | "cmd" => &mut chord.logo,
                _ => return None,
            };
            if std::mem::replace(held, true) {
                return None;
            }
        }
        Some(chord)
    }
}

impl fmt::Display for KeyChord {
    /// The canonical keysym form the settings writer stores: modifiers in a
    /// fixed order, then the key's lowercase character or named word.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [
            (self.control, "ctrl"),
            (self.shift, "shift"),
            (self.alt, "alt"),
            (self.logo, "logo"),
        ] {
            if held {
                formatter.write_str(name)?;
                formatter.write_str("+")?;
            }
        }
        match self.key {
            ChordKey::Character(character) => {
                formatter.write_str(&character.to_ascii_lowercase().to_string())
            }
            ChordKey::Named(name) => formatter.write_str(name.name()),
        }
    }
}

/// One configurable action and the binding(s) the classic table gives it.
pub(crate) struct ActionDef {
    /// The action name a `key-<action>=` row uses.
    pub(crate) name: &'static str,
    /// The chords the action answers to when no override is saved.
    pub(crate) defaults: &'static [KeyChord],
}

const fn character(character: char) -> ChordKey {
    ChordKey::Character(character)
}

const fn named(name: NamedKey) -> ChordKey {
    ChordKey::Named(name)
}

const fn chord(key: ChordKey) -> KeyChord {
    KeyChord {
        key,
        shift: false,
        control: false,
        alt: false,
        logo: false,
    }
}

const fn shifted(key: ChordKey) -> KeyChord {
    KeyChord {
        shift: true,
        ..chord(key)
    }
}

const fn controlled(key: ChordKey) -> KeyChord {
    KeyChord {
        control: true,
        ..chord(key)
    }
}

const fn controlled_shifted(key: ChordKey) -> KeyChord {
    KeyChord {
        control: true,
        shift: true,
        ..chord(key)
    }
}

const fn alted(key: ChordKey) -> KeyChord {
    KeyChord {
        alt: true,
        ..chord(key)
    }
}

const fn alted_shifted(key: ChordKey) -> KeyChord {
    KeyChord {
        alt: true,
        shift: true,
        ..chord(key)
    }
}

/// The actions a `key-<action>=` row can move, with the classic Winamp
/// bindings they keep when the row is absent. Chords the mapper matches by
/// physical key (Alt+E, Alt+G, Alt+O, Alt+3, Ctrl+Shift+1) and the keypad and
/// media-key bindings stay fixed: they are either layout-independent by
/// position or hardware keys rather than letter collisions.
pub(crate) const ACTIONS: &[ActionDef] = &[
    ActionDef {
        name: "previous",
        defaults: &[chord(character('z'))],
    },
    // Nostalgia's own album steps, beside the one-track Previous and Next
    // they extend. Unlike the classic table's Shift tolerance, each is an
    // exact shifted chord: moving or unbinding it stops that chord rather
    // than leaving a one-track step behind.
    ActionDef {
        name: "previous-album",
        defaults: &[shifted(character('z'))],
    },
    ActionDef {
        name: "play",
        defaults: &[chord(character('x'))],
    },
    ActionDef {
        name: "pause",
        defaults: &[chord(character('c'))],
    },
    ActionDef {
        name: "stop",
        defaults: &[chord(character('v'))],
    },
    ActionDef {
        name: "fade-out",
        defaults: &[shifted(character('v'))],
    },
    ActionDef {
        name: "next",
        defaults: &[chord(character('b'))],
    },
    ActionDef {
        name: "next-album",
        defaults: &[shifted(character('b'))],
    },
    ActionDef {
        name: "repeat",
        defaults: &[chord(character('r'))],
    },
    ActionDef {
        name: "shuffle",
        defaults: &[chord(character('s'))],
    },
    ActionDef {
        name: "always-on-top",
        defaults: &[chord(character('a')), controlled(character('a'))],
    },
    ActionDef {
        name: "time-display",
        defaults: &[chord(character('t')), controlled(character('t'))],
    },
    ActionDef {
        name: "equalizer-panel",
        defaults: &[chord(character('e'))],
    },
    ActionDef {
        name: "library-panel",
        defaults: &[chord(character('l')), shifted(character('l'))],
    },
    ActionDef {
        name: "preferences",
        defaults: &[controlled(character('p'))],
    },
    ActionDef {
        name: "jump-file",
        defaults: &[chord(character('j'))],
    },
    ActionDef {
        name: "play-url",
        defaults: &[controlled(character('l'))],
    },
    ActionDef {
        name: "save-list",
        defaults: &[controlled(character('s'))],
    },
    ActionDef {
        name: "bookmarks",
        defaults: &[controlled(character('d'))],
    },
    ActionDef {
        name: "open-selected",
        defaults: &[chord(named(NamedKey::Enter))],
    },
    ActionDef {
        name: "open-browse-context",
        defaults: &[shifted(named(NamedKey::F10))],
    },
    ActionDef {
        name: "back",
        defaults: &[chord(named(NamedKey::Backspace))],
    },
    ActionDef {
        name: "remove-selected",
        defaults: &[chord(named(NamedKey::Delete))],
    },
    ActionDef {
        name: "scroll-top",
        defaults: &[chord(named(NamedKey::Home))],
    },
    ActionDef {
        name: "scroll-bottom",
        defaults: &[chord(named(NamedKey::End))],
    },
    ActionDef {
        name: "scroll-page-down",
        defaults: &[chord(named(NamedKey::PageDown))],
    },
    ActionDef {
        name: "scroll-page-up",
        defaults: &[chord(named(NamedKey::PageUp))],
    },
    ActionDef {
        name: "reload-library",
        defaults: &[chord(named(NamedKey::F5))],
    },
    ActionDef {
        name: "volume-up",
        defaults: &[chord(named(NamedKey::Up))],
    },
    ActionDef {
        name: "volume-down",
        defaults: &[chord(named(NamedKey::Down))],
    },
    ActionDef {
        name: "balance-left",
        defaults: &[shifted(named(NamedKey::Left))],
    },
    ActionDef {
        name: "balance-right",
        defaults: &[shifted(named(NamedKey::Right))],
    },
    ActionDef {
        name: "seek-backward",
        defaults: &[chord(named(NamedKey::Left))],
    },
    ActionDef {
        name: "seek-forward",
        defaults: &[chord(named(NamedKey::Right))],
    },
    ActionDef {
        name: "search",
        defaults: &[controlled(character('f'))],
    },
    ActionDef {
        name: "first-track",
        defaults: &[controlled(character('z'))],
    },
    ActionDef {
        name: "last-track",
        defaults: &[controlled(character('b'))],
    },
    ActionDef {
        name: "reverse-browse",
        defaults: &[controlled(character('r'))],
    },
    ActionDef {
        name: "randomize-browse",
        defaults: &[controlled_shifted(character('r'))],
    },
    ActionDef {
        name: "window-shade",
        defaults: &[controlled(character('w'))],
    },
    ActionDef {
        name: "visualization-window",
        defaults: &[controlled_shifted(character('e'))],
    },
    ActionDef {
        name: "jump-time",
        defaults: &[controlled(character('j'))],
    },
    ActionDef {
        name: "stop-after-current",
        defaults: &[controlled(character('v'))],
    },
    ActionDef {
        name: "remove-all",
        defaults: &[controlled_shifted(named(NamedKey::Delete))],
    },
    ActionDef {
        name: "move-browse-selection-up",
        defaults: &[controlled(named(NamedKey::Up))],
    },
    ActionDef {
        name: "move-browse-selection-down",
        defaults: &[controlled(named(NamedKey::Down))],
    },
    ActionDef {
        name: "about",
        defaults: &[controlled(named(NamedKey::F1))],
    },
    ActionDef {
        name: "move-row-up",
        defaults: &[alted(named(NamedKey::Up))],
    },
    ActionDef {
        name: "move-row-down",
        defaults: &[alted(named(NamedKey::Down))],
    },
    ActionDef {
        name: "move-row-to-top",
        defaults: &[alted_shifted(named(NamedKey::Up))],
    },
    ActionDef {
        name: "move-row-to-bottom",
        defaults: &[alted_shifted(named(NamedKey::Down))],
    },
];

/// The saved overrides, keyed by action name. An empty keymap (the default)
/// keeps every classic binding; an absent action uses its defaults; a present
/// entry holds the user's chord, or `None` for an unbound action.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub(crate) struct Keymap {
    overrides: BTreeMap<&'static str, Option<KeyChord>>,
}

/// Why [`Keymap::set`] refused a `key-<action>=<keysym>` value, so the
/// settings parse can name the broken rule in its report instead of calling
/// every refusal an unusable value and leaving the hand-editor to guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyBindingProblem {
    /// The action name after `key-` is not one of [`ACTIONS`].
    UnknownAction,
    /// The non-empty value is not a chord [`KeyChord::parse`] accepts.
    MalformedKeysym,
    /// Another action's override already claims this value's chord.
    AlreadyClaimed {
        /// The action whose saved override holds the refused chord.
        action: &'static str,
    },
}

impl Keymap {
    /// Apply one `key-<action>=<keysym>` value to the map. Returns the
    /// [`KeyBindingProblem`] for an unknown action, a malformed keysym, or a
    /// keysym another action's override already claims. A refused binding
    /// leaves this action with the binding it already had — its classic one
    /// unless an earlier row moved it — like every other unusable settings
    /// value; an empty value is valid and unbinds the action.
    pub(crate) fn set(&mut self, action: &str, value: &str) -> Result<(), KeyBindingProblem> {
        let Some(definition) = ACTIONS.iter().find(|entry| entry.name == action) else {
            return Err(KeyBindingProblem::UnknownAction);
        };
        let binding = if value.is_empty() {
            None
        } else {
            Some(KeyChord::parse(value).ok_or(KeyBindingProblem::MalformedKeysym)?)
        };
        if let Some(chord) = binding
            && let Some(action) = self
                .overrides
                .iter()
                .find(|&(other, saved)| *other != definition.name && *saved == Some(chord))
                .map(|(other, _)| *other)
        {
            return Err(KeyBindingProblem::AlreadyClaimed { action });
        }
        self.overrides.insert(definition.name, binding);
        Ok(())
    }

    /// The label the Preferences panel's `Current:` line shows for `action`:
    /// a saved chord as its canonical keysym, `Unbound` for a saved empty
    /// value, and `<chord> (default)` for an action with no override, with
    /// multiple classic chords joined by ` or `. An action name outside
    /// [`ACTIONS`] has no binding and reads `Unbound`.
    pub(crate) fn binding_text(&self, action: &str) -> String {
        match self.overrides.get(action) {
            Some(Some(chord)) => chord.to_string(),
            Some(None) => "Unbound".to_string(),
            None => match ACTIONS.iter().find(|definition| definition.name == action) {
                Some(definition) => format!(
                    "{} (default)",
                    definition
                        .defaults
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(" or ")
                ),
                None => "Unbound".to_string(),
            },
        }
    }

    /// Drop one action's saved override, restoring its classic binding and
    /// leaving every other override in place.
    pub(crate) fn clear_override(&mut self, action: &str) {
        self.overrides.remove(action);
    }

    /// Drop every saved override, restoring the whole classic table.
    pub(crate) fn clear_overrides(&mut self) {
        self.overrides.clear();
    }

    /// The saved overrides in action-name order, for the settings writer and
    /// for the mapper's override-first pass.
    pub(crate) fn overrides(&self) -> impl Iterator<Item = (&&'static str, &Option<KeyChord>)> {
        self.overrides.iter()
    }

    /// The saved binding for `action`, or `None` when the action keeps its
    /// default table.
    pub(crate) fn override_for(&self, action: &str) -> Option<&Option<KeyChord>> {
        self.overrides.get(action)
    }
}

/// Parse one keysym's key half: a single character, or a named key spelled
/// without modifiers. A character key must be neither whitespace nor a control
/// character: the settings file stores the chord as text and the panel shows
/// it, so a raw escape or other control byte must never become a binding.
fn parse_key(key: &str) -> Option<ChordKey> {
    let mut characters = key.chars();
    if let (Some(character), None) = (characters.next(), characters.next()) {
        if !character.is_whitespace() && !character.is_control() {
            return Some(ChordKey::Character(character.to_ascii_lowercase()));
        }
        return None;
    }
    Some(ChordKey::Named(NamedKey::parse(key)?))
}

#[cfg(test)]
mod tests {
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
}
