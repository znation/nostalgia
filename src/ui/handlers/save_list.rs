//! The `Save list` button's naming panel, the `ADD TO LIST` panel that appends
//! one selected song to a saved list, and the saved song lists' open path:
//! saving the showing song list's ids under a name — the shared `Songs` list
//! and the flat All Songs and Recently Played lists — renaming or deleting a
//! list from the Playlists view's context menu, deleting a list by name from
//! the panel, and resolving a saved list's ids back to songs when its
//! Playlists row opens.
//!
//! Saving mirrors the equalizer's Save preset panel (see [`super::save_preset`]),
//! because the two are the same naming-panel shape over different payloads:
//! the toggle closes every other transient panel, an empty or colon- or
//! line-break-bearing name is refused inline, and a same-name save replaces
//! in place.

use std::time::Duration;

use iced::Task;

use crate::apple_music::AppleMusicError;
use crate::library::{Playlist, Song};
use crate::music_error::AppleMusicErrorKind;
use crate::settings::SavedPlaylist;
use crate::timeout::with_timeout;
use crate::ui::browse::BrowseList;
use crate::ui::loading::{FETCH_TIMEOUT, RequestGeneration, fetch_timeout_report, query_into};
use crate::ui::naming;
use crate::ui::views::{
    ADD_TO_LIST_INPUT_ID, SAVE_LIST_INPUT_ID, SAVE_LIST_NO_SUCH_NOTE, SAVE_LIST_SYNC_AUTH_NOTE,
    SAVE_LIST_SYNC_FAILED_NOTE, SAVE_LIST_SYNC_SAVING_NOTE, SAVE_LIST_SYNC_SUCCESS_NOTE,
    SAVE_LIST_TAKEN_NAME_NOTE,
};
use crate::ui::{CurrentView, Message, SAVED_PLAYLIST_ROW_ID, SongsOrigin, WinampPlayer};

use super::browse::selection::show_group_songs;
use super::browse::{refresh_saved_playlist_rows, switch_view};
use super::{focus_input, restore_window_before};

fn saved_playlist_index(player: &WinampPlayer, name: &str) -> Option<usize> {
    player
        .saved_playlists
        .iter()
        .position(|saved| saved.name.eq_ignore_ascii_case(name))
}

/// Whether a Playlists row is the sentinel row standing for the saved list
/// named `name`: the shared sentinel id plus a case-insensitive name match, so
/// a Sort or reverse of the view cannot misidentify the row.
fn is_saved_list_row(row: &Playlist, name: &str) -> bool {
    row.id == SAVED_PLAYLIST_ROW_ID && row.name.eq_ignore_ascii_case(name)
}

/// Keep a cached Playlists sentinel row's song count current after an append or
/// a removal, without rebuilding the list: find the saved list by name ignoring
/// case and, when the loaded Playlists list holds a sentinel row with that name,
/// write the list's id count into it in place — the same row edit
/// [`rename_list_submitted`] makes for a name. The Playlists selection, list
/// epoch, and cached row order are untouched; a not-yet-loaded list holds no
/// sentinel row and is left to its next fetch, which counts the list itself.
fn sync_saved_playlist_row_count(player: &mut WinampPlayer, name: &str) {
    let Some(index) = saved_playlist_index(player, name) else {
        return;
    };
    let count = player.saved_playlists[index].song_ids.len();
    if let Some(row) = player
        .playlists
        .items
        .iter_mut()
        .find(|row| is_saved_list_row(row, name))
    {
        row.song_count = Some(count);
    }
}

/// The Playlists context menu's selected row when it names a saved list:
/// returns the saved list's index and the row's name. A no-op view, no
/// selection, a row that is not a saved list's sentinel, or a stale sentinel
/// whose saved list is gone all yield `None`.
pub(in crate::ui) fn selected_saved_list(player: &WinampPlayer) -> Option<(usize, String)> {
    if player.current_view != CurrentView::Playlists {
        return None;
    }
    let index = player.playlists.selected()?;
    let row = player.playlists.items.get(index)?;
    if row.id != SAVED_PLAYLIST_ROW_ID {
        return None;
    }
    let saved_index = saved_playlist_index(player, &row.name)?;
    Some((saved_index, row.name.clone()))
}

/// Cancels the pending saved-list resolution for the saved list named `name`
/// when the shared songs buffer still holds that resolution: bumps the songs
/// request generation, empties the hidden buffer, and forgets the pending
/// record, so a reply that lands later is dropped instead of switching back
/// to Songs and showing a list that is being — or already — removed. A
/// pending resolution for another saved list, a loaded or failed list, and a
/// list that is not resolving are left alone.
fn cancel_pending_resolution(player: &mut WinampPlayer, name: &str) {
    let resolving = player.songs.loading
        && matches!(player.songs_origin, SongsOrigin::UserPlaylist(_))
        && player
            .resolving_saved_list
            .as_ref()
            .is_some_and(|(pending, issued)| pending == name && player.songs.is_current(*issued));
    if resolving {
        player.songs.begin_fetch();
        player.songs.store(Vec::new());
        player.resolving_saved_list = None;
    }
}

