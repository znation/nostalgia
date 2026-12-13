//! The rows each browse level offers in its right-click menu, and the
//! capability structs that gate its move rows.

use crate::ui::browse::BrowseList;
use crate::ui::message::{BrowseContextAction, BrowseContextRow};
use crate::ui::{CurrentView, WinampPlayer};

use super::super::browse_row_kind;

/// The direct play row's label on a group level: `Play genre`, `Play year`,
/// or `Play composer`, naming the kind of row the menu was opened on. Only
/// called for the three group levels `BrowseRowKind::Groups` names.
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
/// menu was opened on. Only called for the three group levels
/// `BrowseRowKind::Groups` names.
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
    if !list.is_loaded() {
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
    if browse_row_kind(view).is_groups() {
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
    if browse_row_kind(view).is_albums() {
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
    if browse_row_kind(view).is_songs() {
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
    if browse_row_kind(view).is_songs() {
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
