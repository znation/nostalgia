//! The `ADD TO LIST` panel's open, name-change, submit, and close handlers: the
//! browse context menu's `Add to list`, `Add all to list`, `Add list to list`,
//! and `Add genre/year/composer to list` rows, the OPTIONS menu's `Add to list`
//! row for the current track, and the panel's own keystroke, `Save`, `Close`,
//! and backdrop handlers.

use super::*;

/// The browse context menu's `Add to list` row: open the `ADD TO LIST` panel
/// for the showing song level's selected row. It is a no-op unless the showing
/// view is `Songs`, `All Songs`, or `Recently Played` and its selected row
/// yields a `Song::id` — never the playing track. Opening closes every other
/// transient panel, captures that id as the append target, clears the box and
/// note, and focuses and selects the name box. A right press cannot happen
/// while shaded, so the caller needs no window restore. Returns only the
/// focus/select task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(id) = selected_song_id(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, vec![id])
}

/// The OPTIONS menu's `Add to list` row: open the `ADD TO LIST` panel for the
/// current track (`AppState::current_track`, whether it is playing, paused, or
/// restored stopped), not the browse selection. It is a no-op with no saved
/// list, with no current track, or when the current track is a synthetic
/// `url:` stream; otherwise opening captures that one id exactly as the
/// context menu's row does, closing every other transient panel, clearing the
/// box and note, and focusing and selecting the name box.
pub(in crate::ui) fn open_current_track_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    if player.saved_playlists.is_empty() {
        return Task::none();
    }
    let Some(id) = player.state.blocking_lock().current_track.clone() else {
        return Task::none();
    };
    if id.starts_with("url:") {
        return Task::none();
    }
    open_add_to_list_for(player, vec![id])
}

/// The panel-opening core every `Add to list` route shares: close every other
/// transient panel, open `ADD TO LIST`, capture `song_ids`, clear the typed name
/// and note, and return the focus/select task for the empty name box.
fn open_add_to_list_for(player: &mut WinampPlayer, song_ids: Vec<String>) -> Task<Message> {
    player.close_transient_panels();
    player.add_to_list_open = true;
    player.add_to_list_songs = song_ids;
    player.add_to_list_name.clear();
    player.add_to_list_note = None;
    Task::batch([
        iced::widget::operation::focus(ADD_TO_LIST_INPUT_ID),
        iced::widget::operation::select_all(ADD_TO_LIST_INPUT_ID),
    ])
}

/// The browse context menu's `Add all to list` row: open the `ADD TO LIST`
/// panel carrying every song id the showing song level draws, in showing
/// order, so one named list receives the whole album or list. It is a no-op
/// unless the showing view is `Songs`, `All Songs`, or `Recently Played` and
/// its list is loaded, failed-free, and non-empty — a loading, failed, or
/// empty list has nothing to append. Opening closes every other transient
/// panel, captures the ids, clears the box and note, and focuses and selects
/// the name box exactly like the single-row opener. Returns only the
/// focus/select task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_all_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(song_ids) = appendable_song_ids(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, song_ids)
}

/// The browse context menu's `Add list to list` row: open the `ADD TO LIST`
/// panel carrying the selected saved list's stored song ids in stored order.
/// It resolves the selected row through [`selected_saved_list_song_ids`], so it
/// is a no-op off `Playlists`, on a library playlist row, with no selected row,
/// or for a saved list storing no ids. Opening closes every other transient
/// panel, captures the ids, clears the box and note, and focuses and selects the
/// name box exactly like the other openers; it opens no list, switches no view,
/// changes no selection or playback, and returns only the focus/select task:
/// no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_list_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(song_ids) = selected_saved_list_song_ids(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, song_ids)
}

/// The browse context menu's `Add genre to list`, `Add year to list`, or
/// `Add composer to list` row: open the `ADD TO LIST` panel carrying the
/// selected group's already-loaded songs in their stored order. It is a no-op
/// off `Genres`, `Years`, and `Composers`, with no selected row, on a stale
/// epoch, or when the group has no songs. Opening closes every other transient
/// panel, captures the ids, clears the box and note, and focuses and selects
/// the name box exactly like the other openers. Returns only the focus/select
/// task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_group_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(song_ids) = selected_group_song_ids(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, song_ids)
}

/// A keystroke in the `ADD TO LIST` box: store the typed name and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn add_to_list_name_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.add_to_list_name = text;
    player.add_to_list_note = None;
    Task::none()
}

/// Enter or the `ADD TO LIST` panel's `Save` button: with the panel open and at
/// least one captured song id, append those ids to the saved list matching the
/// trimmed typed name. The shared [`naming::checked_name`] refusals keep the
/// panel open with their note, and a name no saved list carries shows
/// `No such playlist`. On success the target keeps its name and stored
/// position, its earlier ids keep their order, the appended ids follow in the
/// order they were captured (a duplicate id adds another copy, as Winamp's
/// playlist editor does), every other saved list is untouched, and the panel
/// closes with its state cleared. When the player is signed in and the list
/// has a recorded Apple Music id, the same append also adds the songs to that
/// remote playlist — one request carrying every id for a bulk append, the
/// existing one-id request for a single row — and returns that task; a
/// signed-out player or an unmirrored list schedules no request. The shared
/// persist sweep stores the changed `user_playlist=` line, and the local append
/// and panel close are never rolled back by a failed request.
pub(in crate::ui) fn add_to_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.add_to_list_open {
        return Task::none();
    }
    if player.add_to_list_songs.is_empty() {
        return Task::none();
    }
    let song_ids = player.add_to_list_songs.clone();
    let Some(name) =
        naming::checked_name_or_note(&player.add_to_list_name, &mut player.add_to_list_note)
    else {
        return Task::none();
    };
    let name = name.to_string();
    let Some(index) = saved_playlist_index(player, &name) else {
        player.add_to_list_note = Some(SAVE_LIST_NO_SUCH_NOTE);
        return Task::none();
    };
    let task = append_songs_at(player, index, song_ids);
    let _ = close_add_to_list(player);
    task
}

/// The `ADD TO LIST` panel's `Close` button and its backdrop: close the panel
/// and clear its captured song ids, typed name, and note, so a later open
/// starts empty.
pub(in crate::ui) fn close_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    player.add_to_list_open = false;
    player.add_to_list_songs.clear();
    player.add_to_list_name.clear();
    player.add_to_list_note = None;
    Task::none()
}
