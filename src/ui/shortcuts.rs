//! The classic Winamp keyboard bindings: mapping an iced key event to the
//! transport `Message` it triggers.
//!
//! The player's keys are a player concern, so the key-to-message table lives
//! here as pure functions, mirroring `views`, `transport`, and `loading`. They
//! know the `Message` type and iced's key event, not `WinampPlayer` or the
//! update loop, so the window's keyboard subscription routes events through
//! [`message_for_with`] (and its Jump to File and Options variants) for the
//! launch's saved keymap. Its unit tests live in the `tests` submodule.

use iced::keyboard::{Event, Key, Location, Modifiers, key};

use super::Message;
use crate::settings::keymap::{ACTIONS, ChordKey, KeyChord, Keymap, NamedKey};

/// Maps a keyboard event to the classic Winamp transport shortcut, or `None`
/// for every event that binds nothing: a key release, a modifier-only change,
/// or an unbound key or chord. The bound keys
/// include R for Repeat, S for Shuffle, A for always-on-top, T for the
/// elapsed/remaining readout, E for the equalizer panel's show/hide, L (or
/// Shift+L) for the docked library panel's show/hide — this project's binding,
/// not Winamp's, while Ctrl+L remains the Play URL panel — Enter to
/// open the selected browse row, Backspace to step the browse list back one
/// level, Delete to remove the showing songs list's selected row, Home and End
/// to snap it to its first and last rows, Page Up and Page Down to scroll it
/// one page at a time, F5 to refetch the library and return to the Artists
/// list, Ctrl+F to focus the `Search library` box, Ctrl+Z and Ctrl+B to play
/// the first and last song of the showing list, Ctrl+R to reverse the showing
/// list, Ctrl+Shift+R to shuffle it, Ctrl+W to toggle window-shade mode, Ctrl+P
/// to open and close the Preferences panel, Ctrl+L to open and close the Play
/// URL panel, Ctrl+S to open and close the Save list panel, Ctrl+D to open and
/// close the Bookmarks panel (Nostalgia's own binding), Ctrl+Shift+E to open
/// and close the separate visualization window,
/// Ctrl+J to flip the Jump to time panel, Ctrl+A and Ctrl+T to
/// repeat the classic
/// always-on-top and elapsed/remaining toggles, Ctrl+V to arm Stop after
/// current, Ctrl+Shift+Delete to clear the showing songs list, Ctrl+Up and
/// Ctrl+Down to step the browse selection bar, Ctrl+F1 to open the About panel,
/// plain J to flip the Jump to File panel, Ctrl+Shift+1 to sort it by title
/// (see [`playlist_sort_shortcut`]), Alt+3 to flip the File info panel (see
/// [`file_info_shortcut`]), Alt+E and Alt+G to open or close the playlist editor
/// window and show or hide the equalizer panel (see [`panel_shortcut`]), Alt+O
/// to open and close the options menu (see [`options_shortcut`]), and the system media keys
/// (Play/Pause, Play, Pause, Stop, Next track, and Previous track) to their
/// transport messages: Play, Pause, Stop, Next, and Previous match the
/// on-screen controls and classic letters, while Play/Pause is its own toggle.
/// Plain Left and Right seek five seconds, plain Up and Down nudge the volume,
/// and Shift+Left and Shift+Right nudge the stereo balance one slider step.
/// The window subscription's normal mode routes events through
/// [`message_for_with`], which consults this table for every action the user
/// did not rebind, so the classic key-to-message table lives here once. With
/// `NumLock` on, the keypad digits 4, 5, 6, 7, 9, 8, and 2 also drive the
/// transport and volume (see [`numpad_shortcut`]), the top-row digits 1–9 seek
/// to 10%–90% of the loaded preview and 0 seeks to its end (see
/// [`seek_percent_shortcut`]), and Alt+Up and Alt+Down move
/// the selected browse row one place while Shift+Alt+Up and Shift+Alt+Down take
/// it to the list's start or end (see [`move_row_shortcut`]).
pub(super) fn message_for(event: Event) -> Option<Message> {
    message_for_with(&Keymap::default(), event)
}