/// The shared open path of the panel's Save and Rename modes: close every
/// other transient panel, open this one with `name` in the box and no note,
/// start a fresh sync session so a reply to an earlier open is stale, and
/// focus and select the box in a restored window.
fn open_naming_panel(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    player.close_transient_panels();
    player.save_list_open = true;
    player.save_list_name.clear();
    player.save_list_name.push_str(name);
    player.save_list_note = None;
    // A fresh panel session: a reply to a save issued before this open is stale.
    player.save_list_sync_epoch += 1;
    restore_window_before(player, focus_input(SAVE_LIST_INPUT_ID))
}

/// The browse button row's `Save list` button: flip the naming panel that
/// saves the showing song list. The shared `Songs` list and the flat All
/// Songs and Recently Played lists are saveable; on any other view, or with
/// the showing list empty, loading, or failed, the press is a no-op like
/// Sort's no-ops — there is no list to save. Opening closes every other transient
/// panel, starts with an empty box, and focuses and selects the name box;
/// while shaded it first restores the window. Closing only clears the flag.
/// The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_save_list(player: &mut WinampPlayer) -> Task<Message> {
    if player.save_list_open {
        player.save_list_open = false;
        player.rename_list_target = None;
        return Task::none();
    }
    if !can_save_showing_list(player) {
        return Task::none();
    }
    open_naming_panel(player, "")
}

/// The song list the showing view saves, if any: the shared `Songs` buffer
/// under `CurrentView::Songs`, the flat whole-library list under
/// `CurrentView::AllSongs`, and the flat recently-played list under
/// `CurrentView::RecentlyPlayed`. Every other browse level is `None` — the
/// button saves what song rows show, and only these three views draw songs.
pub(in crate::ui) fn saveable_songs(player: &WinampPlayer) -> Option<&BrowseList<Song>> {
    match player.current_view {
        CurrentView::Songs => Some(&player.songs),
        CurrentView::AllSongs => Some(&player.all_songs),
        CurrentView::RecentlyPlayed => Some(&player.recently_played),
        _ => None,
    }
}

/// Whether the showing song list is loaded, failed-free, and non-empty: the
/// three saveable views are in, and every parent level and any loading,
/// failed, or empty song list is out.
fn can_save_showing_list(player: &WinampPlayer) -> bool {
    saveable_songs(player)
        .is_some_and(|songs| !songs.loading && songs.error.is_none() && !songs.items.is_empty())
}

/// A keystroke in the Save list box: store the typed name and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn save_list_name_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.save_list_name = text;
    player.save_list_note = None;
    Task::none()
}

/// Enter or the panel's `Save` button: with the panel open, save the showing
/// song list — its song ids in showing order — under the trimmed typed name;
/// an empty name keeps the panel open with the
/// `Type a name` note, a name containing `:` shows `Use it without a
/// colon` (the settings line's separator), and a name carrying a line
/// break (a multi-line paste can put one in the box; typing cannot) shows
/// `Use one line`, mirroring [`super::save_preset`]'s save-preset
/// refusals. On success an existing save of the
/// same name (case-insensitive) is replaced in place — its ids update and
/// its stored name as first saved stays — otherwise the list pushes onto the
/// end of the saved lists. The showing list is untouched, exactly as
/// Winamp's save clears nothing in the playlist editor. The persist runs
/// through the shared [`WinampPlayer::persist_settings_if_changed`] sweep
/// after the message, so the saved file carries the new `user_playlist=`
/// line with no dedicated write here.
///
/// A signed-out player has no library to write to, so the save ends here:
/// the panel closes with no note, as it always has, and no request is
/// issued. A signed-in player also offers the list to the user's Apple
/// Music library (see [`sync_into`]): the local save has already committed,
/// so the panel stays open while the create request runs and its note line
/// reports the outcome — the saved list stays local either way.
pub(in crate::ui) fn save_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_list_open {
        return Task::none();
    }
    let Some(name) =
        naming::checked_name_or_note(&player.save_list_name, &mut player.save_list_note)
    else {
        return Task::none();
    };
    let Some(songs) = saveable_songs(player) else {
        return Task::none();
    };
    let song_ids: Vec<String> = songs.items.iter().map(|song| song.id.clone()).collect();
    if let Some(index) = saved_playlist_index(player, name) {
        player.saved_playlists[index].song_ids = song_ids.clone();
    } else {
        player.saved_playlists.push(SavedPlaylist {
            name: name.to_string(),
            song_ids: song_ids.clone(),
        });
    }
    let service = player.apple_music_service.clone();
    if service.session().is_none() {
        player.save_list_open = false;
        player.save_list_note = None;
        // The Playlists view may be a cached parent list the user returns to
        // with Back, which does not refetch; update its sentinel rows now so
        // the save is visible there without a reload.
        refresh_saved_playlist_rows(player);
        return Task::none();
    }
    player.save_list_note = Some(SAVE_LIST_SYNC_SAVING_NOTE);
    // This save's reply is the panel's current one; an older in-flight save's
    // reply must not replace its note.
    player.save_list_sync_epoch += 1;
    let task = sync_into(
        &service,
        player.save_list_sync_epoch,
        name.to_string(),
        song_ids,
    );
    // The Playlists view may be a cached parent list the user returns to with
    // Back, which does not refetch; update its sentinel rows now so the save
    // is visible there without a reload.
    refresh_saved_playlist_rows(player);
    task
}

