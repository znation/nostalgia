//! The classic Winamp key-to-message table, before the launch's saved keymap
//! overrides are considered: pure functions from an iced key event to the
//! `Message` it triggers. The parent module [`super::message_for_with`]
//! consults [`classic_message_for`] for every event the saved keymap does not
//! answer, and the `keymap` sibling module swallows the old default chords of
//! moved actions using it.

use iced::keyboard::{Event, Key, Location, Modifiers, key};

use super::Message;

/// Alt+O uses the physical letter position, without additional modifiers.
pub(super) fn options_shortcut(
    physical_key: &key::Physical,
    modifiers: Modifiers,
) -> Option<Message> {
    (matches!(physical_key, key::Physical::Code(key::Code::KeyO))
        && modifiers.alt()
        && !modifiers.control()
        && !modifiers.shift()
        && !modifiers.logo())
    .then_some(Message::ToggleOptions)
}

/// Alt+P uses the physical letter position, without additional modifiers, like
/// [`options_shortcut`]: it opens or closes the equalizer's preset menu. The
/// keymap's only other `p` binding is Ctrl+P (`preferences`), so the chord is
/// free.
pub(super) fn eq_preset_shortcut(
    physical_key: &key::Physical,
    modifiers: Modifiers,
) -> Option<Message> {
    (matches!(physical_key, key::Physical::Code(key::Code::KeyP))
        && modifiers.alt()
        && !modifiers.control()
        && !modifiers.shift()
        && !modifiers.logo())
    .then_some(Message::ToggleEqPresetMenu)
}

/// The classic Winamp table, before the saved overrides are considered.
pub(super) fn classic_message_for(event: Event) -> Option<Message> {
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
            .or_else(|| eq_preset_shortcut(&physical_key, modifiers))
            .or_else(|| move_row_shortcut(&key, modifiers))
            .or_else(|| numpad_shortcut(&key, location, modifiers))
            .or_else(|| seek_percent_shortcut(&key, location, modifiers))
            .or_else(|| shortcut(&key, modifiers)),
        Event::KeyReleased { .. } | Event::ModifiersChanged(_) => None,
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
pub(super) fn move_row_shortcut(key: &Key, modifiers: Modifiers) -> Option<Message> {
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
/// time readout between elapsed and remaining time, E shows or hides the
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
pub(super) fn shortcut(key: &Key, modifiers: Modifiers) -> Option<Message> {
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
