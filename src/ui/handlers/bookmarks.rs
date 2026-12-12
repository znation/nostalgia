//! The OPTIONS menu's `Bookmarks...` row and its BOOKMARKS panel: listing the
//! saved stream URLs, playing one through the Play URL route, and deleting
//! one from the settings-backed list.

use iced::Task;

use crate::ui::{Message, WinampPlayer};

use super::restore_window_before;

/// The OPTIONS menu's `Bookmarks...` row: flip the BOOKMARKS panel. Opening
/// closes every other transient panel, and while shaded first restores the
/// window, like the other panel toggles; closing only clears the flag. The
/// flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_bookmarks(player: &mut WinampPlayer) -> Task<Message> {
    if player.bookmarks_open {
        player.bookmarks_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.bookmarks_open = true;
    restore_window_before(player, Task::none())
}

/// Remove every entry equal to `url` from [`WinampPlayer::bookmarks`], leaving
/// the other rows in saved order. The shared save point writes the shortened
/// list on the next settings change. Callers decide whether the panel must be
/// open.
fn remove_bookmark(player: &mut WinampPlayer, url: &str) {
    player.bookmarks.retain(|saved| saved != url);
}

/// A BOOKMARKS row's `Delete` button: remove the exact URL through
/// [`remove_bookmark`], leaving the panel open and every other row in saved
/// order. A no-op while the panel is closed.
pub(in crate::ui) fn delete_bookmark(player: &mut WinampPlayer, url: String) -> Task<Message> {
    if !player.bookmarks_open {
        return Task::none();
    }
    remove_bookmark(player, &url);
    Task::none()
}

/// Empty [`WinampPlayer::bookmarks`] in one step. Callers decide whether the
/// panel must be open; the shared save point writes the empty list on the next
/// settings change.
fn clear_saved_bookmarks(player: &mut WinampPlayer) {
    player.bookmarks.clear();
}

/// The BOOKMARKS panel's `Clear all` button: empty the saved stream list in
/// one press, leaving the panel open on its `No bookmarks` note. Playback and
/// every other panel are untouched. A no-op while the panel is closed.
pub(in crate::ui) fn clear_bookmarks(player: &mut WinampPlayer) -> Task<Message> {
    if !player.bookmarks_open {
        return Task::none();
    }
    clear_saved_bookmarks(player);
    Task::none()
}

/// The remote `clear-bookmarks` command: empty the saved stream list through
/// [`clear_saved_bookmarks`] without reading or touching the BOOKMARKS panel,
/// so it works while the panel is closed and leaves an open panel open on
/// `No bookmarks`. Playback, the Play URL panel and its box, the last-played
/// URL, and every other setting are untouched; an already-empty list is a
/// no-op.
pub(in crate::ui) fn clear_bookmarks_remote(player: &mut WinampPlayer) -> Task<Message> {
    clear_saved_bookmarks(player);
    Task::none()
}

/// The remote `delete-bookmark` command: remove the trimmed URL through
/// [`remove_bookmark`] without reading or touching the BOOKMARKS panel, so it
/// works while the panel is closed and leaves an open panel open. A blank URL
/// is a silent no-op.
pub(in crate::ui) fn delete_bookmark_remote(player: &mut WinampPlayer, url: &str) -> Task<Message> {
    let url = url.trim();
    if url.is_empty() {
        return Task::none();
    }
    remove_bookmark(player, url);
    Task::none()
}