/// The signed-in save's Apple Music half as a task: create a playlist named
/// `name` holding `song_ids` through
/// [`AppleMusicService::create_playlist`](crate::apple_music::AppleMusicService::create_playlist)
/// and map the outcome onto [`Message::SaveListSynced`] carrying `epoch`.
/// The handler only updates the panel's note line, and only while `epoch` is
/// still the current session id: a reply from a save issued before the panel
/// was closed and reopened, or before a newer save, changes nothing. No extra
/// timeout bounds it (the transport's own request bound already limits it, as
/// with the no-timeout transport actions).
pub(in crate::ui) fn sync_into(
    service: &crate::apple_music::AppleMusicService,
    epoch: u64,
    name: String,
    song_ids: Vec<String>,
) -> Task<Message> {
    let request_name = name.clone();
    query_into(
        service,
        move |service| async move { service.create_playlist(&request_name, &song_ids).await },
        move |result| Message::SaveListSynced {
            epoch,
            name,
            result,
        },
    )
}

/// The panel's Apple Music sync settled: put the outcome on the note line when
/// `epoch` is still the panel's current sync session. Success names the
/// created playlist's destination; a failure is logged
/// verbatim — named after the list it was about — even when its session is
/// gone, and shows a kind-specific note —
/// the `Auth` kind points at signing in again, because a developer token
/// without the write scope answers 401 and the failure is reported, not
/// retried — while the local save stands either way. A reply from an older
/// save, or from a panel that was closed and reopened, leaves the note line
/// alone and schedules no cleanup. The panel stays open
/// whether it was still open or not: a note set while the panel is closed
/// is cleared by the next open, and the user closes, saves again, or
/// deletes from here.
///
/// The created playlist's id replaces the saved list's stored one. When the
/// list already had a different remote id, that old playlist is removed
/// through [`AppleMusicService::delete_playlist`](crate::apple_music::AppleMusicService::delete_playlist)
/// after the create succeeded, so re-saving updates the list's single Apple
/// Music copy instead of stacking another. A first save, a failed create, or a
/// stale reply schedules no delete.
pub(in crate::ui) fn save_list_synced(
    player: &mut WinampPlayer,
    epoch: u64,
    name: &str,
    result: Result<String, AppleMusicError>,
) -> Task<Message> {
    // A failed create request is worth logging even when its panel session is
    // gone; only the live session's note line changes.
    let note = match &result {
        Ok(_) => Some(SAVE_LIST_SYNC_SUCCESS_NOTE),
        Err(err) => {
            eprintln!("{}", sync_failure_report(name, err));
            Some(match err.kind() {
                AppleMusicErrorKind::Auth => SAVE_LIST_SYNC_AUTH_NOTE,
                _ => SAVE_LIST_SYNC_FAILED_NOTE,
            })
        }
    };
    let mut replacement = None;
    if epoch == player.save_list_sync_epoch {
        player.save_list_note = note;
        // The created playlist is recorded against the saved list as it is
        // stored, which may differ in casing from the typed name. A list
        // deleted or renamed away before this reply landed finds no entry, so
        // no remote id is stored for a list that is gone; a failed create
        // leaves any earlier id in place. The value the insert displaces is
        // the old remote copy to remove once the new one exists.
        if let Ok(id) = &result
            && let Some(index) = saved_playlist_index(player, name)
        {
            let stored = player.saved_playlists[index].name.clone();
            let old = player
                .saved_playlist_remotes
                .insert(stored.clone(), id.clone());
            if let Some(old) = old
                && old != *id
            {
                replacement = Some((stored, old));
            }
        }
    }
    match replacement {
        Some((name, old_id)) => {
            let delete_id = old_id.clone();
            query_into(
                &player.apple_music_service,
                move |service| async move { service.delete_playlist(&delete_id).await },
                move |result| Message::SaveListOldCopyRemoved {
                    name,
                    old_id,
                    result,
                },
            )
        }
        None => Task::none(),
    }
}

