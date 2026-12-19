//! The OPTIONS menu's `Bookmarks...` row and its BOOKMARKS panel: listing the
//! saved stream URLs, playing one through the Play URL route, deleting
//! one from the settings-backed list, and the keyboard row navigation — Up,
//! Down, Enter, and Delete — that drives the same routes the row buttons do.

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
    player.bookmarks_selected = 0;
    restore_window_before(player, Task::none())
}

/// Move the BOOKMARKS panel highlight up, clamping at the first row; a closed
/// panel or an empty list ignores it.
pub(in crate::ui) fn bookmarks_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    if player.bookmarks_open && !player.bookmarks.is_empty() {
        player.bookmarks_selected = player.bookmarks_selected.saturating_sub(1);
    }
    Task::none()
}

/// Move the BOOKMARKS panel highlight down, clamping at the last saved row;
/// a closed panel or an empty list ignores it.
pub(in crate::ui) fn bookmarks_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    if player.bookmarks_open && !player.bookmarks.is_empty() {
        let last = player.bookmarks.len() - 1;
        player.bookmarks_selected = player.bookmarks_selected.saturating_add(1).min(last);
    }
    Task::none()
}

/// Invoke the highlighted BOOKMARKS row through its own mouse message while
/// the panel is open: the URL at the index publishes [`Message::PlayUrlRemote`]
/// — the row's play button's message — re-dispatched through `update`, so the
/// keyboard route is exactly the click route. An index past the drawn rows — a
/// stale one a shrunken list left behind — runs nothing and leaves the panel
/// open.
pub(in crate::ui) fn bookmarks_selection_activate(player: &mut WinampPlayer) -> Task<Message> {
    if !player.bookmarks_open {
        return Task::none();
    }
    match player.bookmarks.get(player.bookmarks_selected) {
        Some(url) => crate::ui::update(player, Message::PlayUrlRemote(url.clone())),
        None => Task::none(),
    }
}

/// Remove the highlighted BOOKMARKS row through the same message its `Delete`
/// button publishes, then clamp the highlight to the list's new last index —
/// the row that shifted into the deleted row's place, or the new last row when
/// the deleted row was last. An index past the drawn rows runs nothing, and
/// deleting the final entry leaves the panel open on its `No bookmarks` note
/// with the highlight back at the first row.
pub(in crate::ui) fn bookmarks_selection_delete(player: &mut WinampPlayer) -> Task<Message> {
    if !player.bookmarks_open {
        return Task::none();
    }
    let Some(url) = player.bookmarks.get(player.bookmarks_selected).cloned() else {
        return Task::none();
    };
    let task = crate::ui::update(player, Message::DeleteBookmark(url));
    player.bookmarks_selected = player
        .bookmarks_selected
        .min(player.bookmarks.len().saturating_sub(1));
    task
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
