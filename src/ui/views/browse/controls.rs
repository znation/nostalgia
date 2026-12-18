//! The browse controls drawn above every list: the library search box and its
//! Clear and `Search catalog` buttons, and the toolbar buttons that switch
//! flat lists, navigate back, retry, and open or sort the showing list.
//!
//! The per-level list views these controls sit above live in the parent
//! module; every builder here is pure like those, turning no state into an
//! `Element` and knowing nothing about `WinampPlayer` or the update loop.

use iced::{Element, Length, widget::Row};

use crate::ui::Message;

use super::super::{chrome_text_input, labeled_button};

/// The browse view's Back button, stepping the hierarchy one level up: Songs
/// returns to the list it was opened from (Albums, All Albums, or Playlists),
/// while a library-search result and every other level return to Artists.
/// Rendered only where [`super::can_go_back`] is true; the update loop turns the
/// pressed message into the view change.
pub fn view_back_button() -> Element<'static, Message> {
    labeled_button("Back", Message::Back).into()
}

/// The browse view's Top button, returning the current list to its first row.
/// Rendered above every browse level; the update loop turns the pressed
/// message into a snap-to-top operation on [`super::BROWSE_LIST_ID`].
pub fn view_top_button() -> Element<'static, Message> {
    labeled_button("Top", Message::ScrollBrowseToTop).into()
}

/// The browse view's Sort button: open the transient Sort panel listing the
/// fields the showing level can reorder by. Rendered above every browse level
/// beside Top; the update loop's `ToggleSortMenu` arm opens the panel, and its
/// rows publish `SortFieldSelected`, which reorders that level's list and bumps
/// its epoch. The button itself reorders nothing.
pub fn view_sort_button() -> Element<'static, Message> {
    labeled_button("Sort", Message::ToggleSortMenu).into()
}

/// The browse view's Save list button: open the naming panel that saves the
/// showing song list's song ids under a name the Playlists view reopens.
/// Saves the shared `Songs` list and the flat All Songs and Recently Played
/// lists. Rendered above every browse level beside Top, Sort, and Reload; the
/// update loop's `ToggleSaveList` arm is a no-op on every other level and
/// while the showing list is empty, loading, or failed, exactly like Sort's
/// no-ops.
pub fn view_save_list_button() -> Element<'static, Message> {
    labeled_button("Save list", Message::ToggleSaveList).into()
}

/// The browse view's Reload button, refetching the library's top-level
/// artists list and returning to the Artists view. Rendered above every browse
/// level beside Top and Sort; the update loop's `ReloadLibrary` arm clears an
/// active search, switches the view, and re-issues the artists fetch through
/// the same path Retry uses, leaving the typed search text, playback, and the
/// other browse lists alone.
pub fn view_reload_button() -> Element<'static, Message> {
    labeled_button("Reload", Message::ReloadLibrary).into()
}

/// The browse view's Open button: open the row selected in the showing list
/// through the same artist/album/track/playlist action a second press
/// dispatches. Rendered above every browse level; with nothing selected the
/// update loop's `OpenSelected` arm is a no-op.
pub fn view_open_button() -> Element<'static, Message> {
    labeled_button("Open", Message::OpenSelected).into()
}

/// The Top, Sort, Reload, and Save list buttons as one row, so Sort, Reload,
/// and Save list render beside Top rather than on the row below it, as
/// docs/usage.md and the Browse row order invariant promise. Rendered above every
/// browse level; Reload refetches the artists list and returns to Artists.
pub fn view_browse_nav_buttons() -> Element<'static, Message> {
    Row::new()
        .push(view_top_button())
        .push(view_sort_button())
        .push(view_reload_button())
        .push(view_save_list_button())
        .into()
}

/// The Artists view's All Songs button, opening the flat whole-library list.
/// Rendered only on the Artists view; the update loop's `ShowAllSongs` arm
/// switches to `CurrentView::AllSongs` and issues the fetch.
pub fn view_all_songs_button() -> Element<'static, Message> {
    labeled_button("All Songs", Message::ShowAllSongs).into()
}

/// The Artists view's All Albums button, opening the flat whole-library album
/// list. Rendered only on the Artists view, beside the All Songs button; the
/// update loop's `ShowAllAlbums` arm switches to `CurrentView::AllAlbums` and
/// issues the fetch.
pub fn view_all_albums_button() -> Element<'static, Message> {
    labeled_button("All Albums", Message::ShowAllAlbums).into()
}

/// The Artists view's Recently Played button, opening the user's recently
/// played songs. Rendered only on the Artists view; the update loop's
/// `ShowRecentlyPlayed` arm switches to `CurrentView::RecentlyPlayed` and
/// issues the fetch.
pub fn view_recently_played_button() -> Element<'static, Message> {
    labeled_button("Recently Played", Message::ShowRecentlyPlayed).into()
}

/// The Artists view's Recently Added button, opening the library's recently
/// added albums. Rendered only on the Artists view; the update loop's
/// `ShowRecentlyAdded` arm switches to `CurrentView::RecentlyAdded` and
/// issues the fetch.
pub fn view_recently_added_button() -> Element<'static, Message> {
    labeled_button("Recently Added", Message::ShowRecentlyAdded).into()
}

