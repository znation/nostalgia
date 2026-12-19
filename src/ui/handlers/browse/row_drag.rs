//! Drag-to-reorder of browse rows: the classic Winamp playlist move —
//! press a row, drag it over another row, release, and the row lands there.
//! The press that starts the drag lives in
//! [`selection::select_row`](super::selection::select_row); this module holds
//! the drag state and the hover, drop, and cancel handlers the window-level
//! [`row_drag_message`](crate::ui::subscriptions::row_drag_message) and the
//! dragged-over rows' `MouseArea` feed it. On the song levels a drop is
//! equivalent to the equivalent Alt+Up/Down sequence: the same one-shot
//! reorder through [`BrowseList::move_row_from_to`](crate::ui::browse::BrowseList),
//! the same reveal, the same saved-list stored-order rewrite, and the same
//! epoch bump. On the Playlists view a saved-list row's drop rewrites the
//! stored order instead, landing the dragged list where the hovered list was.
//! Album, artist, group, and library-playlist rows never start a drag, so
//! their selection behavior stays exactly the press behavior.

use iced::Task;

use crate::ui::{CurrentView, Message, WinampPlayer};

use super::super::save_list::{
    saved_list_index_at, selected_saved_list, showing_saved_list_in_stored_order,
};
use super::ordering::reveal_after_move;
use super::{browse_row_kind, scroll, showing_list};

/// A row drag in progress while the left button is held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui) struct RowDrag {
    /// The showing list's epoch at press time. The hover messages carry the
    /// epoch of the list that rendered them, and the drop and cancel compare
    /// this stored epoch against the showing list's, so a drag whose list was
    /// replaced mid-drag — a fetch landing, a navigation — dies instead of
    /// reordering the new rows.
    pub(in crate::ui) epoch: u64,
    /// The row the press selected: the drag's source. A drop whose selection
    /// has moved away from it reorders the source row to the hovered row; a
    /// cancel returns the selection here.
    pub(in crate::ui) source: usize,
}

/// Whether the current view hosts a row drag: the song levels, whose rows
/// reorder through the list's own move, and the Playlists view, whose saved
/// sentinel rows reorder through the stored order. Every other level's rows —
/// the album, artist, group levels and the library-playlist rows included —
/// keep the plain press behavior.
fn drag_view(player: &WinampPlayer) -> bool {
    browse_row_kind(&player.current_view).is_songs()
        || player.current_view == CurrentView::Playlists
}

/// The cursor moved over a row while a drag is active: move the selection to
/// the hovered row through the same `select_row` call the press uses, so the
/// draw-time selection cell restyles the rows with no rebuild, no reveal
/// scroll, no fetch, and no navigation. On the Playlists view the hover moves
/// the selection over any playlist row, library rows included — only the drop
/// tells a library row apart. A message whose epoch no longer names the
/// showing list — the list was replaced mid-drag, or the hover was rendered
/// from an older generation than the drag's press — clears the drag and does
/// nothing, as does a hover once the view has moved off the drag levels. With
/// no drag active the message is a no-op; the rows attach their hover
/// publisher only while a drag is active, so an idle cursor publishes none.
pub(in crate::ui) fn row_drag_hovered(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some(drag_epoch) = player.row_drag.map(|drag| drag.epoch) else {
        return Task::none();
    };
    if drag_epoch != epoch || !drag_view(player) || showing_list(player).epoch() != epoch {
        player.row_drag = None;
        return Task::none();
    }
    showing_list(player).select_row(epoch, index);
    Task::none()
}

