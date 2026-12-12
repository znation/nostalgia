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