/// The remove half of a replacement save settled: a failure is logged
/// verbatim — naming the saved list and the old playlist id — while the new
/// copy stays recorded and the panel note stays `Saved to Apple Music`.
/// Success needs only the log line's absence. A removal was already scheduled
/// only for the current save, so this changes no player state and schedules
/// nothing.
pub(in crate::ui) fn save_list_old_copy_removed(
    name: &str,
    old_id: &str,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    if let Err(err) = result {
        eprintln!("{}", remote_copy_removal_report(name, old_id, &err));
    }
    Task::none()
}

/// Formats the replaced-copy removal report: names the saved list, the old
/// playlist id, and the underlying error, the cleanup twin of
/// [`sync_failure_report`]. Pure, so the contract is testable without
/// capturing stderr.
pub(in crate::ui) fn remote_copy_removal_report(
    name: &str,
    old_id: &str,
    err: &AppleMusicError,
) -> String {
    format!(
        "removing the replaced Apple Music copy {old_id:?} of saved playlist {name:?} failed: {err}"
    )
}

/// Formats the sync failure report: names the list the create request was
/// about and includes the underlying error, the write twin of the fetch and
/// transport failure reports. Pure, so the contract is testable without
/// capturing stderr.
pub(in crate::ui) fn sync_failure_report(name: &str, err: &AppleMusicError) -> String {
    format!("saving playlist {name:?} to Apple Music failed: {err}")
}

/// The mirrored append's Apple Music half as a task: add the one `song_id` to
/// the remote playlist `playlist_id` through
/// [`AppleMusicService::add_playlist_tracks`](crate::apple_music::AppleMusicService::add_playlist_tracks)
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
/// [`append_failure_report`]; on either outcome change no player state and
/// schedule nothing. The local append and the recorded remote id stand, and a
/// success needs only the log line's absence.
pub(in crate::ui) fn saved_list_append_synced(
    name: &str,
    song_id: &str,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    if let Err(err) = result {
        eprintln!("{}", append_failure_report(name, song_id, &err));
    }
    Task::none()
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

/// The mirrored rename's Apple Music half as a task: rename the remote
/// playlist `playlist_id` to `new_name` through
/// [`AppleMusicService::rename_playlist`](crate::apple_music::AppleMusicService::rename_playlist)
/// and map the outcome onto [`Message::SavedListRenamed`] carrying the saved
/// list's stored new `name`. The local rename, the moved remote id, and the
/// closed panel are committed before this runs, so none is rolled back by a
/// failed request.
pub(in crate::ui) fn rename_remote(
    service: &crate::apple_music::AppleMusicService,
    name: String,
    playlist_id: String,
    new_name: String,
) -> Task<Message> {
    let remote_id = playlist_id.clone();
    query_into(
        service,
        move |service| async move { service.rename_playlist(&playlist_id, &new_name).await },
        move |result| Message::SavedListRenamed {
            name,
            playlist_id: remote_id,
            result,
        },
    )
}

/// The mirrored rename settled: on `Err` log the failure through
/// [`rename_failure_report`] and schedule nothing. The local rename, the moved
/// remote id, and the closed panel stand, and a failed request is not retried.
///
/// Two renames of one list can be in flight together (the second starts after
/// the first local rename), and their completions can arrive in either order.
/// A success for `name` whose list now carries a newer local name therefore
/// schedules one more rename to that current name: without it the slower
/// older request could land last and leave Apple Music under the old name
/// while the local list shows the new one. The follow-up is reconciliation of
/// an out-of-order success, not a retry: a failed request still schedules
/// nothing, and a list renamed again while the follow-up runs converges the
/// same way on its next settlement.
pub(in crate::ui) fn saved_list_renamed(
    player: &WinampPlayer,
    name: &str,
    playlist_id: &str,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    match result {
        Err(err) => {
            eprintln!("{}", rename_failure_report(name, &err));
            Task::none()
        }
        Ok(()) => {
            let Some(current) = player
                .saved_playlist_remotes
                .iter()
                .find_map(|(current, id)| (id == playlist_id).then(|| current.clone()))
            else {
                return Task::none();
            };
            if current == name || player.apple_music_service.session().is_none() {
                return Task::none();
            }
            rename_remote(
                &player.apple_music_service,
                current.clone(),
                playlist_id.to_string(),
                current,
            )
        }
    }
}

/// Formats the mirrored-rename failure report: names the saved list and the
/// underlying error, the rename twin of [`sync_failure_report`]. Pure, so the
/// contract is testable without capturing stderr.
pub(in crate::ui) fn rename_failure_report(name: &str, err: &AppleMusicError) -> String {
    format!("renaming the Apple Music copy of saved playlist {name:?} failed: {err}")
}

/// The panel's `Delete` button: with the panel open, remove the saved song
/// list matching the trimmed typed name and close the panel, mirroring
/// [`save_list_submitted`]'s refusals and the Save preset panel's delete
/// ([`super::save_preset::delete_preset_submitted`]): an empty trimmed
/// name keeps the panel open with `Type a name`, a name containing `:`
/// shows `Use it without a colon` (the settings line's separator), and a
/// name carrying a line break (a multi-line paste can put one in the box)
/// shows `Use one line`, each with
/// no removal; a name case-insensitively matching a saved list removes
/// exactly that entry in stored order from
/// [`WinampPlayer::saved_playlists`], keeping every other list's position;
/// a name matching no saved list shows `No such playlist` and keeps the
/// panel open. When the deleted list's ids are still resolving into the
/// hidden shared songs buffer, that resolution is cancelled like the
/// Playlists row's `Delete list` cancels it, so its late reply cannot switch
/// back to Songs and show the deleted list; deleting a list whose songs are
/// already showing touches only the saved list — the showing rows, the
/// playing track, and the transport are untouched, like a removed preset's
/// applied curve. No dedicated write: the shared persist sweep stores the
/// shortened `user_playlist=` lines.
pub(in crate::ui) fn delete_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_list_open {
        return Task::none();
    }
    // A line break can never match a saved list — the writer flattens line
    // breaks to spaces — but the shared refusal keeps the save flow's
    // `Use one line` note instead of misleadingly reading `No such playlist`.
    let Some(name) =
        naming::checked_name_or_note(&player.save_list_name, &mut player.save_list_note)
    else {
        return Task::none();
    };
    if let Some(index) = saved_playlist_index(player, name) {
        let stored_name = player.saved_playlists[index].name.clone();
        cancel_pending_resolution(player, &stored_name);
        let removed = player.saved_playlists.remove(index);
        player.saved_playlist_remotes.remove(&removed.name);
        player.save_list_open = false;
        player.save_list_note = None;
    } else {
        player.save_list_note = Some(SAVE_LIST_NO_SUCH_NOTE);
    }
    Task::none()
}

