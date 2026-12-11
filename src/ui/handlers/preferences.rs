//! The OPTIONS menu's `Preferences...` row and its Preferences panel: the
//! fade-out length is the first saved setting with a surface of its own.
//!
//! The toggle mirrors the other panel openers (see [`super::play_url`]): it
//! closes every other transient panel, seeds the box from the saved value,
//! clears the note, and focuses the box; while shaded it first restores the
//! window. A submit accepts a whole number of seconds in the saved range and
//! closes the panel; anything else keeps it open with an inline note. Nothing
//! touches playback here, and a running fade keeps the step count it started
//! with.

use iced::Task;

use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS};
use crate::ui::views::{PREFERENCES_FADE_INPUT_ID, PREFERENCES_INVALID_NOTE};
use crate::ui::{Message, WinampPlayer};

use super::window::toggle_window_shade;

/// The OPTIONS menu's `Preferences...` row: flip the Preferences panel.
/// Opening closes every other transient panel, seeds the fade-length box from
/// the saved value, and focuses the box; while shaded it first restores the
/// window. Closing only clears the flag. The flag is layout-only and not
/// persisted.
pub(in crate::ui) fn toggle_preferences(player: &mut WinampPlayer) -> Task<Message> {
    if player.preferences_open {
        player.preferences_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.preferences_open = true;
    player.preferences_fade_text = player.fade_out_secs.to_string();
    player.preferences_note = None;
    let focus = Task::batch([
        iced::widget::operation::focus(PREFERENCES_FADE_INPUT_ID),
        iced::widget::operation::select_all(PREFERENCES_FADE_INPUT_ID),
    ]);
    if player.shaded {
        Task::batch([toggle_window_shade(player), focus])
    } else {
        focus
    }
}

/// A keystroke in the Preferences fade-length box: store the typed text and
/// clear the panel's inline note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_fade_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.preferences_fade_text = text;
    player.preferences_note = None;
    Task::none()
}

/// Enter in the Preferences fade-length box: trim the text and accept a whole
/// number of seconds in [`MIN_FADE_OUT_SECS`]..=[`MAX_FADE_OUT_SECS`], saving
/// it as the player's fade length and closing the panel; anything else keeps
/// the panel open with the inline note. The running fade, if any, keeps the
/// total it started with, so the new value only changes the next fade.
pub(in crate::ui) fn preferences_fade_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    match player.preferences_fade_text.trim().parse::<u8>() {
        Ok(seconds) if (MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&seconds) => {
            player.fade_out_secs = seconds;
            player.preferences_open = false;
            player.preferences_fade_text.clear();
            player.preferences_note = None;
        }
        _ => player.preferences_note = Some(PREFERENCES_INVALID_NOTE.to_string()),
    }
    Task::none()
}
