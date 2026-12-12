//! The browse fetch results: the initial artists load and every `*Loaded`,
//! `*LoadFailed`, and `BrowseReply` handler that fills the browse lists.
//!
//! Each handler writes only the list its request named. `browse_reply`
//! re-checks the request generation on the UI thread before dispatching, so a
//! superseded reply cannot overwrite a newer list. The navigation that issues
//! these fetches lives in the parent [`super`] module, and the search in
//! [`super::search`].

use iced::Task;

use crate::library::{Album, Artist, Playlist, Song};
use crate::settings::cache;
use crate::settings::cache::{BrowseCache, CACHED_LIBRARY_NOTE};
use crate::ui::browse::BrowseList;
use crate::ui::composers::Composer;
use crate::ui::genres::Genre;
use crate::ui::loading::{SESSION_CHANGED_FETCH_REPORT, fetch_level};
use crate::ui::song_groups::{SongGroup, group_row_label};
use crate::ui::views;
use crate::ui::years::Year;
use crate::ui::{CurrentView, Message, WinampPlayer};

/// The artists level is fetched: `boot` schedules this for the initial load,
/// and again once the startup sign-in stores a session; it is also the Retry
/// button's case — clearing first drops any earlier failure report and shows
/// "Loading…" while the re-fetch is in flight, exactly as the navigation
/// handlers clear their level before re-fetching.
pub(in crate::ui) fn load_artists(player: &mut WinampPlayer) -> Task<Message> {
    fetch_level(
        &mut player.artists,
        &player.apple_music_service,
        "loading favorite artists".to_string(),
        |service| async move { service.get_favorite_artists().await },
        Message::ArtistsLoaded,
        Message::ArtistsLoadFailed,
    )
}

/// The artists fetch landed: store the rows in the artists list, write them
/// to the offline browse cache, and cache each row's album-count label (see
/// `BrowseList::store_with_labels`) so a view refresh borrows it instead of
/// formatting the same `"N albums"` text again. The artist names stay
/// borrowed from the rows, so only the label cache is populated.
pub(in crate::ui) fn artists_loaded(
    player: &mut WinampPlayer,
    artists: Vec<Artist>,
) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_ARTISTS, &artists);
    store_artists(&mut player.artists, artists);
    Task::none()
}

/// The albums fetch landed: store the rows in the albums list, write them to
/// the offline browse cache, then cache each row's display title and
/// formatted running time (see [`store_albums`]).
pub(in crate::ui) fn albums_loaded(player: &mut WinampPlayer, albums: Vec<Album>) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_ALBUMS, &albums);
    store_albums(&mut player.albums, albums);
    Task::none()
}

/// Store a loaded artist list, caching each row's album-count label through
/// `BrowseList::store_with_labels` (the artist names stay borrowed from the
/// rows). Shared by [`artists_loaded`] and the artists load failure handler's
/// cached serve so both render a row's count the same way.
fn store_artists(list: &mut BrowseList<Artist>, artists: Vec<Artist>) {
    list.store_with_labels(artists, |artist| {
        views::artist_album_count_label(artist).into_owned()
    });
}

/// Store a loaded album list, caching each row's display title and formatted
/// running time once (see `BrowseList::store_with_row_text`), the album twin
/// of [`store_songs`]. Without the cache a view refresh re-joins every album's
/// artist and title and reformats every running time, and the flat All Albums
/// list can hold the whole library. Shared by the album levels' success and
/// failure handlers' cached serve.
fn store_albums(list: &mut BrowseList<Album>, albums: Vec<Album>) {
    list.store_with_row_text(
        albums,
        |album| album.display_title().into_owned(),
        views::album_row_label,
    );
}

/// Store a loaded grouped list (Genres, Years, or Composers), caching each
/// row's song-count and playing-time label. Shared by the three group
/// levels' success and failure handlers' cached serve; the group rows are
/// all [`SongGroup`]s.
fn store_grouped(list: &mut BrowseList<SongGroup>, rows: Vec<SongGroup>) {
    list.store_with_labels(rows, group_row_label);
}

/// The songs fetch landed: store the rows in the songs list, write them to
/// the offline browse cache, then cache each row's display title and
/// formatted length once, when the list loads, so a view refresh borrows
/// them instead of re-joining every artist and title and formatting every
/// row's duration again (see `BrowseList::store_with_row_text`).
pub(in crate::ui) fn songs_loaded(player: &mut WinampPlayer, songs: Vec<Song>) -> Task<Message> {
    player.browse_cache.write_level(cache::LEVEL_SONGS, &songs);
    store_songs(&mut player.songs, songs);
    Task::none()
}

