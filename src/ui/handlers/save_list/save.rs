//! Saving the showing song list: the `Save list` panel's open, name, and submit
//! path; the Apple Music playlist create that mirrors a signed-in save; and the
//! reports for a failed create or a failed replacement-copy removal.
//!
//! The panel's shared open path and the stored-list lookups live in the parent
//! [`super`]; renaming and deleting a stored list live in [`super::manage`].

use super::*;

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
    saveable_songs(player).is_some_and(|songs| songs.has_loaded_rows())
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
/// `Use one line`, mirroring [`crate::ui::handlers::save_preset`]'s save-preset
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
    let Some(_songs) = saveable_songs(player) else {
        return Task::none();
    };
    let name = name.to_string();
    let signed_out = player.apple_music_service.session().is_none();
    let task = commit_showing_list(player, &name);
    if signed_out {
        player.save_list_open = false;
        player.save_list_note = None;
    }
    task
}

/// The commit half the Save list panel and the remote `save-list-as` command
/// share: store the showing song list's ids, in showing order, under `name`.
/// An existing save whose name matches ignoring ASCII case is replaced in
/// place — keeping its stored name, position, and Apple Music id — otherwise
/// the list pushes onto the end. The Playlists view may be a cached parent
/// list the user returns to with Back, which does not refetch, so its sentinel
/// rows update now.
///
/// A signed-out player has no library to write to: the local save ends here
/// and no request is issued. A signed-in player also offers the list to the
/// user's Apple Music library (see [`sync_into`]), setting the panel's note
/// line and bumping its sync epoch exactly as a panel save does; the local
/// save has already committed either way.
fn commit_showing_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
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
    // Back, which does not refetch; update its sentinel rows now so the save is
    // visible there without a reload.
    refresh_saved_playlist_rows(player);
    task
}

/// The remote-control `save-list-as` command: save the showing song list's
/// ids, in showing order, under `name`, exactly as the Save list panel's
/// `Save` button does (see [`commit_showing_list`]).
///
/// It never opens or closes the Save list panel and leaves its typed name and
/// rename target alone; a signed-in sync may still set the panel's note line
/// and sync epoch. It is a silent no-op, returning no task, when the trimmed
/// name is empty, contains `:`, or carries a line break (the settings line
/// cannot carry those), or when the showing view is not Songs, All Songs, or
/// Recently Played, or that list is empty, loading, or failed.
pub(in crate::ui) fn save_showing_list_as(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Ok(name) = naming::checked_name(name) else {
        return Task::none();
    };
    if !can_save_showing_list(player) {
        return Task::none();
    }
    commit_showing_list(player, name)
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
    session_query_into(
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
/// retried, and the `Throttled` kind points at saving again, because a 429 is
/// transient — while the local save stands either way. A reply from an older
/// save, or from a panel that was closed and reopened, leaves the note line
/// alone. The panel stays open whether it was still open or not: a note set
/// while the panel is closed is cleared by the next open, and the user closes,
/// saves again, or deletes from here.
///
/// A successful create made a real playlist whether or not its reply is still
/// current, so the id is always accounted for rather than dropped with the
/// stale reply. While the reply is current the created playlist's id replaces
/// the saved list's stored one, and a displaced id is removed through
/// [`AppleMusicService::delete_playlist`](crate::apple_music::AppleMusicService::delete_playlist)
/// after the create succeeded, so re-saving updates the list's single Apple
/// Music copy instead of stacking another. A stale success is not recorded as
/// the current copy, but it cannot be ignored either: a list that still has no
/// recorded id adopts it (this save is the list's only remote copy), while a
/// list that already records a different id — or has been deleted or renamed
/// away — has the new playlist removed. Otherwise a stale reply would leave an
/// unreferenced duplicate in the user's library forever. A failed create, and
/// a failed removal, schedules no further work; every cleanup task reports a
/// failure through [`save_list_old_copy_removed`] instead of retrying.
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
                AppleMusicErrorKind::Throttled => SAVE_LIST_SYNC_THROTTLED_NOTE,
                _ => SAVE_LIST_SYNC_FAILED_NOTE,
            })
        }
    };
    let current = epoch == player.save_list_sync_epoch;
    if current {
        player.save_list_note = note;
    }
    // A remote playlist this reply created that nothing local will record: the
    // id it displaces on a current save, or the copy itself when a stale reply
    // is superseded or its list is gone.
    let removal = match &result {
        Ok(id) => record_remote_copy(player, name, id, current),
        Err(_) => None,
    };
    match removal {
        Some((name, old_id)) => remove_remote_copy(player, name, old_id),
        None => Task::none(),
    }
}

/// Records the remote copy `id` a save created for the saved list `name`,
/// returning the copy to delete when it displaces one or cannot be recorded:
/// the id it replaces on a current save, or `id` itself when a stale reply is
/// superseded or its list is gone.
///
/// The copy is keyed by the list's stored name, which may differ in casing from
/// the typed name. A list deleted or renamed away before the reply landed finds
/// no entry, so the copy it made is unreferenced and is returned for removal.
fn record_remote_copy(
    player: &mut WinampPlayer,
    name: &str,
    id: &str,
    current: bool,
) -> Option<(String, String)> {
    let Some(index) = saved_playlist_index(player, name) else {
        return Some((name.to_string(), id.to_string()));
    };
    let stored = player.saved_playlists[index].name.clone();
    match player.saved_playlist_remotes.get(&stored) {
        // The list already records this exact copy: nothing to do.
        Some(existing) if existing == id => return None,
        // A stale reply whose list already records another copy is a
        // superseded duplicate; record nothing and remove the new copy.
        Some(_) if !current => return Some((stored, id.to_string())),
        _ => {}
    }
    let displaced = player
        .saved_playlist_remotes
        .insert(stored.clone(), id.to_string());
    displaced
        .filter(|old| old.as_str() != id)
        .map(|old| (stored, old))
}

/// The copy-cleanup half of a save or resync as a task: delete the remote
/// playlist `old_id` and report the outcome through
/// [`Message::SaveListOldCopyRemoved`], naming the saved list `name`.
///
/// A save's superseded or displaced create and a resync's stale or replaced
/// copy all remove exactly one unreferenced playlist this way; the reply only
/// logs a failure ([`save_list_old_copy_removed`]) and schedules nothing.
pub(in crate::ui) fn remove_remote_copy(
    player: &WinampPlayer,
    name: String,
    old_id: String,
) -> Task<Message> {
    let delete_id = old_id.clone();
    session_query_into(
        &player.apple_music_service,
        move |service| async move { service.delete_playlist(&delete_id).await },
        move |result| Message::SaveListOldCopyRemoved {
            name,
            old_id,
            result,
        },
    )
}

/// The remove half of a save's remote-copy cleanup settled: a failure is
/// logged verbatim — naming the saved list and the removed playlist id —
/// while whatever copy stays recorded is untouched and the panel note is not
/// rewritten (a current save keeps `Saved to Apple Music`). Success needs only
/// the log line's absence. The removal was scheduled for a current save's
/// displaced copy or for a stale create's unreferenced copy, so this changes
/// no player state and schedules nothing.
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
