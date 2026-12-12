//! Renaming, deleting, moving, and editing stored lists: the Playlists context
//! menu's rows, the naming panel's rename and delete modes, and the Apple Music
//! rename that mirrors a local rename.
//!
//! The panel's shared open path and the stored-list lookups live in the parent
//! [`super`]; saving a list lives in [`super::save`].

use super::*;

/// Remove the saved list at `index` together with the state keyed to it:
/// cancel the pending resolution recorded under `name`, drop the entry from
/// [`WinampPlayer::saved_playlists`], and forget its Apple Music remote id under
/// the removed list's stored name. Callers keep their own panel and row
/// updates, which differ between the panel's `Delete` button and the Playlists
/// row's `Delete list`.
fn remove_saved_playlist(player: &mut WinampPlayer, index: usize, name: &str) {
    cancel_pending_resolution(player, name);
    let removed = player.saved_playlists.remove(index);
    forget_remote_id(player, &removed.name);
}

/// Forget the recorded Apple Music id for the saved list named `name`, in both
/// the live map and a pending re-sign-in flow's pre-flow snapshot. The snapshot
/// is what a failed flow restores and what the pending save publishes, so a
/// list deleted or renamed during the flow must update it too: otherwise a
/// failed flow resurrects an id for a list that is gone, and a new list saved
/// under that name inherits the old list's remote copy.
fn forget_remote_id(player: &mut WinampPlayer, name: &str) {
    player.saved_playlist_remotes.remove(name);
    if let Some(snapshot) = player.saved_playlist_remotes_before_sign_in.as_mut() {
        snapshot.remove(name);
    }
}

/// Move `from`'s recorded Apple Music id to `to` in the live map and a pending
/// re-sign-in flow's pre-flow snapshot, the rename twin of
/// [`forget_remote_id`]. The snapshot must follow a local rename for the same
/// reason: a failed flow restores it, and it is the map the pending save
/// publishes.
fn move_remote_id(player: &mut WinampPlayer, from: &str, to: &str) {
    if let Some(remote) = player.saved_playlist_remotes.remove(from) {
        player.saved_playlist_remotes.insert(to.to_string(), remote);
    }
    if let Some(snapshot) = player.saved_playlist_remotes_before_sign_in.as_mut()
        && let Some(remote) = snapshot.remove(from)
    {
        snapshot.insert(to.to_string(), remote);
    }
}

/// The panel's `Delete` button: with the panel open, remove the saved song
/// list matching the trimmed typed name and close the panel, mirroring
/// [`save_list_submitted`]'s refusals and the Save preset panel's delete
/// ([`crate::ui::handlers::save_preset::delete_preset_submitted`]): an empty trimmed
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
        remove_saved_playlist(player, index, &stored_name);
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
    let typed = player.save_list_name.clone();
    match rename_saved_list(player, &target, &typed) {
        RenameOutcome::Renamed(task) => {
            player.save_list_open = false;
            player.save_list_note = None;
            player.rename_list_target = None;
            task
        }
        RenameOutcome::Refused(note) => {
            player.save_list_note = Some(note);
            Task::none()
        }
        RenameOutcome::Stale => {
            player.save_list_open = false;
            player.save_list_note = None;
            player.rename_list_target = None;
            Task::none()
        }
    }
}

/// The remote `rename-list` command: rename the saved song list the selected
/// Playlists sentinel row names to `name`, through the same commit the panel's
/// rename mode uses. A refusal (an empty, colon-, or line-break-bearing name,
/// or a name another saved list carries) and a stale sentinel change nothing
/// and draw no note. Another view, no selection, and a library playlist row
/// are no-ops too. It opens no panel and leaves `save_list_open`,
/// `save_list_name`, `save_list_note`, `rename_list_target`, and
/// `save_list_sync_epoch` untouched; only a rename schedules the mirrored
/// [`rename_remote`] task.
pub(in crate::ui) fn rename_selected_saved_list(
    player: &mut WinampPlayer,
    name: &str,
) -> Task<Message> {
    let Some((_, target)) = selected_saved_list(player) else {
        return Task::none();
    };
    match rename_saved_list(player, &target, name) {
        RenameOutcome::Renamed(task) => task,
        RenameOutcome::Refused(_) | RenameOutcome::Stale => Task::none(),
    }
}

