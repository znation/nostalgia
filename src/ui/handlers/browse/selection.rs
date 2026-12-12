//! The browse row presses: the artist, album, playlist, flat row, and
//! in-memory group (Genre, Year, Composer) selections that step down the
//! library's listing hierarchy, plus the shared `show_group_songs` transition.
//! Two of the same presses do one thing: `select_row` only decides whether the
//! row is already the selected one, so a second press opens it.
//!
//! The fetches these handlers issue and the `*Loaded`/`*LoadFailed` replies
//! that fill the lists live in [`super::fetch`]; the flat Artist-view lists
//! (All Songs, All Albums, Recently Played, Recently Added, Playlists, Genres,
//! Years, Composers) in [`super::lists`]; and the row-order edits (Sort,
//! Reverse, Randomize, the Alt+Up/Down move) in [`super::ordering`].

use iced::Task;

use crate::apple_music::AppleMusicError;
use crate::library::{Album, Song};
use crate::timeout::with_timeout;
use crate::ui::loading::{FETCH_TIMEOUT, fetch_failure_report, fetch_timeout_report, query_into};
use crate::ui::{CurrentView, Message, SAVED_PLAYLIST_ROW_ID, SongsOrigin, WinampPlayer};

use super::super::save_list::{play_saved_list, user_playlist_selected};
use super::{
    fetch, fetch_level_at_top, group_songs_at, scroll, selected_group, showing_list, switch_view,
};

/// The context a browse fetch's failure report carries: the action, the row's
/// human-readable name, and the id the request used. The id alone told the user
/// nothing when the browse panel showed the report; the name says which row
/// they opened, while the id keeps the exact query in the log. Both are
/// formatted with `Debug`, so a control character in a remote-supplied name or
/// id is escaped instead of reaching the panel or terminal raw.
fn fetch_context(action: &str, name: &str, id: &str) -> String {
    format!("{action} {name:?} (id {id:?})")
}

/// The reply for a remote `add-album-to-list` or `add-artist-to-list`
/// fetch: its loaded songs when the fetch answered, or
/// [`Message::RemoteSongsToAddFailed`] carrying the failure report when it
/// returned an error or timed out. `loaded` builds the level's
/// `*SongsToAddRemoteLoaded` message, so both commands share one set of
/// failure arms and neither can turn a network failure back into an empty
/// song list. Kept apart from the fetch so the timeout arm is testable
/// without waiting out [`FETCH_TIMEOUT`].
pub(in crate::ui) fn remote_songs_to_add_reply(
    context: &str,
    result: Option<Result<Vec<Song>, AppleMusicError>>,
    loaded: impl FnOnce(Vec<Song>) -> Message,
) -> Message {
    match result {
        Some(Ok(songs)) => loaded(songs),
        Some(Err(error)) => Message::RemoteSongsToAddFailed {
            report: fetch_failure_report(context, &error),
        },
        None => Message::RemoteSongsToAddFailed {
            report: fetch_timeout_report(context, FETCH_TIMEOUT),
        },
    }
}

