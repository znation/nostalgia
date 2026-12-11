//! The library search box's handlers: each keystroke, Ctrl+F focus, the Clear
//! button, the submitted query, and the remote `search` and `catalog-search`
//! commands, which submit through the same two paths.
//!
//! The search replaces the shared songs buffer, so it uses the same
//! clear-before-fetch path as the browse navigation in the parent [`super`]
//! module and delegates its active Clear case to [`super::lists::back`].

use std::future::Future;

use iced::Task;

use super::lists::back;
use super::{fetch_level_at_top, switch_view};
use crate::apple_music::{AppleMusicError, AppleMusicService};
use crate::library::Song;
use crate::ui::views;
use crate::ui::{CurrentView, Message, WinampPlayer};

/// The library search box: each keystroke is stored here and the search box
/// renders it back.
pub(in crate::ui) fn search_changed(player: &mut WinampPlayer, text: String) -> Task<Message> {
    player.search_query = text;
    Task::none()
}

/// Ctrl+F was pressed: move keyboard focus to the library search box through
/// its `views::BROWSE_SEARCH_ID` widget id. The handler mutates no state and
/// submits nothing; typing into the focused box then edits the query exactly
/// as a click does. In shade mode the box is not in the widget tree, so the
/// focus operation finds no matching focusable and the key is a no-op.
pub(in crate::ui) fn focus_search() -> Task<Message> {
    iced::widget::operation::focus(views::BROWSE_SEARCH_ID)
}

/// The Clear button beside the search box: empty the typed query and, when a
/// search is showing, leave it exactly as Back does.
///
/// Reusing [`back`] for the active case is what makes it identical to the
/// Back button: it deactivates the search, switches to Artists, restores the
/// artists list's library order, and snaps the list to its top. The inactive
/// case mutates only the query, so it schedules no fetch or scroll. Neither
/// case refetches or clears any browse rows, and neither touches playback.
pub(in crate::ui) fn clear_search(player: &mut WinampPlayer) -> Task<Message> {
    player.search_query.clear();
    if player.search_active {
        back(player)
    } else {
        Task::none()
    }
}

/// The library search box submitted: take the stored text when Enter is
/// pressed and replace the songs list with the search results.
pub(in crate::ui) fn search_submitted(player: &mut WinampPlayer) -> Task<Message> {
    submit_search(
        player,
        "searching the library for",
        |service, query| async move { service.search_songs(&query).await },
    )
}

/// The `Search catalog` button beside the Clear button: take the same stored
/// text and replace the songs list with the *catalog* matches instead of the
/// library's, through the identical fetch path.
pub(in crate::ui) fn catalog_search_submitted(player: &mut WinampPlayer) -> Task<Message> {
    submit_search(
        player,
        "searching the catalog for",
        |service, query| async move { service.search_catalog_songs(&query).await },
    )
}

/// A remote `search` command: store the query in the box and submit through
/// the box's own handler, so the remote route fetches the same songs, switches
/// to the same view, and reports a failure the same way Enter does.
pub(in crate::ui) fn search_remote(player: &mut WinampPlayer, query: String) -> Task<Message> {
    player.search_query = query;
    search_submitted(player)
}

/// A remote `catalog-search` command: store the query in the box and submit
/// through the `Search catalog` button's own handler.
pub(in crate::ui) fn catalog_search_remote(
    player: &mut WinampPlayer,
    query: String,
) -> Task<Message> {
    player.search_query = query;
    catalog_search_submitted(player)
}

/// What both submits share: a blank query is a no-op (the service would only
/// reject it, and issuing the fetch would turn the empty box into an error
/// report), and a non-blank one switches to the songs view, marks the list as
/// a search's results, and replaces the shared songs buffer through the same
/// clear-before-fetch path the navigation handlers use, so a press during the
/// fetch cannot resolve against the replaced rows.
fn submit_search<F, Fut>(player: &mut WinampPlayer, what: &str, call: F) -> Task<Message>
where
    F: FnOnce(AppleMusicService, String) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Vec<Song>, AppleMusicError>> + Send + 'static,
{
    let query = player.search_query.trim().to_string();
    if query.is_empty() {
        return Task::none();
    }
    player.search_query = query.clone();
    switch_view(player, CurrentView::Songs);
    player.search_active = true;
    fetch_level_at_top(
        &mut player.songs,
        &player.apple_music_service,
        format!("{what} {query:?}"),
        move |service| call(service, query),
        Message::SongsLoaded,
        Message::SongsLoadFailed,
    )
}
