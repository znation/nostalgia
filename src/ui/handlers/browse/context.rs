//! The browse row's right-click context menu: the right press that selects a
//! row and opens the menu, the menu rows the showing level offers, and the
//! action that closes the menu and runs the chosen row's existing message.
//!
//! Nothing here performs work of its own. Selecting reuses the same
//! `BrowseList::select_row` the left press goes through, and every menu action
//! closes the panel and re-dispatches the existing browse message for that
//! action, so a menu row and the view's own control cannot drift.

use iced::Task;

use crate::ui::browse::BrowseList;
use crate::ui::message::{BrowseContextAction, BrowseContextRow};
use crate::ui::{CurrentView, Message, PlayNext, WinampPlayer};

use super::showing_list;
use crate::ui::handlers::restore_window_before;
use crate::ui::handlers::save_list::saveable_songs;

/// Whether the showing level's rows are songs: the three lists
/// `WinampPlayer::file_info_track` resolves a selected song from.
fn rows_are_songs(view: &CurrentView) -> bool {
    matches!(
        view,
        CurrentView::Songs | CurrentView::AllSongs | CurrentView::RecentlyPlayed
    )
}

/// Whether the showing level's rows are albums: the three lists whose rows
/// open an album's songs and so offer the menu's direct `Play album` row.
fn rows_are_albums(view: &CurrentView) -> bool {
    matches!(
        view,
        CurrentView::Albums | CurrentView::AllAlbums | CurrentView::RecentlyAdded
    )
}

/// Whether the showing level's rows are groups: the three lists whose rows
/// open an in-memory group's songs and so offer the menu's direct play row.
fn rows_are_groups(view: &CurrentView) -> bool {
    matches!(
        view,
        CurrentView::Genres | CurrentView::Years | CurrentView::Composers
    )
}

/// The direct play row's label on a group level: `Play genre`, `Play year`,
/// or `Play composer`, naming the kind of row the menu was opened on. Only
/// called for the three levels [`rows_are_groups`] names.
fn play_group_label(view: &CurrentView) -> &'static str {
    match view {
        CurrentView::Genres => "Play genre",
        CurrentView::Years => "Play year",
        CurrentView::Composers => "Play composer",
        other => unreachable!("{other:?} is not a group level"),
    }
}

/// The add-to-list row's label on a group level: `Add genre to list`,
/// `Add year to list`, or `Add composer to list`, naming the kind of row the
/// menu was opened on. Only called for the three levels [`rows_are_groups`]
/// names.
fn add_group_label(view: &CurrentView) -> &'static str {
    match view {
        CurrentView::Genres => "Add genre to list",
        CurrentView::Years => "Add year to list",
        CurrentView::Composers => "Add composer to list",
        other => unreachable!("{other:?} is not a group level"),
    }
}

/// The saved-list rows a Playlists context menu may draw: `Rename list` and
/// `Delete list` always, plus `Move list up` and `Move list down` only where a
/// neighbour exists in stored order, and `Move list to top` and `Move list to
/// bottom` only where the one-place row does not already reach that edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) struct SavedListActions {
    /// The selected saved list has an earlier saved list to swap with.
    pub can_move_up: bool,
    /// The selected saved list has a later saved list to swap with.
    pub can_move_down: bool,
    /// The selected saved list has at least two earlier saved lists.
    pub can_move_to_top: bool,
    /// The selected saved list has at least two later saved lists.
    pub can_move_to_bottom: bool,
}

/// The selected browse row's row-move rows: each flag is true when that move
/// would change the row order, so the menu draws only a row that does
/// something. A one-place move is offered whenever a neighbour exists; a
/// to-edge move only when the row is more than one place from that edge,
/// because otherwise the one-place row already covers the same move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) struct RowMoveActions {
    /// The selected row has an earlier row to move above.
    pub can_move_up: bool,
    /// The selected row has a later row to move below.
    pub can_move_down: bool,
    /// The selected row has at least two earlier rows to move above.
    pub can_move_to_top: bool,
    /// The selected row has at least two later rows to move below.
    pub can_move_to_bottom: bool,
}

/// Reads `list`'s selected row and row count for the context menu's row-move
/// rows, without cloning the list. `None` while the list is loading or failed,
/// or when nothing is selected: every row move is a no-op there.
fn row_move_actions_for<T>(list: &BrowseList<T>) -> Option<RowMoveActions> {
    if list.loading || list.error.is_some() {
        return None;
    }
    let index = list.selected()?;
    let len = list.items.len();
    Some(RowMoveActions {
        can_move_up: index > 0,
        can_move_down: index + 1 < len,
        can_move_to_top: index > 1,
        can_move_to_bottom: index + 2 < len,
    })
}

