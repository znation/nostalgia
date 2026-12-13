//! Opening a stored list: turn its saved song ids into the showing Songs list,
//! with the browse-reply request and session generations and the timeout that
//! a failed or superseded resolution needs.
//!
//! The stored-list lookups live in the parent [`super`].

use super::*;

/// What a resolved saved song list does once its ids are answered: show the
/// rows, or show them and start the first one. Naming the two outcomes keeps
/// bare `true`/`false` out of the shared helpers' call sites, where a swapped
/// value would silently turn a play into a plain open (or the reverse).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SavedListStart {
    /// Store the resolved rows and leave the transport alone.
    Show,
    /// Store the resolved rows and start the first one when the list is not
    /// empty.
    Play,
}

/// The longest a saved list's whole id resolution may run before the UI
/// gives up on it: the browse fetches' [`FETCH_TIMEOUT`], because a saved
/// list is one browse operation — a whole-library read plus a lookup per id
/// it omits for a large batch, or a lookup per id for a small one.
///
/// Each request is bounded on its own (the REST client's own request
/// timeout), but the walk is not: a saved list of a few hundred ids against a
/// stalled network would keep the songs panel on "Loading…" for the whole
/// list — minutes or more — with no report and no way back. One bound over
/// the walk turns that into the same reported failure a browse fetch shows.
pub(in crate::ui) const SAVED_LIST_RESOLVE_TIMEOUT: Duration = FETCH_TIMEOUT;

/// The remote `open-list` command's handler: open the saved song list whose
/// stored name matches `name` ignoring ASCII case, through the Playlists row's
/// own [`user_playlist_selected`] path, so the clear-then-issue fetch, saved
/// order, stored-name origin, pending resolution, timeout, and Back
/// destination are the row's. An unknown name touches no view, songs buffer,
/// search state, or selection and schedules no work.
pub(in crate::ui) fn open_saved_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    let stored_name = player.saved_playlists[index].name.clone();
    user_playlist_selected(player, &stored_name)
}

/// The Playlists level's `Play list` row handler for a saved-list sentinel and
/// the remote `play-list` command's handler: play the saved song list whose
/// stored name matches `name` ignoring ASCII case, through the row's own
/// [`user_playlist_selected_with`] path with [`SavedListStart::Play`], so the
/// clear-then-issue fetch, saved order, stored-name origin, pending
/// resolution, timeout, Back destination, and first-row start are the row's.
/// An unknown name touches no view, songs buffer, search state, or selection
/// and schedules no work.
pub(in crate::ui) fn play_saved_list(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Some(index) = saved_playlist_index(player, name) else {
        return Task::none();
    };
    let stored_name = player.saved_playlists[index].name.clone();
    user_playlist_selected_with(player, &stored_name, SavedListStart::Play)
}

/// A Playlists row whose id is the sentinel pressed once: open the saved
/// list the row names. The row carries the saved list's name, so a
/// Sort/reverse of the Playlists view cannot mis-route the press; the saved
/// list with that name — or none, when a stale press outlived its row —
/// decides. The songs level is cleared and marked in flight while the ids
/// resolve, so a press during the resolution cannot act on stale rows, and
/// the task reports one message the ordinary browse-reply path delivers,
/// with the ids resolved in saved order and the ones the library no longer
/// answers dropped. The whole resolution is bounded by
/// [`SAVED_LIST_RESOLVE_TIMEOUT`], so a network that never answers reports a
/// failed songs list rather than leaving it loading forever.
pub(in crate::ui) fn user_playlist_selected(
    player: &mut WinampPlayer,
    row_name: &str,
) -> Task<Message> {
    user_playlist_selected_with(player, row_name, SavedListStart::Show)
}

/// The shared body of [`user_playlist_selected`] and [`play_saved_list`]: clear
/// the songs level, issue the resolution's generation under the saved-list
/// origin, and resolve `row_name`'s stored ids. `start` chooses the reply — the
/// saved list is shown, or shown and its first row started.
fn user_playlist_selected_with(
    player: &mut WinampPlayer,
    row_name: &str,
    start: SavedListStart,
) -> Task<Message> {
    let Some(song_ids) = player
        .saved_playlists
        .iter()
        .find(|saved| saved.name == row_name)
        .map(|saved| saved.song_ids.clone())
    else {
        return Task::none();
    };
    let service = player.apple_music_service.clone();
    // The twin of every browse navigation's clear-then-issue step: drop the
    // stale rows first, then issue the request's generation, so a genre or
    // album fetch in flight is superseded and stale rows cannot be pressed.
    player.songs.clear();
    let generation = player.songs.begin_fetch();
    player.songs_origin = SongsOrigin::UserPlaylist(row_name.to_string());
    player.resolving_saved_list = Some((row_name.to_string(), generation.issued()));
    switch_view(player, CurrentView::Songs);
    match start {
        SavedListStart::Show => resolve_into(
            &service,
            song_ids,
            generation,
            SAVED_LIST_RESOLVE_TIMEOUT,
            row_name.to_string(),
        ),
        SavedListStart::Play => resolve_into_with(
            &service,
            song_ids,
            generation,
            SAVED_LIST_RESOLVE_TIMEOUT,
            row_name.to_string(),
            SavedListStart::Play,
        ),
    }
}

