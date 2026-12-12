//! The browse views — the artist → album → song drill-down and the flat All
//! Songs, All Albums, Playlists, Genres, Years, Composers, Recently Added,
//! and Recently Played lists: the per-level view builders, the search box
//! (tagged with [`BROWSE_SEARCH_ID`] so Ctrl+F can focus it), the Clear
//! button beside it, and the Back, Open, Top, Sort, Reload, Save list,
//! All Songs, All Albums, Playlists, Genres, Years, Composers, Recently
//! Added, Recently Played, and Retry buttons above them. The
//! scrollable list and list builders live in the [`rows`] submodule; the pure
//! wording, row-label, and summary helpers live in [`rows::text`].
//!
//! Every builder is pure — it turns `&[Artist]` / `&[Album]` / `&[Song]` /
//! `&[Playlist]` / `&[Genre]` (or the rows they map to) into an `Element` and
//! knows nothing about `WinampPlayer` or the update loop — so the browse UI is
//! testable without an iced renderer.

use std::borrow::Cow;

use iced::{Element, Length, widget::Row};

use crate::library::{Album, Artist, Playlist, Song};
use crate::ui::composers::Composer;
use crate::ui::genres::Genre;
use crate::ui::song_groups::{SongGroup, group_list_summary};
use crate::ui::years::Year;
use crate::ui::{CurrentView, Message};

use super::{chrome_text_input, labeled_button};

pub(super) mod rows;

use rows::text::{
    album_count_label, artist_list_summary, artist_row, browse_placeholder, playlist_row,
    with_cache_note,
};
use rows::{album_list, list_with_count, scrollable_list, song_list, with_footer};

pub use rows::{BROWSE_LIST_ID, BROWSE_LIST_PADDING, BROWSE_PAGE_HEIGHT, BROWSE_ROW_HEIGHT};

/// The secondary label an artist row caches at load time: the same
/// [`album_count_label`] text the row falls back to composing, exposed so the
/// artists fetch can store it through `BrowseList::store_with_labels` without
/// duplicating the singular/plural wording.
pub(crate) fn artist_album_count_label(artist: &Artist) -> Cow<'static, str> {
    album_count_label(artist.album_count)
}

/// The Artists browse view: one row per artist, in the order given, each
/// selecting its row with [`Message::SelectRow`] carrying the artist's index
/// in the list and the list's `epoch`; pressing the selected row again opens
/// the artist. `labels` holds the album-count text the loaded list cached in
/// the same order as `artists` (see `BrowseList::store_with_labels`); an index
/// without a cached label falls back to composing it. `selected` paints that
/// row's blue bar without adding the `▶` playing marker. `loading` and `error`
/// select the placeholder wording (see [`browse_placeholder`]); a fetch
/// failure wins. Built by [`scrollable_list`] from the [`artist_row`] mapping;
/// a non-empty list also appends its artist-count and album-total footer
/// ([`artist_list_summary`]), which puts the selected artist's album count
/// before the total and, when `note` is present (the offline-cache serve),
/// the cached-library wording.
pub fn view_artists<'a>(
    artists: &'a [Artist],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    let list = scrollable_list(
        artists
            .iter()
            .enumerate()
            .map(|(index, artist)| artist_row(artist, labels.get(index).map(String::as_str))),
        &CurrentView::Artists,
        epoch,
        None,
        selected,
        browse_placeholder(&CurrentView::Artists, loading, error, false),
    );
    if artists.is_empty() {
        list
    } else {
        with_footer(
            list,
            with_cache_note(artist_list_summary(artists, selected), note),
        )
    }
}

/// The Albums browse view: one row per album, in the order given, each
/// selecting its row with [`Message::SelectRow`] (a second press opens it).
/// `titles` and `labels` hold the display titles and formatted running times
/// the loaded list cached in the same order as `albums` (see
/// `BrowseList::store_with_row_text`); an index without a cached title or
/// label falls back to composing that album's title or formatting its
/// duration. `selected` paints that row's blue bar. `loading` and `error`
/// select the placeholder wording (see [`browse_placeholder`]); a fetch
/// failure wins. Built by [`album_list`] from the [`rows::text::album_row`] mapping.
#[allow(clippy::too_many_arguments)]
pub fn view_albums<'a>(
    albums: &'a [Album],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    album_list(
        albums,
        titles,
        labels,
        &CurrentView::Albums,
        epoch,
        selected,
        browse_placeholder(&CurrentView::Albums, loading, error, false),
        note,
    )
}

