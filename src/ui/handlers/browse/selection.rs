//! The browse row presses: the artist, album, playlist, flat row, and
//! in-memory group (Genre, Year, Composer) selections that step down the
//! library's listing hierarchy. Each level's presses live in its own child:
//! [`artists`], [`albums`], [`playlists`], [`groups`], and [`rows`] for the
//! showing list's selection and Open. Two of the same presses do one thing:
//! `select_row` only decides whether the row is already the selected one, so a
//! second press opens it.
//!
//! The fetches these handlers issue and the `*Loaded`/`*LoadFailed` replies
//! that fill the lists live in [`super::fetch`]; the flat Artist-view lists
//! (All Songs, All Albums, Recently Played, Recently Added, Playlists, Genres,
//! Years, Composers) in [`super::lists`]; and the row-order edits (Sort,
//! Reverse, Randomize, the Alt+Up/Down move) in [`super::ordering`].

use std::future::Future;

use iced::Task;

use crate::apple_music::{AppleMusicError, AppleMusicService};
use crate::library::Song;
use crate::music_kit_auth::MusicKitSession;
use crate::timeout::with_timeout;
use crate::ui::handlers::save_list::saved_playlist_index;
use crate::ui::loading::{FETCH_TIMEOUT, fetch_failure_report, fetch_timeout_report, query_into};
use crate::ui::{Message, WinampPlayer};

mod albums;
mod artists;
mod groups;
mod playlists;
mod rows;

pub(in crate::ui) use self::albums::{
    add_selected_album_to_list, add_selected_album_to_list_remote, album_selected,
    play_selected_album,
};
pub(in crate::ui) use self::artists::{
    add_selected_artist_to_list, add_selected_artist_to_list_remote, artist_selected,
    play_selected_artist,
};
pub(in crate::ui) use self::groups::{
    composer_selected, genre_selected, play_selected_group, show_group_songs, year_selected,
};
pub(in crate::ui) use self::playlists::{play_selected_playlist, playlist_selected};
pub(in crate::ui) use self::rows::{
    move_browse_selection, open_selected, select_row, select_row_remote,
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

/// Issue a remote `add-album-to-list` or `add-artist-to-list` fetch through
/// [`query_into`], bounded by [`FETCH_TIMEOUT`], and map its answer through
/// [`remote_songs_to_add_reply`]. The shared body of
/// [`add_selected_album_to_list_remote`] and
/// [`add_selected_artist_to_list_remote`]:
/// it schedules nothing when no saved list carries `name`, captures the stored
/// session with the request so a sign-in or sign-out while the fetch is in
/// flight appends nothing, and hands `context` to the failure report so a
/// network failure names the row the command targeted. `fetch` issues the
/// level's service call and `loaded` builds its `*SongsToAddRemoteLoaded`
/// message from the captured name, session, and songs.
fn fetch_remote_songs_to_add<Fut>(
    player: &WinampPlayer,
    name: &str,
    context: String,
    fetch: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    loaded: impl FnOnce(String, Option<MusicKitSession>, Vec<Song>) -> Message + Send + 'static,
) -> Task<Message>
where
    Fut: Future<Output = Result<Vec<Song>, AppleMusicError>> + Send + 'static,
{
    if saved_playlist_index(player, name).is_none() {
        return Task::none();
    }
    let session = player.apple_music_service.session();
    let name = name.to_string();
    query_into(
        &player.apple_music_service,
        move |service| async move { with_timeout(FETCH_TIMEOUT, fetch(service)).await },
        move |songs| {
            remote_songs_to_add_reply(&context, songs, move |songs| loaded(name, session, songs))
        },
    )
}
