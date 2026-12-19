//! The browse row's right-click context menu: the right press that selects a
//! row and opens the menu, the action that closes the menu and runs the chosen
//! row's existing message, and the queue/play-next queries over the showing
//! list. The rows each level offers live in the `rows` child module.
//!
//! Nothing here performs work of its own. Selecting reuses the same
//! `BrowseList::select_row` the left press goes through, and every menu action
//! closes the panel and re-dispatches the existing browse message for that
//! action, so a menu row and the view's own control cannot drift.

use iced::Task;

use crate::ui::message::BrowseContextAction;
use crate::ui::{Message, PlayNext, WinampPlayer};

use super::{showing_list, showing_song_list};
use crate::ui::handlers::restore_window_before;

mod rows;

pub(in crate::ui) use rows::*;

/// A browse row's right press: select the row the press names and open the
/// context menu over the showing list. A stale epoch or out-of-range index is
/// rejected by `BrowseList::select_row` exactly as a left press's is, and then
/// selects nothing and opens nothing. The press itself fetches, plays, and
/// changes no view; the menu's rows carry the action.
pub(in crate::ui) fn browse_row_context(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let selected = showing_list(player).select_row(epoch, index);
    if selected.is_none() {
        return Task::none();
    }
    // Opening a panel closes every other transient panel, as every other
    // opener does. A right press cannot happen while shaded — the shaded strip
    // draws no browse rows — so unlike the button-row openers this restores no
    // window.
    player.close_transient_panels();
    player.browse_context_open = true;
    player.browse_context_selected = 0;
    Task::none()
}

/// The context menu's four view arguments — the selected saved list's move
/// flags, whether any saved list exists, whether the selected row is already
/// queued, and the selected row's move options — computed from the player so
/// the overlay's drawn rows and the keyboard activate route's rows come from
/// the same values. The overlay and the activate handler share it; pure, like
/// [`context_rows_for`].
pub(in crate::ui) fn context_menu_args(
    player: &WinampPlayer,
) -> (Option<SavedListActions>, bool, bool, Option<RowMoveActions>) {
    let saved_list =
        crate::ui::handlers::save_list::selected_saved_list(player).map(|(index, _name)| {
            let in_order = player.playlists.in_library_order();
            SavedListActions {
                can_move_up: in_order && index > 0,
                can_move_down: in_order && index + 1 < player.saved_playlists.len(),
                can_move_to_top: in_order && index > 1,
                can_move_to_bottom: in_order && index + 2 < player.saved_playlists.len(),
            }
        });
    // A saved-list sentinel row keeps the menu's persistent list-move rows as
    // its only move vocabulary, so it never shares them with the generic row
    // moves.
    let row_move = if saved_list.is_some() {
        None
    } else {
        row_move_actions(player)
    };
    let saved_lists_exist = !player.saved_playlists.is_empty();
    let queued_here = play_next_matches_selection(player);
    (saved_list, saved_lists_exist, queued_here, row_move)
}

/// The keyboard route to a browse row's context menu: Shift+F10 opens the same
/// menu a right press on the selected row opens. It reads the showing list's
/// current selection and epoch, so it needs no row of its own, and hands them
/// to `browse_row_context` so both routes share the epoch guard, the selection,
/// the transient-panel closer, and the open flag. A list with no selected row
/// opens nothing and schedules no task. Unlike a right press — impossible while
/// shaded because the shaded strip draws no browse rows — the chord can fire
/// while shaded, so the open task restores the window before the menu draws.
pub(in crate::ui) fn open_browse_context(player: &mut WinampPlayer) -> Task<Message> {
    let (epoch, index) = {
        let list = showing_list(player);
        match list.selected() {
            Some(index) => (list.epoch(), index),
            None => return Task::none(),
        }
    };
    let task = browse_row_context(player, epoch, index);
    restore_window_before(player, task)
}

/// The context menu's `Close` row and its backdrop: close the menu and change
/// nothing else. Escape reaches the same arm through the shared transient
/// panel closer.
pub(in crate::ui) fn close_browse_context(player: &mut WinampPlayer) -> Task<Message> {
    player.browse_context_open = false;
    Task::none()
}