/// The Playlists context menu's `Rename list` row: open the naming panel in
/// rename mode for the saved song list the selected sentinel row names. A
/// no-op unless the Playlists view is showing, a row is selected, that row is
/// a saved list's sentinel, and a saved list still carries the row's name (a
/// stale row changes nothing). Opening closes every other transient panel and
/// seeds the box with the row's exact stored name, selected so typing replaces
/// it, and records that name as the panel's rename target. Like the Save list
/// button, a shaded window is restored first. Returns only the focus/select
/// task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn rename_list_selected(player: &mut WinampPlayer) -> Task<Message> {
    let Some((_, row_name)) = selected_saved_list(player) else {
        return Task::none();
    };
    let task = open_naming_panel(player, &row_name);
    player.rename_list_target = Some(row_name);
    task
}

/// Rename mode's Enter or the panel's `Save` button: with the panel open on a
/// rename target, rename that saved song list in place to the trimmed typed
/// name. The refusals mirror [`save_list_submitted`]: an empty name shows
/// `Type a name`, a name containing `:` shows `Use it without a colon`, and a
/// name carrying a line break shows `Use one line`, each keeping the panel
/// open and changing nothing. A target whose list has disappeared closes the
/// panel and changes nothing. A new name case-insensitively matching a
/// *different* saved list shows `A list has that name` and changes nothing;
/// renaming to the target's own name in a new casing is accepted. On success
/// the entry keeps its song ids and stored position, the showing Playlists
/// sentinel row is renamed with it (library rows are left alone), and the
/// panel closes with the target cleared. A pending resolution of the renamed
/// list's ids is re-recorded under the new name, so deleting the list after the
/// rename still cancels that reply. When the player is signed in, the new name
/// differs from the target's stored name, and the list has a recorded Apple
/// Music id, the same rename also renames that remote playlist through
/// [`rename_remote`]; the local rename, the moved remote id, and the closed
/// panel are committed first and are never rolled back by a failed request.
/// A signed-out player, an unmirrored list, and an unchanged name schedule no
/// request. The shared persist sweep stores the renamed `saved_playlists`, and
/// no fetch is scheduled.
pub(in crate::ui) fn rename_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_list_open {
        return Task::none();
    }
    let Some(target) = player.rename_list_target.clone() else {
        return Task::none();
    };
    let Some(name) =
        naming::checked_name_or_note(&player.save_list_name, &mut player.save_list_note)
    else {
        return Task::none();
    };
    let name = name.to_string();
    let Some(target_index) = saved_playlist_index(player, &target) else {
        player.save_list_open = false;
        player.save_list_note = None;
        player.rename_list_target = None;
        return Task::none();
    };
    if saved_playlist_index(player, &name).is_some_and(|index| index != target_index) {
        player.save_list_note = Some(SAVE_LIST_TAKEN_NAME_NOTE);
        return Task::none();
    }
    // Capture the stored name before the entry takes the typed name: the
    // remote id is keyed by that name, and only a name that actually changes
    // is worth a remote rename.
    let stored_name = player.saved_playlists[target_index].name.clone();
    let remote_id = player.saved_playlist_remotes.get(&stored_name).cloned();
    player.saved_playlists[target_index].name = name.clone();
    // The list's remote Apple Music id follows it to the new name, so the
    // `user_playlist_remote=` line keeps naming a list that exists.
    if let Some(remote) = player.saved_playlist_remotes.remove(&target) {
        player.saved_playlist_remotes.insert(name.clone(), remote);
    }
    // The pending resolution, if any, is recorded under the list's name so
    // deleting the list can invalidate exactly that reply. Keep it named after
    // the list it resolves, or a delete after this rename would miss it and
    // the late reply would reopen the deleted list.
    if let Some((resolving, _)) = player.resolving_saved_list.as_mut()
        && resolving == &target
    {
        *resolving = name.clone();
    }
    if let Some(row) = player
        .playlists
        .items
        .iter_mut()
        .find(|row| is_saved_list_row(row, &target))
    {
        row.name = name.clone();
    }
    player.save_list_open = false;
    player.save_list_note = None;
    player.rename_list_target = None;
    if name != stored_name
        && player.apple_music_service.session().is_some()
        && let Some(playlist_id) = remote_id
    {
        rename_remote(&player.apple_music_service, name.clone(), playlist_id, name)
    } else {
        Task::none()
    }
}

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
/// list is untouched, and the panel closes with its state cleared. Returns no
/// task: the shared persist sweep stores the changed `user_playlist=` line.
/// When the player is signed in and the list has a recorded Apple Music id,
/// the same append also adds the one song to that remote playlist through
/// [`append_into`]; a signed-out player or an unmirrored list schedules no
/// request, and the local append and panel close are never rolled back by a
/// failed request.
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
    // The remote id is keyed by the list's stored name, whose casing may differ
    // from the typed name.
    let stored_name = player.saved_playlists[index].name.clone();
    let remote_id = player.saved_playlist_remotes.get(&stored_name).cloned();
    player.saved_playlists[index].song_ids.push(song_id.clone());
    sync_saved_playlist_row_count(player, &stored_name);
    let _ = close_add_to_list(player);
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

