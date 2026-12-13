//! Moving a stored list within `saved_playlists`: the Playlists context menu's
//! move rows and the remote commands that send them.
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::super::*;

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
