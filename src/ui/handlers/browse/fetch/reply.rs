//! The stale-reply guard for browse fetch results.
//!
//! [`browse_reply`] re-checks the request and session generations on the UI
//! thread before dispatching a reply that `fetch_into` already mapped; the
//! handlers that apply the reply live in the parent module and in the
//! `failures` module.

use iced::Task;

use crate::ui::loading::SESSION_CHANGED_FETCH_REPORT;
use crate::ui::{CurrentView, Message, WinampPlayer};

/// A browse reply stamped with the request and session generations that
/// produced it. The executor-thread checks in `fetch_into` already dropped
/// replies a newer request or a stored session had superseded when they were
/// mapped. This re-checks both stamps on the UI thread, where the store
/// happens, closing the window between those checks and this handler: a
/// navigation there issues a newer request, and a re-sign-in there stores a
/// new session, and in either case the stale reply must not repopulate the
/// list, record its error, or write the previous account's rows to the cache.
pub(in crate::ui) fn browse_reply(
    player: &mut WinampPlayer,
    issued: u64,
    session: u64,
    reply: Box<Message>,
) -> Task<Message> {
    if !player.apple_music_service.session_is_current(session) {
        fail_session_changed_reply(player, issued, reply.as_ref());
        return Task::none();
    }
    let current = match reply.as_ref() {
        Message::ArtistsLoaded(_) | Message::ArtistsLoadFailed(_) => {
            player.artists.is_current(issued)
        }
        Message::AlbumsLoaded(_) | Message::AlbumsLoadFailed(_) => player.albums.is_current(issued),
        Message::SongsLoaded(_) | Message::SongsLoadFailed(_) => player.songs.is_current(issued),
        // The album play's reply must also still be showing the Songs view:
        // a reply that lands after Back, or after another level replaced it,
        // must not store the album's rows or start its first song.
        Message::AlbumPlaybackLoaded(_)
        | Message::ArtistPlaybackLoaded(_)
        | Message::PlaylistPlaybackLoaded(_) => {
            player.songs.is_current(issued) && player.current_view == CurrentView::Songs
        }
        // The saved-list play's reply needs the same guard: a reply after Back
        // or another view must not store the list's rows or start its first
        // song.
        Message::UserPlaylistPlaybackLoaded(_) => {
            player.songs.is_current(issued) && player.current_view == CurrentView::Songs
        }
        // The album and artist append replies need the same guard: a reply
        // after Back or another view must not store the rows or open the
        // panel.
        Message::AlbumSongsToAddLoaded(_) | Message::ArtistSongsToAddLoaded(_) => {
            player.songs.is_current(issued) && player.current_view == CurrentView::Songs
        }
        Message::UserPlaylistLoaded(_) => player.songs.is_current(issued),
        Message::AllSongsLoaded(_) | Message::AllSongsLoadFailed(_) => {
            player.all_songs.is_current(issued)
        }
        Message::AllAlbumsLoaded(_) | Message::AllAlbumsLoadFailed(_) => {
            player.all_albums.is_current(issued)
        }
        Message::RecentlyAddedLoaded(_) | Message::RecentlyAddedLoadFailed(_) => {
            player.recently_added.is_current(issued)
        }
        Message::RecentlyPlayedLoaded(_) | Message::RecentlyPlayedLoadFailed(_) => {
            player.recently_played.is_current(issued)
        }
        Message::PlaylistsLoaded(_) | Message::PlaylistsLoadFailed(_) => {
            player.playlists.is_current(issued)
        }
        Message::GenresLoaded(_) | Message::GenresLoadFailed(_) => player.genres.is_current(issued),
        Message::YearsLoaded(_) | Message::YearsLoadFailed(_) => player.years.is_current(issued),
        Message::ComposersLoaded(_) | Message::ComposersLoadFailed(_) => {
            player.composers.is_current(issued)
        }
        _ => true,
    };
    if current {
        crate::ui::update(player, *reply)
    } else {
        Task::none()
    }
}

/// Clears the loading flag a browse fetch left behind when a stored-session
/// change made its reply stale. The reply's own rows, error, and offline
/// cache serve are never applied: they belong to the replaced session. The
/// message variant still names the list that made the request, so only that
/// list is failed (and only while it is still loading this request's
/// generation), with the session-changed report.
fn fail_session_changed_reply(player: &mut WinampPlayer, issued: u64, reply: &Message) {
    match reply {
        Message::ArtistsLoaded(_) | Message::ArtistsLoadFailed(_) => {
            player
                .artists
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::AlbumsLoaded(_) | Message::AlbumsLoadFailed(_) => {
            player
                .albums
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::SongsLoaded(_)
        | Message::SongsLoadFailed(_)
        | Message::AlbumPlaybackLoaded(_)
        | Message::ArtistPlaybackLoaded(_)
        | Message::PlaylistPlaybackLoaded(_)
        | Message::UserPlaylistLoaded(_)
        | Message::UserPlaylistPlaybackLoaded(_)
        | Message::AlbumSongsToAddLoaded(_)
        | Message::ArtistSongsToAddLoaded(_) => {
            player
                .songs
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::AllSongsLoaded(_) | Message::AllSongsLoadFailed(_) => {
            player
                .all_songs
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::AllAlbumsLoaded(_) | Message::AllAlbumsLoadFailed(_) => {
            player
                .all_albums
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::RecentlyAddedLoaded(_) | Message::RecentlyAddedLoadFailed(_) => {
            player
                .recently_added
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::RecentlyPlayedLoaded(_) | Message::RecentlyPlayedLoadFailed(_) => {
            player
                .recently_played
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::PlaylistsLoaded(_) | Message::PlaylistsLoadFailed(_) => {
            player
                .playlists
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::GenresLoaded(_) | Message::GenresLoadFailed(_) => {
            player
                .genres
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::YearsLoaded(_) | Message::YearsLoadFailed(_) => {
            player
                .years
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        Message::ComposersLoaded(_) | Message::ComposersLoadFailed(_) => {
            player
                .composers
                .fail_superseded_fetch(issued, SESSION_CHANGED_FETCH_REPORT);
        }
        _ => {}
    }
}

/// A browse reply that a newer request for the same list has superseded:
/// `fetch_into` emits this instead of the `*Loaded` message so the stale
/// reply never reaches `BrowseList::store`. The handler is a no-op.
pub(in crate::ui) fn ignored(_player: &mut WinampPlayer) -> Task<Message> {
    Task::none()
}
