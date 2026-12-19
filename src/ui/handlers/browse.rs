//! The browse message handlers: the artist → album → song hierarchy, the
//! flat whole-library lists, and the Back, Open, Top, Sort, and Reload
//! navigation over every level. The row presses live in [`selection`], the
//! Artist-view lists and Back in [`lists`], and the row-order edits in
//! [`ordering`]; the initial load and the fetch results that fill the lists
//! in [`fetch`], the list's scroll operations in [`scroll`], and the library
//! search and its Clear button in [`search`]; the right-click context menu and
//! its action rows in [`context`]; the re-authentication flow behind the
//! browse panel's `Sign in again` button in [`sign_in`]. The two transitions every
//! replaced list goes through live here: the switch that leaves the search
//! behind, and the scroll that follows each replaced list.

use std::future::Future;

use iced::Task;

use crate::apple_music::{AppleMusicError, AppleMusicService};
use crate::library::{Album, Playlist, Song};
use crate::ui::browse::{BrowseList, RowEdge};
use crate::ui::loading::fetch_level;
use crate::ui::song_groups::SongGroup;
use crate::ui::{CurrentView, Message, SAVED_PLAYLIST_ROW_ID, SongsOrigin, WinampPlayer};

pub(in crate::ui) mod clear_cache;
pub(in crate::ui) mod context;
pub(in crate::ui) mod fetch;
pub(in crate::ui) mod lists;
pub(in crate::ui) mod ordering;
pub(in crate::ui) mod row_drag;
pub(in crate::ui) mod scroll;
pub(in crate::ui) mod search;
pub(in crate::ui) mod selection;
pub(in crate::ui) mod sign_in;

/// The row operations every browse level shares, implemented for any
/// [`BrowseList`] so a handler can act on whichever list the current view
/// shows without repeating the view-to-list match.
trait ShowingList {
    fn select_row(&mut self, epoch: u64, index: usize) -> Option<bool>;
    fn has_loaded_rows(&self) -> bool;
    fn selected(&self) -> Option<usize>;
    fn epoch(&self) -> u64;
    fn move_selection(&mut self, down: bool) -> Option<usize>;
    fn reverse_rows(&mut self);
    fn shuffle_rows(&mut self, seed: u64);
    fn move_selected(&mut self, down: bool);
    fn move_selected_to_edge(&mut self, edge: RowEdge);
    fn move_row_from_to(&mut self, from: usize, to: usize);
    fn restore_library_order(&mut self) -> Option<usize>;
}

impl<T> ShowingList for BrowseList<T> {
    fn select_row(&mut self, epoch: u64, index: usize) -> Option<bool> {
        BrowseList::select_row(self, epoch, index)
    }

    fn has_loaded_rows(&self) -> bool {
        BrowseList::has_loaded_rows(self)
    }

    fn selected(&self) -> Option<usize> {
        BrowseList::selected(self)
    }

    fn epoch(&self) -> u64 {
        self.epoch
    }

    fn move_selection(&mut self, down: bool) -> Option<usize> {
        BrowseList::move_selection(self, down)
    }

    fn reverse_rows(&mut self) {
        BrowseList::reverse_rows(self);
    }

    fn shuffle_rows(&mut self, seed: u64) {
        BrowseList::shuffle_rows(self, seed);
    }

    fn move_selected(&mut self, down: bool) {
        BrowseList::move_selected(self, down);
    }

    fn move_selected_to_edge(&mut self, edge: RowEdge) {
        BrowseList::move_selected_to_edge(self, edge);
    }

    fn move_row_from_to(&mut self, from: usize, to: usize) {
        BrowseList::move_row_from_to(self, from, to);
    }

    fn restore_library_order(&mut self) -> Option<usize> {
        BrowseList::restore_library_order(self)
    }
}

/// The browse list the current view shows, for the row operations every level
/// shares: selecting a row, stepping the selection, and the order edits.
/// Keeping the view-to-list mapping here means a new level is added in one
/// match instead of one per handler.
fn showing_list(player: &mut WinampPlayer) -> &mut dyn ShowingList {
    match player.current_view {
        CurrentView::Artists => &mut player.artists,
        CurrentView::Albums => &mut player.albums,
        CurrentView::Songs => &mut player.songs,
        CurrentView::AllSongs => &mut player.all_songs,
        CurrentView::AllAlbums => &mut player.all_albums,
        CurrentView::RecentlyAdded => &mut player.recently_added,
        CurrentView::RecentlyPlayed => &mut player.recently_played,
        CurrentView::Playlists => &mut player.playlists,
        CurrentView::Genres => &mut player.genres,
        CurrentView::Years => &mut player.years,
        CurrentView::Composers => &mut player.composers,
    }
}

