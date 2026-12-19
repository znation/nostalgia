//! The browse views — the artist → album → song drill-down and the flat All
//! Songs, All Albums, Playlists, Genres, Years, Composers, Recently Added,
//! and Recently Played lists: the per-level view builders. The search box
//! (tagged with [`BROWSE_SEARCH_ID`] so Ctrl+F can focus it), its Clear and
//! `Search catalog` buttons, and the toolbar buttons drawn above the lists
//! live in the [`controls`] submodule; the
//! scrollable list and list builders live in the [`rows`] submodule; the pure
//! wording, row-label, and summary helpers live in [`rows::text`].
//!
//! Every builder is pure — it turns `&[Artist]` / `&[Album]` / `&[Song]` /
//! `&[Playlist]` / `&[Genre]` (or the rows they map to) into an `Element` and
//! knows nothing about `WinampPlayer` or the update loop — so the browse UI is
//! testable without an iced renderer.

use std::borrow::Cow;
use std::collections::BTreeSet;

use iced::Element;

use crate::library::{Album, Artist, Playlist, Song};
use crate::ui::composers::Composer;
use crate::ui::genres::Genre;
use crate::ui::song_groups::{SongGroup, group_list_summary};
use crate::ui::years::Year;
use crate::ui::{CurrentView, Message};

use super::SelectionCell;

mod controls;
pub(super) mod rows;

pub use controls::{
    BROWSE_SEARCH_ID, view_back_button, view_browse_nav_buttons, view_flat_list_buttons,
    view_open_button, view_retry_button, view_search_row,
};
#[cfg(test)]
pub use controls::{
    view_all_albums_button, view_all_songs_button, view_catalog_search_button,
    view_clear_search_button, view_composers_button, view_genres_button, view_playlists_button,
    view_recently_added_button, view_recently_played_button, view_reload_button,
    view_save_list_button, view_search_box, view_sort_button, view_top_button, view_years_button,
};

use rows::text::{
    album_count_label, artist_list_summary, artist_row, browse_placeholder, playlist_row,
    with_cache_note,
};
use rows::{
    SummaryKey, album_list, list_with_count, scrollable_list_lazy, song_list, summary_footer,
};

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
/// without a cached label falls back to composing it. `selected` names the
/// row painted with the blue bar (read through `selection` at draw time),
/// without adding the `▶` playing marker. `loading` and `error` select the
/// placeholder wording (see [`browse_placeholder`]); a fetch failure wins.
/// Built by [`scrollable_list_lazy`] from the [`artist_row`] mapping;
/// a non-empty list also appends its artist-count and album-total footer
/// ([`artist_list_summary`]), which puts the selected artist's album count
/// before the total and, when `note` is present (the offline-cache serve),
/// the cached-library wording.
#[allow(clippy::too_many_arguments)]
pub fn view_artists<'a>(
    artists: &'a [Artist],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    let list = scrollable_list_lazy(
        &CurrentView::Artists,
        epoch,
        None,
        selected,
        selection,
        artists.len(),
        None,
        // Only song rows drag-reorder; the artist list carries no hover
        // publisher.
        false,
        browse_placeholder(&CurrentView::Artists, loading, error, false),
        // Artist rows draw no note marker, so the key holds no note revision.
        0,
        || {
            artists
                .iter()
                .enumerate()
                .map(|(index, artist)| artist_row(artist, labels.get(index).map(String::as_str)))
                .collect()
        },
    );
    if artists.is_empty() {
        list
    } else {
        summary_footer(
            list,
            SummaryKey::new(&CurrentView::Artists, epoch, selected, note),
            move || with_cache_note(artist_list_summary(artists, selected), note),
        )
    }
}

/// The Albums browse view: one row per album, in the order given, each
/// selecting its row with [`Message::SelectRow`] (a second press opens it).
/// `titles` and `labels` hold the display titles and formatted running times
/// the loaded list cached in the same order as `albums` (see
/// `BrowseList::store_with_row_text`); an index without a cached title or
/// label falls back to composing that album's title or formatting its
/// duration. `selected` names the row painted with the blue bar (read through
/// `selection` at draw time). `loading` and `error` select the placeholder
/// wording (see [`browse_placeholder`]); a fetch failure wins. Built by
/// [`album_list`] from the [`rows::text::album_row`] mapping.
#[allow(clippy::too_many_arguments)]
pub fn view_albums<'a>(
    albums: &'a [Album],
    titles: &'a [String],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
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
        selection,
        browse_placeholder(&CurrentView::Albums, loading, error, false),
        note,
    )
}

