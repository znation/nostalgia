//! The Artists level's row presses: opening an artist's albums, and the
//! direct play and append that fetch every song of the selected artist.
//! These are the artist twins of the album handlers in [`super::albums`].

use iced::Task;

use crate::timeout::with_timeout;
use crate::ui::handlers::save_list::saved_playlist_index;
use crate::ui::loading::{FETCH_TIMEOUT, query_into};
use crate::ui::{CurrentView, Message, SongsOrigin, WinampPlayer};

use super::super::{fetch_level_at_top, switch_view};
use super::{fetch_context, remote_songs_to_add_reply};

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
    if saved_playlist_index(player, name).is_none() {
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
/// [`songs_playback_loaded`](super::super::fetch::songs_playback_loaded) reply.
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
