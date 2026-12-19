//! The classic Winamp keyboard bindings: mapping an iced key event to the
//! transport `Message` it triggers.
//!
//! The player's keys are a player concern, so the key-to-message table lives
//! here as pure functions, mirroring `views`, `transport`, and `loading`. They
//! know the `Message` type and iced's key event, not `WinampPlayer` or the
//! update loop, so the window's keyboard subscription routes events through
//! [`message_for_with`] (and its Jump to File and Options variants) for the
//! launch's saved keymap. The classic table lives in the `classic` submodule,
//! the saved-override resolution in `keymap`, and the unit tests in `tests`.

use iced::keyboard::{Event, Key, key};

use super::Message;
use crate::settings::keymap::Keymap;

mod classic;
mod keymap;

use classic::classic_message_for;
use keymap::{action_message, bound_action, suppresses_default};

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
/// (see `playlist_sort_shortcut` in `classic`), Alt+3 to flip the File info
/// panel (see `file_info_shortcut`), Alt+E and Alt+G to open or close the
/// playlist editor window and show or hide the equalizer panel (see
/// `panel_shortcut`), Alt+O to open and close the options menu (see
/// `options_shortcut`), and the system media keys
/// (Play/Pause, Play, Pause, Stop, Next track, and Previous track) to their
/// transport messages: Play, Pause, Stop, Next, and Previous match the
/// on-screen controls and classic letters, while Play/Pause is its own toggle.
/// Plain Left and Right seek five seconds, plain Up and Down nudge the volume,
/// and Shift+Left and Shift+Right nudge the stereo balance one slider step.
/// The window subscription's normal mode routes events through
/// [`message_for_with`], which consults this table for every action the user
/// did not rebind, so the classic key-to-message table lives here once. With
/// `NumLock` on, the keypad digits 4, 5, 6, 7, 9, 8, and 2 also drive the
/// transport and volume (see `numpad_shortcut`), the top-row digits 1–9 seek
/// to 10%–90% of the loaded preview and 0 seeks to its end (see
/// `seek_percent_shortcut`), and Alt+Up and Alt+Down move
/// the selected browse row one place while Shift+Alt+Up and Shift+Alt+Down take
/// it to the list's start or end (see `move_row_shortcut`).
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

/// The row-navigation capture the transient menus' mappers share: a named
/// Up, Down, or Enter press with Control, Alt, and Logo released maps to the
/// menu's own `up`, `down`, and `activate` messages — or, when `activate` is
/// `None`, Up and Down still map but Enter falls through to the saved keymap
/// like every other event; every other event keeps its normal binding under
/// the saved keymap through [`message_for_with`], so Escape and the rest stay
/// where they were.
fn row_navigation_with(
    keymap: &Keymap,
    event: Event,
    up: fn() -> Message,
    down: fn() -> Message,
    activate: Option<fn() -> Message>,
) -> Option<Message> {
    if let Event::KeyPressed {
        key: Key::Named(named),
        modifiers,
        ..
    } = &event
        && !modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
    {
        match (named, activate) {
            (key::Named::ArrowUp, _) => return Some(up()),
            (key::Named::ArrowDown, _) => return Some(down()),
            (key::Named::Enter, Some(activate)) => return Some(activate()),
            _ => {}
        }
    }
    message_for_with(keymap, event)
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
    row_navigation_with(
        keymap,
        event,
        || Message::OptionsSelectionUp,
        || Message::OptionsSelectionDown,
        Some(|| Message::OptionsActivate),
    )
}

/// Test-only shorthand for the Sort panel mapper over the classic table; the
/// subscription always passes the launch's adopted keymap to
/// [`message_for_sort_menu_with`].
#[cfg(test)]
pub(super) fn message_for_sort_menu(event: Event) -> Option<Message> {
    message_for_sort_menu_with(&Keymap::default(), event)
}

/// The Sort panel mapper with the launch's saved keyboard overrides applied
/// to every event the panel does not capture itself: Up and Down move the
/// panel's highlight and Enter activates the selected row, each without
/// Control, Alt, or Logo; every other event keeps its normal binding under
/// the saved keymap. Escape is not this mapper's: the dedicated Escape
/// listener keeps closing the panel through the shared transient-panel
/// closer, independent of the mode.
pub(super) fn message_for_sort_menu_with(keymap: &Keymap, event: Event) -> Option<Message> {
    row_navigation_with(
        keymap,
        event,
        || Message::SortMenuSelectionUp,
        || Message::SortMenuSelectionDown,
        Some(|| Message::SortMenuSelectionActivate),
    )
}

/// Test-only shorthand for the preset menu mapper over the classic table; the
/// subscription always passes the launch's adopted keymap to
/// [`message_for_eq_presets_with`].
#[cfg(test)]
pub(super) fn message_for_eq_presets(event: Event) -> Option<Message> {
    message_for_eq_presets_with(&Keymap::default(), event)
}

