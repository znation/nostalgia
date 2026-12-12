//! The `ADD TO LIST` panel, its Apple Music half, and the remote-control
//! append: open the panel with the ids an append route captured — the showing
//! song level's selected row or whole list (`Add all to list`), a saved list's
//! stored ids (`Add list to list`), a fetched album's or artist's songs, a
//! group's songs, or the current track from the OPTIONS menu — append them to
//! the named stored list, close the panel, and add the same songs to a mirrored
//! list's remote playlist in one request. The remote `add-to-list` command's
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

/// The showing song level's ids in showing order when its list is loaded,
/// failed-free, and non-empty; `None` when the view draws no song list or its
/// list has nothing to append.
fn appendable_song_ids(player: &WinampPlayer) -> Option<Vec<String>> {
    let songs = saveable_songs(player)?;
    if !songs.has_loaded_rows() {
        return None;
    }
    Some(songs.items.iter().map(|song| song.id.clone()).collect())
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
/// It resolves the selected row through [`selected_saved_list`], so it is a
/// no-op off `Playlists`, on a library playlist row, with no selected row, or
/// for a saved list storing no ids. Opening closes every other transient panel,
/// captures the ids, clears the box and note, and focuses and selects the name
/// box exactly like the other openers; it opens no list, switches no view,
/// changes no selection or playback, and returns only the focus/select task:
/// no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_list_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some((index, _name)) = selected_saved_list(player) else {
        return Task::none();
    };
    let Some(song_ids) = player
        .saved_playlists
        .get(index)
        .map(|list| list.song_ids.clone())
        .filter(|ids| !ids.is_empty())
    else {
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

/// The selected group row's song ids in stored order, read from the group's
/// already-loaded rows through [`selected_group_ref`]. `None` off the three
/// group levels, with no selected row, on a stale epoch, or for a group with
/// no songs. Only the ids are copied: the group's songs stay in its list
/// instead of being deep-cloned just to read them.
fn selected_group_song_ids(player: &WinampPlayer) -> Option<Vec<String>> {
    let (group, _) = selected_group_ref(player)?;
    (!group.songs.is_empty()).then(|| group.songs.iter().map(|song| song.id.clone()).collect())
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

/// The saved-list append a panel submit shares: push `song_ids` onto the saved
/// list at `index` in order, keep the one-id path on [`append_song_at`], and
/// for several ids refresh the showing Playlists sentinel row count once and,
/// when the player is signed in and the list has a recorded Apple Music id,
/// return one [`append_songs_into`] request carrying every id. The remote id
/// is keyed by the list's stored name, whose casing may differ from the name a
/// caller looked it up by. No ids, a signed-out player, or an unmirrored list
/// schedules no request.
fn append_songs_at(
    player: &mut WinampPlayer,
    index: usize,
    song_ids: Vec<String>,
) -> Task<Message> {
    match song_ids.len() {
        0 => Task::none(),
        1 => append_song_at(player, index, song_ids[0].clone()),
        _ => {
            let stored_name = player.saved_playlists[index].name.clone();
            let remote_id = player.saved_playlist_remotes.get(&stored_name).cloned();
            player.saved_playlists[index]
                .song_ids
                .extend(song_ids.iter().cloned());
            sync_saved_playlist_row_count(player, &stored_name);
            if player.apple_music_service.session().is_none() {
                return Task::none();
            }
            let Some(playlist_id) = remote_id else {
                return Task::none();
            };
            append_songs_into(
                &player.apple_music_service,
                stored_name,
                playlist_id,
                song_ids,
            )
        }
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

/// A remote-control `add-current-to-list` command: append the current track
/// (`AppState::current_track`, whether it is playing, paused, or restored
/// stopped) to the saved list whose stored name matches `name` ignoring ASCII
/// case, through the same [`append_song_at`] core the OPTIONS menu's `Add to
/// list` row feeds and the `ADD TO LIST` panel's `Save` uses, including its
/// mirrored Apple Music append. It is a no-op with no current track, when the
/// current track is a synthetic `url:` stream, or with an unknown name; the
/// panel and view are left untouched (the panel stays closed), and it changes
/// no view, selection, showing rows, or playback.
pub(in crate::ui) fn add_current_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_id) = player.state.blocking_lock().current_track.clone() else {
        return Task::none();
    };
    if song_id.starts_with("url:") {
        return Task::none();
    }
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    append_song_at(player, index, song_id)
}

/// A remote-control `add-all-to-list` command: append every song id the
/// showing song level draws, in showing order, to the saved list whose stored
/// name matches `name` ignoring ASCII case, through the same
/// [`append_songs_at`] core the `ADD TO LIST` panel's bulk `Save` uses,
/// including its one mirrored Apple Music append. The panel and view are left
/// untouched (the panel stays closed), and a showing view other than `Songs`,
/// `All Songs`, or `Recently Played`, a loading, failed, or empty list, or an
/// unknown name is a no-op with no list changed.
pub(in crate::ui) fn add_all_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_ids) = appendable_song_ids(player) else {
        return Task::none();
    };
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    append_songs_at(player, index, song_ids)
}