/// The Artists view's Composers button, opening the library's composer list.
/// The update loop's `ShowComposers` arm switches to `CurrentView::Composers`.
pub fn view_composers_button<'a>() -> Element<'a, Message> {
    labeled_button("Composers", Message::ShowComposers).into()
}

/// The Artists view's Years button, opening the library's release-year list.
/// The update loop's `ShowYears` arm switches to `CurrentView::Years`.
pub fn view_years_button<'a>() -> Element<'a, Message> {
    labeled_button("Years", Message::ShowYears).into()
}

/// The Artists view's Genres button, opening the library's genre list. The
/// update loop's `ShowGenres` arm switches to `CurrentView::Genres`.
pub fn view_genres_button() -> Element<'static, Message> {
    labeled_button("Genres", Message::ShowGenres).into()
}

/// The Artists view's Playlists button, opening the library's playlist list.
/// Rendered only on the Artists view, beside the All Songs and All Albums
/// buttons; the update loop's `ShowPlaylists` arm switches to
/// `CurrentView::Playlists` and issues the fetch.
pub fn view_playlists_button() -> Element<'static, Message> {
    labeled_button("Playlists", Message::ShowPlaylists).into()
}

/// The Artists view's eight flat-list entry points as one toolbar row: All
/// Songs, All Albums, Playlists, Genres, Years, Composers, Recently Added, and
/// Recently Played. Rendered only on the Artists view; the update loop's
/// `Show*` arms switch the view and issue the fetch. One row rather than eight
/// stacked rows keeps the first launch's docked library — three artist rows,
/// their footer, and the compact transport strip — inside the fixed 1024×768
/// window while the equalizer is open.
pub fn view_flat_list_buttons() -> Element<'static, Message> {
    Row::new()
        .push(view_all_songs_button())
        .push(view_all_albums_button())
        .push(view_playlists_button())
        .push(view_genres_button())
        .push(view_years_button())
        .push(view_composers_button())
        .push(view_recently_added_button())
        .push(view_recently_played_button())
        .into()
}

/// The browse panel's Retry button, re-running the showing list's own fetch
/// after it failed. Rendered only where [`super::can_retry_list`] is true; the
/// update loop's `RetryBrowseList` arm clears that list's failure and
/// re-issues its fetch, so the button turns a failed flat list — including
/// the startup artists fetch — into an in-place retry.
pub fn view_retry_button() -> Element<'static, Message> {
    labeled_button("Retry", Message::RetryBrowseList).into()
}

/// The stable id of the library search box's text input, so
/// [`Message::FocusSearch`] can move keyboard focus there with iced's focus
/// operation without the box being rebuilt.
pub const BROWSE_SEARCH_ID: &str = "nostalgia-search-box";

/// The library search box shown above the browse list: an iced text input with
/// the `Search library` placeholder and the [`BROWSE_SEARCH_ID`] widget id.
/// Typing emits [`Message::SearchChanged`] so the player stores the box's text;
/// pressing Enter emits the payload-free [`Message::SearchSubmitted`], which the
/// update loop resolves against that stored text into a library search.
/// Rendered on every browse screen in normal mode, so a search can be started
/// from any level of the hierarchy and Ctrl+F can focus it there (shade mode
/// has no search box, so the key is a no-op). The submit message owns no copy
/// of the query, so this per-view builder allocates nothing for the submit
/// path; the text input itself still builds its own value. Pair it with
/// [`view_clear_search_button`] and [`view_catalog_search_button`] through
/// [`view_search_row`].
pub fn view_search_box(query: &str) -> Element<'_, Message> {
    chrome_text_input(
        "Search library",
        query,
        BROWSE_SEARCH_ID,
        Message::SearchChanged,
        Message::SearchSubmitted,
    )
    .into()
}

/// The Clear button beside the library search box: the update loop's
/// [`Message::ClearSearch`] arm empties the typed query and, when a search is
/// showing, returns to the artists list exactly as Back does. Rendered beside
/// the box through [`view_search_row`] on every normal-mode browse level;
/// shade mode builds neither.
pub fn view_clear_search_button() -> Element<'static, Message> {
    labeled_button("Clear", Message::ClearSearch).into()
}

/// The `Search catalog` button beside the Clear button: the update loop's
/// [`Message::CatalogSearchSubmitted`] arm submits the stored query against
/// Apple Music's catalog — the storefront the user token names — through the
/// same fetch path a library search uses, so a song the library does not own
/// can still be found and played. Rendered beside the Clear button through
/// [`view_search_row`] on every normal-mode browse level; shade mode builds
/// neither.
pub fn view_catalog_search_button() -> Element<'static, Message> {
    labeled_button("Search catalog", Message::CatalogSearchSubmitted).into()
}

/// The search box and its two buttons as one row: the box keeps its
/// [`Length::Fill`] width, and Clear and `Search catalog` follow it at the
/// row's right, Clear first. Rendered on every browse screen in normal mode;
/// shade mode builds no search row.
pub fn view_search_row(query: &str) -> Element<'_, Message> {
    Row::new()
        .width(Length::Fill)
        .push(view_search_box(query))
        .push(view_clear_search_button())
        .push(view_catalog_search_button())
        .into()
}
