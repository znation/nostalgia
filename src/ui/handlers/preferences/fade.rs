//! The Preferences panel's fade-length row: the typed text and the submit that
//! validates a whole number of seconds in the saved range and closes the panel.
//! The panel's open/close script and the other rows live in the parent
//! [`super`].

use iced::Task;

use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS};
use crate::ui::views::PREFERENCES_INVALID_NOTE;
use crate::ui::{Message, WinampPlayer};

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
