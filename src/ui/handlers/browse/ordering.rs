//! The browse row-order edits: Sort, Reverse (Ctrl+R), Randomize
//! (Ctrl+Shift+R), the Delete selected-row removal, and the Alt+Up/Down
//! selected-row move. Each is one-shot and local to the list the browse view
//! shows: it bumps that list's epoch (a press rendered before the edit is
//! rejected) and leaves every other list, the current view, the search state,
//! and playback alone. Returning to an edited parent restores that list's
//! library order, and reopening a list fetches it afresh, so no edit mode
//! persists — except the removal, which is destructive: a refetch or
//! reopening rebuilds the removed row from the library.

use iced::Task;

use crate::library::{Album, Song};
use crate::ui::browse::BrowseList;
use crate::ui::message::{SortField, SortOrder};
use crate::ui::{CurrentView, Message, WinampPlayer};

use super::scroll;

/// The Name row every browse level offers.
const NAME_FIELDS: [SortField; 1] = [SortField::Name];
/// The rows the song lists (Songs, All Songs, Recently Played) offer.
const SONG_FIELDS: [SortField; 5] = [
    SortField::Name,
    SortField::Artist,
    SortField::Album,
    SortField::TrackNumber,
    SortField::Length,
];
/// The rows the album lists (Albums, All Albums, Recently Added) offer.
const ALBUM_FIELDS: [SortField; 4] = [
    SortField::Name,
    SortField::Artist,
    SortField::Year,
    SortField::Length,
];

/// The Sort panel's field rows for the browse level `view`, in drawn order:
/// Title/Artist/Album/Track #/Length over a song list, Title/Artist/Year/Length
/// over an album list, and Name over every other level (artists, playlists, and
/// the genre, year, and composer groups), whose rows carry no song fields. The
/// panel draws exactly these rows and [`sort_field_browse`] accepts exactly
/// these for the showing level, so the rows on screen and the keys the handler
/// can build cannot drift.
pub(in crate::ui) fn sort_fields_for(view: &CurrentView) -> &'static [SortField] {
    match view {
        CurrentView::Songs | CurrentView::AllSongs | CurrentView::RecentlyPlayed => &SONG_FIELDS,
        CurrentView::Albums | CurrentView::AllAlbums | CurrentView::RecentlyAdded => &ALBUM_FIELDS,
        CurrentView::Artists
        | CurrentView::Playlists
        | CurrentView::Genres
        | CurrentView::Years
        | CurrentView::Composers => &NAME_FIELDS,
    }
}

/// Ctrl+1 or the Sort panel's Title/Name rows: reorder the showing list
/// alphabetically by each row's rendered text, case-insensitively, ascending.
///
/// The reorder is one-shot and local to the visible list: it bumps that list's
/// epoch (so a press rendered before the sort is rejected) but leaves every
/// other list, the current view, the search state, and playback alone. Returning
/// to a sorted parent restores that list's library order, and reopening a list
/// fetches it afresh, so no sort mode persists.
pub(in crate::ui) fn sort_browse(player: &mut WinampPlayer) -> Task<Message> {
    match player.current_view {
        CurrentView::Artists => player.artists.sort_rows_by(|artist| artist.name.clone()),
        CurrentView::Albums => player
            .albums
            .sort_rows_by(|album| album.display_title().into_owned()),
        CurrentView::Songs => player
            .songs
            .sort_rows_by(|song| song.display_title().into_owned()),
        CurrentView::AllSongs => player
            .all_songs
            .sort_rows_by(|song| song.display_title().into_owned()),
        CurrentView::AllAlbums => player
            .all_albums
            .sort_rows_by(|album| album.display_title().into_owned()),
        CurrentView::RecentlyAdded => player
            .recently_added
            .sort_rows_by(|album| album.display_title().into_owned()),
        CurrentView::RecentlyPlayed => player
            .recently_played
            .sort_rows_by(|song| song.display_title().into_owned()),
        CurrentView::Playlists => player
            .playlists
            .sort_rows_by(|playlist| playlist.name.clone()),
        CurrentView::Genres => player.genres.sort_rows_by(|genre| genre.name.clone()),
        CurrentView::Years => player.years.sort_rows_by(|year| year.name.clone()),
        CurrentView::Composers => player
            .composers
            .sort_rows_by(|composer| composer.name.clone()),
    }
    Task::none()
}

