//! The remote-control appends: the `add-to-list`, `add-current-to-list`,
//! `add-all-to-list`, `add-list-to-list`, and `add-group-to-list` commands, each
//! resolving its ids and handing them to the parent's shared target-resolution
//! core with the panel and view left untouched.

use super::*;

/// A remote-control `add-to-list` command: append the showing song level's
/// selected row id to the saved list whose stored name matches `name`
/// ignoring ASCII case, through the shared [`append_song_ids_to_saved_list`]
/// core the `ADD TO LIST` panel's `Save` uses, including its mirrored Apple
/// Music append. The panel and view are left untouched (the panel stays
/// closed), and a missing selection, a showing view other than `Songs`, `All
/// Songs`, or `Recently Played`, or an unknown name is a no-op with no list
/// changed.
pub(in crate::ui) fn add_selected_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_id) = selected_song_id(player) else {
        return Task::none();
    };
    append_song_ids_to_saved_list(player, name, vec![song_id])
}

/// A remote-control `add-current-to-list` command: append the current track
/// (`AppState::current_track`, whether it is playing, paused, or restored
/// stopped) to the saved list whose stored name matches `name` ignoring ASCII
/// case, through the shared [`append_song_ids_to_saved_list`] core the OPTIONS
/// menu's `Add to list` row feeds and the `ADD TO LIST` panel's `Save` uses,
/// including its mirrored Apple Music append. It is a no-op with no current
/// track, when the current track is a synthetic `url:` stream, or with an
/// unknown name; the panel and view are left untouched (the panel stays
/// closed), and it changes no view, selection, showing rows, or playback.
pub(in crate::ui) fn add_current_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_id) = player.state.blocking_lock().current_track.clone() else {
        return Task::none();
    };
    if song_id.starts_with("url:") {
        return Task::none();
    }
    append_song_ids_to_saved_list(player, name, vec![song_id])
}

/// A remote-control `add-all-to-list` command: append every song id the
/// showing song level draws, in showing order, to the saved list whose stored
/// name matches `name` ignoring ASCII case, through the same
/// [`append_song_ids_to_saved_list`] core the `ADD TO LIST` panel's bulk `Save`
/// uses, including its one mirrored Apple Music append. The panel and view are
/// left untouched (the panel stays closed), and a showing view other than
/// `Songs`, `All Songs`, or `Recently Played`, a loading, failed, or empty
/// list, or an unknown name is a no-op with no list changed.
pub(in crate::ui) fn add_all_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_ids) = appendable_song_ids(player) else {
        return Task::none();
    };
    append_song_ids_to_saved_list(player, name, song_ids)
}

/// A remote-control `add-list-to-list` command: append the selected saved
/// list's stored song ids, in stored order, to the saved list whose stored
/// name matches `name` ignoring ASCII case, through the same
/// [`append_song_ids_to_saved_list`] core the `ADD TO LIST` panel's bulk `Save`
/// uses, including its one mirrored Apple Music append. The source is resolved
/// by [`selected_saved_list_song_ids`] and cloned before the append, so a
/// target named the same as the source gains its ids after its existing ones.
/// It is a no-op off `Playlists`, on a library playlist row, with no selected
/// row, for a source list storing no ids, or for an unknown target name; no
/// fetch is involved. The panel and view are left untouched (the panel stays
/// closed), and it changes no view, selection, showing rows, or playback.
pub(in crate::ui) fn add_list_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_ids) = selected_saved_list_song_ids(player) else {
        return Task::none();
    };
    append_song_ids_to_saved_list(player, name, song_ids)
}

/// A remote-control `add-group-to-list` command: append the selected genre,
/// year, or composer group's already-loaded song ids, in their stored order,
/// to the saved list whose stored name matches `name` ignoring ASCII case,
/// through the shared [`append_song_ids_to_saved_list`] core the `ADD TO LIST`
/// panel's bulk `Save` uses, including its one mirrored Apple Music append. The
/// ids come from [`selected_group_song_ids`], so it is a no-op off `Genres`,
/// `Years`, and `Composers`, with no selected row, on a stale epoch, or for a
/// group with no songs; an unknown name is also a no-op. The panel and view are
/// left untouched (the panel stays closed), and it changes no view, selection,
/// showing rows, or playback: no fetch is scheduled.
pub(in crate::ui) fn add_group_to_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(song_ids) = selected_group_song_ids(player) else {
        return Task::none();
    };
    append_song_ids_to_saved_list(player, name, song_ids)
}