/// The Playlists context menu's `Delete list` row: remove the saved song list
/// the selected sentinel row names, and that row. A no-op unless the Playlists
/// view is showing, a row is selected, that row is a saved list's sentinel,
/// and a saved list still carries the row's name (a stale row changes
/// nothing). The entry leaves `saved_playlists` and the showing list drops its
/// row — cached title and label and the selection with it, keeping a sorted
/// view's permutation consistent — in place. When the deleted list's ids are
/// still resolving into the hidden shared songs buffer, that resolution is
/// invalidated and the buffer left empty, so its late reply cannot switch back
/// to Songs and show the list whose row is gone; another saved list's pending
/// resolution is left alone. Returns no task: no fetch, no Apple Music
/// request, and no panel open. The shared persist sweep stores the shortened
/// `user_playlist=` lines afterwards, exactly as
/// [`delete_list_submitted`] does. The showing songs, playback, and every
/// other saved list are untouched.
pub(in crate::ui) fn delete_selected_saved_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some((saved_index, row_name)) = selected_saved_list(player) else {
        return Task::none();
    };
    // A resolution for this row may still be in flight after the user backed
    // out to Playlists. Its reply belongs to a saved list that is about to be
    // gone, so cancel it and leave the hidden songs buffer empty; applying it
    // would switch back to Songs and show the deleted list. The saved-list
    // name and generation checks keep a superseded or other list's resolution
    // untouched.
    cancel_pending_resolution(player, &row_name);
    let removed = player.saved_playlists.remove(saved_index);
    player.saved_playlist_remotes.remove(&removed.name);
    player.playlists.remove_selected_row();
    Task::none()
}