/// The equalizer preset menu mapper: with the launch's saved keyboard
/// overrides applied to every event the menu does not capture, Up and Down
/// move the menu's highlight and Enter activates the highlighted row, each
/// without Control, Alt, or Logo; every other event keeps its normal binding
/// under the saved keymap. Escape belongs to the dedicated transient-panel
/// listener, which closes the menu through the shared closer independent of
/// the mode, not to this mapper.
pub(super) fn message_for_eq_presets_with(keymap: &Keymap, event: Event) -> Option<Message> {
    row_navigation_with(
        keymap,
        event,
        || Message::EqPresetSelectionUp,
        || Message::EqPresetSelectionDown,
        Some(|| Message::EqPresetSelectionActivate),
    )
}

/// Test-only shorthand for the BOOKMARKS panel mapper over the classic table;
/// the subscription always passes the launch's adopted keymap to
/// [`message_for_bookmarks_with`].
#[cfg(test)]
pub(super) fn message_for_bookmarks(event: Event) -> Option<Message> {
    message_for_bookmarks_with(&Keymap::default(), event)
}

/// The BOOKMARKS panel mapper with the launch's saved keyboard overrides
/// applied to every event the panel does not capture itself: Up and Down move
/// the panel's highlight, Enter invokes the highlighted row, and Delete removes
/// it, each without Control, Alt, or Logo — so while the panel is open, plain
/// Delete acts on the highlighted bookmark instead of the showing songs list's
/// selected row. Every other event keeps its normal binding under the saved
/// keymap. Escape is not this mapper's: the dedicated Escape listener keeps
/// closing the panel through the shared transient-panel closer, independent of
/// the mode. The mapper is self-contained rather than built on
/// [`row_navigation_with`], which captures only Up, Down, and Enter and has no
/// Delete capture.
pub(super) fn message_for_bookmarks_with(keymap: &Keymap, event: Event) -> Option<Message> {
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
            key::Named::ArrowUp => return Some(Message::BookmarksSelectionUp),
            key::Named::ArrowDown => return Some(Message::BookmarksSelectionDown),
            key::Named::Enter => return Some(Message::BookmarksSelectionActivate),
            key::Named::Delete => return Some(Message::BookmarksSelectionDelete),
            _ => {}
        }
    }
    message_for_with(keymap, event)
}

/// Test-only shorthand for the BROWSE context menu mapper over the classic
/// table; the subscription always passes the launch's adopted keymap to
/// [`message_for_browse_context_with`].
#[cfg(test)]
pub(super) fn message_for_browse_context(event: Event) -> Option<Message> {
    message_for_browse_context_with(&Keymap::default(), event)
}

/// The BROWSE context menu mapper with the launch's saved keyboard overrides
/// applied to every event the menu does not capture itself: Up and Down move
/// the menu's highlight and Enter activates the selected row, each without
/// Control, Alt, or Logo; every other event keeps its normal binding under
/// the saved keymap. Escape is not this mapper's: the dedicated Escape
/// listener keeps closing the menu through the shared transient-panel
/// closer, independent of the mode.
pub(super) fn message_for_browse_context_with(keymap: &Keymap, event: Event) -> Option<Message> {
    row_navigation_with(
        keymap,
        event,
        || Message::BrowseContextSelectionUp,
        || Message::BrowseContextSelectionDown,
        Some(|| Message::BrowseContextSelectionActivate),
    )
}

/// Test-only shorthand for the `ADD TO LIST` panel mapper over the classic
/// table; the subscription always passes the launch's adopted keymap to
/// [`message_for_add_to_list_with`].
#[cfg(test)]
pub(super) fn message_for_add_to_list(event: Event) -> Option<Message> {
    message_for_add_to_list_with(&Keymap::default(), event)
}

/// The `ADD TO LIST` panel mapper with the launch's saved keyboard overrides
/// applied to every event the panel does not capture itself: Up and Down move
/// the pick list's highlight and fill the name box, each without Control, Alt,
/// or Logo. Enter is not this mapper's: it is the name box's submit path
/// (`chrome_text_input`'s submit to [`Message::AddToListSubmitted`]), so
/// capturing it would risk a double submit — it falls through to the saved
/// keymap like every other event. Escape is likewise not this mapper's: the
/// dedicated Escape listener keeps closing the panel through the shared
/// transient-panel closer, independent of the mode.
pub(super) fn message_for_add_to_list_with(keymap: &Keymap, event: Event) -> Option<Message> {
    row_navigation_with(
        keymap,
        event,
        || Message::AddToListSelectionUp,
        || Message::AddToListSelectionDown,
        None,
    )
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

#[cfg(test)]
mod tests;