/// A direct play's fetch landed: store the album's or artist's songs through
/// the same cache path [`songs_loaded`] uses, then start the first row through
/// the playback handler a row press goes through, so the play, preview URL,
/// and Now Playing recording stay on that one path. Shared by the album and
/// artist plays. Empty songs store no rows and start nothing; a reply that
/// arrives after Back or another view is dropped by [`browse_reply`]'s guard
/// before this runs.
pub(in crate::ui) fn songs_playback_loaded(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
) -> Task<Message> {
    player.browse_cache.write_level(cache::LEVEL_SONGS, &songs);
    store_songs(&mut player.songs, songs);
    if player.songs.items.is_empty() {
        return Task::none();
    }
    let epoch = player.songs.epoch;
    super::super::playback::track_selected(player, epoch, 0)
}

/// A library playlist's play fetch landed: store its songs through the same
/// cache path [`songs_playback_loaded`] uses, then start the first row through
/// the playback handler a row press goes through. An empty playlist stores no
/// rows and starts nothing; a reply that arrives after Back or another view is
/// dropped by [`browse_reply`]'s guard before this runs.
pub(in crate::ui) fn playlist_playback_loaded(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
) -> Task<Message> {
    songs_playback_loaded(player, songs)
}

/// The album append's fetch landed: store the album's songs through the same
/// cache path [`songs_loaded`] uses, then open the `ADD TO LIST` panel for
/// every fetched id in album order through the same opener the song list's
/// `Add all to list` row uses. An empty album stores no rows and opens no
/// panel; a reply that arrives after Back or another view is dropped by
/// [`browse_reply`]'s guard before this runs.
pub(in crate::ui) fn album_songs_to_add_loaded(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
) -> Task<Message> {
    player.browse_cache.write_level(cache::LEVEL_SONGS, &songs);
    store_songs(&mut player.songs, songs);
    if player.songs.items.is_empty() {
        return Task::none();
    }
    super::super::save_list::open_add_all_to_list(player)
}

/// The artist append's fetch landed: store every song of the artist's albums
/// through the same cache path [`songs_loaded`] uses, then open the
/// `ADD TO LIST` panel for every fetched id in album order through the same
/// opener the song list's `Add all to list` row uses. An artist with no songs
/// stores no rows and opens no panel; a reply that arrives after Back or
/// another view is dropped by [`browse_reply`]'s guard before this runs.
pub(in crate::ui) fn artist_songs_to_add_loaded(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
) -> Task<Message> {
    player.browse_cache.write_level(cache::LEVEL_SONGS, &songs);
    store_songs(&mut player.songs, songs);
    if player.songs.items.is_empty() {
        return Task::none();
    }
    super::super::save_list::open_add_all_to_list(player)
}

/// The remote album append's fetch landed: append every fetched id, in album
/// order, to the named saved list through the same bulk append core the
/// `ADD TO LIST` panel uses, while the named list still exists and the stored
/// session still equals the one the fetch was issued under. A session changed
/// since the request (a sign-in or sign-out), an empty fetch (a failure, a
/// timeout, or an album with no songs), or a name renamed or deleted while the
/// fetch was in flight appends nothing. The showing rows, view, selection,
/// panel, and playback are untouched: unlike [`album_songs_to_add_loaded`], no
/// songs are stored and no panel opens.
pub(in crate::ui) fn album_songs_to_add_remote_loaded(
    player: &mut WinampPlayer,
    name: &str,
    session: &Option<crate::music_kit_auth::MusicKitSession>,
    songs: Vec<Song>,
) -> Task<Message> {
    append_remote_songs_to_saved_list(player, name, session, songs)
}

/// The remote artist append's fetch landed: append every fetched id, in the
/// artist fetch's album order, to the named saved list through the same
/// checks [`album_songs_to_add_remote_loaded`] makes. A changed session, an
/// empty fetch, or a name renamed or deleted while the fetch was in flight
/// appends nothing, and the showing rows, view, selection, panel, and playback
/// are untouched.
pub(in crate::ui) fn artist_songs_to_add_remote_loaded(
    player: &mut WinampPlayer,
    name: &str,
    session: &Option<crate::music_kit_auth::MusicKitSession>,
    songs: Vec<Song>,
) -> Task<Message> {
    append_remote_songs_to_saved_list(player, name, session, songs)
}

