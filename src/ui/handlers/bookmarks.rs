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

/// A BOOKMARKS row's `Delete` button: remove the exact URL from
/// [`WinampPlayer::bookmarks`], leaving the panel open and every other row in
/// saved order. A no-op while the panel is closed. The shared save point
/// writes the shortened list on the next settings change.
pub(in crate::ui) fn delete_bookmark(player: &mut WinampPlayer, url: String) -> Task<Message> {
    if !player.bookmarks_open {
        return Task::none();
    }
    player.bookmarks.retain(|saved| saved != &url);
    Task::none()
}