/// The showing list's row-move rows for the context menu, or `None` when the
/// list is loading, failed, or has no selected row. The match mirrors
/// `showing_list`'s view-to-list mapping, so the menu reads exactly the list
/// the Alt chords and the remote `move-row-*` commands move.
pub(in crate::ui) fn row_move_actions(player: &WinampPlayer) -> Option<RowMoveActions> {
    match player.current_view {
        CurrentView::Artists => row_move_actions_for(&player.artists),
        CurrentView::Albums => row_move_actions_for(&player.albums),
        CurrentView::Songs => row_move_actions_for(&player.songs),
        CurrentView::AllSongs => row_move_actions_for(&player.all_songs),
        CurrentView::AllAlbums => row_move_actions_for(&player.all_albums),
        CurrentView::RecentlyAdded => row_move_actions_for(&player.recently_added),
        CurrentView::RecentlyPlayed => row_move_actions_for(&player.recently_played),
        CurrentView::Playlists => row_move_actions_for(&player.playlists),
        CurrentView::Genres => row_move_actions_for(&player.genres),
        CurrentView::Years => row_move_actions_for(&player.years),
        CurrentView::Composers => row_move_actions_for(&player.composers),
    }
}

/// The context menu's rows for the browse level `view`: `Open` and `Reload` on
/// every level, plus the edits that only make sense on the list the user can
/// reorder or empty. `Artists` adds `Play artist` directly after `Open`, the
/// direct play of every song on the artist's albums. The three album levels
/// (`Albums`, `All Albums`, and `RecentlyAdded`) add `Play album` directly
/// after `Open`, the direct play of the row the menu was opened on; the
/// Playlists level adds `Play list` there for a library playlist row and a
/// saved list's sentinel row, loading that list's songs and starting the first;
/// a saved-list sentinel row also draws `Add list to list` directly after
/// `Play list`, opening the `ADD TO LIST` panel for that saved list's stored
/// ids without opening or playing it. When `saved_lists_exist` says at least
/// one saved list exists,
/// `Add artist to list` follows `Play artist` on `Artists`, and
/// `Add album to list` follows `Play album` on the album levels, loading that
/// artist's or album's songs and opening the `ADD TO LIST` panel instead of
/// playing. The
/// group levels (`Genres`, `Years`, and `Composers`) add `Play genre`,
/// `Play year`, or `Play composer` directly after `Open`, the direct play of
/// every song in the row's in-memory group. When `saved_lists_exist` says at
/// least one saved list exists, `Add genre to list`, `Add year to list`, or
/// `Add composer to list` follows that play row, opening the `ADD TO LIST`
/// panel for the group's already-loaded songs instead of playing. The song
/// lists also get `File info`
/// for the row the menu
/// was opened on. Only the shared songs buffer (`CurrentView::Songs`) gets
/// `Remove`, `Crop`, `Clear`, and `Remove duplicates` — the same levels
/// `handlers::browse::ordering::remove_selected`, `crop_to_selected`,
/// `remove_all`, and `remove_duplicates` restrict those actions to. `Crop`
/// directly follows `Remove` and keeps only the selected row, shortening the
/// showing saved list to that song when the rows came from one. `Save list`
/// follows the save guard
/// (`save_list::can_save_showing_list`) on all three song levels, so it is
/// drawn only where its handler acts on the showing list (its own guards still
/// apply). When `saved_lists_exist`
/// says at least one saved list exists, `Add to list` follows it on those same
/// song levels, and `Add all to list` follows `Add to list`; with no saved list
/// the append has nowhere to go, so both rows are absent. On those same song
/// levels `Play next` follows `File info`, labelled
/// `Cancel play next` when `queued_here` says the selected row is already the
/// pending queue's row, so that row toggles the queue off. The Playlists
/// level, when `saved_list` names a saved list's sentinel row, adds
/// `Rename list` and `Delete list` between `Open` and `Sort`, and draws
/// `Move list up` after `Rename list`, then `Move list down`, `Move list to
/// top`, and `Move list to bottom` before `Delete list` according to its flags;
/// a library playlist row never draws any of them,
/// because the library integration is read-only. The selected row's
/// `Move row up`, `Move row down`, `Move row to top`, and `Move row to bottom`
/// follow `Add all to list` and precede `Sort` when `row_move` offers them; the
/// caller passes `None` for a saved-list sentinel row, so its persistent
/// `Move list up`/`Move list down` rows never share the menu with the generic
/// row moves. Pure, and shared with the view, so the panel draws exactly the
/// actions the handler runs for the showing level.
pub(in crate::ui) fn context_rows_for(
    view: &CurrentView,
    saved_list: Option<SavedListActions>,
    saved_lists_exist: bool,
    queued_here: bool,
    row_move: Option<RowMoveActions>,
) -> Vec<BrowseContextRow> {
    let songs_level = matches!(view, CurrentView::Songs);
    let mut rows = vec![BrowseContextRow {
        label: "Open",
        action: BrowseContextAction::Open,
    }];
    if matches!(view, CurrentView::Artists) {
        rows.push(BrowseContextRow {
            label: "Play artist",
            action: BrowseContextAction::PlayArtist,
        });
        if saved_lists_exist {
            rows.push(BrowseContextRow {
                label: "Add artist to list",
                action: BrowseContextAction::AddArtistToList,
            });
        }
    }
    if matches!(view, CurrentView::Playlists) {
        rows.push(BrowseContextRow {
            label: "Play list",
            action: BrowseContextAction::PlayList,
        });
        if saved_list.is_some() {
            rows.push(BrowseContextRow {
                label: "Add list to list",
                action: BrowseContextAction::AddListToList,
            });
        }
    }
    if rows_are_groups(view) {
        rows.push(BrowseContextRow {
            label: play_group_label(view),
            action: BrowseContextAction::PlayGroup,
        });
        if saved_lists_exist {
            rows.push(BrowseContextRow {
                label: add_group_label(view),
                action: BrowseContextAction::AddGroupToList,
            });
        }
    }
    if rows_are_albums(view) {
        rows.push(BrowseContextRow {
            label: "Play album",
            action: BrowseContextAction::PlayAlbum,
        });
        if saved_lists_exist {
            rows.push(BrowseContextRow {
                label: "Add album to list",
                action: BrowseContextAction::AddAlbumToList,
            });
        }
    }
    if rows_are_songs(view) {
        rows.push(BrowseContextRow {
            label: "File info",
            action: BrowseContextAction::FileInfo,
        });
        rows.push(BrowseContextRow {
            label: if queued_here {
                "Cancel play next"
            } else {
                "Play next"
            },
            action: BrowseContextAction::PlayNext,
        });
    }
    if songs_level {
        rows.extend(
            [
                ("Remove", BrowseContextAction::Remove),
                ("Crop", BrowseContextAction::Crop),
                ("Clear", BrowseContextAction::Clear),
                ("Remove duplicates", BrowseContextAction::RemoveDuplicates),
            ]
            .map(|(label, action)| BrowseContextRow { label, action }),
        );
    }
    if rows_are_songs(view) {
        rows.push(BrowseContextRow {
            label: "Save list",
            action: BrowseContextAction::SaveList,
        });
        if saved_lists_exist {
            rows.push(BrowseContextRow {
                label: "Add to list",
                action: BrowseContextAction::AddToList,
            });
            rows.push(BrowseContextRow {
                label: "Add all to list",
                action: BrowseContextAction::AddAllToList,
            });
        }
    }
    if let Some(saved_list) = saved_list.filter(|_| matches!(view, CurrentView::Playlists)) {
        rows.push(BrowseContextRow {
            label: "Rename list",
            action: BrowseContextAction::RenameList,
        });
        if saved_list.can_move_up {
            rows.push(BrowseContextRow {
                label: "Move list up",
                action: BrowseContextAction::MoveListUp,
            });
        }
        if saved_list.can_move_down {
            rows.push(BrowseContextRow {
                label: "Move list down",
                action: BrowseContextAction::MoveListDown,
            });
        }
        if saved_list.can_move_to_top {
            rows.push(BrowseContextRow {
                label: "Move list to top",
                action: BrowseContextAction::MoveListToTop,
            });
        }
        if saved_list.can_move_to_bottom {
            rows.push(BrowseContextRow {
                label: "Move list to bottom",
                action: BrowseContextAction::MoveListToBottom,
            });
        }
        rows.push(BrowseContextRow {
            label: "Delete list",
            action: BrowseContextAction::DeleteList,
        });
    }
    if let Some(row_move) = row_move {
        if row_move.can_move_up {
            rows.push(BrowseContextRow {
                label: "Move row up",
                action: BrowseContextAction::MoveRowUp,
            });
        }
        if row_move.can_move_down {
            rows.push(BrowseContextRow {
                label: "Move row down",
                action: BrowseContextAction::MoveRowDown,
            });
        }
        if row_move.can_move_to_top {
            rows.push(BrowseContextRow {
                label: "Move row to top",
                action: BrowseContextAction::MoveRowToTop,
            });
        }
        if row_move.can_move_to_bottom {
            rows.push(BrowseContextRow {
                label: "Move row to bottom",
                action: BrowseContextAction::MoveRowToBottom,
            });
        }
    }
    rows.push(BrowseContextRow {
        label: "Sort",
        action: BrowseContextAction::Sort,
    });
    rows.push(BrowseContextRow {
        label: "Reload",
        action: BrowseContextAction::Reload,
    });
    rows
}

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
    Task::none()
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
/// names one: its `current_index` in [`saveable_songs`] under
/// [`WinampPlayer::current_view`], the same gate `queue_play_next` writes
/// through. `None` with no pending queue, off the three song views, or when a
/// view, list epoch, index, or song id no longer matches. The context menu's
/// `Cancel play next` label and the browse list's `Next` marker both read
/// this one definition; it changes no state.
pub(in crate::ui) fn queued_row(player: &WinampPlayer) -> Option<usize> {
    let pending = player.play_next.as_ref()?;
    let songs = saveable_songs(player)?;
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
        saveable_songs(player).is_some_and(|songs| songs.selected() == Some(index))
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
        let Some(songs) = saveable_songs(player) else {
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
    let Some(songs) = saveable_songs(player) else {
        return Task::none();
    };
    let Some(index) = songs.selected() else {
        return Task::none();
    };
    let epoch = songs.epoch;
    queue_play_next(player, epoch, index);
    Task::none()
}