/// The Songs browse view: one row per song, in the order given, each
/// selecting its row with [`Message::SelectRow`] (a second press plays it);
/// the row whose id is `current_track` is marked as playing and `selected`
/// paints the selected row's blue bar. `titles` and `labels` hold the display
/// titles and formatted lengths the loaded list cached in the same order as
/// `songs` (see `BrowseList::store_with_row_text`); an index without a cached
/// title or label falls back to composing that song's title or formatting its
/// duration. `loading`, `error`, and `search_active` select the placeholder
/// wording (see [`browse_placeholder`]); a fetch failure wins, and a
/// loaded-empty search reads as "no matches" rather than as an empty album.
/// Built by [`song_list`] from the [`rows::text::song_row`] mapping.
#[allow(clippy::too_many_arguments)]
pub fn view_songs<'a>(
    songs: &'a [Song],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    current_track: Option<&str>,
    search_active: bool,
    note: Option<&'a str>,
    queued: Option<usize>,
) -> Element<'a, Message> {
    song_list(
        songs,
        titles,
        labels,
        &CurrentView::Songs,
        epoch,
        selected,
        current_track,
        browse_placeholder(&CurrentView::Songs, loading, error, search_active),
        note,
        queued,
    )
}

/// The All Songs browse view: one row per song in the whole library, in the
/// order given, each selecting its row with [`Message::SelectRow`] (a second
/// press plays it); the row whose id is `current_track` is marked as playing
/// and `selected` paints the selected row's blue bar. `titles` and `labels`
/// are the same cached display-title and formatted-length slices
/// [`view_songs`] takes. It mirrors [`view_songs`] but never shows the search
/// wording, because the flat list is not a search's result. Built by
/// [`song_list`] from the [`rows::text::song_row`] mapping.
#[allow(clippy::too_many_arguments)]
pub fn view_all_songs<'a>(
    songs: &'a [Song],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    current_track: Option<&str>,
    note: Option<&'a str>,
    queued: Option<usize>,
) -> Element<'a, Message> {
    song_list(
        songs,
        titles,
        labels,
        &CurrentView::AllSongs,
        epoch,
        selected,
        current_track,
        browse_placeholder(&CurrentView::AllSongs, loading, error, false),
        note,
        queued,
    )
}

/// The Recently Played browse view: one row per recently played song, most
/// recent first as given. It mirrors [`view_all_songs`] over its own
/// `recently_played` list.
#[allow(clippy::too_many_arguments)]
pub fn view_recently_played<'a>(
    songs: &'a [Song],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    current_track: Option<&str>,
    note: Option<&'a str>,
    queued: Option<usize>,
) -> Element<'a, Message> {
    song_list(
        songs,
        titles,
        labels,
        &CurrentView::RecentlyPlayed,
        epoch,
        selected,
        current_track,
        browse_placeholder(&CurrentView::RecentlyPlayed, loading, error, false),
        note,
        queued,
    )
}

/// The All Albums browse view: one row per album in the whole library, in the
/// order given, each selecting its row with [`Message::SelectRow`] (a second
/// press opens it); `titles` and `labels` are the same cached display-title
/// and formatted-running-time slices [`view_albums`] takes. `selected` paints
/// that row's blue bar. It mirrors [`view_albums`] — album rows carry no
/// current-track marker — but is its own view so its presses resolve against
/// `all_albums` and Back from the songs it opens returns to this list. It
/// never shows the search wording, because the flat list is not a search's
/// result. Built by [`album_list`] from the [`rows::text::album_row`] mapping.
#[allow(clippy::too_many_arguments)]
pub fn view_all_albums<'a>(
    albums: &'a [Album],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    album_list(
        albums,
        titles,
        labels,
        &CurrentView::AllAlbums,
        epoch,
        selected,
        browse_placeholder(&CurrentView::AllAlbums, loading, error, false),
        note,
    )
}

/// The Recently Added browse view: one row per recently added album, newest
/// first as given. It mirrors [`view_all_albums`] over its own
/// `recently_added` list, so Back from the songs it opens returns here.
#[allow(clippy::too_many_arguments)]
pub fn view_recently_added<'a>(
    albums: &'a [Album],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    album_list(
        albums,
        titles,
        labels,
        &CurrentView::RecentlyAdded,
        epoch,
        selected,
        browse_placeholder(&CurrentView::RecentlyAdded, loading, error, false),
        note,
    )
}

/// The Playlists browse view: one row per playlist, in the order given, each
/// selecting its row with [`Message::SelectRow`] (a second press opens it);
/// `selected` paints that row's blue bar. `loading` and `error` select the
/// placeholder wording (see [`browse_placeholder`]); a fetch failure wins.
/// Built by [`scrollable_list`] from the [`playlist_row`] mapping; a non-empty
/// list also appends its item-count footer ([`list_with_count`]).
pub fn view_playlists<'a>(
    playlists: &'a [Playlist],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    list_with_count(
        scrollable_list(
            playlists.iter().map(playlist_row),
            &CurrentView::Playlists,
            epoch,
            None,
            selected,
            browse_placeholder(&CurrentView::Playlists, loading, error, false),
        ),
        playlists.len(),
        "playlist",
        "playlists",
        note,
    )
}

