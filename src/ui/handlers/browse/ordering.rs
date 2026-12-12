//! The browse row-order edits: Sort, Reverse (Ctrl+R), Randomize
//! (Ctrl+Shift+R), the Delete selected-row removal, the context menu's Remove
//! duplicates and Crop, and the Alt+Up/Down
//! selected-row move. Each is one-shot and local to the list the browse view
//! shows: it bumps that list's epoch (a press rendered before the edit is
//! rejected) and leaves every other list, the current view, the search state,
//! and playback alone. Returning to an edited parent restores that list's
//! library order, and reopening a list fetches it afresh, so no edit mode
//! persists — except Delete on a saved list's songs, which also drops the
//! song's id from that saved list so the shortened list survives a reopen and
//! the next launch, Remove duplicates, which does the same for every repeated
//! id, Crop, which shortens it to the kept song, and a row move in a saved list
//! shown in stored order, which rewrites the stored ids in the new order. Every
//! other removal is destructive only to the showing rows, which a refetch
//! rebuilds from the library.

use iced::Task;

use crate::library::{Album, Song};
use crate::ui::browse::BrowseList;
use crate::ui::message::{SortField, SortOrder};
use crate::ui::{CurrentView, Message, SongsOrigin, WinampPlayer};

use super::super::restore_window_before;
use super::super::save_list::{
    remove_saved_list_duplicates, remove_saved_list_song, reorder_showing_saved_list,
    resync_saved_list_copy, retain_saved_list_song, showing_saved_list_in_stored_order,
};
use super::{ShowingList, scroll, showing_list};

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
/// That is exactly the Sort panel's Name field row, so this defers to
/// [`sort_field_browse`] with [`SortField::Name`] in ascending order. The
/// reorder is one-shot and local to the visible list: it bumps that list's
/// epoch (so a press rendered before the sort is rejected) but leaves every
/// other list, the current view, the search state, and playback alone. Returning
/// to a sorted parent restores that list's library order, and reopening a list
/// fetches it afresh, so no sort mode persists.
pub(in crate::ui) fn sort_browse(player: &mut WinampPlayer) -> Task<Message> {
    sort_field_browse(player, SortField::Name, SortOrder::Ascending)
}

/// A Sort panel row or a remote `sort`/`sort-desc` command: reorder the showing
/// list by `field` in `order`, one-shot like [`sort_browse`] — that list's epoch
/// is bumped so a press rendered before the sort is rejected, its cached titles
/// and labels follow the rows, and the reorder composes into the permutation
/// `BrowseList::restore_library_order` inverts. The level's own
/// [`sort_fields_for`] list gates the press: a field the showing level does not
/// offer changes nothing, so a panel row that outlived a level change cannot
/// sort by a field its rows do not carry. Descending is applied inside the
/// reorder (not as a sort plus `reverse_rows`), so the restore stays one step
/// however many sorts are composed. The remote commands call this directly and
/// never touch `sort_menu_open`; the panel row's own wrapper
/// [`sort_field_selected`] owns that flag.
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
    restore_window_before(player, Task::none())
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
    showing_list(player).reverse_rows();
    Task::none()
}

/// Ctrl+Shift+R was pressed: shuffle the currently showing list's order.
///
/// Like [`reverse_browse`] the reorder is one-shot and local to the visible
/// list, and returning to a shuffled parent restores its library order. One
/// [`crate::ui::transport::shuffle_roll`] seeds the permutation.
pub(in crate::ui) fn randomize_browse(player: &mut WinampPlayer) -> Task<Message> {
    let seed = crate::ui::transport::shuffle_roll();
    showing_list(player).shuffle_rows(seed);
    Task::none()
}

