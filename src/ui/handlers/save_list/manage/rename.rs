//! Renaming a stored list: the naming panel's rename mode, the Playlists
//! context menu's `Rename list` row, and the Apple Music rename that mirrors a
//! local rename.
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::super::*;
use super::move_remote_id;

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
