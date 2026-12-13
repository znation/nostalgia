//! Keeping a stored list's Apple Music copy current after a local song edit:
//! the resync request and the reply that records or removes the remote copy.
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::super::*;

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