/// [`message_for`] with the launch's saved `key-<action>` overrides applied:
/// an override's chord is checked first, then the classic table for every
/// action the user did not move. The old default chords of a moved or unbound
/// action are swallowed, so rebinding Next to `J` leaves `B` answering
/// nothing instead of still stepping forward.
pub(super) fn message_for_with(keymap: &Keymap, event: Event) -> Option<Message> {
    let Event::KeyPressed { key, modifiers, .. } = &event else {
        return None;
    };
    if let Some(action) = bound_action(keymap, key, *modifiers) {
        return action_message(action);
    }
    if suppresses_default(keymap, &event) {
        return None;
    }
    classic_message_for(event)
}

/// The classic Winamp table, before the saved overrides are considered.
fn classic_message_for(event: Event) -> Option<Message> {
    match event {
        Event::KeyPressed {
            key,
            modifiers,
            physical_key,
            location,
            ..
        } => playlist_sort_shortcut(&physical_key, location, modifiers)
            .or_else(|| file_info_shortcut(&physical_key, location, modifiers))
            .or_else(|| panel_shortcut(&physical_key, modifiers))
            .or_else(|| options_shortcut(&physical_key, modifiers))
            .or_else(|| move_row_shortcut(&key, modifiers))
            .or_else(|| numpad_shortcut(&key, location, modifiers))
            .or_else(|| seek_percent_shortcut(&key, location, modifiers))
            .or_else(|| shortcut(&key, modifiers)),
        Event::KeyReleased { .. } | Event::ModifiersChanged(_) => None,
    }
}

/// Test-only shorthand for the options mapper over the classic table; the
/// subscription always passes the launch's adopted keymap to
/// [`message_for_options_with`].
#[cfg(test)]
pub(super) fn message_for_options(event: Event) -> Option<Message> {
    message_for_options_with(&Keymap::default(), event)
}

/// The options mapper with the launch's saved keyboard overrides applied to
/// every event the menu does not capture itself: Up and Down move the menu's
/// highlight and Enter activates the selected row, each without Control, Alt,
/// or Logo; every other event keeps its normal binding under the saved keymap.
pub(super) fn message_for_options_with(keymap: &Keymap, event: Event) -> Option<Message> {
    if let Event::KeyPressed {
        key: Key::Named(named),
        modifiers,
        ..
    } = &event
        && !modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
    {
        match named {
            key::Named::ArrowUp => return Some(Message::OptionsSelectionUp),
            key::Named::ArrowDown => return Some(Message::OptionsSelectionDown),
            key::Named::Enter => return Some(Message::OptionsActivate),
            _ => {}
        }
    }
    message_for_with(keymap, event)
}

/// Alt+O uses the physical letter position, without additional modifiers.
fn options_shortcut(physical_key: &key::Physical, modifiers: Modifiers) -> Option<Message> {
    (matches!(physical_key, key::Physical::Code(key::Code::KeyO))
        && modifiers.alt()
        && !modifiers.control()
        && !modifiers.shift()
        && !modifiers.logo())
    .then_some(Message::ToggleOptions)
}

/// Test-only shorthand for the Jump to File mapper over the classic table; the
/// subscription always passes the launch's adopted keymap to
/// [`message_for_jump_file_with`].
#[cfg(test)]
pub(super) fn message_for_jump_file(event: Event) -> Option<Message> {
    message_for_jump_file_with(&Keymap::default(), event)
}

/// The keyboard mapper used while the Jump to File panel is open: Up and Down
/// move the panel's highlight instead of nudging the volume, and Page Up and
/// Page Down move it one page instead of scrolling the browse list behind the
/// panel. A key press with Control, Alt, and Logo released maps `ArrowUp`,
/// `ArrowDown`, `PageUp`, and `PageDown` (Shift allowed, like the letter
/// bindings) to [`Message::JumpFileSelectionUp`],
/// [`Message::JumpFileSelectionDown`], [`Message::JumpFileSelectionPageUp`],
/// and [`Message::JumpFileSelectionPageDown`]. Every other event falls through
/// to [`message_for_with`] under the saved keymap, so J, Ctrl+J, and the rest
/// keep their mappings; Home and End stay with the focused filter box. iced's
/// `TextInput` leaves Up, Down, Page Up, and Page Down to the listener, so the
/// filter box keeps focus while they move the highlight.
pub(super) fn message_for_jump_file_with(keymap: &Keymap, event: Event) -> Option<Message> {
    match &event {
        Event::KeyPressed {
            key: Key::Named(key::Named::ArrowUp),
            modifiers,
            ..
        } if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            Some(Message::JumpFileSelectionUp)
        }
        Event::KeyPressed {
            key: Key::Named(key::Named::ArrowDown),
            modifiers,
            ..
        } if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            Some(Message::JumpFileSelectionDown)
        }
        Event::KeyPressed {
            key: Key::Named(key::Named::PageUp),
            modifiers,
            ..
        } if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            Some(Message::JumpFileSelectionPageUp)
        }
        Event::KeyPressed {
            key: Key::Named(key::Named::PageDown),
            modifiers,
            ..
        } if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            Some(Message::JumpFileSelectionPageDown)
        }
        _ => message_for_with(keymap, event),
    }
}