/// The shared body of the remote album and artist append replies: append every
/// fetched id, in the fetch's order, to the named saved list through the same
/// bulk append core the `ADD TO LIST` panel uses, while the named list still
/// exists and the stored session still equals the one the fetch was issued
/// under. A session changed since the request (a sign-in or sign-out), an
/// empty fetch (a failure, a timeout, or no songs), or a name renamed or
/// deleted while the fetch was in flight appends nothing. No songs are stored
/// and no panel opens.
fn append_remote_songs_to_saved_list(
    player: &mut WinampPlayer,
    name: &str,
    session: &Option<crate::music_kit_auth::MusicKitSession>,
    songs: Vec<Song>,
) -> Task<Message> {
    if player.apple_music_service.session() != *session || songs.is_empty() {
        return Task::none();
    }
    let song_ids = songs.iter().map(|song| song.id.clone()).collect();
    super::super::save_list::append_song_ids_to_saved_list(player, name, song_ids)
}

/// Store a loaded song list, caching each row's display title and formatted
/// length once (see `BrowseList::store_with_row_text`). Shared by
/// [`songs_loaded`], [`all_songs_loaded`], [`recently_played_loaded`], and
/// [`songs_playback_loaded`] so they stay in
/// sync, and by the same levels' cached serve in the failure handlers.
pub(super) fn store_songs(list: &mut BrowseList<Song>, songs: Vec<Song>) {
    list.store_with_row_text(
        songs,
        |song| song.display_title().into_owned(),
        |song| views::format_track_time(song.duration_ms),
    );
}

/// The flat whole-library songs fetch landed: store the rows in the All Songs
/// list.
pub(in crate::ui) fn all_songs_loaded(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_ALL_SONGS, &songs);
    store_songs(&mut player.all_songs, songs);
    Task::none()
}

/// The flat whole-library albums fetch landed: store the rows in the All
/// Albums list, with the same cached row text as the browsed list.
pub(in crate::ui) fn all_albums_loaded(
    player: &mut WinampPlayer,
    albums: Vec<Album>,
) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_ALL_ALBUMS, &albums);
    store_albums(&mut player.all_albums, albums);
    Task::none()
}

/// The recently added albums fetch landed: store the rows in the Recently
/// Added list, with the same cached row text as the browsed list.
pub(in crate::ui) fn recently_added_loaded(
    player: &mut WinampPlayer,
    albums: Vec<Album>,
) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_RECENTLY_ADDED, &albums);
    store_albums(&mut player.recently_added, albums);
    Task::none()
}

/// The recently played songs fetch landed: store the rows in the Recently
/// Played list, with the same cached row text as the other song lists.
pub(in crate::ui) fn recently_played_loaded(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_RECENTLY_PLAYED, &songs);
    store_songs(&mut player.recently_played, songs);
    Task::none()
}

/// The playlists fetch landed: store the rows in the playlists list, then
/// append one sentinel row per saved song list, so the Playlists view renders
/// them after the library's own rows with continued row numbering through
/// the ordinary row builder and the footer counts them. The cached rows hold
/// the library's own playlists alone; a failed fetch serves them through
/// [`fail_serving_cache`] without the sentinels, so a saved list row is
/// never pressed against a list the cache never carried.
pub(in crate::ui) fn playlists_loaded(
    player: &mut WinampPlayer,
    playlists: Vec<Playlist>,
) -> Task<Message> {
    let mut rows = playlists;
    // The cache holds the library's own playlists only: the saved sentinel
    // rows below come from the settings snapshot, which is already persisted.
    player
        .browse_cache
        .write_level(cache::LEVEL_PLAYLISTS, &rows);
    rows = super::playlist_rows_with_saved(player, rows);
    player.playlists.store(rows);
    Task::none()
}

