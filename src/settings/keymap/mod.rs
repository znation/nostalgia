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

/// Every named key with its canonical keysym spelling. [`NamedKey::parse`]
/// and [`NamedKey::name`] both read this one table, so a saved binding's name
/// is the one [`KeyChord`]'s display form writes back.
const NAMED_KEYS: &[(&str, NamedKey)] = &[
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
];

impl NamedKey {
    /// Parse a keysym's named-key half, accepting the arrow aliases
    /// (`arrowup` and the like) the settings file may spell out.
    fn parse(name: &str) -> Option<Self> {
        let name = name.to_ascii_lowercase();
        // The aliases are accepted on input only; `name` always writes the
        // canonical spelling from the table.
        let canonical = match name.as_str() {
            "arrowup" => "up",
            "arrowdown" => "down",
            "arrowleft" => "left",
            "arrowright" => "right",
            _ => name.as_str(),
        };
        NAMED_KEYS
            .iter()
            .find_map(|&(spelling, key)| (spelling == canonical).then_some(key))
    }

    /// The canonical keysym name [`KeyChord`]'s display form writes. The
    /// table covers every variant (the keymap tests pin each spelling); a
    /// missing row would write an empty name rather than panic in the UI.
    fn name(self) -> &'static str {
        NAMED_KEYS
            .iter()
            .find_map(|&(spelling, key)| (key == self).then_some(spelling))
            .unwrap_or_default()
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

mod actions;

pub(crate) use self::actions::ACTIONS;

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
mod tests;
