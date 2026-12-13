//! The album levels' row presses: opening an album's songs, and the direct
//! play, append, and remote append that resolve against the showing album
//! list (`Albums`, `All Albums`, or `Recently Added`).

use iced::Task;

use crate::library::Album;
use crate::timeout::with_timeout;
use crate::ui::handlers::save_list::saved_playlist_index;
use crate::ui::loading::{FETCH_TIMEOUT, query_into};
use crate::ui::{CurrentView, Message, SongsOrigin, WinampPlayer};

use super::super::{fetch_level_at_top, switch_view};
use super::{fetch_context, remote_songs_to_add_reply};

/// An album's row was pressed: step down to the Songs level and fetch that
/// album's songs. The album twin of the artist handler above. The Songs view
/// can be opened from the per-artist Albums list or from the flat All
/// Albums list, so resolve the press against the list that view rendered;
/// `select` rejects the same stale-epoch and out-of-range presses either
/// way. The origin is recorded from the same view, so Back later returns to
/// the level the row came from.
pub(in crate::ui) fn album_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    album_songs(player, epoch, index, AlbumOutcome::Open)
}

/// The album levels' append: fetch the selected row's album and open the
/// `ADD TO LIST` panel for its songs instead of playing them. A non-album view
/// or no selected row schedules nothing; otherwise it runs the same album
/// fetch and Songs transition [`play_selected_album`] does, then opens the
/// panel when the songs land.
pub(in crate::ui) fn add_selected_album_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some((epoch, index)) = selected_album_row(player) else {
        return Task::none();
    };
    album_songs(player, epoch, index, AlbumOutcome::AppendToList)
}

/// A remote-control `add-album-to-list` command: fetch the selected row's album
/// on `Albums`, `All Albums`, or `Recently Added` and reply with every song in
/// the album's fetched order, to be appended to the named saved list. Unlike
/// [`add_selected_album_to_list`], it never switches view or replaces a browse
/// list: no `BrowseList` is cleared, marked loading, or stored, so the showing
/// rows, selection, panel, and playback are untouched while the fetch is in
/// flight. A non-album view, no selected row, a stale epoch, or a name no saved
/// list carries schedules nothing; the fetch is bounded by [`FETCH_TIMEOUT`],
/// and a failed or timed-out fetch replies through
/// [`Message::RemoteSongsToAddFailed`] so the failure is reported on stderr
/// instead of looking like an album with no songs; nothing is appended. The
/// stored session is captured with the request and compared by the reply, so a
/// sign-in or sign-out while the fetch is in flight also appends nothing.
pub(in crate::ui) fn add_selected_album_to_list_remote(
    player: &mut WinampPlayer,
    name: &str,
) -> Task<Message> {
    let Some((epoch, index)) = selected_album_row(player) else {
        return Task::none();
    };
    let Some(album) = album_at(player, epoch, index) else {
        return Task::none();
    };
    if saved_playlist_index(player, name).is_none() {
        return Task::none();
    }
    let context = format!(
        "adding album {:?} (id {:?}) songs to saved list {name:?}",
        album.title, album.id
    );
    let album_id = album.id.clone();
    let session = player.apple_music_service.session();
    let name = name.to_string();
    query_into(
        &player.apple_music_service,
        move |service| async move {
            with_timeout(FETCH_TIMEOUT, async move {
                service.get_songs_from_album(&album_id).await
            })
            .await
        },
        move |songs| {
            remote_songs_to_add_reply(&context, songs, move |songs| {
                Message::AlbumSongsToAddRemoteLoaded {
                    name,
                    session,
                    songs,
                }
            })
        },
    )
}

/// The album levels' direct play: play the selected row of the showing album
/// list. A non-album view or no selected row schedules nothing. Otherwise it
/// runs the same album fetch and Songs transition [`album_selected`] does,
/// then starts the first row when the songs land.
pub(in crate::ui) fn play_selected_album(player: &mut WinampPlayer) -> Task<Message> {
    let Some((epoch, index)) = selected_album_row(player) else {
        return Task::none();
    };
    album_songs(player, epoch, index, AlbumOutcome::Play)
}

