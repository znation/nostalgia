//! The showing list's row selection: a press, the remote `select-row`
//! command, the Open button's dispatch, and the Ctrl+Up/Ctrl+Down step.

use iced::Task;

use crate::ui::{CurrentView, Message, SAVED_PLAYLIST_ROW_ID, WinampPlayer};

use super::super::{browse_row_kind, row_drag::RowDrag, scroll, showing_list};

/// A browse row was pressed once. Select it in the showing list; only a
/// second press on the row that is already selected opens it, through
/// [`open_row`]. A stale epoch or out-of-range index is rejected by
/// `BrowseList::select_row` and leaves the selection alone, and a first press
/// schedules no fetch, playback, or view change. On a song-level list, and on
/// the Playlists view a first press that selected a different row also starts
/// a drag reorder ([`RowDrag`]) — on the Playlists view only when the pressed
/// row is a saved list's sentinel row and the rows are still in stored order —
/// the press is its source, and the drag ends on the drop or cancel the
/// window-level listener delivers. A second press that opens the row starts no
/// drag.
pub(in crate::ui) fn select_row(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let already_selected = showing_list(player).select_row(epoch, index);
    match already_selected {
        Some(true) => open_row(player, epoch, index),
        Some(false) => {
            let drag_start = browse_row_kind(&player.current_view).is_songs()
                || (player.current_view == CurrentView::Playlists
                    && player.playlists.in_library_order()
                    && player
                        .playlists
                        .items
                        .get(index)
                        .is_some_and(|row| row.id == SAVED_PLAYLIST_ROW_ID));
            if drag_start {
                player.row_drag = Some(RowDrag {
                    epoch,
                    source: index,
                });
            }
            Task::none()
        }
        None => Task::none(),
    }
}

/// The remote `select-row` command: select the showing list's one-based
/// `row`, the twin of [`select_row`] without its second-press open. A row
/// number past the rows, an empty list, or a loading or failed list changes
/// nothing; the already-selected row stays selected and does not open, unlike
/// a second press. A selection that changed scrolls the list only as far as
/// needed to show the row, like a selection step.
pub(in crate::ui) fn select_row_remote(player: &mut WinampPlayer, row: usize) -> Task<Message> {
    let Some(index) = row.checked_sub(1) else {
        return Task::none();
    };
    let list = showing_list(player);
    if !list.has_loaded_rows() {
        return Task::none();
    }
    let epoch = list.epoch();
    match list.select_row(epoch, index) {
        Some(false) => scroll::reveal_browse_row(index),
        _ => Task::none(),
    }
}

/// The browse view's Open button: open the row the showing list has selected
/// through the same message a second press dispatches. Nothing selected means
/// nothing to open, so the press is a no-op that schedules no task.
pub(in crate::ui) fn open_selected(player: &mut WinampPlayer) -> Task<Message> {
    let selection = {
        let list = showing_list(player);
        list.selected().map(|index| (list.epoch(), index))
    };
    let Some((epoch, index)) = selection else {
        return Task::none();
    };
    open_row(player, epoch, index)
}

/// Dispatches the existing open action for the showing list: the artist,
/// album, track, or playlist selection message the old single row press used
/// to emit directly. Those handlers keep their epoch/index staleness checks,
/// fetch clearing, and playback path, so selecting a row first changes only
/// when the action fires, not what it does.
fn open_row(player: &WinampPlayer, epoch: u64, index: usize) -> Task<Message> {
    match player.current_view {
        CurrentView::Artists => Task::done(Message::ArtistSelected { epoch, index }),
        CurrentView::Albums | CurrentView::AllAlbums | CurrentView::RecentlyAdded => {
            Task::done(Message::AlbumSelected { epoch, index })
        }
        CurrentView::Songs | CurrentView::AllSongs | CurrentView::RecentlyPlayed => {
            Task::done(Message::TrackSelected { epoch, index })
        }
        CurrentView::Playlists => Task::done(Message::PlaylistSelected { epoch, index }),
        CurrentView::Genres => Task::done(Message::GenreSelected { epoch, index }),
        CurrentView::Years => Task::done(Message::YearSelected { epoch, index }),
        CurrentView::Composers => Task::done(Message::ComposerSelected { epoch, index }),
    }
}

/// Ctrl+Up or Ctrl+Down was pressed: step the showing list's selection bar
/// one row up or down (`down`), Winamp's playlist editor's selection keys,
/// beside [`super::super::ordering::move_selected_row`]'s Alt row move. The rows
/// stay where they are and no epoch is bumped — a selection step names the
/// showing list itself, so there is no stale index to reject — and every
/// list, view, search state, and playback state the showing one is left
/// alone. A step that changes the selection scrolls the list only as far as
/// needed to show it, like the row moves; a no-op step (nothing selected, an
/// edge repeat, or a loading or failed list) schedules no task.
pub(in crate::ui) fn move_browse_selection(player: &mut WinampPlayer, down: bool) -> Task<Message> {
    let moved_to = showing_list(player).move_selection(down);
    moved_to.map_or_else(Task::none, scroll::reveal_browse_row)
}
