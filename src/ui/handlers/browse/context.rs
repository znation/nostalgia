//! The browse row's right-click context menu: the right press that selects a
//! row and opens the menu, the menu rows the showing level offers, and the
//! action that closes the menu and runs the chosen row's existing message.
//!
//! Nothing here performs work of its own. Selecting reuses the same
//! `BrowseList::select_row` the left press goes through, and every menu action
//! closes the panel and re-dispatches the message the browse button row's
//! matching button publishes, so a menu row and that button cannot drift.

use iced::Task;

use crate::ui::message::{BrowseContextAction, BrowseContextRow};
use crate::ui::{CurrentView, Message, WinampPlayer};

use super::showing_list;

/// Whether the showing level's rows are songs: the three lists
/// `WinampPlayer::file_info_track` resolves a selected song from.
fn rows_are_songs(view: &CurrentView) -> bool {
    matches!(
        view,
        CurrentView::Songs | CurrentView::AllSongs | CurrentView::RecentlyPlayed
    )
}

/// The context menu's rows for the browse level `view`: `Open` and `Reload` on
/// every level, plus the edits that only make sense on the list the user can
/// reorder or empty. The song lists also get `File info` for the row the menu
/// was opened on. Only the shared songs buffer (`CurrentView::Songs`) gets
/// `Remove` and `Clear` — the same levels
/// `handlers::browse::ordering::remove_selected` and `remove_all` restrict
/// those two buttons to. `Save list` follows the save guard
/// (`save_list::can_save_showing_list`) on all three song levels, so a menu
/// row is never drawn where its message would be a no-op. When `saved_lists_exist`
/// says at least one saved list exists, `Add to list` follows it on those same
/// song levels; with no saved list the append has nowhere to go, so the row is
/// absent. The Playlists
/// level, when `saved_playlist_selected` says the menu was opened on a saved
/// list's sentinel row, adds `Rename list` and `Delete list` between `Open`
/// and `Sort`; a library playlist row never draws either, because the library
/// integration is read-only. Pure, and shared with the view, so the panel
/// draws exactly the actions the handler runs for the showing level.
pub(in crate::ui) fn context_rows_for(
    view: &CurrentView,
    saved_playlist_selected: bool,
    saved_lists_exist: bool,
) -> Vec<BrowseContextRow> {
    let songs_level = matches!(view, CurrentView::Songs);
    let mut rows = vec![BrowseContextRow {
        label: "Open",
        action: BrowseContextAction::Open,
    }];
    if rows_are_songs(view) {
        rows.push(BrowseContextRow {
            label: "File info",
            action: BrowseContextAction::FileInfo,
        });
    }
    if songs_level {
        rows.extend(
            [
                ("Remove", BrowseContextAction::Remove),
                ("Clear", BrowseContextAction::Clear),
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
        }
    }
    if matches!(view, CurrentView::Playlists) && saved_playlist_selected {
        rows.extend(
            [
                ("Rename list", BrowseContextAction::RenameList),
                ("Delete list", BrowseContextAction::DeleteList),
            ]
            .map(|(label, action)| BrowseContextRow { label, action }),
        );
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
        BrowseContextAction::FileInfo => Message::ToggleFileInfo,
        BrowseContextAction::Remove => Message::RemoveSelectedBrowse,
        BrowseContextAction::Clear => Message::RemoveAllBrowse,
        BrowseContextAction::RenameList => Message::RenameSelectedSavedList,
        BrowseContextAction::DeleteList => Message::DeleteSelectedSavedList,
        BrowseContextAction::Sort => Message::ToggleSortMenu,
        BrowseContextAction::SaveList => Message::ToggleSaveList,
        BrowseContextAction::AddToList => Message::AddToListSelected,
        BrowseContextAction::Reload => Message::ReloadLibrary,
    };
    Task::done(message)
}
