//! The Preferences panel's title-format row: the typed text, the submit that
//! saves the trimmed format, and the panel-independent remote
//! `set-title-format` and `clear-title-format` commands. The panel's open/close
//! script and the other rows live in the parent [`super`].

use iced::Task;

use crate::ui::views::{PREFERENCES_TITLE_CONTROL_NOTE, PREFERENCES_TITLE_LINE_BREAK_NOTE};
use crate::ui::{Message, WinampPlayer};

/// A keystroke in the Preferences title-format box: store the typed text and
/// clear the panel's inline note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_title_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.preferences_title_text = text;
    player.preferences_note = None;
    Task::none()
}

/// Enter in the Preferences title-format box: the trimmed text becomes the
/// player's track-name format and the panel closes; an empty box clears the
/// format, restoring the built-in `<number><artist> - <title>` naming. A
/// trimmed format carrying a `\n` or `\r` keeps the panel open with
/// [`PREFERENCES_TITLE_LINE_BREAK_NOTE`] instead: the settings file stores the
/// format on one row, and letting the writer flatten the break would make the
/// saved format differ from the one this box accepted. Any other control
/// character keeps the panel open with [`PREFERENCES_TITLE_CONTROL_NOTE`],
/// since the settings codec and the remote commands refuse one too. No token
/// is validated, since `presentation::format_track_text` renders an unknown
/// token verbatim.
pub(in crate::ui) fn preferences_title_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let trimmed = player.preferences_title_text.trim();
    if trimmed.contains(['\n', '\r']) {
        player.preferences_note = Some(PREFERENCES_TITLE_LINE_BREAK_NOTE.to_string());
        return Task::none();
    }
    if trimmed.chars().any(char::is_control) {
        player.preferences_note = Some(PREFERENCES_TITLE_CONTROL_NOTE.to_string());
        return Task::none();
    }
    player.title_format = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    };
    player.preferences_open = false;
    player.preferences_title_text.clear();
    player.preferences_note = None;
    Task::none()
}

/// The remote `set-title-format` command: store the trimmed text as the
/// player's track-name format, or clear it when the trimmed text is empty,
/// exactly as the Preferences title box's Enter does. A trimmed format
/// carrying a control character changes nothing, matching the box's refusal
/// rather than letting the writer flatten a line break or save a character the
/// settings codec refuses. It never opens, closes, or edits the Preferences
/// panel or any other panel, leaves the panel's box text and note as they are,
/// and lets the shared persist sweep write the changed `title_format=` line.
pub(in crate::ui) fn set_title_format_remote(
    player: &mut WinampPlayer,
    text: &str,
) -> Task<Message> {
    let trimmed = text.trim();
    if trimmed.chars().any(char::is_control) {
        return Task::none();
    }
    player.title_format = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    };
    Task::none()
}

/// The remote `clear-title-format` command: drop the saved format, restoring
/// the built-in `<number><artist> - <title>` naming exactly as an empty
/// Preferences title box does. It never opens, closes, or edits the panel, and
/// the shared persist sweep drops the file's `title_format=` line.
pub(in crate::ui) fn clear_title_format_remote(player: &mut WinampPlayer) -> Task<Message> {
    player.title_format = None;
    Task::none()
}