/// A remote-control `add-list-to-list` command: append the selected saved
/// list's stored song ids, in stored order, to the saved list whose stored
/// name matches `name` ignoring ASCII case, through the same
/// [`append_songs_at`] core the `ADD TO LIST` panel's bulk `Save` uses,
/// including its one mirrored Apple Music append. The source is resolved by
/// [`selected_saved_list`] and cloned before the append, so a target named the
/// same as the source gains its ids after its existing ones. It is a no-op off
/// `Playlists`, on a library playlist row, with no selected row, for a source
/// list storing no ids, or for an unknown target name; no fetch is involved.
/// The panel and view are left untouched (the panel stays closed), and it
/// changes no view, selection, showing rows, or playback.
pub(in crate::ui) fn add_list_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some((index, _name)) = selected_saved_list(player) else {
        return Task::none();
    };
    let Some(song_ids) = player
        .saved_playlists
        .get(index)
        .map(|list| list.song_ids.clone())
        .filter(|ids| !ids.is_empty())
    else {
        return Task::none();
    };
    let Some(target) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    append_songs_at(player, target, song_ids)
}

/// A remote-control `add-group-to-list` command: append the selected genre,
/// year, or composer group's already-loaded song ids, in their stored order,
/// to the saved list whose stored name matches `name` ignoring ASCII case,
/// through the same [`append_songs_at`] core the `ADD TO LIST` panel's bulk
/// `Save` uses, including its one mirrored Apple Music append. The ids come
/// from [`selected_group_song_ids`], so it is a no-op off `Genres`, `Years`,
/// and `Composers`, with no selected row, on a stale epoch, or for a group
/// with no songs; an unknown name is also a no-op. The panel and view are
/// left untouched (the panel stays closed), and it changes no view, selection,
/// showing rows, or playback: no fetch is scheduled.
pub(in crate::ui) fn add_group_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_ids) = selected_group_song_ids(player) else {
        return Task::none();
    };
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    append_songs_at(player, index, song_ids)
}

/// A remote-control `add-album-to-list` command's append: push every id in
/// `song_ids`, in album order, onto the saved list whose stored name matches
/// `name` ignoring ASCII case, through the same [`append_songs_at`] core the
/// `ADD TO LIST` panel's bulk `Save` uses, including its one mirrored Apple
/// Music append. An empty id list or an unknown name changes no list and
/// schedules nothing; the panel and view are left untouched.
pub(in crate::ui) fn append_song_ids_to_saved_list(
    player: &mut WinampPlayer,
    name: &str,
    song_ids: Vec<String>,
) -> Task<Message> {
    if song_ids.is_empty() {
        return Task::none();
    }
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    append_songs_at(player, index, song_ids)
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
    session_query_into(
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

/// The mirrored bulk append's Apple Music half as a task: add every `song_ids`
/// entry to the remote playlist `playlist_id` through one
/// [`add_playlist_tracks`](crate::apple_music::AppleMusicService::add_playlist_tracks)
/// call and map the outcome onto [`Message::SavedListBulkAppendSynced`] carrying
/// the saved list's stored `name` and the appended count. The local list
/// already holds the songs and the panel is closed before this runs, so neither
/// is rolled back by a failed request.
pub(in crate::ui) fn append_songs_into(
    service: &crate::apple_music::AppleMusicService,
    name: String,
    playlist_id: String,
    song_ids: Vec<String>,
) -> Task<Message> {
    let appended = song_ids.len();
    session_query_into(
        service,
        move |service| async move { service.add_playlist_tracks(&playlist_id, &song_ids).await },
        move |result| Message::SavedListBulkAppendSynced {
            name,
            appended,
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

/// The mirrored bulk append settled: on `Err` log the failure through
/// [`bulk_append_failure_report`] and replace the list's Apple Music copy
/// through [`resync_saved_list_copy`] once, exactly as a failed one-id append
/// does. The local append and panel close were committed before the request
/// ran, so a failed addition would otherwise leave the remote copy permanently
/// missing the songs the local list already holds. A list deleted, renamed, or
/// emptied since the request, an unmirrored list, and a signed-out player
/// schedule nothing, and a success changes no state and schedules nothing.
pub(in crate::ui) fn saved_list_bulk_append_synced(
    player: &mut WinampPlayer,
    name: &str,
    appended: usize,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    match result {
        Ok(()) => Task::none(),
        Err(err) => {
            eprintln!("{}", bulk_append_failure_report(name, appended, &err));
            resync_saved_list_copy(player, name)
        }
    }
}

/// Formats the mirrored bulk-append failure report: names the saved list, the
/// number of appended songs, and the underlying error, the bulk twin of
/// [`append_failure_report`]. Pure, so the contract is testable without
/// capturing stderr.
pub(in crate::ui) fn bulk_append_failure_report(
    name: &str,
    appended: usize,
    err: &AppleMusicError,
) -> String {
    format!("appending {appended} songs to saved playlist {name:?} failed: {err}")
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
