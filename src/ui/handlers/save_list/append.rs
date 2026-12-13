//! The saved-list append core: the shared id-resolution helpers every append
//! route uses, the local append and its Apple Music mirror, and both failure
//! reports. The `ADD TO LIST` panel's own handlers live in [`panel`] and the
//! remote `add-*-to-list` commands in [`remote`].
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::*;
use crate::ui::handlers::browse::showing_song_list;

mod panel;
mod remote;

pub(in crate::ui) use self::panel::*;
pub(in crate::ui) use self::remote::*;

/// The selected row's song id on the showing song level, without falling back
/// to the playing track: `None` off `Songs`, `All Songs`, and
/// `Recently Played` or when no row is selected.
fn selected_song_id(player: &WinampPlayer) -> Option<String> {
    let songs = showing_song_list(player)?;
    songs.selected_item().map(|song| song.id.clone())
}

/// The showing song level's ids in showing order when its list is loaded,
/// failed-free, and non-empty; `None` when the view draws no song list or its
/// list has nothing to append.
fn appendable_song_ids(player: &WinampPlayer) -> Option<Vec<String>> {
    let songs = showing_song_list(player)?;
    if !songs.has_loaded_rows() {
        return None;
    }
    Some(song_ids(&songs.items))
}

/// The selected saved list's stored song ids in stored order, or `None` off
/// `Playlists`, on a library playlist row, with no selected row, or for a saved
/// list storing no ids. Only the ids are copied; the list stays in
/// `saved_playlists`.
fn selected_saved_list_song_ids(player: &WinampPlayer) -> Option<Vec<String>> {
    let (index, _name) = selected_saved_list(player)?;
    player
        .saved_playlists
        .get(index)
        .map(|list| list.song_ids.clone())
        .filter(|ids| !ids.is_empty())
}

/// The selected group row's song ids in stored order, read from the group's
/// already-loaded rows through [`selected_group_ref`]. `None` off the three
/// group levels, with no selected row, on a stale epoch, or for a group with
/// no songs. Only the ids are copied: the group's songs stay in its list
/// instead of being deep-cloned just to read them.
fn selected_group_song_ids(player: &WinampPlayer) -> Option<Vec<String>> {
    let (group, _) = selected_group_ref(player)?;
    (!group.songs.is_empty()).then(|| song_ids(&group.songs))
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

/// The target-resolution core every remote `add-*-to-list` command shares and
/// the remote album and artist append replies reuse: push `song_ids`, in their
/// given order, onto the saved list whose stored name matches `name` ignoring
/// ASCII case, through the same [`append_songs_at`] core the `ADD TO LIST`
/// panel's bulk `Save` uses, including its one mirrored Apple Music append. An
/// empty id list or an unknown name changes no list and schedules nothing; the
/// panel and view are left untouched.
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
