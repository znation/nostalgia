//! The File info panel's note handling: the Edit note naming panel the
//! panel's `Edit note` button opens, its typed text, and the note write the
//! submit publishes. The panel's own toggle lives in `window`
//! ([`super::window::toggle_file_info`]); this module owns everything the
//! `Edit note` button starts.

use iced::Task;

use crate::ui::views;
use crate::ui::{Message, WinampPlayer};

/// The File info panel's `Edit note` button: flip the transient Edit note
/// naming panel over the File info panel. Opening needs the track
/// [`WinampPlayer::file_info_track_id`] resolves (the File info panel only
/// opens with one, so this can only fail after the panel's track vanished);
/// without one the flag stays as it was. Opening prefills the box with the
/// named track's saved note — an empty box when none is saved — and focuses
/// and selects it. Closing only clears the flag: the File info flag stays up,
/// so the panel lands back on File info. The flag is layout-only and not
/// persisted.
pub(in crate::ui) fn toggle_note_edit(player: &mut WinampPlayer) -> Task<Message> {
    if player.note_edit_open {
        player.note_edit_open = false;
        return Task::none();
    }
    let Some(id) = player.file_info_track_id() else {
        return Task::none();
    };
    player.note_edit_text = {
        let state = player.state.blocking_lock();
        state.notes.get(&id).cloned().unwrap_or_default()
    };
    player.note_edit_open = true;
    Task::batch([
        iced::widget::operation::focus(views::NOTE_EDIT_INPUT_ID),
        iced::widget::operation::select_all(views::NOTE_EDIT_INPUT_ID),
    ])
}

/// A keystroke in the Edit note box: store the typed text. The box carries no
/// inline note (the shared naming panel draws `note` only when a handler
/// stored one), so there is nothing to clear.
pub(in crate::ui) fn note_edit_changed(player: &mut WinampPlayer, text: String) -> Task<Message> {
    player.note_edit_text = text;
    Task::none()
}

/// Enter or `Save` in the Edit note box: with the panel open, resolve the
/// File info panel's track id, close the box (landing back on File info), and
/// dispatch [`Message::SaveNote`] with the typed text. A track the panel can
/// no longer resolve closes the box without writing; the user reopens it for
/// whatever File info names next.
pub(in crate::ui) fn note_edit_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.note_edit_open {
        return Task::none();
    }
    player.note_edit_open = false;
    let Some(id) = player.file_info_track_id() else {
        return Task::none();
    };
    let text = std::mem::take(&mut player.note_edit_text);
    crate::ui::update(player, Message::SaveNote { id, text })
}

/// The note write itself: store `text` as song `id`'s note, or remove the
/// song's note when the text is empty or blank (a cleared box submitted is
/// the deletion). The shared state lock is the only writer, and the persist
/// after `update` turns the map change into the file's `note-<id>=` row —
/// a note equal to the saved one writes nothing, like every other unchanged
/// message.
pub(in crate::ui) fn save_note(
    player: &mut WinampPlayer,
    id: String,
    text: String,
) -> Task<Message> {
    let note = text.trim().to_string();
    let mut state = player.state.blocking_lock();
    if note.is_empty() {
        state.notes.remove(&id);
    } else {
        state.notes.insert(id, note);
    }
    Task::none()
}