/// Delete was pressed: remove the showing songs list's selected row.
///
/// Like [`reverse_browse`] the edit is one-shot over the visible list: it bumps
/// that list's epoch and clears its selection, and leaves every other list, the
/// current view, the search state, playback, and the played history alone (the
/// playing track is not named by any browse-list index). Unlike
/// [`randomize_browse`] it is restricted to `CurrentView::Songs`: the songs
/// view is Winamp's playlist-shaped artifact the row edits compose on, and a
/// deletion on the artists, albums, or the other song lists would cut a row
/// the user did not compose — so every other view is a no-op there, like
/// Sort is a reorder rather than a deletion outside the songs buffer.
///
/// A row shown from a saved list (`SongsOrigin::UserPlaylist(name)`, with no
/// search active) also drops the selected song's first stored id from that
/// saved list through [`remove_saved_list_song`], keeping the list's name,
/// stored position, and the order of its surviving ids; removing its last song
/// removes the empty saved list and its Playlists sentinel row. That one edit
/// persists through the shared settings sweep, so reopening the saved list and
/// the next launch show the shortened list. A search result over a saved list,
/// and every other origin (an album's, a library playlist's, a genre's, a
/// year's, a composer's, All Songs, Recently Played), removes only the showing
/// row and leaves every saved list intact. A signed-in list with a recorded
/// Apple Music copy also replaces that remote copy through
/// [`resync_saved_list_copy`], so the list keeps one current copy after the
/// delete; a signed-out, unmirrored, or last-song removal schedules no
/// request.
pub(in crate::ui) fn remove_selected(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view != CurrentView::Songs {
        return Task::none();
    }
    // A search result over a saved list is not that saved list, so its Delete
    // stays one-shot and leaves the stored ids alone.
    let saved_list = if player.search_active {
        None
    } else {
        match &player.songs_origin {
            SongsOrigin::UserPlaylist(name) => Some(name.clone()),
            _ => None,
        }
    };
    let song_id = player
        .songs
        .selected()
        .and_then(|index| player.songs.items.get(index))
        .map(|song| song.id.clone());
    if !player.songs.remove_selected_row() {
        return Task::none();
    }
    if let (Some(name), Some(song_id)) = (saved_list, song_id)
        && remove_saved_list_song(player, &name, &song_id)
    {
        return resync_saved_list_copy(player, &name);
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
/// browse-list index). Clear is one-shot even over a saved list's songs: the
/// saved list's ids are untouched, so reopening that saved list restores the
/// cleared rows. Nothing persists; a refetch or reopening the list rebuilds
/// the rows.
pub(in crate::ui) fn remove_all(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view == CurrentView::Songs {
        player.songs.remove_all_rows();
    }
    Task::none()
}

/// The context menu's `Remove duplicates` row: keep the first copy of each
/// song in the showing songs list and drop every later copy, with
/// [`remove_selected`]'s guards and saved-list persistence.
///
/// Like `remove_selected` and `remove_all` it is restricted to
/// `CurrentView::Songs`, one-shot and local to the visible list, and leaves
/// every other list, the current view, the search state, playback, the played
/// history, and the settings it does not shorten alone. When the rows came from
/// a saved list (`SongsOrigin::UserPlaylist(name)`, with no search active), the
/// same action shortens that saved list's ids through
/// [`remove_saved_list_duplicates`] so reopening it and the next launch show the
/// deduplicated list; a search result over a saved list, and every other
/// origin, leaves the stored ids untouched. A signed-in list with a recorded
/// Apple Music copy also replaces that remote copy through
/// [`resync_saved_list_copy`], so the list keeps one current copy
/// after the deduplication; a signed-out or unmirrored list schedules no
/// request. A list with no duplicate id changes nothing, epoch included.
pub(in crate::ui) fn remove_duplicates(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view != CurrentView::Songs {
        return Task::none();
    }
    // A search result over a saved list is not that saved list, so its dedupe
    // stays one-shot and leaves the stored ids alone, exactly like Delete's.
    let saved_list = if player.search_active {
        None
    } else {
        match &player.songs_origin {
            SongsOrigin::UserPlaylist(name) => Some(name.clone()),
            _ => None,
        }
    };
    if !player.songs.remove_duplicate_rows(|song| song.id.clone()) {
        return Task::none();
    }
    if let Some(name) = saved_list
        && remove_saved_list_duplicates(player, &name)
    {
        return resync_saved_list_copy(player, &name);
    }
    Task::none()
}

/// The context menu's `Crop` row: keep only the selected row of the showing
/// songs list and drop every other, with [`remove_selected`]'s guards and
/// saved-list persistence.
///
/// Like `remove_selected`, `remove_all`, and `remove_duplicates` it is
/// restricted to `CurrentView::Songs`, one-shot and local to the visible list,
/// and leaves every other list, the current view, the search state, playback,
/// the played history, and the settings it does not shorten alone. The kept row
/// stays selected as the list's first row. When the rows came from a saved list
/// (`SongsOrigin::UserPlaylist(name)`, with no search active), the same action
/// shortens that saved list's stored ids to the kept song through
/// [`retain_saved_list_song`], so reopening it and the next launch show the one
/// song; a search result over a saved list, and every other origin, leaves the
/// stored ids untouched. A signed-in list with a recorded Apple Music copy also
/// replaces that remote copy through [`resync_saved_list_copy`], so the list
/// keeps one current copy after the crop; a signed-out or unmirrored list
/// schedules no request. With no selection, on a one-row list, on a loading or
/// failed list, or on any other view, nothing changes, epoch included.
pub(in crate::ui) fn crop_to_selected(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view != CurrentView::Songs {
        return Task::none();
    }
    // A search result over a saved list is not that saved list, so its crop
    // stays one-shot and leaves the stored ids alone, exactly like Delete's.
    let saved_list = if player.search_active {
        None
    } else {
        match &player.songs_origin {
            SongsOrigin::UserPlaylist(name) => Some(name.clone()),
            _ => None,
        }
    };
    let song_id = player
        .songs
        .selected()
        .and_then(|index| player.songs.items.get(index))
        .map(|song| song.id.clone());
    if !player.songs.retain_selected_row() {
        return Task::none();
    }
    if let (Some(name), Some(song_id)) = (saved_list, song_id)
        && retain_saved_list_song(player, &name, &song_id)
    {
        return resync_saved_list_copy(player, &name);
    }
    Task::none()
}

/// Alt+Up or Alt+Down was pressed: move the showing list's selected row one
/// place up or down (`down`). Like [`reverse_browse`] the reorder is one-shot
/// over the visible list, and returning to a moved parent restores its library
/// order; the row stays selected so repeated presses keep moving it. A move
/// that changes the selection scrolls the list only as far as needed to show
/// the moved row; a no-op move schedules no task.
///
/// A move in a saved list whose songs are showing in their stored order (see
/// [`showing_saved_list_in_stored_order`]) also rewrites that list's stored
/// ids and, when it has a recorded Apple Music copy, resyncs the copy through
/// [`resync_saved_list_copy`]. A sorted, reversed, shuffled, or searched view
/// and a list with an unresolved id stay one-shot, like every other list.
pub(in crate::ui) fn move_selected_row(player: &mut WinampPlayer, down: bool) -> Task<Message> {
    let saved_list = showing_saved_list_in_stored_order(player);
    let moved_to = move_in(showing_list(player), down);
    reveal_after_move(player, saved_list, moved_to)
}

/// Alt+Shift+Up or Alt+Shift+Down was pressed: move the showing list's
/// selected row all the way to its first or last row (`bottom`), the edge
/// move of Winamp's Shift+Alt+arrow row move, beside [`move_selected_row`]'s
/// one-place move. Like it the reorder is one-shot over the visible list,
/// returning to a moved parent restores its library order, the row stays
/// selected at the edge, and a saved list shown in stored order keeps the
/// move through the same stored-order rewrite and copy resync. A move that
/// changes the selection scrolls the list only as far as needed to show the
/// moved row, and a no-op move (an edge-selection repeat included) schedules
/// no task.
pub(in crate::ui) fn move_selected_row_to_edge(
    player: &mut WinampPlayer,
    bottom: bool,
) -> Task<Message> {
    let saved_list = showing_saved_list_in_stored_order(player);
    let moved_to = move_edge_in(showing_list(player), bottom);
    reveal_after_move(player, saved_list, moved_to)
}

/// Finish a row move: reveal the row that moved, and when the pre-move check
/// named a saved list shown in stored order, rewrite that list's stored ids
/// and batch the resync of its Apple Music copy with the reveal. A no-op move
/// schedules nothing, and a move that did not come from a saved list in stored
/// order gets the reveal alone.
fn reveal_after_move(
    player: &mut WinampPlayer,
    saved_list: Option<String>,
    moved_to: Option<usize>,
) -> Task<Message> {
    let Some(index) = moved_to else {
        return Task::none();
    };
    let reveal = scroll::reveal_browse_row(index);
    let Some(name) = saved_list else {
        return reveal;
    };
    if !reorder_showing_saved_list(player, &name) {
        return reveal;
    }
    Task::batch([reveal, resync_saved_list_copy(player, &name)])
}

/// Moves `list`'s selected row and returns its new index, or `None` when the
/// selection did not change (nothing selected, an edge, or a loading or
/// failed list).
fn move_in(list: &mut dyn ShowingList, down: bool) -> Option<usize> {
    let before = list.selected();
    list.move_selected(down);
    let after = list.selected();
    if after == before { None } else { after }
}

/// The edge-move counterpart of [`move_in`]: moves `list`'s selected row all
/// the way to an edge (`bottom` picks the last row) and returns its new
/// index, or `None` when the selection did not change.
fn move_edge_in(list: &mut dyn ShowingList, bottom: bool) -> Option<usize> {
    let before = list.selected();
    list.move_selected_to_edge(bottom);
    let after = list.selected();
    if after == before { None } else { after }
}