/// The data the song-list views — [`view_songs`], [`view_all_songs`], and
/// [`view_recently_played`] — draw from, as named fields: the loaded list's
/// songs and their cached display titles and lengths, the list's epoch and
/// selection, the load state, the playing row's id, the saved-note marker
/// snapshot and its revision, the offline-cache note, the queued row, and the
/// drag state. Callers build it as a struct literal, so a new field or a
/// reordered one cannot mis-place an argument the way the family's former
/// fourteen positional parameters could.
pub struct SongListData<'a, 'b> {
    /// The loaded songs, in list order.
    pub songs: &'a [Song],
    /// The display titles the load cached, in the same order as `songs`.
    pub titles: &'a [String],
    /// The formatted lengths the load cached, in the same order as `songs`.
    pub labels: &'a [String],
    /// The list's epoch: a navigation or reload bump rebuilds the cached rows.
    pub epoch: u64,
    /// The row painted with the selection's blue bar, if any.
    pub selected: Option<usize>,
    /// The player's shared selection cell the cached rows read while drawing,
    /// when present.
    pub selection: Option<&'a SelectionCell>,
    /// Whether the list's reply is still in flight.
    pub loading: bool,
    /// The fetch failure's wording, which wins over the loading and empty
    /// states.
    pub error: Option<&'a str>,
    /// The playing track's id, which marks its row. Its own lifetime: the id
    /// is owned inside `song_list`'s builder, so the reference need only live
    /// for the call, not for the built element.
    pub current_track: Option<&'b str>,
    /// The owned snapshot of the song ids carrying a saved non-blank note.
    pub noted: BTreeSet<String>,
    /// The player's revision of `noted`: a bump rebuilds the marked rows.
    pub note_revision: u64,
    /// The offline-cache note drawn beneath a non-empty list.
    pub note: Option<&'a str>,
    /// The queued row's index, which prefixes its label with `Next`.
    pub queued: Option<usize>,
    /// Whether a song-row drag is in progress.
    pub row_drag_active: bool,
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
/// `selection` is the player's shared selection cell: when present, the cached
/// rows read it while drawing, so a selection move does not rebuild the list.
/// `row_drag_active` tells the rows a song-row drag is in progress, so their
/// hover publisher follows the drag state (see [`song_list`]).
/// `noted` is the owned snapshot of the song ids carrying a saved non-blank
/// note (see `handlers::file_info::noted_song_ids`) and `note_revision` the
/// player's revision of it: the rows whose songs the snapshot names draw the
/// trailing ` N` marker, and a note save's revision bump rebuilds them.
/// Built by [`song_list`] from the [`rows::text::song_row`] mapping.
pub fn view_songs<'a, 'b>(data: SongListData<'a, 'b>, search_active: bool) -> Element<'a, Message> {
    let placeholder =
        browse_placeholder(&CurrentView::Songs, data.loading, data.error, search_active);
    song_list(data, &CurrentView::Songs, placeholder)
}

/// The All Songs browse view: one row per song in the whole library, in the
/// order given, each selecting its row with [`Message::SelectRow`] (a second
/// press plays it); the row whose id is `current_track` is marked as playing
/// and `selected` paints the selected row's blue bar. `titles` and `labels`
/// are the same cached display-title and formatted-length slices
/// [`view_songs`] takes. It mirrors [`view_songs`] but never shows the search
/// wording, because the flat list is not a search's result.
/// `row_drag_active` tells the rows a song-row drag is in progress, so their
/// hover publisher follows the drag state (see [`song_list`]). `noted` and
/// `note_revision` carry the saved-note marker rule ([`view_songs`]). Built by
/// [`song_list`] from the [`rows::text::song_row`] mapping.
pub fn view_all_songs<'a, 'b>(data: SongListData<'a, 'b>) -> Element<'a, Message> {
    let placeholder = browse_placeholder(&CurrentView::AllSongs, data.loading, data.error, false);
    song_list(data, &CurrentView::AllSongs, placeholder)
}

/// The Recently Played browse view: one row per recently played song, most
/// recent first as given. It mirrors [`view_all_songs`] over its own
/// `recently_played` list, `row_drag_active` and the saved-note marker rule
/// ([`view_songs`]) and all.
pub fn view_recently_played<'a, 'b>(data: SongListData<'a, 'b>) -> Element<'a, Message> {
    let placeholder = browse_placeholder(
        &CurrentView::RecentlyPlayed,
        data.loading,
        data.error,
        false,
    );
    song_list(data, &CurrentView::RecentlyPlayed, placeholder)
}

/// The All Albums browse view: one row per album in the whole library, in the
/// order given, each selecting its row with [`Message::SelectRow`] (a second
/// press opens it); `titles` and `labels` are the same cached display-title
/// and formatted-running-time slices [`view_albums`] takes. `selected` names
/// the row painted with the blue bar. It mirrors [`view_albums`] — album rows
/// carry no current-track marker — but is its own view so its presses resolve against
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
    selection: Option<&'a SelectionCell>,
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
        selection,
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
    selection: Option<&'a SelectionCell>,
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
        selection,
        browse_placeholder(&CurrentView::RecentlyAdded, loading, error, false),
        note,
    )
}

