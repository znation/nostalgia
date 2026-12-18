//! Editing a stored list's songs: removing songs and duplicates, cropping to
//! one song, and rewriting the order, plus locating the saved list the showing
//! songs came from.
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::super::*;
use super::forget_remote_id;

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
/// and removed through [`crate::ui::browse::BrowseList::remove_row_at`], so the Playlists list's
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
    let ids = song_ids(&player.songs.items);
    player.saved_playlists[index].song_ids = ids;
    true
}