/// An artist's row was pressed: step down to the Albums level and fetch that
/// artist's albums. As with `TrackSelected`, the row message carries the
/// artist's index and its list's epoch. A mismatched epoch is a stale press
/// from a replaced list; an out-of-range index has no artist to browse.
/// `artists.select` rejects both.
pub(in crate::ui) fn artist_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some(artist) = player.artists.select(epoch, index) else {
        return Task::none();
    };
    let context = fetch_context("loading albums for artist", &artist.name, &artist.id);
    let artist_id = artist.id.clone();
    switch_view(player, CurrentView::Albums);
    // Drop the previous artist's albums before the new fetch lands:
    // otherwise the Albums view renders them, and a press during the
    // fetch resolves against the wrong artist's list.
    fetch_level_at_top(
        &mut player.albums,
        &player.apple_music_service,
        context,
        move |service| async move { service.get_albums_by_artist(&artist_id).await },
        Message::AlbumsLoaded,
        Message::AlbumsLoadFailed,
    )
}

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
    if super::super::save_list::saved_playlist_index(player, name).is_none() {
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

/// A remote-control `add-artist-to-list` command: fetch the selected row's
/// artist on `Artists` and reply with every song in the artist fetch's album
/// order, to be appended to the named saved list. Unlike
/// [`add_selected_artist_to_list`], it never switches view or replaces a browse
/// list: no `BrowseList` is cleared, marked loading, or stored, so the showing
/// rows, selection, panel, and playback are untouched while the fetch is in
/// flight. A non-Artists view, no selected row, a stale epoch, or a name no
/// saved list carries schedules nothing; the fetch is bounded by
/// [`FETCH_TIMEOUT`], and a failed or timed-out fetch replies through
/// [`Message::RemoteSongsToAddFailed`] so the failure is reported on stderr
/// instead of looking like an artist with no songs; nothing is appended. The
/// stored session is captured with the request and compared by the reply, so a
/// sign-in or sign-out while the fetch is in flight also appends nothing.
pub(in crate::ui) fn add_selected_artist_to_list_remote(
    player: &mut WinampPlayer,
    name: &str,
) -> Task<Message> {
    if player.current_view != CurrentView::Artists {
        return Task::none();
    }
    let Some(index) = player.artists.selected() else {
        return Task::none();
    };
    let epoch = player.artists.epoch;
    let Some(artist) = player.artists.select(epoch, index) else {
        return Task::none();
    };
    if super::super::save_list::saved_playlist_index(player, name).is_none() {
        return Task::none();
    }
    let context = format!(
        "adding artist {:?} (id {:?}) songs to saved list {name:?}",
        artist.name, artist.id
    );
    let artist_id = artist.id.clone();
    let session = player.apple_music_service.session();
    let name = name.to_string();
    query_into(
        &player.apple_music_service,
        move |service| async move {
            with_timeout(FETCH_TIMEOUT, async move {
                service.get_songs_by_artist(&artist_id).await
            })
            .await
        },
        move |songs| {
            remote_songs_to_add_reply(&context, songs, move |songs| {
                Message::ArtistSongsToAddRemoteLoaded {
                    name,
                    session,
                    songs,
                }
            })
        },
    )
}

/// The Artists level's direct play: play every song of the selected artist's
/// albums in album order. A non-Artists view or no selected row schedules
/// nothing. Otherwise it captures the selected row's id, records
/// [`SongsOrigin::Artist`] so Back returns to Artists, clears and fetches the
/// shared Songs list, and starts row 0 once the songs land through the shared
/// [`songs_playback_loaded`](super::fetch::songs_playback_loaded) reply.
/// An artist with no albums stores an empty Songs list and starts nothing,
/// and the reply's generation guard drops one that arrives after Back.
pub(in crate::ui) fn play_selected_artist(player: &mut WinampPlayer) -> Task<Message> {
    artist_songs(player, ArtistOutcome::Play)
}

/// The Artists level's append: fetch every song of the selected artist's
/// albums into the shared Songs list and open the `ADD TO LIST` panel for
/// them instead of playing. A non-Artists view or no selected row schedules
/// nothing; otherwise it runs the same artist fetch and Songs transition
/// [`play_selected_artist`] does, then opens the panel when the songs land.
pub(in crate::ui) fn add_selected_artist_to_list(player: &mut WinampPlayer) -> Task<Message> {
    artist_songs(player, ArtistOutcome::AppendToList)
}

/// Which reply the artist fetch publishes once its songs land: the direct
/// play, or the append that opens the `ADD TO LIST` panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArtistOutcome {
    /// Store the songs and start row 0.
    Play,
    /// Store the songs and open the `ADD TO LIST` panel for them.
    AppendToList,
}