/// The song list the current view shows, or `None` on any view whose rows are
/// not songs: the shared `Songs` buffer, the flat whole-library All Songs
/// list, and the flat Recently Played list. Those are the only views that draw
/// song rows, so the File info panel, Jump to File, the Save and Add-to-list
/// routes, and Play's idle-row start all resolve through this one mapping.
pub(in crate::ui) fn showing_song_list(player: &WinampPlayer) -> Option<&BrowseList<Song>> {
    match player.current_view {
        CurrentView::Songs => Some(&player.songs),
        CurrentView::AllSongs => Some(&player.all_songs),
        CurrentView::RecentlyPlayed => Some(&player.recently_played),
        _ => None,
    }
}

/// The album list the current view shows, or `None` on any view whose rows are
/// not albums: the per-artist `Albums` list, the flat whole-library All Albums
/// list, and the flat Recently Added list. Those are the three levels whose
/// rows open an album, so the album row presses resolve their selected row and
/// their stale-epoch rejection through this one mapping.
pub(in crate::ui) fn showing_album_list(player: &WinampPlayer) -> Option<&BrowseList<Album>> {
    match player.current_view {
        CurrentView::Albums => Some(&player.albums),
        CurrentView::AllAlbums => Some(&player.all_albums),
        CurrentView::RecentlyAdded => Some(&player.recently_added),
        _ => None,
    }
}

/// The kind of rows the showing browse level draws. This is the one
/// view-to-row-kind mapping: the Sort panel's field list, the context menu's
/// row offers, and the playing-row reveal all ask here rather than repeating
/// the view triples, and a new view has to be classified in one place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum BrowseRowKind {
    /// A list of song rows: `Songs`, `AllSongs`, or `RecentlyPlayed`.
    Songs,
    /// A list of album rows: `Albums`, `AllAlbums`, or `RecentlyAdded`.
    Albums,
    /// A list of in-memory group rows: `Genres`, `Years`, or `Composers`.
    Groups,
    /// Any other level: the artist and playlist lists.
    Other,
}

/// Classify the browse level `view` by the kind of rows it draws.
pub(in crate::ui) fn browse_row_kind(view: &CurrentView) -> BrowseRowKind {
    match view {
        CurrentView::Songs | CurrentView::AllSongs | CurrentView::RecentlyPlayed => {
            BrowseRowKind::Songs
        }
        CurrentView::Albums | CurrentView::AllAlbums | CurrentView::RecentlyAdded => {
            BrowseRowKind::Albums
        }
        CurrentView::Genres | CurrentView::Years | CurrentView::Composers => BrowseRowKind::Groups,
        CurrentView::Artists | CurrentView::Playlists => BrowseRowKind::Other,
    }
}

impl BrowseRowKind {
    /// `self` is one of the song-row levels.
    pub(in crate::ui) fn is_songs(self) -> bool {
        matches!(self, Self::Songs)
    }

    /// `self` is one of the album-row levels.
    pub(in crate::ui) fn is_albums(self) -> bool {
        matches!(self, Self::Albums)
    }

    /// `self` is one of the in-memory group-row levels.
    pub(in crate::ui) fn is_groups(self) -> bool {
        matches!(self, Self::Groups)
    }
}

/// The group at `epoch`/`index` in one in-memory group list, with the
/// [`SongsOrigin`] Back returns to. A stale epoch or out-of-range index is
/// `None`. Borrowed, so a caller that only reads the group (its ids, say) does
/// not deep-clone every song in it.
fn group_at(
    list: &BrowseList<SongGroup>,
    epoch: u64,
    index: usize,
    origin: SongsOrigin,
) -> Option<(&SongGroup, SongsOrigin)> {
    let group = list.select(epoch, index)?;
    Some((group, origin))
}

/// The songs of the row at `epoch`/`index` in one in-memory group list, with
/// the [`SongsOrigin`] Back returns to. A stale epoch or out-of-range index is
/// `None`. The songs are cloned because the caller stores them as its own
/// list; a caller that only reads them uses [`group_at`] through
/// [`selected_group_ref`].
fn group_songs_at(
    list: &BrowseList<SongGroup>,
    epoch: u64,
    index: usize,
    origin: SongsOrigin,
) -> Option<(Vec<Song>, SongsOrigin)> {
    group_at(list, epoch, index, origin).map(|(group, origin)| (group.songs.clone(), origin))
}

