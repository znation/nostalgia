//! The `ADD TO LIST` panel, its Apple Music half, and the remote-control
//! append: open the panel on the showing song level's selected row, append the
//! captured id to the named stored list, close the panel, and add the same song
//! to a mirrored list's remote playlist. The remote `add-to-list` command's
//! [`add_selected_to_list`] appends to a named list without opening the panel.
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::*;

/// The selected row's song id on the showing song level, without falling back
/// to the playing track: `None` off `Songs`, `All Songs`, and
/// `Recently Played` or when no row is selected.
fn selected_song_id(player: &WinampPlayer) -> Option<String> {
    let songs = saveable_songs(player)?;
    songs
        .selected()
        .and_then(|index| songs.items.get(index))
        .map(|song| song.id.clone())
}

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
    player.close_transient_panels();
    player.add_to_list_open = true;
    player.add_to_list_song = Some(id);
    player.add_to_list_name.clear();
    player.add_to_list_note = None;
    Task::batch([
        iced::widget::operation::focus(ADD_TO_LIST_INPUT_ID),
        iced::widget::operation::select_all(ADD_TO_LIST_INPUT_ID),
    ])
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

/// Enter or the `ADD TO LIST` panel's `Save` button: with the panel open and a
/// captured song id, append that id to the saved list matching the trimmed
/// typed name. The shared [`naming::checked_name`] refusals keep the panel
/// open with their note, and a name no saved list carries shows
/// `No such playlist`. On success the target keeps its name and stored
/// position, its earlier ids keep their order, the new id is last (a duplicate
/// id adds another copy, as Winamp's playlist editor does), every other saved
/// list is untouched, and the panel closes with its state cleared. When the
/// player is signed in and the list has a recorded Apple Music id, the same
/// append also adds the one song to that remote playlist through
/// [`append_into`] and returns that task; a signed-out player or an unmirrored
/// list schedules no request. The shared persist sweep stores the changed
/// `user_playlist=` line, and the local append and panel close are never rolled
/// back by a failed request.
pub(in crate::ui) fn add_to_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.add_to_list_open {
        return Task::none();
    }
    let Some(song_id) = player.add_to_list_song.clone() else {
        return Task::none();
    };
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
    let task = append_song_at(player, index, song_id);
    let _ = close_add_to_list(player);
    task
}

/// The local append every saved-list append shares: push `song_id` onto the
/// saved list at `index`, refresh that list's showing Playlists sentinel row
/// count, and, when the player is signed in and the list has a recorded Apple
/// Music id, return the mirrored [`append_into`] request. The remote id is
/// keyed by the list's stored name, whose casing may differ from the name a
/// caller looked it up by. A signed-out player or an unmirrored list returns
/// no task.
fn append_song_at(player: &mut WinampPlayer, index: usize, song_id: String) -> Task<Message> {
    let stored_name = player.saved_playlists[index].name.clone();
    let remote_id = player.saved_playlist_remotes.get(&stored_name).cloned();
    player.saved_playlists[index].song_ids.push(song_id.clone());
    sync_saved_playlist_row_count(player, &stored_name);
    if player.apple_music_service.session().is_some()
        && let Some(playlist_id) = remote_id
    {
        append_into(
            &player.apple_music_service,
            stored_name,
            playlist_id,
            song_id,
        )
    } else {
        Task::none()
    }
}

/// A remote-control `add-to-list` command: append the showing song level's
/// selected row id to the saved list whose stored name matches `name`
/// ignoring ASCII case, through the same [`append_song_at`] core the `ADD TO
/// LIST` panel's `Save` uses, including its mirrored Apple Music append. The
/// panel and view are left untouched (the panel stays closed), and a missing
/// selection, a showing view other than `Songs`, `All Songs`, or `Recently
/// Played`, or an unknown name is a no-op with no list changed.
pub(in crate::ui) fn add_selected_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_id) = selected_song_id(player) else {
        return Task::none();
    };
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    append_song_at(player, index, song_id)
}

/// The `ADD TO LIST` panel's `Close` button and its backdrop: close the panel
/// and clear its captured song, typed name, and note, so a later open starts
/// empty.
pub(in crate::ui) fn close_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    player.add_to_list_open = false;
    player.add_to_list_song = None;
    player.add_to_list_name.clear();
    player.add_to_list_note = None;
    Task::none()
}

/// The mirrored append's Apple Music half as a task: add the one `song_id` to
/// the remote playlist `playlist_id` through
/// [`add_playlist_tracks`](crate::apple_music::AppleMusicService::add_playlist_tracks)
/// and map the outcome onto [`Message::SavedListAppendSynced`] carrying the
/// saved list's stored `name` and the appended id. The local list already
/// holds the song and the panel is closed before this runs, so neither is
/// rolled back by a failed request.
pub(in crate::ui) fn append_into(
    service: &crate::apple_music::AppleMusicService,
    name: String,
    playlist_id: String,
    song_id: String,
) -> Task<Message> {
    let request_song_id = song_id.clone();
    query_into(
        service,
        move |service| async move {
            service
                .add_playlist_tracks(&playlist_id, std::slice::from_ref(&request_song_id))
                .await
        },
        move |result| Message::SavedListAppendSynced {
            name,
            song_id,
            result,
        },
    )
}

/// The mirrored append settled: on `Err` log the failure through
/// [`append_failure_report`] and replace the list's Apple Music copy through
/// [`resync_saved_list_copy`]. The local append and panel close were committed
/// before the request ran, so a failed addition would otherwise leave the
/// remote copy permanently missing the song the local list already holds; the
/// resync creates one copy from the stored ids and removes the old one through
/// the same stale-reply guard a removal or reorder uses. A list deleted,
/// renamed, or emptied since the request, an unmirrored list, and a signed-out
/// player schedule nothing, and a success changes no state and schedules
/// nothing.
pub(in crate::ui) fn saved_list_append_synced(
    player: &mut WinampPlayer,
    name: &str,
    song_id: &str,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    match result {
        Ok(()) => Task::none(),
        Err(err) => {
            eprintln!("{}", append_failure_report(name, song_id, &err));
            resync_saved_list_copy(player, name)
        }
    }
}

/// Formats the mirrored-append failure report: names the appended song, the
/// saved list, and the underlying error, the append twin of
/// [`sync_failure_report`]. Pure, so the contract is testable without
/// capturing stderr.
pub(in crate::ui) fn append_failure_report(
    name: &str,
    song_id: &str,
    err: &AppleMusicError,
) -> String {
    format!("appending song {song_id:?} to saved playlist {name:?} failed: {err}")
}
