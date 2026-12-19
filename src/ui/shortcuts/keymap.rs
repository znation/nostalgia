//! Resolving the launch's saved `key-<action>` overrides: which action an
//! event binds, which old default chords go quiet after a move, and the
//! action-name to `Message` table the overrides answer with. The classic
//! table itself lives in the `classic` sibling module.

use iced::keyboard::{Event, Key, Modifiers, key};

use super::Message;
use super::classic::classic_message_for;
use crate::settings::keymap::{ACTIONS, ChordKey, KeyChord, Keymap, NamedKey};

/// The action whose current binding matches this event, checking saved
/// overrides before the classic defaults so a moved key wins any collision
/// with another action's untouched default.
pub(super) fn bound_action(
    keymap: &Keymap,
    key: &Key,
    modifiers: Modifiers,
) -> Option<&'static str> {
    for (action, binding) in keymap.overrides() {
        if let Some(chord) = binding
            && chord_matches(chord, key, modifiers)
        {
            return Some(*action);
        }
    }
    for definition in ACTIONS {
        if keymap.override_for(definition.name).is_some() {
            continue;
        }
        if definition
            .defaults
            .iter()
            .any(|chord| chord_matches(chord, key, modifiers))
        {
            return Some(definition.name);
        }
    }
    None
}

/// Whether this event is one of an overridden or unbound action's old default
/// chords, which must stop answering after the user moves that action. The
/// classic table lets Shift ride on a letter or named key (Shift+S toggles
/// Shuffle like S, and Ctrl+Shift+Up moves the browse selection like Ctrl+Up),
/// so the
/// shifted form is swallowed with the default — but only when the classic
/// table still sends that shifted chord to this action, which leaves Stop's
/// Shift+V with the fade-out and Ctrl+R with Ctrl+Shift+R's shuffle. The
/// override's own chord is skipped: it is the binding that answers now.
pub(super) fn suppresses_default(keymap: &Keymap, event: &Event) -> bool {
    let Event::KeyPressed { key, modifiers, .. } = event else {
        return false;
    };
    let modifiers = *modifiers;
    for (action, binding) in keymap.overrides() {
        let Some(definition) = ACTIONS.iter().find(|entry| entry.name == *action) else {
            continue;
        };
        if binding
            .as_ref()
            .is_some_and(|chord| chord_matches(chord, key, modifiers))
        {
            continue;
        }
        let exact = definition
            .defaults
            .iter()
            .any(|chord| chord_matches(chord, key, modifiers));
        let shifted = modifiers.shift()
            && definition
                .defaults
                .iter()
                .any(|chord| chord_matches_unshifted(chord, key, modifiers))
            && classic_message_for(event.clone()).is_some_and(|message| {
                // `Message` carries no `PartialEq`; every configurable action's
                // message is a unit variant, so the discriminant is the variant.
                action_message(action).is_some_and(|expected| {
                    std::mem::discriminant(&expected) == std::mem::discriminant(&message)
                })
            });
        if exact || shifted {
            return true;
        }
    }
    false
}

/// Whether the pressed `key` is `chord`'s key, ignoring the modifiers.
fn key_matches(chord: &KeyChord, key: &Key) -> bool {
    match chord.key {
        ChordKey::Character(expected) => matches!(
            key,
            Key::Character(actual) if actual.chars().count() == 1
                && actual.chars().next().is_some_and(|actual| actual.eq_ignore_ascii_case(&expected))
        ),
        ChordKey::Named(name) => matches!(key, Key::Named(named) if named_matches(name, named)),
    }
}

/// Whether `key` with the exact `modifiers` matches `chord`. Characters
/// compare ignoring ASCII case (Shift's own bit still has to match), and the
/// named keys are the ones the keysym parser accepts.
fn chord_matches(chord: &KeyChord, key: &Key, modifiers: Modifiers) -> bool {
    chord.shift == modifiers.shift()
        && chord.control == modifiers.control()
        && chord.alt == modifiers.alt()
        && chord.logo == modifiers.logo()
        && key_matches(chord, key)
}

/// Whether `chord` is the unshifted form of this `key` with `modifiers`: the
/// extra Shift is the classic table's tolerance (Shift+S toggles Shuffle like
/// S), so the caller decides from the classic table whether that shifted
/// chord still belongs to this action.
fn chord_matches_unshifted(chord: &KeyChord, key: &Key, modifiers: Modifiers) -> bool {
    !chord.shift
        && chord.control == modifiers.control()
        && chord.alt == modifiers.alt()
        && chord.logo == modifiers.logo()
        && key_matches(chord, key)
}