/// Fetch an artist's songs into the shared Songs list and record the origin
/// Back returns to. The shared body of [`play_selected_artist`] and
/// [`add_selected_artist_to_list`]: it keeps the existing Artists view,
/// selected-row, and epoch checks, sets [`SongsOrigin::Artist`], switches to
/// Songs, clears the old rows through `fetch_level_at_top`, and fetches with
/// `get_songs_by_artist`. `outcome` chooses the reply: the play uses
/// `ArtistPlaybackLoaded` to start row 0 once the songs land, and the append
/// uses `ArtistSongsToAddLoaded` to open the panel for them.
fn artist_songs(player: &mut WinampPlayer, outcome: ArtistOutcome) -> Task<Message> {
    if player.current_view != CurrentView::Artists {
        return Task::none();
    }
    let Some(index) = player.artists.selected() else {
        return Task::none();
    };
    let epoch = player.artists.epoch;
    let Some(artist) = player.artists.select(epoch, index) else {
        return Task::none();
    };
    let context = fetch_context("loading songs from artist", &artist.name, &artist.id);
    let artist_id = artist.id.clone();
    player.songs_origin = SongsOrigin::Artist;
    switch_view(player, CurrentView::Songs);
    // As with the album play, clear the previous rows before the fetch lands
    // so they cannot be shown or pressed while this artist's fetch is in
    // flight.
    let loaded = match outcome {
        ArtistOutcome::Play => Message::ArtistPlaybackLoaded,
        ArtistOutcome::AppendToList => Message::ArtistSongsToAddLoaded,
    };
    fetch_level_at_top(
        &mut player.songs,
        &player.apple_music_service,
        context,
        move |service| async move { service.get_songs_by_artist(&artist_id).await },
        loaded,
        Message::SongsLoadFailed,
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

/// A browse row was pressed once. Select it in the showing list; only a
/// second press on the row that is already selected opens it, through
/// [`open_row`]. A stale epoch or out-of-range index is rejected by
/// `BrowseList::select_row` and leaves the selection alone, and a first press
/// schedules no fetch, playback, or view change.
pub(in crate::ui) fn select_row(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let already_selected = showing_list(player).select_row(epoch, index);
    if already_selected == Some(true) {
        open_row(player, epoch, index)
    } else {
        Task::none()
    }
}

/// The remote `select-row` command: select the showing list's one-based
/// `row`, the twin of [`select_row`] without its second-press open. A row
/// number past the rows, an empty list, or a loading or failed list changes
/// nothing; the already-selected row stays selected and does not open, unlike
/// a second press. A selection that changed scrolls the list only as far as
/// needed to show the row, like a selection step.
pub(in crate::ui) fn select_row_remote(player: &mut WinampPlayer, row: usize) -> Task<Message> {
    let Some(index) = row.checked_sub(1) else {
        return Task::none();
    };
    let list = showing_list(player);
    if !list.has_loaded_rows() {
        return Task::none();
    }
    let epoch = list.epoch();
    match list.select_row(epoch, index) {
        Some(false) => scroll::reveal_browse_row(index),
        _ => Task::none(),
    }
}

/// The browse view's Open button: open the row the showing list has selected
/// through the same message a second press dispatches. Nothing selected means
/// nothing to open, so the press is a no-op that schedules no task.
pub(in crate::ui) fn open_selected(player: &mut WinampPlayer) -> Task<Message> {
    let selection = {
        let list = showing_list(player);
        list.selected().map(|index| (list.epoch(), index))
    };
    let Some((epoch, index)) = selection else {
        return Task::none();
    };
    open_row(player, epoch, index)
}

/// Dispatches the existing open action for the showing list: the artist,
/// album, track, or playlist selection message the old single row press used
/// to emit directly. Those handlers keep their epoch/index staleness checks,
/// fetch clearing, and playback path, so selecting a row first changes only
/// when the action fires, not what it does.
fn open_row(player: &WinampPlayer, epoch: u64, index: usize) -> Task<Message> {
    match player.current_view {
        CurrentView::Artists => Task::done(Message::ArtistSelected { epoch, index }),
        CurrentView::Albums | CurrentView::AllAlbums | CurrentView::RecentlyAdded => {
            Task::done(Message::AlbumSelected { epoch, index })
        }
        CurrentView::Songs | CurrentView::AllSongs | CurrentView::RecentlyPlayed => {
            Task::done(Message::TrackSelected { epoch, index })
        }
        CurrentView::Playlists => Task::done(Message::PlaylistSelected { epoch, index }),
        CurrentView::Genres => Task::done(Message::GenreSelected { epoch, index }),
        CurrentView::Years => Task::done(Message::YearSelected { epoch, index }),
        CurrentView::Composers => Task::done(Message::ComposerSelected { epoch, index }),
    }
}

/// A playlist's row was pressed: load the playlist's songs into the shared
/// songs buffer and record the origin for Back. The playlist twin of the
/// album handler above: resolve the press against the Playlists list that
/// rendered it, rejecting a stale epoch or out-of-range index.
pub(in crate::ui) fn playlist_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some(playlist) = player.playlists.select(epoch, index) else {
        return Task::none();
    };
    if playlist.id == SAVED_PLAYLIST_ROW_ID {
        // A saved song list's sentinel row: open the saved list the row
        // names instead of querying the server for the sentinel id.
        let name = playlist.name.clone();
        return user_playlist_selected(player, &name);
    }
    playlist_songs(player, epoch, index, PlaylistOutcome::Open)
}

/// The Playlists level's direct play: play the selected row of the showing
/// Playlists list. A non-Playlists view or no selected row schedules nothing.
/// A saved list's sentinel row plays that saved list through its own
/// resolution; every other row runs the same playlist fetch and Songs
/// transition [`playlist_selected`] does, then starts the first row when the
/// songs land.
pub(in crate::ui) fn play_selected_playlist(player: &mut WinampPlayer) -> Task<Message> {
    if player.current_view != CurrentView::Playlists {
        return Task::none();
    }
    let epoch = player.playlists.epoch;
    let Some(index) = player.playlists.selected() else {
        return Task::none();
    };
    let Some(playlist) = player.playlists.select(epoch, index) else {
        return Task::none();
    };
    if playlist.id == SAVED_PLAYLIST_ROW_ID {
        let name = playlist.name.clone();
        return play_saved_list(player, &name);
    }
    playlist_songs(player, epoch, index, PlaylistOutcome::Play)
}

/// Which reply the library playlist fetch publishes once its songs land: the
/// plain open or the direct play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlaylistOutcome {
    /// Store the songs as [`playlist_selected`] always has.
    Open,
    /// Store the songs and start row 0.
    Play,
}