/// The action whose current binding matches this event, checking saved
/// overrides before the classic defaults so a moved key wins any collision
/// with another action's untouched default.
fn bound_action(keymap: &Keymap, key: &Key, modifiers: Modifiers) -> Option<&'static str> {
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
fn suppresses_default(keymap: &Keymap, event: &Event) -> bool {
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

fn named_matches(name: NamedKey, named: &key::Named) -> bool {
    let expected = match name {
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
    };
    expected == *named
}

/// The message a configurable action publishes. The names come from
/// [`ACTIONS`] in the settings keymap.
fn action_message(action: &str) -> Option<Message> {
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

/// Winamp's Ctrl+Shift+1, "Sort list by title", sending the same message as the
/// `Sort` button. It matches the top-row `1` by physical key, not by logical
/// character: with Shift held the logical key is `!` on US layouts and another
/// character elsewhere, but the key position is the same. Control and Shift
/// must both be held without Alt or Logo, and the keypad `1` (a different
/// physical key at `Location::Numpad`) never matches.
fn playlist_sort_shortcut(
    physical_key: &key::Physical,
    location: Location,
    modifiers: Modifiers,
) -> Option<Message> {
    (modifiers.control()
        && modifiers.shift()
        && !modifiers.alt()
        && !modifiers.logo()
        && location == Location::Standard
        && *physical_key == key::Physical::Code(key::Code::Digit1))
    .then_some(Message::SortBrowse)
}

/// Winamp's Alt+3, "File info", flipping the File info panel. Like
/// [`playlist_sort_shortcut`] it matches the top-row `3` by physical key, and
/// requires Alt held with Control, Shift, and Logo released; the keypad `3`
/// (`Location::Numpad`) never matches.
fn file_info_shortcut(
    physical_key: &key::Physical,
    location: Location,
    modifiers: Modifiers,
) -> Option<Message> {
    (modifiers.alt()
        && !modifiers.control()
        && !modifiers.shift()
        && !modifiers.logo()
        && location == Location::Standard
        && *physical_key == key::Physical::Code(key::Code::Digit3))
    .then_some(Message::ToggleFileInfo)
}

/// Winamp's Alt+E and Alt+G, opening or closing the playlist editor window and
/// showing or hiding the equalizer panel. The keys are matched by physical
/// position, not logical character, because on macOS Alt+E and Alt+G produce
/// other characters (a dead key, `©`). Alt must be held with Control, Shift,
/// and Logo released.
fn panel_shortcut(physical_key: &key::Physical, modifiers: Modifiers) -> Option<Message> {
    if !modifiers.alt() || modifiers.control() || modifiers.shift() || modifiers.logo() {
        return None;
    }
    match physical_key {
        key::Physical::Code(key::Code::KeyE) => Some(Message::TogglePlaylistWindow),
        key::Physical::Code(key::Code::KeyG) => Some(Message::ToggleEqualizerPanel),
        _ => None,
    }
}

/// Alt+Up and Alt+Down move the selected browse row one place up or down, like
/// Winamp's playlist editor, and Shift+Alt+Up and Shift+Alt+Down take it all
/// the way to the list's first or last row. The logical arrow key is matched
/// wherever it sits; Alt must be held with Control and Logo released, while
/// Shift only widens the move; plain arrows stay volume.
fn move_row_shortcut(key: &Key, modifiers: Modifiers) -> Option<Message> {
    if !modifiers.alt() || modifiers.control() || modifiers.logo() {
        return None;
    }
    match (key, modifiers.shift()) {
        (Key::Named(key::Named::ArrowUp), false) => Some(Message::MoveSelectedRowUp),
        (Key::Named(key::Named::ArrowDown), false) => Some(Message::MoveSelectedRowDown),
        (Key::Named(key::Named::ArrowUp), true) => Some(Message::MoveSelectedRowToTop),
        (Key::Named(key::Named::ArrowDown), true) => Some(Message::MoveSelectedRowToBottom),
        // Shift+Alt+Left/Right stays unbound so a plain Shift+arrow keeps the
        // volume and seek arms unclaimed.
        _ => None,
    }
}

/// Winamp's numeric-keypad bindings, for keys pressed at `Location::Numpad`
/// with `NumLock` on: 4 previous, 5 play, 6 next, 7 seek five seconds back, 9
/// seek five seconds forward, 8 volume up, and 2 volume down, sending the same
/// messages as Z, X, B, and the arrows. Shift is allowed; Control, Alt, or Logo
/// yields `None`. Keypad 1 and 3 jump ten songs back or forward. Keypad 0 and
/// the operators stay unbound, and top-row
/// digits never reach this function's bindings (see [`seek_percent_shortcut`]).
/// With `NumLock` off the keypad
/// sends arrow keys, which `shortcut` already handles.
fn numpad_shortcut(key: &Key, location: Location, modifiers: Modifiers) -> Option<Message> {
    if location != Location::Numpad || modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }
    let Key::Character(character) = key else {
        return None;
    };
    match character.as_str() {
        "4" => Some(Message::PreviousTrack),
        "5" => Some(Message::Play),
        "6" => Some(Message::NextTrack),
        "7" => Some(Message::SeekBackward),
        "9" => Some(Message::SeekForward),
        "8" => Some(Message::VolumeUp),
        "2" => Some(Message::VolumeDown),
        "1" => Some(Message::JumpTracksBack),
        "3" => Some(Message::JumpTracksForward),
        _ => None,
    }
}

/// Winamp's top-row number keys: `1` through `9` seek to 10% through 90% of
/// the loaded preview's length, and `0` seeks to its end (100%). It matches
/// `Location::Standard` only, so a keypad digit keeps its transport binding,
/// and allows Shift like the letter bindings; Control, Alt, or Logo yields
/// `None`, which leaves Ctrl+Shift+1 to [`playlist_sort_shortcut`].
fn seek_percent_shortcut(key: &Key, location: Location, modifiers: Modifiers) -> Option<Message> {
    if location != Location::Standard || modifiers.control() || modifiers.alt() || modifiers.logo()
    {
        return None;
    }
    let Key::Character(character) = key else {
        return None;
    };
    match character.as_str() {
        "1" => Some(Message::SeekToPercent(10)),
        "2" => Some(Message::SeekToPercent(20)),
        "3" => Some(Message::SeekToPercent(30)),
        "4" => Some(Message::SeekToPercent(40)),
        "5" => Some(Message::SeekToPercent(50)),
        "6" => Some(Message::SeekToPercent(60)),
        "7" => Some(Message::SeekToPercent(70)),
        "8" => Some(Message::SeekToPercent(80)),
        "9" => Some(Message::SeekToPercent(90)),
        "0" => Some(Message::SeekToPercent(100)),
        _ => None,
    }
}

/// The classic Winamp main-window bindings: Z previous, X play, C pause, V
/// stop, B next, R repeat, S shuffle, A toggles always-on-top, T switches the
/// large readout between elapsed and remaining time, E shows or hides the
/// equalizer panel, L (or Shift+L) shows or hides the docked library panel
/// through the configurable `library-panel` action ahead of this classic table
/// (this project's binding, not Winamp's, while Ctrl+L remains the Play URL
/// panel), Enter opens the selected browse row, Backspace steps the
/// browse list back one level, Delete removes the showing songs list's
/// selected row (plain only: Shift+Delete is unbound, and Ctrl+Shift+Delete
/// clears the list instead, see the Control block), Home and End
/// snap it to its first and last rows, Page Up and Page Down scroll it one
/// page at a time, F5 refetches the library and returns to the Artists list,
/// Ctrl+F focuses the `Search library` box, the up/down arrows nudge the
/// volume, the left/right arrows seek five seconds back or forward, and the
/// system media keys (Play/Pause, Play, Pause, Stop, Next track, and Previous
/// track) drive the transport.
///
/// Apart from Ctrl+F, Ctrl+Z (play the first song), Ctrl+B (play the last
/// song), Ctrl+R (reverse the showing list), Ctrl+Shift+R (shuffle it),
/// Ctrl+Shift+Delete (clear the showing songs list), Ctrl+P (open and close the
/// Preferences panel), Ctrl+L (open and close the Play URL panel), Ctrl+S (open
/// and close the Save list panel), Ctrl+D (open and close the Bookmarks panel,
/// Nostalgia's own binding), Ctrl+J
/// (flip the Jump to time panel), Ctrl+W (toggle
/// window-shade mode), Ctrl+A and Ctrl+T (repeat the classic always-on-top and
/// elapsed/remaining toggles), Ctrl+V (arm Stop
/// after current), Ctrl+Up and Ctrl+Down (step the browse selection bar one row
/// up or down over the showing list, like the playlist editor's selection
/// keys), and Ctrl+F1 (open the About panel), a Control, Alt, or Logo chord is
/// left to the OS and window manager, so those modifiers yield `None`; Shift
/// is allowed, and the letter match ignores ASCII case, so Shift+S toggles
/// Shuffle exactly like S and Ctrl+Shift+F focuses the box too. Shift+Z and
/// Shift+B are the album steps' own exact defaults, checked by the keymap
/// before this tolerance applies, so they step to another album rather than
/// one track. Plain J opens the
/// transient Jump to File panel. Alt+F and Logo+F stay unbound because they are
/// chords for the window manager, not the player. Keypad digits are handled by
/// [`numpad_shortcut`] and top-row digits by [`seek_percent_shortcut`]
/// (Ctrl+Shift+1 is handled by [`playlist_sort_shortcut`]).
fn shortcut(key: &Key, modifiers: Modifiers) -> Option<Message> {
    // Ctrl+F focuses the search box; Alt or Logo held with the chord stays a
    // window-manager chord, so only plain Control (plus optional Shift)
    // reaches the box. The other Control chords this table claims — Ctrl+Up/Down
    // below, Ctrl+Shift+Delete and Ctrl+F1, and the letter chords in the match
    // after this — are handled by their own arms (Ctrl+Shift+1 is claimed
    // earlier by `playlist_sort_shortcut`).
    if modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
        && matches!(key, Key::Character(character) if character.eq_ignore_ascii_case("f"))
    {
        return Some(Message::FocusSearch);
    }

    // Ctrl+Z and Ctrl+B jump to the first and last song of the list Z and B step through, Ctrl+R
    // reverses the showing list, Ctrl+Shift+R shuffles it, Ctrl+Shift+Delete clears the
    // showing songs list, and Ctrl+W rolls the window up into shade mode and back,
    // Ctrl+J flips the Jump to time panel, Ctrl+A and Ctrl+T repeat the
    // classic always-on-top and elapsed/remaining toggles, Ctrl+V arms Stop after current, and
    // Ctrl+F1 opens the About panel, under the same no-Alt, no-Logo rule as Ctrl+F.
    if modifiers.control() && !modifiers.alt() && !modifiers.logo() {
        match key {
            Key::Character(character) if character.eq_ignore_ascii_case("z") => {
                return Some(Message::FirstTrack);
            }
            Key::Character(character) if character.eq_ignore_ascii_case("b") => {
                return Some(Message::LastTrack);
            }
            Key::Character(character)
                if character.eq_ignore_ascii_case("r") && !modifiers.shift() =>
            {
                return Some(Message::ReverseBrowse);
            }
            Key::Character(character) if character.eq_ignore_ascii_case("r") => {
                return Some(Message::RandomizeBrowse);
            }
            Key::Character(character) if character.eq_ignore_ascii_case("w") => {
                return Some(Message::ToggleWindowShade);
            }
            Key::Character(character)
                if character.eq_ignore_ascii_case("j") && !modifiers.shift() =>
            {
                return Some(Message::ToggleJumpTime);
            }
            Key::Character(character) if character.eq_ignore_ascii_case("a") => {
                return Some(Message::ToggleAlwaysOnTop);
            }
            Key::Character(character) if character.eq_ignore_ascii_case("t") => {
                return Some(Message::ToggleTimeDisplay);
            }
            Key::Character(character) if character.eq_ignore_ascii_case("v") => {
                return Some(Message::ToggleStopAfterCurrent);
            }
            // Ctrl+Shift+Delete clears the showing songs list (Winamp's
            // playlist editor's Remove all, beside plain Delete's Remove
            // selected), claiming the Delete chord the plain-key gate withholds.
            Key::Named(key::Named::Delete) if modifiers.shift() => {
                return Some(Message::RemoveAllBrowse);
            }
            // Ctrl+Up and Ctrl+Down step the browse selection bar over the
            // showing list, Winamp's playlist editor's selection keys, beside
            // the Alt+arrow row moves. Shift held with the chord maps the
            // same way: the arrows carry no shift behavior anywhere.
            Key::Named(key::Named::ArrowUp) => {
                return Some(Message::MoveBrowseSelectionUp);
            }
            Key::Named(key::Named::ArrowDown) => {
                return Some(Message::MoveBrowseSelectionDown);
            }
            Key::Named(key::Named::F1) => {
                return Some(Message::ToggleAbout);
            }
            _ => {}
        }
    }

    if modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }

    match key {
        Key::Character(character) if character.eq_ignore_ascii_case("j") => {
            Some(Message::ToggleJumpFile)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("z") => {
            Some(Message::PreviousTrack)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("x") => Some(Message::Play),
        Key::Character(character) if character.eq_ignore_ascii_case("c") => Some(Message::Pause),
        Key::Character(character) if character.eq_ignore_ascii_case("v") && modifiers.shift() => {
            Some(Message::FadeOutAndStop)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("v") => Some(Message::Stop),
        Key::Character(character) if character.eq_ignore_ascii_case("b") => {
            Some(Message::NextTrack)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("r") => {
            Some(Message::ToggleRepeat)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("s") => {
            Some(Message::ToggleShuffle)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("a") => {
            Some(Message::ToggleAlwaysOnTop)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("t") => {
            Some(Message::ToggleTimeDisplay)
        }
        Key::Character(character) if character.eq_ignore_ascii_case("e") => {
            Some(Message::ToggleEqualizerPanel)
        }
        Key::Named(key::Named::Enter) => Some(Message::OpenSelected),
        Key::Named(key::Named::Backspace) => Some(Message::Back),
        // Delete removes the showing songs list's selected row like Winamp's
        // playlist editor's Remove selected. Plain only: every other named-key
        // binding lets a Shift through with the no-chord gate, but a
        // Shift+Delete chord would read as an edit command, not a remove.
        Key::Named(key::Named::Delete) if !modifiers.shift() => Some(Message::RemoveSelectedBrowse),
        Key::Named(key::Named::Home) => Some(Message::ScrollBrowseToTop),
        Key::Named(key::Named::End) => Some(Message::ScrollBrowseToBottom),
        Key::Named(key::Named::PageDown) => Some(Message::ScrollBrowsePageDown),
        Key::Named(key::Named::PageUp) => Some(Message::ScrollBrowsePageUp),
        Key::Named(key::Named::F5) => Some(Message::ReloadLibrary),
        Key::Named(key::Named::ArrowUp) => Some(Message::VolumeUp),
        Key::Named(key::Named::ArrowDown) => Some(Message::VolumeDown),
        Key::Named(key::Named::ArrowLeft) => Some(Message::SeekBackward),
        Key::Named(key::Named::ArrowRight) => Some(Message::SeekForward),
        Key::Named(key::Named::MediaPlayPause) => Some(Message::PlayPause),
        Key::Named(key::Named::MediaPlay) => Some(Message::Play),
        Key::Named(key::Named::MediaPause) => Some(Message::Pause),
        Key::Named(key::Named::MediaStop) => Some(Message::Stop),
        Key::Named(key::Named::MediaTrackNext) => Some(Message::NextTrack),
        Key::Named(key::Named::MediaTrackPrevious) => Some(Message::PreviousTrack),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