/// The commit half of a saved-list rename, shared by the panel's rename mode
/// and the remote `rename-list` command. Validates the raw typed name, finds
/// the target by its stored name, refuses a name another saved list carries,
/// and performs the local rename plus the optional mirrored rename. The caller
/// owns the panel state: a refusal's note, and whether a renamed or stale
/// target closes an open panel.
enum RenameOutcome {
    Renamed(Task<Message>),
    Refused(&'static str),
    Stale,
}

fn rename_saved_list(player: &mut WinampPlayer, target: &str, raw_name: &str) -> RenameOutcome {
    let name = match naming::checked_name(raw_name) {
        Ok(name) => name.to_string(),
        Err(note) => return RenameOutcome::Refused(note),
    };
    let Some(target_index) = saved_playlist_index(player, target) else {
        return RenameOutcome::Stale;
    };
    if saved_playlist_index(player, &name).is_some_and(|index| index != target_index) {
        return RenameOutcome::Refused(SAVE_LIST_TAKEN_NAME_NOTE);
    }
    // Capture the stored name before the entry takes the typed name: the
    // remote id is keyed by that name, and only a name that actually changes
    // is worth a remote rename.
    let stored_name = player.saved_playlists[target_index].name.clone();
    let remote_id = player.saved_playlist_remotes.get(&stored_name).cloned();
    player.saved_playlists[target_index].name = name.clone();
    // The list's remote Apple Music id follows it to the new name, so the
    // `user_playlist_remote=` line keeps naming a list that exists. A pending
    // re-sign-in's pre-flow snapshot moves with it too, so a failed flow
    // restores the id under the list's current name rather than its old one.
    move_remote_id(player, &stored_name, &name);
    // The pending resolution, if any, is recorded under the list's name so
    // deleting the list can invalidate exactly that reply. Keep it named after
    // the list it resolves, or a delete after this rename would miss it and
    // the late reply would reopen the deleted list.
    if let Some((resolving, _)) = player.resolving_saved_list.as_mut()
        && resolving == target
    {
        *resolving = name.clone();
    }
    if let Some(row) = player
        .playlists
        .items
        .iter_mut()
        .find(|row| is_saved_list_row(row, target))
    {
        row.name = name.clone();
    }
    let task = if name != stored_name
        && player.apple_music_service.session().is_some()
        && let Some(playlist_id) = remote_id
    {
        rename_remote(&player.apple_music_service, name.clone(), playlist_id, name)
    } else {
        Task::none()
    };
    RenameOutcome::Renamed(task)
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
    session_query_into(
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
    remove_saved_playlist(player, saved_index, &row_name);
    player.playlists.remove_selected_row();
    Task::none()
}

/// Where [`move_selected_saved_list`] takes the selected saved list: one place
/// toward the start or end of `saved_playlists`, or all the way to the first or
/// last stored position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum SavedListMove {
    /// One place toward the start of `saved_playlists`.
    Up,
    /// One place toward the end of `saved_playlists`.
    Down,
    /// All the way to the first stored position.
    Top,
    /// All the way to the last stored position.
    Bottom,
}

/// The Playlists context menu's `Move list up` and `Move list down` rows, and
/// its `Move list to top` and `Move list to bottom` rows, plus the remote
/// commands that send them: move the selected saved list in
/// `saved_playlists`, rebuild the sentinel rows from the new stored order, and
/// keep the moved row selected at its new position. A no-op unless the
/// Playlists view shows a selected saved list's sentinel row, the rows are
/// still in stored order, and the requested destination differs from the
/// current position. The move rotates the slice between the current and
/// destination positions one step, so the lists it passes keep their relative
/// order; remote ids and pending id resolutions are left alone because both are
/// keyed by name. The shared persist sweep stores the new `user_playlist=`
/// order. Schedules no fetch, Apple Music request, playback, or view change.
pub(in crate::ui) fn move_selected_saved_list(
    player: &mut WinampPlayer,
    movement: SavedListMove,
) -> Task<Message> {
    let Some((saved_index, _name)) = selected_saved_list(player) else {
        return Task::none();
    };
    if !player.playlists.in_library_order() {
        return Task::none();
    }
    let len = player.saved_playlists.len();
    let target = match movement {
        SavedListMove::Up => match saved_index.checked_sub(1) {
            Some(target) => target,
            None => return Task::none(),
        },
        SavedListMove::Down => match saved_index.checked_add(1) {
            Some(target) if target < len => target,
            _ => return Task::none(),
        },
        SavedListMove::Top => 0,
        SavedListMove::Bottom => match len.checked_sub(1) {
            Some(target) => target,
            None => return Task::none(),
        },
    };
    if target == saved_index {
        return Task::none();
    }
    if target > saved_index {
        player.saved_playlists[saved_index..=target].rotate_left(1);
    } else {
        player.saved_playlists[target..=saved_index].rotate_right(1);
    }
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
        let removed_name = player.saved_playlists.remove(index).name;
        forget_remote_id(player, &removed_name);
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

/// Shorten the saved list named `name` to the single song `song_id`, keeping
/// the list's name and stored position: when the list holds `song_id` and has
/// more than that one id, its `song_ids` becomes just `song_id`, its Playlists
/// row count is refreshed through `sync_saved_playlist_row_count`, and this
/// returns `true`. A name with no saved list, a list without `song_id`, and a
/// list already holding only `song_id` change nothing and return `false`. The
/// kept id is the argument's, so a list storing the same id twice keeps one
/// copy; unlike [`remove_saved_list_song`] this never removes the list — one
/// id always survives.
///
/// Like the other saved-list edits, the shortened ids persist through the
/// shared settings sweep, so reopening the saved list and the next launch show
/// the one song.
pub(in crate::ui) fn retain_saved_list_song(
    player: &mut WinampPlayer,
    name: &str,
    song_id: &str,
) -> bool {
    let Some(index) = saved_playlist_index(player, name) else {
        return false;
    };
    let ids = &player.saved_playlists[index].song_ids;
    if ids.len() <= 1 || !ids.iter().any(|id| id == song_id) {
        return false;
    }
    player.saved_playlists[index].song_ids = vec![song_id.to_string()];
    sync_saved_playlist_row_count(player, name);
    true
}
/// The saved list the showing songs came from, when the Songs view shows a
/// saved list's songs (`SongsOrigin::UserPlaylist`) with no search active.
/// A search result over a saved list is not that list, so the row edits
/// (Delete, Remove duplicates, Crop) leave its stored ids alone; every other
/// view and origin answers `None` too. The stored name is returned so the
/// caller edits exactly that list.
pub(in crate::ui) fn showing_saved_list(player: &WinampPlayer) -> Option<String> {
    if player.current_view != CurrentView::Songs || player.search_active {
        return None;
    }
    let SongsOrigin::UserPlaylist(name) = &player.songs_origin else {
        return None;
    };
    Some(name.clone())
}

/// The stored name, or `None` unless the Songs view shows a saved list's songs
/// (`SongsOrigin::UserPlaylist`) with no search active and the list's stored
/// ids equal the showing rows' ids one-for-one in order. The stored name is
/// returned, found case-insensitively through [`saved_playlist_index`], so a
/// row move can rewrite exactly that list's order; a sorted, reversed, or
/// shuffled view, a search result over the list, and a list with a stored id
/// that did not resolve into a row all answer `None` and stay one-shot.
pub(in crate::ui) fn showing_saved_list_in_stored_order(player: &WinampPlayer) -> Option<String> {
    let name = showing_saved_list(player)?;
    let index = saved_playlist_index(player, &name)?;
    let stored = &player.saved_playlists[index];
    stored
        .song_ids
        .iter()
        .map(String::as_str)
        .eq(player.songs.items.iter().map(|song| song.id.as_str()))
        .then(|| stored.name.clone())
}

/// Replace the saved list `name`'s stored ids with the showing songs' ids in
/// showing order, returning whether the list was found. The row count does
/// not change, so the Playlists sentinel row needs no edit; the shared persist
/// sweep writes the new `user_playlist=` line, and the next launch reopens the
/// list in this order.
pub(in crate::ui) fn reorder_showing_saved_list(player: &mut WinampPlayer, name: &str) -> bool {
    let Some(index) = saved_playlist_index(player, name) else {
        return false;
    };
    let ids = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    player.saved_playlists[index].song_ids = ids;
    true
}

/// The mirrored saved list's Apple Music half as a task: replace the saved
/// list `name`'s remote copy with one holding the stored ids, the same
/// create-then-delete sequence [`sync_into`] and [`save_list_synced`] use for
/// a re-save. A removal that left the list empty removed the saved list, so
/// there is no replacement to make. Signed out, a list the removal already
/// dropped, and an unmirrored list (no recorded remote id) all schedule
/// nothing; the local change stands either way.
pub(in crate::ui) fn resync_saved_list_copy(
    player: &mut WinampPlayer,
    name: &str,
) -> Task<Message> {
    if player.apple_music_service.session().is_none() {
        return Task::none();
    }
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    let stored = player.saved_playlists[index].name.clone();
    let ids = player.saved_playlists[index].song_ids.clone();
    if ids.is_empty() {
        return Task::none();
    }
    let Some(old_id) = player.saved_playlist_remotes.get(&stored).cloned() else {
        return Task::none();
    };
    let request_name = stored.clone();
    let request_ids = ids.clone();
    session_query_into(
        &player.apple_music_service,
        move |service| async move { service.create_playlist(&request_name, &request_ids).await },
        move |result| Message::SavedListCopyResynced {
            name: stored,
            ids,
            old_id,
            result,
        },
    )
}

/// The copy resync's create settled: record the new id and remove the old
/// copy, but only while the reply still describes the current list. A failure
/// is logged through [`saved_list_copy_failure_report`] and changes no state,
/// leaving the changed local list and the old remote copy as they were. A
/// success is applied only while a saved list still carries `name` with
/// exactly `ids` and `saved_playlist_remotes` still maps that name to
/// `old_id`: a list deleted, emptied by a removal, or renamed away, a later
/// removal or reorder that changed the ids, and a save that replaced the
/// recorded id all make the reply stale. A stale success stores nothing and
/// removes the copy it created through the same
/// [`Message::SaveListOldCopyRemoved`] report, so a superseded create leaves no
/// extra copy behind; the new id is recorded before the old copy's delete
/// runs, exactly like a re-save.
pub(in crate::ui) fn saved_list_copy_resynced(
    player: &mut WinampPlayer,
    name: &str,
    ids: &[String],
    old_id: &str,
    result: Result<String, AppleMusicError>,
) -> Task<Message> {
    let new_id = match result {
        Ok(id) => id,
        Err(err) => {
            eprintln!("{}", saved_list_copy_failure_report(name, &err));
            return Task::none();
        }
    };
    let still_current = saved_playlist_index(player, name)
        .is_some_and(|index| player.saved_playlists[index].song_ids == ids)
        && player.saved_playlist_remotes.get(name).map(String::as_str) == Some(old_id);
    if !still_current {
        return remove_remote_copy(player, name.to_string(), new_id);
    }
    player
        .saved_playlist_remotes
        .insert(name.to_string(), new_id.clone());
    if new_id == old_id {
        return Task::none();
    }
    remove_remote_copy(player, name.to_string(), old_id.to_string())
}

/// Formats the copy resync's failure report: names the saved list and the
/// underlying error, the change-after-commit twin of [`sync_failure_report`].
/// Pure, so the contract is testable without capturing stderr.
pub(in crate::ui) fn saved_list_copy_failure_report(name: &str, err: &AppleMusicError) -> String {
    format!("updating the Apple Music copy of saved playlist {name:?} after a change failed: {err}")
}