/// Builds a Genres, Years, or Composers list: one row per group, each beside
/// its cached song-count label (an index without one shows none), under the
/// count-and-time footer ([`group_list_summary`], which includes the selected
/// group's playing time) for `view` (`epoch`,
/// `selected`, `loading`, `error` and the nouns are the list's epoch and
/// selection, loading flag and error, and singular and plural noun). An empty
/// list returns only its placeholder.
fn grouped_list<'a>(
    groups: &'a [SongGroup],
    labels: &'a [String],
    view: &CurrentView,
    (epoch, selected): (u64, Option<usize>),
    (loading, error): (bool, Option<&'a str>),
    note: Option<&'a str>,
    (singular, plural): (&'static str, &'static str),
) -> Element<'a, Message> {
    let list = scrollable_list(
        groups.iter().enumerate().map(|(index, group)| {
            (
                Cow::Borrowed(group.name.as_str()),
                Cow::Borrowed(labels.get(index).map_or("", String::as_str)),
                false,
            )
        }),
        view,
        epoch,
        None,
        selected,
        browse_placeholder(view, loading, error, false),
    );
    if groups.is_empty() {
        return list;
    }
    with_footer(
        list,
        with_cache_note(group_list_summary(groups, selected, singular, plural), note),
    )
}

/// The Genres browse view: one row per genre, in the order given, each
/// showing its song-count and playing-time label (`labels`, cached when the list loaded; an
/// index without one shows none) and selecting its row with
/// [`Message::SelectRow`] (a second press opens it). Built like
/// [`view_playlists`]; a non-empty list also appends its count-and-time footer.
pub fn view_genres<'a>(
    genres: &'a [Genre],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    grouped_list(
        genres,
        labels,
        &CurrentView::Genres,
        (epoch, selected),
        (loading, error),
        note,
        ("genre", "genres"),
    )
}

/// The Years browse view: one row per release year, in the order given, each
/// showing its song-count and playing-time label. The Years twin of [`view_genres`].
pub fn view_years<'a>(
    years: &'a [Year],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    grouped_list(
        years,
        labels,
        &CurrentView::Years,
        (epoch, selected),
        (loading, error),
        note,
        ("year", "years"),
    )
}

/// Whether the browse view has a level above it to return to. Every view
/// below the top-level Artists list does — the Back button is shown above
/// their lists — while Artists itself has nothing to go back to.
///
/// `#[must_use]`: a discarded result is a logic bug — the caller that decides
/// whether to show the Back button would silently never show it.
#[must_use]
pub fn can_go_back(view: &CurrentView) -> bool {
    !matches!(view, CurrentView::Artists)
}

/// Whether the Artists view should offer its Retry button. Only the
/// top-level artists fetch is unrecoverable by navigation, so Retry belongs
/// to the Artists view and only while that fetch has failed; every other
/// browse level recovers by navigating back into it. The update loop's
/// `LoadArtists` arm clears the failure and re-issues the fetch.
///
/// `#[must_use]`: a discarded result is a logic bug — the caller that decides
/// whether to show the Retry button would silently never show it.
#[must_use]
pub fn can_retry_artists(view: &CurrentView, error: Option<&str>) -> bool {
    matches!(view, CurrentView::Artists) && error.is_some()
}

/// The browse view's Back button, stepping the hierarchy one level up: Songs
/// returns to the list it was opened from (Albums, All Albums, or Playlists),
/// while a library-search result and every other level return to Artists.
/// Rendered only where [`can_go_back`] is true; the update loop turns the
/// pressed message into the view change.
pub fn view_back_button() -> Element<'static, Message> {
    labeled_button("Back", Message::Back).into()
}

/// The browse view's Top button, returning the current list to its first row.
/// Rendered above every browse level; the update loop turns the pressed
/// message into a snap-to-top operation on [`BROWSE_LIST_ID`].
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

/// The Composers browse view: one row per composer, in the order given, each
/// showing its song-count and playing-time label. The Composers twin of [`view_years`].
pub fn view_composers<'a>(
    composers: &'a [Composer],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    grouped_list(
        composers,
        labels,
        &CurrentView::Composers,
        (epoch, selected),
        (loading, error),
        note,
        ("composer", "composers"),
    )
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

/// The Artists view's Retry button, re-running the top-level artists fetch
/// after it failed. Rendered only where [`can_retry_artists`] is true; the
/// update loop's `LoadArtists` arm clears the failure and re-issues the
/// fetch, so the button turns the otherwise unrecoverable failed startup
/// fetch — no navigation re-issues it — into a retry.
pub fn view_retry_button() -> Element<'static, Message> {
    labeled_button("Retry", Message::LoadArtists).into()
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

/// Every browse view the UI can assemble, in hierarchy order. The per-view
/// tests and the full-input test in `ui::tests` all drive each level, so
/// naming the list once means a new view is added here rather than to each
/// loop's literal.
#[cfg(test)]
pub const BROWSE_VIEWS: [CurrentView; 11] = [
    CurrentView::Artists,
    CurrentView::Albums,
    CurrentView::Songs,
    CurrentView::AllSongs,
    CurrentView::AllAlbums,
    CurrentView::RecentlyAdded,
    CurrentView::RecentlyPlayed,
    CurrentView::Playlists,
    CurrentView::Genres,
    CurrentView::Years,
    CurrentView::Composers,
];