/// One saved list's resolution as a task: resolve `song_ids` through
/// `try_resolve_songs` in saved order under `timeout`, and map the outcome to
/// the stamped browse reply — the songs on success, a `SongsLoadFailed` report
/// naming `row_name` when a lookup fails or the bound expires (after the
/// report is echoed to stderr, as every browse failure's is). A 404 for a
/// deleted song is an absent row, not a failed list; any other lookup failure
/// fails the list instead of showing it silently shortened. A resolution a
/// newer songs request superseded maps to `Message::Ignored`, exactly as
/// [`crate::ui::loading::fetch_into`] does for a browse fetch.
///
/// `timeout` is a parameter, not a use of [`SAVED_LIST_RESOLVE_TIMEOUT`], for
/// the same reason `fetch_into`'s is: a test drives the expired-bound path
/// with a short bound instead of waiting out the production one.
pub(in crate::ui) fn resolve_into(
    service: &crate::apple_music::AppleMusicService,
    song_ids: Vec<String>,
    generation: RequestGeneration,
    timeout: Duration,
    row_name: String,
) -> Task<Message> {
    resolve_into_with(
        service,
        song_ids,
        generation,
        timeout,
        row_name,
        SavedListStart::Show,
    )
}

/// The shared body of [`resolve_into`] and the saved-list play: resolve the
/// ids exactly as [`resolve_into`] describes, and publish the shown reply or,
/// with [`SavedListStart::Play`], the shown-and-started reply. A timeout still
/// maps to the failed songs list, so a play that never resolves plays nothing.
fn resolve_into_with(
    service: &crate::apple_music::AppleMusicService,
    song_ids: Vec<String>,
    generation: RequestGeneration,
    timeout: Duration,
    row_name: String,
    start: SavedListStart,
) -> Task<Message> {
    let service = service.clone();
    let reply_service = service.clone();
    let session = service.session_generation();
    Task::perform(
        async move {
            with_timeout(timeout, async move {
                service.try_resolve_songs(&song_ids).await
            })
            .await
        },
        move |resolution| {
            if !generation.is_current() || !reply_service.session_is_current(session) {
                // A newer songs request for the same level, or a stored
                // session, supersedes this resolution, exactly as it does a
                // browse fetch.
                return Message::Ignored;
            }
            let reply = resolution_reply(resolution, start, &row_name, timeout);
            generation.stamp(session, reply)
        },
    )
}

/// Maps one saved-list resolution outcome to the browse reply it publishes,
/// echoing a failure or timeout report to stderr. `start` chooses whether the
/// success reply shows the rows or shows and starts them; a timeout still maps
/// to the failed songs list.
fn resolution_reply(
    resolution: Option<Result<Vec<Option<Song>>, AppleMusicError>>,
    start: SavedListStart,
    row_name: &str,
    timeout: Duration,
) -> Message {
    let context = format!("opening saved song list {row_name:?}");
    match resolution {
        Some(Ok(songs)) => {
            let songs = songs.into_iter().flatten().collect();
            match start {
                SavedListStart::Show => Message::UserPlaylistLoaded(songs),
                SavedListStart::Play => Message::UserPlaylistPlaybackLoaded(songs),
            }
        }
        Some(Err(error)) => {
            let report = fetch_failure_report(&context, &error);
            eprintln!("{report}");
            // The shared songs buffer is the one this resolution cleared, so
            // its failure message is the one that clears the loading flag and
            // shows the report in the panel.
            Message::SongsLoadFailed(report)
        }
        None => {
            let report = fetch_timeout_report(&context, timeout);
            eprintln!("{report}");
            Message::SongsLoadFailed(report)
        }
    }
}

/// A resolved saved song list is showing: store the songs in the shared
/// songs buffer under `SongsOrigin::UserPlaylist(name)`, exactly as a genre's
/// or a year's group stores, where `name` is the pending resolution's saved
/// list — the target Delete removes from. The rows play, sort, reverse,
/// shuffle, and report through the ordinary song-list paths from here.
///
/// The reply is applied only while the Songs view is still showing: `Back`
/// leaves a loading saved list for its Playlists rows without issuing a newer
/// songs request, so the generation re-check alone cannot drop this reply.
/// Storing it then would make `show_group_songs` switch the view back to Songs
/// after the user left, so a reply that outlived its view is dropped here.
pub(in crate::ui) fn user_playlist_loaded(
    player: &mut WinampPlayer,
    songs: Vec<crate::library::Song>,
) -> Task<Message> {
    let name = player
        .resolving_saved_list
        .take()
        .map_or_else(String::new, |(name, _)| name);
    if player.current_view != CurrentView::Songs {
        return Task::none();
    }
    show_group_songs(player, songs, SongsOrigin::UserPlaylist(name))
}

/// A played saved song list resolved: store the songs under
/// `SongsOrigin::UserPlaylist(name)`, exactly as [`user_playlist_loaded`] does,
/// then start row 0 through the playback handler a row press goes through. An
/// empty list stores its empty rows and starts nothing. The reply is applied
/// only while the Songs view is still showing, for the same reason
/// [`user_playlist_loaded`] checks it: a reply that outlived its view must not
/// switch back to Songs and start a song after the user left.
pub(in crate::ui) fn user_playlist_playback_loaded(
    player: &mut WinampPlayer,
    songs: Vec<crate::library::Song>,
) -> Task<Message> {
    let name = player
        .resolving_saved_list
        .take()
        .map_or_else(String::new, |(name, _)| name);
    if player.current_view != CurrentView::Songs {
        return Task::none();
    }
    let shown = show_group_songs(player, songs, SongsOrigin::UserPlaylist(name));
    if player.songs.items.is_empty() {
        return shown;
    }
    let epoch = player.songs.epoch;
    let play = super::super::playback::track_selected(player, epoch, 0);
    Task::batch([shown, play])
}