/// The selected group row (Genres, Years, or Composers) and the
/// [`SongsOrigin`] Back returns to, borrowed from the list the showing view
/// owns at that list's own epoch. `None` off those levels or with no selected
/// row. The groups are already in memory, so this fetches nothing and changes
/// no state; callers that need owned songs clone them from here, while id-only
/// callers read the existing rows.
pub(super) fn selected_group_ref(player: &WinampPlayer) -> Option<(&SongGroup, SongsOrigin)> {
    let (list, origin) = match player.current_view {
        CurrentView::Genres => (&player.genres, SongsOrigin::Genre),
        CurrentView::Years => (&player.years, SongsOrigin::Year),
        CurrentView::Composers => (&player.composers, SongsOrigin::Composer),
        _ => return None,
    };
    let index = list.selected()?;
    group_at(list, list.epoch, index, origin)
}

/// The selected row's songs on a group level, with the [`SongsOrigin`] Back
/// returns to. The one deep clone the playback and open paths need to store
/// the songs in their own list.
pub(super) fn selected_group(player: &WinampPlayer) -> Option<(Vec<Song>, SongsOrigin)> {
    selected_group_ref(player).map(|(group, origin)| (group.songs.clone(), origin))
}

/// Switches the browse view from a navigation action: shows `view`, leaves any
/// active search behind, and closes Jump to File. A replaced list's rows must
/// not stay reachable through Back or the panel, and the search's songs are
/// about to be replaced, so neither can still be treated as current.
pub(super) fn switch_view(player: &mut WinampPlayer, view: CurrentView) {
    player.search_active = false;
    player.current_view = view;
    player.jump_file_visible = false;
}

/// The Playlists rows for the saved song lists, each carrying the sentinel id,
/// the saved name, and the number of ids it stores, in saved order.
fn saved_playlist_rows(player: &WinampPlayer) -> impl Iterator<Item = Playlist> + '_ {
    player.saved_playlists.iter().map(|saved| Playlist {
        id: SAVED_PLAYLIST_ROW_ID.to_string(),
        name: saved.name.clone(),
        song_count: Some(saved.song_ids.len()),
    })
}

/// The library's playlist rows followed by one sentinel row per saved list,
/// the row set the Playlists view renders.
fn playlist_rows_with_saved(
    player: &WinampPlayer,
    library: impl IntoIterator<Item = Playlist>,
) -> Vec<Playlist> {
    let mut rows: Vec<Playlist> = library.into_iter().collect();
    rows.extend(saved_playlist_rows(player));
    rows
}

/// Rebuild the cached Playlists rows after a save, so the Playlists view
/// reached through Back (which does not refetch a parent list) lists the new
/// saved name beneath the library's rows. A list that has not landed yet is
/// left alone: its own reply appends the then-current saved lists.
pub(super) fn refresh_saved_playlist_rows(player: &mut WinampPlayer) {
    if !player.playlists.is_loaded() {
        return;
    }
    let library_rows: Vec<Playlist> = player
        .playlists
        .items
        .iter()
        .filter(|row| row.id != SAVED_PLAYLIST_ROW_ID)
        .cloned()
        .collect();
    let rows = playlist_rows_with_saved(player, library_rows);
    if rows == player.playlists.items {
        return;
    }
    player.playlists.store(rows);
}

/// Runs a browse fetch and then snaps the list it fills to the top.
/// Navigation replaces the visible list, so leaving the new level at the
/// previous list's scroll offset would hide its first rows; batching the
/// scroll with the fetch keeps the two one operation from the update loop.
pub(super) fn fetch_at_top(task: Task<Message>) -> Task<Message> {
    Task::batch([task, scroll::scroll_browse_to_top()])
}

/// Fetches one browse level and lands the replaced list scrolled to its first
/// row: [`fetch_level`]'s clear-then-issue-then-fetch, batched with
/// [`fetch_at_top`]'s scroll as one update-loop operation. Every navigation
/// and search arm that replaces the visible level repeats exactly this
/// composition, so the ordering lives here once. The Artists-level load
/// (`fetch::load_artists`) stays unwrapped: boot, Retry, and the post-sign-in
/// refresh (`lists::session_ready`) fill a list that is already showing, and
/// only `Reload`, which also switches the view, batches the scroll itself.
pub(super) fn fetch_level_at_top<T, Fut>(
    list: &mut BrowseList<T>,
    service: &AppleMusicService,
    context: String,
    fetch: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    loaded: impl Fn(Vec<T>) -> Message + Send + 'static,
    failed: impl Fn(String) -> Message + Send + 'static,
) -> Task<Message>
where
    T: Send + 'static,
    Fut: Future<Output = Result<Vec<T>, AppleMusicError>> + Send + 'static,
{
    fetch_at_top(fetch_level(list, service, context, fetch, loaded, failed))
}