/// Fetch a library playlist's songs into the shared Songs list and record the
/// origin Back returns to. The shared body of [`playlist_selected`] and
/// [`play_selected_playlist`]: it resolves the press against the Playlists
/// list that rendered it, rejecting a stale epoch or out-of-range row, and
/// `outcome` chooses the reply — `SongsLoaded` for an open, or
/// `PlaylistPlaybackLoaded` to start row 0 once the songs land.
fn playlist_songs(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
    outcome: PlaylistOutcome,
) -> Task<Message> {
    let Some(playlist) = player.playlists.select(epoch, index) else {
        return Task::none();
    };
    let context = fetch_context("loading songs from playlist", &playlist.name, &playlist.id);
    let playlist_id = playlist.id.clone();
    player.songs_origin = SongsOrigin::Playlist;
    switch_view(player, CurrentView::Songs);
    // Clear the previous list before the fetch lands, as the album handler
    // does, so a press during the fetch cannot resolve against stale
    // rows.
    let loaded = match outcome {
        PlaylistOutcome::Open => Message::SongsLoaded,
        PlaylistOutcome::Play => Message::PlaylistPlaybackLoaded,
    };
    fetch_level_at_top(
        &mut player.songs,
        &player.apple_music_service,
        context,
        move |service| async move { service.get_songs_from_playlist(&playlist_id).await },
        loaded,
        Message::SongsLoadFailed,
    )
}

