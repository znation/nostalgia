use super::*;

#[test]
fn artists_loaded_populates_list() {
    let (mut player, _state) = test_player();
    let artists = vec![sample_artist()];

    assert_loaded_populates_list(
        &mut player,
        artists,
        Message::ArtistsLoaded,
        |player| &mut player.artists.items,
        |player| player.artists.loading,
    );

    // The artists list caches each row's album-count label when it is stored,
    // in row order, so a view refresh borrows it instead of formatting the
    // same count again. The title cache stays empty because the name is
    // already borrowed from the row.
    let mut artist = sample_artist();
    artist.album_count = 2;
    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist]));
    assert_eq!(
        player.artists.labels,
        ["2 albums"],
        "the artist row's album count is cached at store time"
    );
    assert!(
        player.artists.titles.is_empty(),
        "the artists list caches only labels, not a duplicate of every name"
    );
}

#[test]
fn albums_loaded_populates_list() {
    let (mut player, _state) = test_player();
    let albums = vec![sample_album()];

    assert_loaded_populates_list(
        &mut player,
        albums,
        Message::AlbumsLoaded,
        |player| &mut player.albums.items,
        |player| player.albums.loading,
    );

    // The list caches each row's display title and formatted running time
    // when it is stored, in row order, so a view refresh borrows them instead
    // of re-joining every artist and title and formatting every duration
    // again (see `BrowseList::store_with_row_text`).
    let mut album = sample_album();
    album.duration_ms = 630_000;
    let _ = update(&mut player, Message::AlbumsLoaded(vec![album]));
    assert_eq!(
        player.albums.titles,
        ["The Sample Band - First Record"],
        "the album row's display title is cached at store time"
    );
    assert_eq!(
        player.albums.labels,
        ["10:30"],
        "the album row's running time is cached at store time"
    );
}

#[test]
fn songs_loaded_populates_list() {
    let (mut player, _state) = test_player();
    let songs = vec![sample_song()];

    assert_loaded_populates_list(
        &mut player,
        songs,
        Message::SongsLoaded,
        |player| &mut player.songs.items,
        |player| player.songs.loading,
    );
}

// A failed browse fetch must not read as an empty library: the failure's
// report is stored for the list (so the view can show it), the list is marked
// not-loading, and the buffer stays empty. A later successful reply clears the
// stored error, so the panel returns to the list's rows.
#[test]
fn albums_load_failed_stores_the_error_until_the_next_load() {
    let (mut player, _state) = test_player();
    player.albums.items = vec![sample_album()];
    player.albums.loading = true;

    let report = "music-library fetch failed (loading albums for artist \"artist-1\"): boom";
    let _ = update(&mut player, Message::AlbumsLoadFailed(report.to_string()));

    assert!(player.albums.items.is_empty());
    assert!(!player.albums.loading);
    assert_eq!(player.albums.error.as_deref(), Some(report));

    let _ = update(&mut player, Message::AlbumsLoaded(vec![sample_album()]));

    assert!(player.albums.error.is_none());
}