/// The Playlists browse view: one row per playlist, in the order given, each
/// selecting its row with [`Message::SelectRow`] (a second press opens it);
/// `selected` names the row painted with the blue bar. `loading` and `error`
/// select the placeholder wording (see [`browse_placeholder`]); a fetch
/// failure wins. `row_drag_active` tells the rows a saved-list row drag is in
/// progress, so their hover publisher follows the drag state. Built by
/// [`scrollable_list_lazy`] from the [`playlist_row`] mapping; a non-empty
/// list also appends its item-count footer ([`list_with_count`]).
#[allow(clippy::too_many_arguments)]
pub fn view_playlists<'a>(
    playlists: &'a [Playlist],
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
    row_drag_active: bool,
) -> Element<'a, Message> {
    list_with_count(
        scrollable_list_lazy(
            &CurrentView::Playlists,
            epoch,
            None,
            selected,
            selection,
            playlists.len(),
            None,
            // A saved-list row drag-reorders, like a song-row drag does: the
            // rows carry the hover publisher only while the drag is active.
            row_drag_active,
            browse_placeholder(&CurrentView::Playlists, loading, error, false),
            // Playlist rows draw no note marker, so the key holds no note
            // revision.
            0,
            || playlists.iter().map(playlist_row).collect(),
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
#[allow(clippy::too_many_arguments)]
fn grouped_list<'a>(
    groups: &'a [SongGroup],
    labels: &'a [String],
    view: &CurrentView,
    (epoch, selected): (u64, Option<usize>),
    selection: Option<&'a SelectionCell>,
    (loading, error): (bool, Option<&'a str>),
    note: Option<&'a str>,
    (singular, plural): (&'static str, &'static str),
) -> Element<'a, Message> {
    let list = scrollable_list_lazy(
        view,
        epoch,
        None,
        selected,
        selection,
        groups.len(),
        None,
        // Only song rows drag-reorder; the group lists carry no hover
        // publisher.
        false,
        browse_placeholder(view, loading, error, false),
        // Group rows draw no note marker, so the key holds no note revision.
        0,
        || {
            groups
                .iter()
                .enumerate()
                .map(|(index, group)| {
                    (
                        Cow::Borrowed(group.name.as_str()),
                        Cow::Borrowed(labels.get(index).map_or("", String::as_str)),
                        false,
                    )
                })
                .collect()
        },
    );
    if groups.is_empty() {
        return list;
    }
    summary_footer(
        list,
        SummaryKey::new(view, epoch, selected, note),
        move || with_cache_note(group_list_summary(groups, selected, singular, plural), note),
    )
}

/// The Genres browse view: one row per genre, in the order given, each
/// showing its song-count and playing-time label (`labels`, cached when the list loaded; an
/// index without one shows none) and selecting its row with
/// [`Message::SelectRow`] (a second press opens it). Built like
/// [`view_playlists`]; a non-empty list also appends its count-and-time footer.
#[allow(clippy::too_many_arguments)]
pub fn view_genres<'a>(
    genres: &'a [Genre],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    grouped_list(
        genres,
        labels,
        &CurrentView::Genres,
        (epoch, selected),
        selection,
        (loading, error),
        note,
        ("genre", "genres"),
    )
}

/// The Years browse view: one row per release year, in the order given, each
/// showing its song-count and playing-time label. The Years twin of [`view_genres`].
#[allow(clippy::too_many_arguments)]
pub fn view_years<'a>(
    years: &'a [Year],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    grouped_list(
        years,
        labels,
        &CurrentView::Years,
        (epoch, selected),
        selection,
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

/// Whether the browse panel should offer its Retry button for `view` while
/// that level's fetch carries `error`. Artists and the eight flat root lists
/// fetch directly from a button, so their failures recover in place; Albums
/// and Songs are fetched through a parent row, so their failures recover by
/// pressing Back and reopening that row. The update loop's
/// `RetryBrowseList` arm clears the showing flat list's failure and re-issues
/// its own fetch.
///
/// `#[must_use]`: a discarded result is a logic bug — the caller that decides
/// whether to show the Retry button would silently never show it.
#[must_use]
pub fn can_retry_list(view: &CurrentView, error: Option<&str>) -> bool {
    !matches!(view, CurrentView::Albums | CurrentView::Songs) && error.is_some()
}

/// The Composers browse view: one row per composer, in the order given, each
/// showing its song-count and playing-time label. The Composers twin of [`view_years`].
#[allow(clippy::too_many_arguments)]
pub fn view_composers<'a>(
    composers: &'a [Composer],
    labels: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
    loading: bool,
    error: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    grouped_list(
        composers,
        labels,
        &CurrentView::Composers,
        (epoch, selected),
        selection,
        (loading, error),
        note,
        ("composer", "composers"),
    )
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