/// Show an in-memory song group (a genre's or a year's) in the shared songs
/// buffer and record its origin for Back. Starting a songs fetch generation
/// makes an in-flight album or playlist reply stale.
pub(in crate::ui) fn show_group_songs(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
    origin: SongsOrigin,
) -> Task<Message> {
    player.songs.begin_fetch();
    fetch::store_songs(&mut player.songs, songs);
    player.songs_origin = origin;
    switch_view(player, CurrentView::Songs);
    scroll::scroll_browse_to_top()
}

/// The group levels' direct play: play the selected genre's, year's, or
/// composer's songs, already grouped in memory. A non-group view or no selected
/// row schedules nothing. Otherwise it resolves the selected row's songs and
/// origin through [`selected_group`], stores them through the same
/// [`show_group_songs`] transition the open path uses — recording
/// `SongsOrigin::Genre`, `SongsOrigin::Year`, or `SongsOrigin::Composer` for
/// Back — and starts row 0 through the same playback handler a row press goes
/// through when the stored list is non-empty. A group with no songs stores an
/// empty `Songs` list and starts nothing.
pub(in crate::ui) fn play_selected_group(player: &mut WinampPlayer) -> Task<Message> {
    let Some((songs, origin)) = selected_group(player) else {
        return Task::none();
    };
    let scroll = show_group_songs(player, songs, origin);
    if player.songs.items.is_empty() {
        return scroll;
    }
    let epoch = player.songs.epoch;
    Task::batch([
        scroll,
        super::super::playback::track_selected(player, epoch, 0),
    ])
}

/// A genre's row was opened: show the genre's songs, already grouped in
/// memory, in the shared songs buffer and record the origin for Back. A stale
/// epoch or out-of-range index is rejected like the playlist twin's. Starting
/// a songs fetch generation makes an in-flight album or playlist reply stale.
pub(in crate::ui) fn genre_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some((songs, origin)) = group_songs_at(&player.genres, epoch, index, SongsOrigin::Genre)
    else {
        return Task::none();
    };
    show_group_songs(player, songs, origin)
}

/// A year's row was opened: the Years twin of [`genre_selected`], showing the
/// year's songs in the shared songs buffer with `SongsOrigin::Year` for Back.
pub(in crate::ui) fn year_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some((songs, origin)) = group_songs_at(&player.years, epoch, index, SongsOrigin::Year)
    else {
        return Task::none();
    };
    show_group_songs(player, songs, origin)
}

/// A composer's row was opened: the Composers twin of [`year_selected`],
/// showing the composer's songs in the shared songs buffer with
/// `SongsOrigin::Composer` for Back.
pub(in crate::ui) fn composer_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some((songs, origin)) =
        group_songs_at(&player.composers, epoch, index, SongsOrigin::Composer)
    else {
        return Task::none();
    };
    show_group_songs(player, songs, origin)
}

/// Ctrl+Up or Ctrl+Down was pressed: step the showing list's selection bar
/// one row up or down (`down`), Winamp's playlist editor's selection keys,
/// beside [`super::ordering::move_selected_row`]'s Alt row move. The rows
/// stay where they are and no epoch is bumped — a selection step names the
/// showing list itself, so there is no stale index to reject — and every
/// list, view, search state, and playback state the showing one is left
/// alone. A step that changes the selection scrolls the list only as far as
/// needed to show it, like the row moves; a no-op step (nothing selected, an
/// edge repeat, or a loading or failed list) schedules no task.
pub(in crate::ui) fn move_browse_selection(player: &mut WinampPlayer, down: bool) -> Task<Message> {
    let moved_to = showing_list(player).move_selection(down);
    moved_to.map_or_else(Task::none, scroll::reveal_browse_row)
}