/// The Playlists context menu's `Move list up` and `Move list down` rows: swap
/// the selected saved list with its neighbour in `saved_playlists`, rebuild the
/// sentinel rows from the new stored order, and keep the moved row selected at
/// its new position. A no-op unless the Playlists view shows a selected saved
/// list's sentinel row, the rows are still in stored order, and a neighbour
/// exists on the requested side. The swap leaves remote ids and pending id
/// resolutions alone because both are keyed by name; the shared persist sweep
/// stores the new `user_playlist=` order. Schedules no fetch, Apple Music
/// request, playback, or view change.
pub(in crate::ui) fn move_selected_saved_list(
    player: &mut WinampPlayer,
    down: bool,
) -> Task<Message> {
    let Some((saved_index, _name)) = selected_saved_list(player) else {
        return Task::none();
    };
    if !player.playlists.in_library_order() {
        return Task::none();
    }
    let target = if down {
        let Some(target) = saved_index.checked_add(1) else {
            return Task::none();
        };
        target
    } else {
        let Some(target) = saved_index.checked_sub(1) else {
            return Task::none();
        };
        target
    };
    if target >= player.saved_playlists.len() {
        return Task::none();
    }
    player.saved_playlists.swap(saved_index, target);
    refresh_saved_playlist_rows(player);
    let library_rows = player.playlists.items.len() - player.saved_playlists.len();
    player
        .playlists
        .select_row(player.playlists.epoch, library_rows + target);
    Task::none()
}

/// Delete on one of a saved list's songs: drop the first stored occurrence of
/// `song_id` from the saved list named `name`, in place, and when that leaves
/// no ids remove the whole saved list and its matching Playlists sentinel row
/// (an empty id list is not a persisted list). The list's name, stored
/// position, and the order of its surviving ids are kept; a name with no saved
/// list or an id the list does not hold changes nothing. Returns whether
/// anything changed. No dedicated write: the shared persist sweep stores the
/// shortened `user_playlist=` line.
///
/// The sentinel row is found by `SAVED_PLAYLIST_ROW_ID` and the list's name,
/// and removed through [`BrowseList::remove_row_at`], so the Playlists list's
/// own epoch bumps and selection drops exactly as they do for a row removed
/// from the Playlists view. A not-yet-loaded Playlists list holds no sentinel
/// row; its next fetch appends one only for a saved list that still exists.
pub(in crate::ui) fn remove_saved_list_song(
    player: &mut WinampPlayer,
    name: &str,
    song_id: &str,
) -> bool {
    let Some(index) = saved_playlist_index(player, name) else {
        return false;
    };
    let Some(position) = player.saved_playlists[index]
        .song_ids
        .iter()
        .position(|id| id == song_id)
    else {
        return false;
    };
    player.saved_playlists[index].song_ids.remove(position);
    if player.saved_playlists[index].song_ids.is_empty() {
        player.saved_playlists.remove(index);
        if let Some(row) = player
            .playlists
            .items
            .iter()
            .position(|row| is_saved_list_row(row, name))
        {
            player.playlists.remove_row_at(row);
        }
    } else {
        sync_saved_playlist_row_count(player, name);
    }
    true
}

/// Drops every repeated id from the saved list named `name`, keeping the first
/// occurrence of each and the surviving ids in stored order. The list itself
/// always survives — its first copy of every id remains — so this never removes
/// a saved list or its Playlists row, and it re-syncs that row's count through
/// `sync_saved_playlist_row_count` only when the ids actually shortened. A
/// missing name, or a list with no repeated id, changes nothing and returns
/// `false`.
///
/// Like [`remove_saved_list_song`], the edit persists through the shared
/// settings sweep, so reopening the saved list and the next launch show the
/// shortened list.
pub(in crate::ui) fn remove_saved_list_duplicates(player: &mut WinampPlayer, name: &str) -> bool {
    let Some(index) = saved_playlist_index(player, name) else {
        return false;
    };
    let mut seen = std::collections::HashSet::new();
    let before = player.saved_playlists[index].song_ids.len();
    player.saved_playlists[index]
        .song_ids
        .retain(|id| seen.insert(id.clone()));
    if player.saved_playlists[index].song_ids.len() == before {
        return false;
    }
    sync_saved_playlist_row_count(player, name);
    true
}

/// The longest a saved list's whole id resolution may run before the UI
/// gives up on it: the browse fetches' [`FETCH_TIMEOUT`], because a saved
/// list is one browse request even though it resolves its ids one by one.
///
/// Each `resolve_song` is bounded on its own (the REST client's own request
/// timeout), but the loop is not: a saved list of a few hundred ids against a
/// stalled network would keep the songs panel on "Loading…" for the whole
/// list — minutes or more — with no report and no way back. One bound over
/// the loop turns that into the same reported failure a browse fetch shows.
pub(in crate::ui) const SAVED_LIST_RESOLVE_TIMEOUT: Duration = FETCH_TIMEOUT;