/// The left button was released during a drag: commit the drop. A stale epoch
/// (the list was replaced mid-drag) or a view that moved off the drag levels
/// clears the drag and reorders nothing. On the Playlists view the drop goes
/// through [`drop_saved_list_row`], which rewrites the stored order. On the
/// song levels, when the selection has moved away from the drag's source, the
/// source row moves to the selected row with
/// [`BrowseList::move_row_from_to`](crate::ui::browse::BrowseList) and the
/// drop finishes through [`reveal_after_move`] — the reveal scroll, the
/// saved-list stored-order rewrite, and the Apple Music copy resync the
/// Alt+Up/Down path uses. A drop whose selection still equals the source (a
/// press-and-release on one row, or a drag that returned home) reorders
/// nothing and bumps no epoch.
pub(in crate::ui) fn row_drag_drop(player: &mut WinampPlayer) -> Task<Message> {
    let Some(drag) = player.row_drag.take() else {
        return Task::none();
    };
    if !drag_view(player) {
        return Task::none();
    }
    if player.current_view == CurrentView::Playlists {
        return drop_saved_list_row(player, drag);
    }
    let saved_list = showing_saved_list_in_stored_order(player);
    // A move the list rejects — a stale epoch, no selection, or a selection
    // still at the drag's source — leaves `moved_to` `None`, and the finish
    // below then schedules nothing.
    let moved_to = {
        let list = showing_list(player);
        if list.epoch() != drag.epoch {
            None
        } else {
            match list.selected() {
                // The epoch still matching since the press means the rows
                // were never replaced, and a selection names a row of the
                // loaded list — every path that empties or replaces the rows
                // without bumping the epoch also clears the selection — so
                // both indices are in range and the list method's walk runs:
                // the moved row lands at `selection`, which is where the
                // reveal and the stored-order rewrite finish through. The
                // selection was already at `selection` (the hover moved it
                // there), so the before-and-after comparison the one-place
                // move uses cannot see this move; the moved row's landing is
                // the guarantee instead.
                Some(selection) if selection != drag.source => {
                    list.move_row_from_to(drag.source, selection);
                    Some(selection)
                }
                _ => None,
            }
        }
    };
    reveal_after_move(player, saved_list, moved_to)
}

/// The drop of a saved-list row drag: land the dragged list where the hovered
/// list was in the stored order, rebuild the rendered rows through
/// [`refresh_saved_playlist_rows`], and select and reveal the dragged row's
/// new rendered position. The epoch guard is the one every drag shares; a
/// selection that still equals the source, that is a library-playlist row, or
/// that resolves either endpoint to a stored position reorders nothing, bumps
/// no epoch, and leaves the selection where the cursor left it. No Apple Music
/// request goes out: the saved-list order has no remote counterpart, so the
/// drop is local and the shared persist sweep carries the new order to the
/// settings file.
fn drop_saved_list_row(player: &mut WinampPlayer, drag: RowDrag) -> Task<Message> {
    if player.playlists.epoch != drag.epoch {
        return Task::none();
    }
    let Some(selection) = player.playlists.selected() else {
        return Task::none();
    };
    if selection == drag.source {
        return Task::none();
    }
    // The hovered row must be a saved list's sentinel: a release over a
    // library-playlist row reorders nothing and leaves the selection on the
    // hovered row.
    let Some((target, _name)) = selected_saved_list(player) else {
        return Task::none();
    };
    let Some(source) = saved_list_index_at(player, drag.source) else {
        return Task::none();
    };
    if target == source {
        return Task::none();
    }
    // The dragged list takes the hovered list's stored index: removing the
    // source first and inserting at `target` lands it at exactly `target` —
    // the position the hovered list held before the drag — with the lists it
    // passes shifting up one, the same landing the song levels' swap walk
    // gives. The stored order drives the rendered order, so the dragged row's
    // new rendered index is the library-row count plus its stored index.
    let saved = player.saved_playlists.remove(source);
    player.saved_playlists.insert(target, saved);
    super::refresh_saved_playlist_rows(player);
    let library_rows = player.playlists.items.len() - player.saved_playlists.len();
    let revealed = library_rows + target;
    player
        .playlists
        .select_row(player.playlists.epoch, revealed);
    scroll::reveal_browse_row(revealed)
}

/// The cursor left the window mid-drag: cancel it. A stale epoch or a view
/// that moved off the drag levels clears the drag and does nothing; otherwise
/// the selection returns to the pressed row and the drag clears. The cursor
/// leaving the window is the only cancel — a release anywhere in the window,
/// over a non-row area included, commits the drop at the last hovered row.
pub(in crate::ui) fn row_drag_cancel(player: &mut WinampPlayer) -> Task<Message> {
    let Some(drag) = player.row_drag.take() else {
        return Task::none();
    };
    if !drag_view(player) {
        return Task::none();
    }
    let list = showing_list(player);
    if list.epoch() != drag.epoch {
        return Task::none();
    }
    list.select_row(drag.epoch, drag.source);
    Task::none()
}