/// Record a fetch failure on one browse list, or serve the offline browse
/// cache instead. When `cache` holds non-empty rows for `level`, they are
/// stored through the same store call the level's success handler uses (the
/// `serve` closure, so cached rows render exactly like live ones) and the
/// note [`CACHED_LIBRARY_NOTE`] is appended for the view's footer; when the
/// cache holds nothing usable — no file, a corrupt one, or no rows — the
/// plain `report` is recorded and the buffer stays empty, unchanged from the
/// pre-cache behavior. Leave the UI task-free either way.
fn fail_serving_cache<T: serde::de::DeserializeOwned>(
    cache: &BrowseCache,
    level: &str,
    list: &mut BrowseList<T>,
    report: String,
    serve: impl FnOnce(&mut BrowseList<T>, Vec<T>),
) -> Task<Message> {
    if let Some(rows) = cache.read_level(level).filter(|rows| !rows.is_empty()) {
        serve(list, rows);
        list.note = Some(CACHED_LIBRARY_NOTE.to_string());
        return Task::none();
    }
    list.fail(report);
    Task::none()
}

/// The artists fetch failed: record the report so the browse panel can show
/// why the list is empty instead of misreading the failure as an empty
/// library — or, when the offline cache holds the artists rows, serve them
/// with [`CACHED_LIBRARY_NOTE`] appended (see [`fail_serving_cache`]).
pub(in crate::ui) fn artists_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ARTISTS,
        &mut player.artists,
        report,
        store_artists,
    )
}

/// The albums fetch failed: record the report on the albums list, or serve
/// the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn albums_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ALBUMS,
        &mut player.albums,
        report,
        store_albums,
    )
}

/// The songs fetch failed: record the report on the songs list, or serve the
/// cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn songs_load_failed(player: &mut WinampPlayer, report: String) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_SONGS,
        &mut player.songs,
        report,
        store_songs,
    )
}

/// The flat whole-library songs fetch failed: record the report on the All
/// Songs list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn all_songs_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ALL_SONGS,
        &mut player.all_songs,
        report,
        store_songs,
    )
}

/// The flat whole-library albums fetch failed: record the report on the All
/// Albums list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn all_albums_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ALL_ALBUMS,
        &mut player.all_albums,
        report,
        store_albums,
    )
}

/// The recently added albums fetch failed: record the report on the Recently
/// Added list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn recently_added_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_RECENTLY_ADDED,
        &mut player.recently_added,
        report,
        store_albums,
    )
}

/// The genres grouping landed: store the rows in the genres list, caching
/// each row's song-count and playing-time label, and write them to the
/// offline browse cache.
pub(in crate::ui) fn genres_loaded(player: &mut WinampPlayer, genres: Vec<Genre>) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_GENRES, &genres);
    store_grouped(&mut player.genres, genres);
    Task::none()
}

/// The years grouping landed: store the rows in the years list, caching each
/// row's song-count and playing-time label, and write them to the offline
/// browse cache.
pub(in crate::ui) fn years_loaded(player: &mut WinampPlayer, years: Vec<Year>) -> Task<Message> {
    player.browse_cache.write_level(cache::LEVEL_YEARS, &years);
    store_grouped(&mut player.years, years);
    Task::none()
}

/// The years fetch failed: record the report on the years list.
pub(in crate::ui) fn years_load_failed(player: &mut WinampPlayer, report: String) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_YEARS,
        &mut player.years,
        report,
        store_grouped,
    )
}

/// The composers grouping landed: store the rows in the composers list,
/// caching each row's song-count and playing-time label, and write them to
/// the offline browse cache.
pub(in crate::ui) fn composers_loaded(
    player: &mut WinampPlayer,
    composers: Vec<Composer>,
) -> Task<Message> {
    player
        .browse_cache
        .write_level(cache::LEVEL_COMPOSERS, &composers);
    store_grouped(&mut player.composers, composers);
    Task::none()
}

/// The composers fetch failed: record the report on the composers list, or
/// serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn composers_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_COMPOSERS,
        &mut player.composers,
        report,
        store_grouped,
    )
}

/// The recently played songs fetch failed: record the report on the Recently
/// Played list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn recently_played_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_RECENTLY_PLAYED,
        &mut player.recently_played,
        report,
        store_songs,
    )
}

/// The playlists fetch failed: record the report on the playlists list, or
/// serve the cached rows (see [`fail_serving_cache`]). The serve is the
/// plain `store` path: the cache holds the library's own playlists, and the
/// saved sentinel rows the success handler appends are not cached rows.
pub(in crate::ui) fn playlists_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_PLAYLISTS,
        &mut player.playlists,
        report,
        BrowseList::store,
    )
}

/// The genres fetch failed: record the report on the genres list, or serve
/// the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn genres_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_GENRES,
        &mut player.genres,
        report,
        store_grouped,
    )
}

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