/// A Sort panel row: reorder the showing list by `field` in `order`, one-shot
/// like [`sort_browse`] — that list's epoch is bumped so a press rendered before
/// the sort is rejected, its cached titles and labels follow the rows, and the
/// reorder composes into the permutation `BrowseList::restore_library_order`
/// inverts. The level's own [`sort_fields_for`] list gates the press: a field
/// the showing level does not offer changes nothing, so a panel row that
/// outlived a level change cannot sort by a field its rows do not carry.
/// Descending is applied inside the reorder (not as a sort plus
/// `reverse_rows`), so the restore stays one step however many sorts are
/// composed.
pub(in crate::ui) fn sort_field_browse(
    player: &mut WinampPlayer,
    field: SortField,
    order: SortOrder,
) -> Task<Message> {
    if !sort_fields_for(&player.current_view).contains(&field) {
        return Task::none();
    }
    let descending = order == SortOrder::Descending;
    match player.current_view {
        CurrentView::Artists => player
            .artists
            .sort_rows_by_text(|artist| artist.name.clone(), descending),
        CurrentView::Albums => sort_album_list(&mut player.albums, field, descending),
        CurrentView::AllAlbums => sort_album_list(&mut player.all_albums, field, descending),
        CurrentView::RecentlyAdded => {
            sort_album_list(&mut player.recently_added, field, descending)
        }
        CurrentView::Songs => sort_song_list(&mut player.songs, field, descending),
        CurrentView::AllSongs => sort_song_list(&mut player.all_songs, field, descending),
        CurrentView::RecentlyPlayed => {
            sort_song_list(&mut player.recently_played, field, descending)
        }
        CurrentView::Playlists => player
            .playlists
            .sort_rows_by_text(|playlist| playlist.name.clone(), descending),
        CurrentView::Genres => player
            .genres
            .sort_rows_by_text(|genre| genre.name.clone(), descending),
        CurrentView::Years => player
            .years
            .sort_rows_by_text(|year| year.name.clone(), descending),
        CurrentView::Composers => player
            .composers
            .sort_rows_by_text(|composer| composer.name.clone(), descending),
    }
    Task::none()
}