/// The iced named key the settings keymap's `name` keysym stands for: the
/// total map from [`NamedKey`] to `key::Named` (the arrows map to their
/// `Arrow*` variants). [`named_matches`] compares a pressed key against it,
/// and the tests' `key_for_chord` feeds a saved chord's named half through
/// it, so the matcher and the test oracle cannot drift apart.
pub(super) fn named_key(name: NamedKey) -> key::Named {
    match name {
        NamedKey::Enter => key::Named::Enter,
        NamedKey::Backspace => key::Named::Backspace,
        NamedKey::Delete => key::Named::Delete,
        NamedKey::Home => key::Named::Home,
        NamedKey::End => key::Named::End,
        NamedKey::PageUp => key::Named::PageUp,
        NamedKey::PageDown => key::Named::PageDown,
        NamedKey::Up => key::Named::ArrowUp,
        NamedKey::Down => key::Named::ArrowDown,
        NamedKey::Left => key::Named::ArrowLeft,
        NamedKey::Right => key::Named::ArrowRight,
        NamedKey::F1 => key::Named::F1,
        NamedKey::F2 => key::Named::F2,
        NamedKey::F3 => key::Named::F3,
        NamedKey::F4 => key::Named::F4,
        NamedKey::F5 => key::Named::F5,
        NamedKey::F6 => key::Named::F6,
        NamedKey::F7 => key::Named::F7,
        NamedKey::F8 => key::Named::F8,
        NamedKey::F9 => key::Named::F9,
        NamedKey::F10 => key::Named::F10,
        NamedKey::F11 => key::Named::F11,
        NamedKey::F12 => key::Named::F12,
    }
}

/// Whether the settings keymap's `name` keysym stands for the iced named
/// key `named` the event pressed, so a saved override's named chord matches
/// the event's key. [`key_matches`] calls it for the chord's named half.
pub(super) fn named_matches(name: NamedKey, named: &key::Named) -> bool {
    named_key(name) == *named
}

/// The message a configurable action publishes. The names come from
/// [`ACTIONS`] in the settings keymap.
pub(super) fn action_message(action: &str) -> Option<Message> {
    match action {
        "previous" => Some(Message::PreviousTrack),
        "previous-album" => Some(Message::PreviousAlbum),
        "play" => Some(Message::Play),
        "pause" => Some(Message::Pause),
        "stop" => Some(Message::Stop),
        "fade-out" => Some(Message::FadeOutAndStop),
        "next" => Some(Message::NextTrack),
        "next-album" => Some(Message::NextAlbum),
        "repeat" => Some(Message::ToggleRepeat),
        "shuffle" => Some(Message::ToggleShuffle),
        "always-on-top" => Some(Message::ToggleAlwaysOnTop),
        "time-display" => Some(Message::ToggleTimeDisplay),
        "equalizer-panel" => Some(Message::ToggleEqualizerPanel),
        "library-panel" => Some(Message::ToggleLibraryPanel),
        "preferences" => Some(Message::TogglePreferences),
        "jump-file" => Some(Message::ToggleJumpFile),
        "play-url" => Some(Message::TogglePlayUrl),
        "save-list" => Some(Message::ToggleSaveList),
        "bookmarks" => Some(Message::ToggleBookmarks),
        "visualization-window" => Some(Message::ToggleVisualizationWindow),
        "open-selected" => Some(Message::OpenSelected),
        "open-browse-context" => Some(Message::OpenBrowseContext),
        "back" => Some(Message::Back),
        "remove-selected" => Some(Message::RemoveSelectedBrowse),
        "scroll-top" => Some(Message::ScrollBrowseToTop),
        "scroll-bottom" => Some(Message::ScrollBrowseToBottom),
        "scroll-page-down" => Some(Message::ScrollBrowsePageDown),
        "scroll-page-up" => Some(Message::ScrollBrowsePageUp),
        "reload-library" => Some(Message::ReloadLibrary),
        "volume-up" => Some(Message::VolumeUp),
        "volume-down" => Some(Message::VolumeDown),
        "balance-left" => Some(Message::BalanceLeft),
        "balance-right" => Some(Message::BalanceRight),
        "seek-backward" => Some(Message::SeekBackward),
        "seek-forward" => Some(Message::SeekForward),
        "search" => Some(Message::FocusSearch),
        "first-track" => Some(Message::FirstTrack),
        "last-track" => Some(Message::LastTrack),
        "reverse-browse" => Some(Message::ReverseBrowse),
        "randomize-browse" => Some(Message::RandomizeBrowse),
        "window-shade" => Some(Message::ToggleWindowShade),
        "jump-time" => Some(Message::ToggleJumpTime),
        "stop-after-current" => Some(Message::ToggleStopAfterCurrent),
        "remove-all" => Some(Message::RemoveAllBrowse),
        "move-browse-selection-up" => Some(Message::MoveBrowseSelectionUp),
        "move-browse-selection-down" => Some(Message::MoveBrowseSelectionDown),
        "about" => Some(Message::ToggleAbout),
        "move-row-up" => Some(Message::MoveSelectedRowUp),
        "move-row-down" => Some(Message::MoveSelectedRowDown),
        "move-row-to-top" => Some(Message::MoveSelectedRowToTop),
        "move-row-to-bottom" => Some(Message::MoveSelectedRowToBottom),
        _ => None,
    }
}
