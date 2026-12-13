//! The Playlists level's row presses: opening a library playlist's songs and
//! the direct play of the selected row, including a saved list's sentinel.

use iced::Task;

use crate::ui::handlers::save_list::{play_saved_list, user_playlist_selected};
use crate::ui::{CurrentView, Message, SAVED_PLAYLIST_ROW_ID, SongsOrigin, WinampPlayer};

use super::super::{fetch_level_at_top, switch_view};
use super::fetch_context;

/// A playlist's row was pressed: load the playlist's songs into the shared
/// songs buffer and record the origin for Back. The playlist twin of the
/// album handler in [`super::albums`]: resolve the press against the Playlists list that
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