/// A row of the context menu: close the menu, then run the action. Closing
/// first means a row that opens another panel — `Sort` and `Save list` —
/// starts from the state where that panel is the only one open, and an action
/// is never left behind a menu that has stopped drawing.
pub(in crate::ui) fn browse_context_action(
    player: &mut WinampPlayer,
    action: BrowseContextAction,
) -> Task<Message> {
    player.browse_context_open = false;
    let message = match action {
        BrowseContextAction::Open => Message::OpenSelected,
        BrowseContextAction::PlayAlbum => Message::PlayAlbumSelected,
        BrowseContextAction::PlayArtist => Message::PlayArtistSelected,
        BrowseContextAction::AddArtistToList => Message::AddArtistToListSelected,
        BrowseContextAction::PlayList => Message::PlaySelectedPlaylist,
        BrowseContextAction::AddListToList => Message::AddListToListSelected,
        BrowseContextAction::PlayGroup => Message::PlayGroupSelected,
        BrowseContextAction::AddGroupToList => Message::AddGroupToListSelected,
        BrowseContextAction::AddAlbumToList => Message::AddAlbumToListSelected,
        BrowseContextAction::FileInfo => Message::ToggleFileInfo,
        BrowseContextAction::PlayNext => Message::PlayNextSelected,
        BrowseContextAction::Remove => Message::RemoveSelectedBrowse,
        BrowseContextAction::Crop => Message::CropBrowse,
        BrowseContextAction::Clear => Message::RemoveAllBrowse,
        BrowseContextAction::RemoveDuplicates => Message::RemoveDuplicatesBrowse,
        BrowseContextAction::RenameList => Message::RenameSelectedSavedList,
        BrowseContextAction::MoveListUp => Message::MoveSelectedSavedListUp,
        BrowseContextAction::MoveListDown => Message::MoveSelectedSavedListDown,
        BrowseContextAction::MoveListToTop => Message::MoveSelectedSavedListToTop,
        BrowseContextAction::MoveListToBottom => Message::MoveSelectedSavedListToBottom,
        BrowseContextAction::DeleteList => Message::DeleteSelectedSavedList,
        BrowseContextAction::Sort => Message::ToggleSortMenu,
        BrowseContextAction::SaveList => Message::ToggleSaveList,
        BrowseContextAction::AddToList => Message::AddToListSelected,
        BrowseContextAction::AddAllToList => Message::AddAllToListSelected,
        BrowseContextAction::MoveRowUp => Message::MoveSelectedRowUp,
        BrowseContextAction::MoveRowDown => Message::MoveSelectedRowDown,
        BrowseContextAction::MoveRowToTop => Message::MoveSelectedRowToTop,
        BrowseContextAction::MoveRowToBottom => Message::MoveSelectedRowToBottom,
        BrowseContextAction::Reload => Message::ReloadLibrary,
    };
    Task::done(message)
}

/// The showing song list's queued row, if the pending `Play next` queue still
/// names one: its `current_index` in [`showing_song_list`] under
/// [`WinampPlayer::current_view`], the same gate `queue_play_next` writes
/// through. `None` with no pending queue, off the three song views, or when a
/// view, list epoch, index, or song id no longer matches. The context menu's
/// `Cancel play next` label and the browse list's `Next` marker both read
/// this one definition; it changes no state.
pub(in crate::ui) fn queued_row(player: &WinampPlayer) -> Option<usize> {
    let pending = player.play_next.as_ref()?;
    let songs = showing_song_list(player)?;
    pending.current_index(player.current_view, &songs.items, songs.epoch)
}

/// Whether the pending `Play next` queue names the selected row of the showing
/// song list: [`queued_row`] names that row, so its view, epoch, index, and
/// song id all still match and its index is the selected one. The menu uses
/// this to label the queued row `Cancel play next`; a view, list revision,
/// selection, or row change makes it false. False with no pending queue or off
/// the three song views.
pub(in crate::ui) fn play_next_matches_selection(player: &WinampPlayer) -> bool {
    queued_row(player).is_some_and(|index| {
        showing_song_list(player).is_some_and(|songs| songs.selected() == Some(index))
    })
}

/// Queues the showing song list's row `index` as the next forward step's pick,
/// binding the queue to the showing view, `epoch`, `index`, and that row's
/// `Song::id`, so a later step plays it only while all four still match.
/// Returns `false` and stores nothing when no song list is showing, the
/// list's epoch differs, or `index` has no row. It changes no selection, view,
/// playback, or setting, and schedules no task: the queue is layout-only and
/// not persisted.
pub(in crate::ui) fn queue_play_next(player: &mut WinampPlayer, epoch: u64, index: usize) -> bool {
    let queued = {
        let Some(songs) = showing_song_list(player) else {
            return false;
        };
        if songs.epoch != epoch {
            return false;
        }
        let Some(song) = songs.items.get(index) else {
            return false;
        };
        PlayNext {
            view: player.current_view,
            epoch,
            index,
            song_id: song.id.clone(),
        }
    };
    player.play_next = Some(queued);
    true
}

/// The browse context menu's `Play next` row: queue the selected row of the
/// showing song list, or clear the queue when that same row is already
/// queued. It resolves the selected index and then writes through
/// [`queue_play_next`] for the set path, so the menu and Jump to File's
/// `Enqueue` bind the queue the same way. A no-op off `Songs`, `All Songs`,
/// and `Recently Played` and with no selected row. It changes no selection,
/// view, playback, or setting, and schedules no task: the queue is layout-only
/// and not persisted.
pub(in crate::ui) fn play_next_selected(player: &mut WinampPlayer) -> Task<Message> {
    if play_next_matches_selection(player) {
        player.play_next = None;
        return Task::none();
    }
    let Some(songs) = showing_song_list(player) else {
        return Task::none();
    };
    let Some(index) = songs.selected() else {
        return Task::none();
    };
    let epoch = songs.epoch;
    queue_play_next(player, epoch, index);
    Task::none()
}