/// A Playlists row whose id is the sentinel pressed once: open the saved
/// list the row names. The row carries the saved list's name, so a
/// Sort/reverse of the Playlists view cannot mis-route the press; the saved
/// list with that name — or none, when a stale press outlived its row —
/// decides. The songs level is cleared and marked in flight while the ids
/// resolve, so a press during the resolution cannot act on stale rows, and
/// the task reports one message the ordinary browse-reply path delivers,
/// with the ids resolved in saved order and the ones the library no longer
/// answers dropped. The whole resolution is bounded by
/// [`SAVED_LIST_RESOLVE_TIMEOUT`], so a network that never answers reports a
/// failed songs list rather than leaving it loading forever.
/// The remote `open-list` command's handler: open the saved song list whose
/// stored name matches `name` ignoring ASCII case, through the Playlists row's
/// own [`user_playlist_selected`] path, so the clear-then-issue fetch, saved
/// order, stored-name origin, pending resolution, timeout, and Back
/// destination are the row's. An unknown name touches no view, songs buffer,
/// search state, or selection and schedules no work.
pub(in crate::ui) fn open_saved_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    let stored_name = player.saved_playlists[index].name.clone();
    user_playlist_selected(player, &stored_name)
}

pub(in crate::ui) fn user_playlist_selected(
    player: &mut WinampPlayer,
    row_name: &str,
) -> Task<Message> {
    let Some(song_ids) = player
        .saved_playlists
        .iter()
        .find(|saved| saved.name == row_name)
        .map(|saved| saved.song_ids.clone())
    else {
        return Task::none();
    };
    let service = player.apple_music_service.clone();
    // The twin of every browse navigation's clear-then-issue step: drop the
    // stale rows first, then issue the request's generation, so a genre or
    // album fetch in flight is superseded and stale rows cannot be pressed.
    player.songs.clear();
    let generation = player.songs.begin_fetch();
    player.songs_origin = SongsOrigin::UserPlaylist(row_name.to_string());
    player.resolving_saved_list = Some((row_name.to_string(), generation.issued()));
    switch_view(player, CurrentView::Songs);
    resolve_into(
        &service,
        song_ids,
        generation,
        SAVED_LIST_RESOLVE_TIMEOUT,
        row_name.to_string(),
    )
}

/// One saved list's resolution as a task: resolve `song_ids` through
/// `resolve_songs` in saved order under `timeout`, and map the outcome to the
/// stamped browse reply — the songs on success, a `SongsLoadFailed` report
/// naming `row_name` when the bound expires (after the report is echoed to
/// stderr, as every fetch timeout's is). A resolution a newer songs request
/// superseded maps to `Message::Ignored`, exactly as
/// [`crate::ui::loading::fetch_into`] does for a browse fetch.
///
/// `timeout` is a parameter, not a use of [`SAVED_LIST_RESOLVE_TIMEOUT`], for
/// the same reason `fetch_into`'s is: a test drives the expired-bound path
/// with a short bound instead of waiting out the production one.
pub(in crate::ui) fn resolve_into(
    service: &crate::apple_music::AppleMusicService,
    song_ids: Vec<String>,
    generation: RequestGeneration,
    timeout: Duration,
    row_name: String,
) -> Task<Message> {
    let service = service.clone();
    Task::perform(
        async move {
            with_timeout(timeout, async move {
                service
                    .resolve_songs(&song_ids)
                    .await
                    .into_iter()
                    .flatten()
                    .collect()
            })
            .await
        },
        move |resolution| {
            if !generation.is_current() {
                // A newer songs request for the same level supersedes this
                // resolution, exactly as a browse fetch does.
                return Message::Ignored;
            }
            let reply = match resolution {
                Some(songs) => Message::UserPlaylistLoaded(songs),
                None => {
                    let context = format!("opening saved song list {row_name:?}");
                    let report = fetch_timeout_report(&context, timeout);
                    eprintln!("{report}");
                    // The shared songs buffer is the one this resolution
                    // cleared, so its failure message is the one that clears
                    // the loading flag and shows the report in the panel.
                    Message::SongsLoadFailed(report)
                }
            };
            Message::BrowseReply {
                issued: generation.issued(),
                reply: Box::new(reply),
            }
        },
    )
}

/// A resolved saved song list is showing: store the songs in the shared
/// songs buffer under `SongsOrigin::UserPlaylist(name)`, exactly as a genre's
/// or a year's group stores, where `name` is the pending resolution's saved
/// list — the target Delete removes from. The rows play, sort, reverse,
/// shuffle, and report through the ordinary song-list paths from here.
///
/// The reply is applied only while the Songs view is still showing: `Back`
/// leaves a loading saved list for its Playlists rows without issuing a newer
/// songs request, so the generation re-check alone cannot drop this reply.
/// Storing it then would make `show_group_songs` switch the view back to Songs
/// after the user left, so a reply that outlived its view is dropped here.
pub(in crate::ui) fn user_playlist_loaded(
    player: &mut WinampPlayer,
    songs: Vec<crate::library::Song>,
) -> Task<Message> {
    let name = player
        .resolving_saved_list
        .take()
        .map_or_else(String::new, |(name, _)| name);
    if player.current_view != CurrentView::Songs {
        return Task::none();
    }
    show_group_songs(player, songs, SongsOrigin::UserPlaylist(name))
}