/// The browse button row's `Sort` button: flip the transient Sort panel. This
/// is layout-only — the press reorders nothing; the panel's rows carry the
/// sort through [`sort_field_browse`]. Opening closes every other transient
/// panel; opening while shaded first restores the window, as the other panel
/// toggles do. Closing only clears the flag. The flag is layout-only and not
/// persisted, since the panel lists choices rather than a mode.
pub(in crate::ui) fn toggle_sort_menu(player: &mut WinampPlayer) -> Task<Message> {
    if player.sort_menu_open {
        player.sort_menu_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.sort_menu_open = true;
    if player.shaded {
        super::super::window::toggle_window_shade(player)
    } else {
        Task::none()
    }
}

/// A row of the Sort panel: reorder the showing list, then close the panel. The
/// sort itself — per-level field gating, key building, and the direction —
/// lives in [`sort_field_browse`], so this only owns the panel flag: a press is
/// a sort whether or not the panel is open, exactly as it was while the Sort
/// button published [`Message::SortBrowse`] directly.
pub(in crate::ui) fn sort_field_selected(
    player: &mut WinampPlayer,
    field: SortField,
    order: SortOrder,
) -> Task<Message> {
    player.sort_menu_open = false;
    sort_field_browse(player, field, order)
}

/// Reorders the album list `list` by the panel's `field`: Name is the row's
/// rendered `artist - title` text (the same key [`sort_browse`] uses), Artist is
/// the artist name alone, Year the release year, and Length the album's summed
/// song length. Year and Length are optional fields: an album the source gave
/// no year for, or whose songs report no length (`duration_ms` 0, the same
/// sentinel the list footer's trailing `+` marks), sorts last either way.
fn sort_album_list(list: &mut BrowseList<Album>, field: SortField, descending: bool) {
    match field {
        SortField::Artist => list.sort_rows_by_text(|album| album.artist.clone(), descending),
        SortField::Year => list.sort_rows_by_optional_key(|album| album.year, descending),
        SortField::Length => list
            .sort_rows_by_optional_key(|album| unknown_length_last(album.duration_ms), descending),
        SortField::Name => {
            list.sort_rows_by_text(|album| album.display_title().into_owned(), descending)
        }
        SortField::Album | SortField::TrackNumber => {}
    }
}

/// Reorders the song list `list` by the panel's `field`: Name is the row's
/// rendered `artist - title` text, Artist, Album, and Track # the song's own
/// fields, and Length its `duration_ms`. Track number and length are optional:
/// a song with no reported track number, or with `duration_ms` 0, sorts last
/// either way.
fn sort_song_list(list: &mut BrowseList<Song>, field: SortField, descending: bool) {
    match field {
        SortField::Artist => list.sort_rows_by_text(|song| song.artist.clone(), descending),
        SortField::Album => list.sort_rows_by_text(|song| song.album.clone(), descending),
        SortField::TrackNumber => {
            list.sort_rows_by_optional_key(|song| song.track_number, descending)
        }
        SortField::Length => {
            list.sort_rows_by_optional_key(|song| unknown_length_last(song.duration_ms), descending)
        }
        SortField::Name => {
            list.sort_rows_by_text(|song| song.display_title().into_owned(), descending)
        }
        SortField::Year => {}
    }
}

/// The Length key for a song or album row: `duration_ms`, or `None` when it is
/// `0` — the sentinel the library uses for "the source reported no length",
/// which the song-list footer marks with a trailing `+`. `None` sorts last in
/// either direction, so a row of unknown length never leads the shortest-first
/// order nor trails the longest-first one.
fn unknown_length_last(duration_ms: u64) -> Option<u64> {
    (duration_ms != 0).then_some(duration_ms)
}

/// Ctrl+R was pressed: reverse the currently showing list's order.
///
/// Like [`sort_browse`] the reorder is one-shot and local to the visible list:
/// it bumps that list's epoch and clears its selection, and leaves every other
/// list, the current view, the search state, and playback alone. Returning to
/// a reversed parent restores its library order.
pub(in crate::ui) fn reverse_browse(player: &mut WinampPlayer) -> Task<Message> {
    match player.current_view {
        CurrentView::Artists => player.artists.reverse_rows(),
        CurrentView::Albums => player.albums.reverse_rows(),
        CurrentView::Songs => player.songs.reverse_rows(),
        CurrentView::AllSongs => player.all_songs.reverse_rows(),
        CurrentView::AllAlbums => player.all_albums.reverse_rows(),
        CurrentView::RecentlyAdded => player.recently_added.reverse_rows(),
        CurrentView::RecentlyPlayed => player.recently_played.reverse_rows(),
        CurrentView::Playlists => player.playlists.reverse_rows(),
        CurrentView::Genres => player.genres.reverse_rows(),
        CurrentView::Years => player.years.reverse_rows(),
        CurrentView::Composers => player.composers.reverse_rows(),
    }
    Task::none()
}

/// Ctrl+Shift+R was pressed: shuffle the currently showing list's order.
///
/// Like [`reverse_browse`] the reorder is one-shot and local to the visible
/// list, and returning to a shuffled parent restores its library order. One
/// [`crate::ui::transport::shuffle_roll`] seeds the permutation.
pub(in crate::ui) fn randomize_browse(player: &mut WinampPlayer) -> Task<Message> {
    let seed = crate::ui::transport::shuffle_roll();
    match player.current_view {
        CurrentView::Artists => player.artists.shuffle_rows(seed),
        CurrentView::Albums => player.albums.shuffle_rows(seed),
        CurrentView::Songs => player.songs.shuffle_rows(seed),
        CurrentView::AllSongs => player.all_songs.shuffle_rows(seed),
        CurrentView::AllAlbums => player.all_albums.shuffle_rows(seed),
        CurrentView::RecentlyAdded => player.recently_added.shuffle_rows(seed),
        CurrentView::RecentlyPlayed => player.recently_played.shuffle_rows(seed),
        CurrentView::Playlists => player.playlists.shuffle_rows(seed),
        CurrentView::Genres => player.genres.shuffle_rows(seed),
        CurrentView::Years => player.years.shuffle_rows(seed),
        CurrentView::Composers => player.composers.shuffle_rows(seed),
    }
    Task::none()
}

/// Delete was pressed: remove the showing songs list's selected row.
///
/// Like [`reverse_browse`] the edit is one-shot and local to the visible list:
/// it bumps that list's epoch and clears its selection, and leaves every other
/// list, the current view, the search state, playback, and the played history
/// alone (the playing track is not named by any browse-list index). Unlike
/// [`randomize_browse`] it is restricted to `CurrentView::Songs`: the songs
/// view is Winamp's playlist-shaped artifact the row edits compose on, and a
/// deletion on the artists, albums, or the other song lists would cut a row
/// the user did not compose — so every other view is a no-op there, like
/// Sort is a reorder rather than a deletion outside the songs buffer.
/// Nothing persists; a refetch or reopening the list
/// rebuilds the rows from the library.
pub(in crate::ui) fn remove_selected(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view == CurrentView::Songs {
        player.songs.remove_selected_row();
    }
    Task::none()
}

/// Ctrl+Shift+Delete was pressed: clear the showing songs list.
///
/// Winamp's playlist editor's "Remove all" beside [`remove_selected`]'s
/// "Remove selected": like [`remove_selected`] the edit is one-shot and local
/// to the visible list, bumps its epoch, and is restricted to
/// `CurrentView::Songs` so the artists, albums, and the other song lists can
/// never be emptied, and playback, the played history, and the saved
/// playlists are left alone (the playing track is not named by any
/// browse-list index). Nothing persists; a refetch or reopening the list
/// rebuilds the rows.
pub(in crate::ui) fn remove_all(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view == CurrentView::Songs {
        player.songs.remove_all_rows();
    }
    Task::none()
}

/// Alt+Up or Alt+Down was pressed: move the showing list's selected row one
/// place up or down (`down`). Like [`reverse_browse`] the reorder is one-shot
/// and local to the visible list, and returning to a moved parent restores its
/// library order; the row stays selected so repeated presses keep moving it.
/// A move that changes the selection scrolls the list only as far as needed
/// to show the moved row; a no-op move schedules no task.
pub(in crate::ui) fn move_selected_row(player: &mut WinampPlayer, down: bool) -> Task<Message> {
    let moved_to = match player.current_view {
        CurrentView::Artists => move_in(&mut player.artists, down),
        CurrentView::Albums => move_in(&mut player.albums, down),
        CurrentView::Songs => move_in(&mut player.songs, down),
        CurrentView::AllSongs => move_in(&mut player.all_songs, down),
        CurrentView::AllAlbums => move_in(&mut player.all_albums, down),
        CurrentView::RecentlyAdded => move_in(&mut player.recently_added, down),
        CurrentView::RecentlyPlayed => move_in(&mut player.recently_played, down),
        CurrentView::Playlists => move_in(&mut player.playlists, down),
        CurrentView::Genres => move_in(&mut player.genres, down),
        CurrentView::Years => move_in(&mut player.years, down),
        CurrentView::Composers => move_in(&mut player.composers, down),
    };
    moved_to.map_or_else(Task::none, scroll::reveal_browse_row)
}

/// Alt+Shift+Up or Alt+Shift+Down was pressed: move the showing list's
/// selected row all the way to its first or last row (`bottom`), the edge
/// move of Winamp's Shift+Alt+arrow row move, beside [`move_selected_row`]'s
/// one-place move. Like it the reorder is one-shot and local to the visible
/// list, returning to a moved parent restores its library order, and the row
/// stays selected at the edge; a move that changes the selection scrolls the
/// list only as far as needed to show the moved row, and a no-op move (an
/// edge-selection repeat included) schedules no task.
pub(in crate::ui) fn move_selected_row_to_edge(
    player: &mut WinampPlayer,
    bottom: bool,
) -> Task<Message> {
    let moved_to = match player.current_view {
        CurrentView::Artists => move_edge_in(&mut player.artists, bottom),
        CurrentView::Albums => move_edge_in(&mut player.albums, bottom),
        CurrentView::Songs => move_edge_in(&mut player.songs, bottom),
        CurrentView::AllSongs => move_edge_in(&mut player.all_songs, bottom),
        CurrentView::AllAlbums => move_edge_in(&mut player.all_albums, bottom),
        CurrentView::RecentlyAdded => move_edge_in(&mut player.recently_added, bottom),
        CurrentView::RecentlyPlayed => move_edge_in(&mut player.recently_played, bottom),
        CurrentView::Playlists => move_edge_in(&mut player.playlists, bottom),
        CurrentView::Genres => move_edge_in(&mut player.genres, bottom),
        CurrentView::Years => move_edge_in(&mut player.years, bottom),
        CurrentView::Composers => move_edge_in(&mut player.composers, bottom),
    };
    moved_to.map_or_else(Task::none, scroll::reveal_browse_row)
}

/// Moves `list`'s selected row and returns its new index, or `None` when the
/// selection did not change (nothing selected, an edge, or a loading or
/// failed list).
fn move_in<T: Clone>(list: &mut BrowseList<T>, down: bool) -> Option<usize> {
    let before = list.selected();
    list.move_selected(down);
    let after = list.selected();
    if after == before { None } else { after }
}

/// The edge-move counterpart of [`move_in`]: moves `list`'s selected row all
/// the way to an edge (`bottom` picks the last row) and returns its new
/// index, or `None` when the selection did not change.
fn move_edge_in<T: Clone>(list: &mut BrowseList<T>, bottom: bool) -> Option<usize> {
    let before = list.selected();
    list.move_selected_to_edge(bottom);
    let after = list.selected();
    if after == before { None } else { after }
}