// Every browse level has its own `update` arm and its own message variant,
// so driving one failure leaves the others unpinned — a copy-paste that
// routed a songs failure into `artists.error`, or a years failure into the
// composers list, would still compile and pass the suite. This drives every
// one of the eleven browse failures and asserts each report lands in its own
// list's error field with the others untouched, and that each failure clears
// its own buffer and loading flag.
#[test]
fn each_browse_failure_stores_its_report_in_its_own_list() {
    let (mut player, _state) = test_player();
    seed_browse_lists(&mut player);
    player.recently_added.items = vec![sample_album()];
    player.recently_played.items = vec![sample_song()];
    player.years.items = group_by_year(vec![sample_song()]);
    player.composers.items = group_by_composer(vec![sample_song()]);
    player.artists.loading = true;
    player.albums.loading = true;
    player.songs.loading = true;
    player.all_songs.loading = true;
    player.all_albums.loading = true;
    player.recently_added.loading = true;
    player.recently_played.loading = true;
    player.playlists.loading = true;
    player.genres.loading = true;
    player.years.loading = true;
    player.composers.loading = true;

    let artists_report = "music-library fetch failed (loading favorite artists): artists boom";
    let albums_report =
        "music-library fetch failed (loading albums for artist \"artist-1\"): albums boom";
    let songs_report =
        "music-library fetch failed (loading songs from album \"album-1\"): songs boom";
    let all_songs_report = "music-library fetch failed (loading all library songs): all songs boom";
    let all_albums_report =
        "music-library fetch failed (loading all library albums): all albums boom";
    let recently_added_report =
        "music-library fetch failed (loading recently added albums): recently added boom";
    let recently_played_report =
        "music-library fetch failed (loading recently played songs): recently played boom";
    let playlists_report = "music-library fetch failed (loading library playlists): playlists boom";
    let genres_report = "music-library fetch failed (loading library genres): genres boom";
    let years_report = "music-library fetch failed (loading library years): years boom";
    let composers_report = "music-library fetch failed (loading library composers): composers boom";

    let _ = update(
        &mut player,
        Message::ArtistsLoadFailed(artists_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::AlbumsLoadFailed(albums_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::SongsLoadFailed(songs_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::AllSongsLoadFailed(all_songs_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::AllAlbumsLoadFailed(all_albums_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::RecentlyAddedLoadFailed(recently_added_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::RecentlyPlayedLoadFailed(recently_played_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::PlaylistsLoadFailed(playlists_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::GenresLoadFailed(genres_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::YearsLoadFailed(years_report.to_string()),
    );
    let _ = update(
        &mut player,
        Message::ComposersLoadFailed(composers_report.to_string()),
    );

    assert_browse_lists_empty(&player);
    assert!(!player.artists.loading);
    assert!(!player.albums.loading);
    assert!(!player.songs.loading);
    assert!(!player.all_songs.loading);
    assert!(!player.all_albums.loading);
    assert!(!player.recently_added.loading);
    assert!(!player.recently_played.loading);
    assert!(!player.playlists.loading);
    assert!(!player.genres.loading);
    assert!(!player.years.loading);
    assert!(!player.composers.loading);
    assert_eq!(player.artists.error.as_deref(), Some(artists_report));
    assert_eq!(player.albums.error.as_deref(), Some(albums_report));
    assert_eq!(player.songs.error.as_deref(), Some(songs_report));
    assert_eq!(player.all_songs.error.as_deref(), Some(all_songs_report));
    assert_eq!(player.all_albums.error.as_deref(), Some(all_albums_report));
    assert_eq!(
        player.recently_added.error.as_deref(),
        Some(recently_added_report)
    );
    assert_eq!(
        player.recently_played.error.as_deref(),
        Some(recently_played_report)
    );
    assert_eq!(player.playlists.error.as_deref(), Some(playlists_report));
    assert_eq!(player.genres.error.as_deref(), Some(genres_report));
    assert_eq!(player.years.error.as_deref(), Some(years_report));
    assert_eq!(player.composers.error.as_deref(), Some(composers_report));
}

// `BrowseList::clear` runs on every navigation step and must reset all three
// pieces of the entered list's state: the stale rows, the loading flag (so
// the panel shows "Loading…"), and any earlier fetch failure (so the retry
// does not keep showing the old error). This pins the error reset in
// particular — a regression that dropped `*error = None` would leave the
// previous failure on screen for the whole retry.
#[test]
fn browse_list_clear_clears_the_buffer_loading_and_error() {
    let mut list = BrowseList::new(false);
    list.items = vec![sample_album()];
    list.error = Some("music-library fetch failed: boom".to_string());

    list.clear();

    assert!(list.items.is_empty());
    assert!(list.loading);
    assert!(list.error.is_none());
}

// Browsing to a new album must *replace* the Songs view's buffer, not
// append to it: after loading album-1's songs and then browsing to
// album-2, `player.songs.items` holds only album-2's song — otherwise the
// Songs view would render stale rows from every album visited. The other
// `*Loaded` tests load only into an empty buffer, and the browse-away
// label test (`now_playing_label_keeps_the_track_name_after_browsing_to_another_album`)
// asserts the label but never the buffer, so an
// append-instead-of-replace regression in `BrowseList::store` would clear every
// existing test and only fail here.
#[test]
fn songs_loaded_replaces_the_previous_albums_songs() {
    let (mut player, _state) = test_player();

    // Load album-1's three songs, then browse to album-2 (one song).
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let _ = update(&mut player, Message::SongsLoaded(second_album_songs()));

    assert_ids(&player.songs.items, |song| song.id.as_str(), &["song-4"]);
}

// Stop and a new selection clear the seek bar's scale and any drag
// immediately, along with the position and format.
#[test]
fn stop_and_track_selection_clear_the_playback_duration() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.playback_duration = Some(Duration::from_secs(30));
    player.seek_preview = Some(Duration::from_secs(5));

    let _ = update(&mut player, Message::Stop);

    assert_eq!(player.playback_duration, None);
    assert_eq!(player.seek_preview, None);

    player.playback_duration = Some(Duration::from_secs(30));
    player.seek_preview = Some(Duration::from_secs(5));
    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });

    assert_eq!(player.playback_duration, None);
    assert_eq!(player.seek_preview, None);
}

/// A player over a signed-in service whose every REST request fails, so a
/// browse handler's fetch takes its error path instead of answering from the
/// sample library.
fn failing_rest_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service =
        AppleMusicService::with_transport(state.clone(), Box::new(StubTransport::failing("boom")));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (WinampPlayer::new(state.clone(), service), state)
}

/// Asserts a failed browse fetch's report names both the row the user opened
/// and the id the request used.
fn assert_failure_names(error: &Option<String>, name: &str, id: &str) {
    let report = error
        .as_deref()
        .expect("the failure must be stored for the panel");
    assert!(
        report.contains(name) && report.contains(id),
        "the failure report must name {name:?} and its id {id:?}, got {report:?}"
    );
}

// A browse fetch's failure report is what the panel shows, so it must name the
// row the user opened rather than only the opaque id: "artist-1" says nothing
// about which artist failed. Every row handler builds the context from the
// selected row and keeps its id for the log.
#[tokio::test]
async fn failed_browse_fetches_name_the_row_they_opened() {
    let (mut player, _state) = failing_rest_player();
    player.artists.items = vec![sample_artist()];
    let message = browse_reply(
        task_output(
            update(&mut player, Message::ArtistSelected { epoch: 0, index: 0 }),
            "failed artist fetch",
        )
        .await,
    );
    let _ = update(&mut player, message);
    assert_failure_names(&player.albums.error, "The Sample Band", "artist-1");

    let (mut player, _state) = failing_rest_player();
    player.albums.items = vec![sample_album()];
    let message = browse_reply(
        task_output(
            update(&mut player, Message::AlbumSelected { epoch: 0, index: 0 }),
            "failed album fetch",
        )
        .await,
    );
    let _ = update(&mut player, message);
    assert_failure_names(
        &player.songs.error,
        "The Sample Band - First Record",
        "album-1",
    );

    let (mut player, _state) = failing_rest_player();
    player.playlists.items = vec![sample_playlist()];
    let message = browse_reply(
        task_output(
            update(
                &mut player,
                Message::PlaylistSelected { epoch: 0, index: 0 },
            ),
            "failed playlist fetch",
        )
        .await,
    );
    let _ = update(&mut player, message);
    assert_failure_names(&player.songs.error, "Morning Drive", "playlist-1");
}