/// The selected row of the showing album list — per-artist `Albums`, flat
/// `All Albums`, or `Recently Added` — as its epoch and index, or `None` for
/// any other view or when no row is selected. The album handlers resolve
/// their press through it before fetching.
fn selected_album_row(player: &WinampPlayer) -> Option<(u64, usize)> {
    let (epoch, index) = match player.current_view {
        CurrentView::Albums => (player.albums.epoch, player.albums.selected()),
        CurrentView::AllAlbums => (player.all_albums.epoch, player.all_albums.selected()),
        CurrentView::RecentlyAdded => (
            player.recently_added.epoch,
            player.recently_added.selected(),
        ),
        _ => return None,
    };
    index.map(|index| (epoch, index))
}

/// The album at `epoch`/`index` in the showing album list, rejecting the same
/// stale-epoch and out-of-range rows `BrowseList::select` does. A view that is
/// not one of the flat album levels resolves against the per-artist `Albums`
/// list, the list `AlbumSelected` opens from.
fn album_at(player: &WinampPlayer, epoch: u64, index: usize) -> Option<&Album> {
    match player.current_view {
        CurrentView::AllAlbums => player.all_albums.select(epoch, index),
        CurrentView::RecentlyAdded => player.recently_added.select(epoch, index),
        _ => player.albums.select(epoch, index),
    }
}

/// Which reply the album fetch publishes once its songs land: the plain album
/// open, the direct play, or the append that opens the `ADD TO LIST` panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlbumOutcome {
    /// Store the songs as [`album_selected`] always has.
    Open,
    /// Store the songs and start row 0.
    Play,
    /// Store the songs and open the `ADD TO LIST` panel for them.
    AppendToList,
}

/// Fetch an album's songs into the shared Songs list and record the origin
/// Back returns to. The shared body of [`album_selected`],
/// [`play_selected_album`], and [`add_selected_album_to_list`]: it resolves
/// the press against the list the view is showing — per-artist `Albums`, flat
/// `All Albums`, or `Recently Added` — and rejects a stale epoch or out-of-range
/// row. `outcome` chooses the reply: opening the album keeps the plain
/// `SongsLoaded` reply, the direct play uses `AlbumPlaybackLoaded` to start row
/// 0 once the songs land, and the append uses `AlbumSongsToAddLoaded` to open
/// the panel for them.
fn album_songs(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
    outcome: AlbumOutcome,
) -> Task<Message> {
    let from_all_albums = player.current_view == CurrentView::AllAlbums;
    let from_recently_added = player.current_view == CurrentView::RecentlyAdded;
    let Some(album) = album_at(player, epoch, index) else {
        return Task::none();
    };
    let context = fetch_context(
        "loading songs from album",
        &album.display_title(),
        &album.id,
    );
    let album_id = album.id.clone();
    player.songs_origin = if from_all_albums {
        SongsOrigin::AllAlbums
    } else if from_recently_added {
        SongsOrigin::RecentlyAdded
    } else {
        SongsOrigin::Album
    };
    switch_view(player, CurrentView::Songs);
    // The songs twin of the artist handler above: clear the previous
    // album's songs so they cannot be shown or pressed while the new
    // album's fetch is in flight.
    let loaded = match outcome {
        AlbumOutcome::Open => Message::SongsLoaded,
        AlbumOutcome::Play => Message::AlbumPlaybackLoaded,
        AlbumOutcome::AppendToList => Message::AlbumSongsToAddLoaded,
    };
    fetch_level_at_top(
        &mut player.songs,
        &player.apple_music_service,
        context,
        move |service| async move { service.get_songs_from_album(&album_id).await },
        loaded,
        Message::SongsLoadFailed,
    )
}
