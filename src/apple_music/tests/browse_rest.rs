use super::*;

// The Playlists view routes through the REST client when a session is stored,
// so a signed-in user sees their real playlists rather than the sample ones.
// The stub returns a playlist whose id is not a sample id, so the result can
// only have come from the REST collection; the URL pins the endpoint.
#[tokio::test]
async fn get_playlists_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"rest-playlist","attributes":{"name":"Remote Mix"}}]}"#,
    );
    let service = signed_in_service(&stub);

    let playlists = service.get_playlists().await.unwrap();

    assert_eq!(
        playlists,
        vec![Playlist {
            id: "rest-playlist".to_string(),
            name: "Remote Mix".to_string(),
            song_count: None,
        }]
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/playlists");
}

// A signed-in playlists load has no sample-library fallback: it answers from
// the sample library only when no session is stored, so a failed request must
// surface the error for the UI's Retry path. The sample library has playlists,
// so a fallback on failure would return them instead of the error.
#[tokio::test]
async fn get_playlists_fails_when_the_playlists_request_fails() {
    let stub = StubTransport::failing("playlists down");
    let service = signed_in_service(&stub);

    let error = service.get_playlists().await.unwrap_err();

    assert_eq!(error.to_string(), "playlists down");
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/playlists");
}

// Opening a playlist routes through the REST client when a session is stored,
// so a signed-in user browses the real playlist's tracks. The stub returns a
// song whose id is not a sample id, so the result can only have come from the
// REST collection; the URL pins the id-scoped endpoint.
#[tokio::test]
async fn get_songs_from_playlist_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let songs = service.get_songs_from_playlist("playlist-9").await.unwrap();

    assert_eq!(songs, vec![rest_song()]);
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/playlists/playlist-9/tracks",
    );
}

// A signed-in playlist load has no sample-library fallback: it answers from
// the sample library only when no session is stored, so a failed tracks
// request must surface the error for the UI's Retry path. The id is a sample
// playlist's, so a fallback on failure would have sample songs to return
// instead of the error.
#[tokio::test]
async fn get_songs_from_playlist_fails_when_the_tracks_request_fails() {
    let stub = StubTransport::failing("playlist tracks down");
    let service = signed_in_service(&stub);

    let error = service
        .get_songs_from_playlist("playlist-1")
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), "playlist tracks down");
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/playlists/playlist-1/tracks",
    );
}

#[tokio::test]
async fn get_favorite_artists_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"artist-1","attributes":{"name":"The Sample Band"}}]}"#,
        EMPTY_DATA_BODY,
    ]);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();

    assert_eq!(artists, vec![sample_artist()]);
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/artists",
            "https://api.music.apple.com/v1/me/library/albums",
        ],
    );
}

#[tokio::test]
async fn get_favorite_artists_counts_albums_by_artist_name_from_the_rest_library() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[
            {"id":"artist-1","attributes":{"name":"The Sample Band"}},
            {"id":"artist-2","attributes":{"name":"Echo Chamber"}}
        ]}"#,
        r#"{"data":[
            {"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}},
            {"id":"album-2","attributes":{"name":"Second Record","artistName":"The Sample Band"}},
            {"id":"album-3","attributes":{"name":"Debut","artistName":"Echo Chamber"}},
            {"id":"album-4","attributes":{"name":"Unknown Artist Record"}}
        ]}"#,
    ]);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();

    assert_eq!(
        artists,
        vec![
            Artist {
                id: "artist-1".to_string(),
                name: "The Sample Band".to_string(),
                album_count: 2,
            },
            Artist {
                id: "artist-2".to_string(),
                name: "Echo Chamber".to_string(),
                album_count: 1,
            },
        ]
    );
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/artists",
            "https://api.music.apple.com/v1/me/library/albums",
        ],
    );
}

// The albums collection the artists load reads to count each artist's albums
// is the same whole-library read the All Albums list opens. A flat list opened
// after boot, Reload, or a sign-in must reuse that read: the single albums URL
// is followed by the songs read that fills in running times, not a second
// albums walk.
#[tokio::test]
async fn get_all_albums_reuses_the_artists_loads_whole_library_read() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"artist-1","attributes":{"name":"The Sample Band"}}]}"#,
        r#"{"data":[{"id":"rest-album","attributes":{"name":"Remote Record","artistName":"The Sample Band"}}]}"#,
        r#"{"data":[{"id":"rest-song","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":210000}}]}"#,
    ]);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();
    assert_eq!(artists[0].album_count, 1);
    let albums = service.get_all_albums().await.unwrap();

    assert_eq!(albums[0].id, "rest-album");
    assert_eq!(albums[0].duration_ms, 210_000);
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/artists",
            "https://api.music.apple.com/v1/me/library/albums",
            "https://api.music.apple.com/v1/me/library/songs",
        ],
    );
}

// A signed-in account with an empty library is an ordinary empty result, not
// the sample fallback: the sample library answers only when no session is
// stored, so a regression that treated "no artists came back" as "fall back
// to the samples" would show a signed-in user music they do not own. With no
// artists there is nothing to count, so the albums collection is not read;
// the pinned single call and empty body prove the load answers with an empty
// list rather than an error.
#[tokio::test]
async fn get_favorite_artists_returns_no_artists_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();

    assert!(
        artists.is_empty(),
        "an empty signed-in library must not fall back to the sample artists: {artists:?}"
    );
    // No artists means no rows to fill, so the albums collection is not read.
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/artists"],
    );
}

// The empty signed-in library is an ordinary empty result for the whole-library
// queries too, not the sample fallback: a regression that treated an empty
// collection as "no session" would show a signed-in user playlists they do not
// own. The pinned URL proves the answer came from the signed-in collection.
#[tokio::test]
async fn get_playlists_returns_no_playlists_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let playlists = service.get_playlists().await.unwrap();

    assert!(
        playlists.is_empty(),
        "an empty signed-in library must not fall back to the sample playlists: {playlists:?}"
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/playlists");
}

// The All Songs twin: the sample library has songs, so an empty signed-in
// collection that fell back would fill the flat view with music the user does
// not own. The URL pins the signed-in songs collection as the source.
#[tokio::test]
async fn get_all_songs_returns_no_songs_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_all_songs().await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in library must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// The All Albums twin: the load reads the album collection, then — when there
// are albums to fill — the songs collection for the running times. The empty
// signed-in library stays empty rather than falling back to the sample albums,
// and with no albums there is nothing to fill, so the songs request is not
// made at all. The single pinned call pins the skip.
#[tokio::test]
async fn get_all_albums_returns_no_albums_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_all_albums().await.unwrap();

    assert!(
        albums.is_empty(),
        "an empty signed-in library must not fall back to the sample albums: {albums:?}"
    );
    assert_call_urls(&stub, &["https://api.music.apple.com/v1/me/library/albums"]);
}

// The per-artist Albums view reads its albums, then — when there are albums to
// fill — the whole-library songs collection for the running times. An empty
// signed-in album result is an ordinary empty result, not the sample fallback:
// `artist-1` has two sample albums, so a regression that fell back on an empty
// result would return them. There are no rows to fill, so the songs request is
// not made at all; the single pinned call pins the skip.
#[tokio::test]
async fn get_albums_by_artist_returns_no_albums_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_albums_by_artist("artist-1").await.unwrap();

    assert!(
        albums.is_empty(),
        "an empty signed-in album result must not fall back to the sample albums: {albums:?}"
    );
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/artists/artist-1/albums"],
    );
}

// The per-album Songs view's empty signed-in result is an ordinary empty
// result, not the sample fallback: `album-1` has three sample songs, so a
// regression that treated "no tracks came back" as "fall back to the samples"
// would show a signed-in user music they do not own. The pinned URL proves the
// answer came from the album's tracks endpoint.
#[tokio::test]
async fn get_songs_from_album_returns_no_songs_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_songs_from_album("album-1").await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in album result must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/albums/album-1/tracks",
    );
}

// The per-playlist twin of the album test above: `playlist-1` has two sample
// songs, so an empty signed-in playlist result that fell back would return
// them. The URL pins the playlist's tracks endpoint as the source.
#[tokio::test]
async fn get_songs_from_playlist_returns_no_songs_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_songs_from_playlist("playlist-1").await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in playlist result must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/playlists/playlist-1/tracks",
    );
}

#[tokio::test]
async fn get_albums_by_artist_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#,
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"First Record","durationInMillis":210000}}]}"#,
    ]);
    let service = signed_in_service(&stub);

    let albums = service.get_albums_by_artist("artist-9").await.unwrap();

    assert_eq!(
        albums,
        vec![Album {
            artist_id: "artist-9".to_string(),
            duration_ms: 210_000,
            ..sample_album()
        }]
    );
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/artists/artist-9/albums",
            "https://api.music.apple.com/v1/me/library/songs",
        ],
    );
}

// The documented guarantee is that a failure in *either* signed-in request
// fails the whole album load. The durations request is pinned below; this
// covers the artist's album request itself. The songs body is left
// successful, so a regression that swallowed the album error (say with
// `unwrap_or_default`) would return an empty album list instead of an error,
// and the single recorded call pins that the songs request is not attempted
// after the first failure.
#[tokio::test]
async fn get_albums_by_artist_fails_when_the_albums_request_fails() {
    let stub = StubTransport::returning_results(&[
        Err(AppleMusicError::new("albums down")),
        Ok(
            r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"First Record","durationInMillis":210000}}]}"#
                .to_string(),
        ),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_albums_by_artist("artist-9").await.unwrap_err();

    assert_eq!(error.to_string(), "albums down");
    let calls = stub.calls();
    assert_eq!(
        calls.len(),
        1,
        "the songs request must not follow a failed album request"
    );
    assert_eq!(
        calls[0].0,
        "https://api.music.apple.com/v1/me/library/artists/artist-9/albums"
    );
}

// The per-artist albums load reads the whole-library songs collection after
// the artist's album list so it can fill in each row's running time. A
// failure there must fail the whole load (the Retry path) instead of
// quietly leaving every duration at zero, which the row would render as the
// `--:--` placeholder. The All Albums twin is already pinned; this covers
// the same guarantee on the Albums view's own query.
#[tokio::test]
async fn get_albums_by_artist_fails_when_the_album_durations_request_fails() {
    let stub = StubTransport::returning_results(&[
        Ok(
            r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#
                .to_string(),
        ),
        Err(AppleMusicError::new("songs down")),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_albums_by_artist("artist-9").await.unwrap_err();

    assert_eq!(error.to_string(), "songs down");
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/artists/artist-9/albums",
            "https://api.music.apple.com/v1/me/library/songs",
        ],
    );
}

#[tokio::test]
async fn get_songs_from_album_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000}}]}"#,
    );
    let service = signed_in_service(&stub);

    let songs = service.get_songs_from_album("album-9").await.unwrap();

    assert_eq!(
        songs,
        vec![Song {
            album: String::new(),
            album_id: "album-9".to_string(),
            ..sample_song()
        }]
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/albums/album-9/tracks",
    );
}

// A signed-in album load has no sample-library fallback: it answers from the
// sample library only when no session is stored, so a failed tracks request
// must surface the error for the UI's Retry path. The id is a sample album's,
// so a fallback on failure would have sample songs to return instead of the
// error.
#[tokio::test]
async fn get_songs_from_album_fails_when_the_tracks_request_fails() {
    let stub = StubTransport::failing("tracks down");
    let service = signed_in_service(&stub);

    let error = service.get_songs_from_album("album-1").await.unwrap_err();

    assert_eq!(error.to_string(), "tracks down");
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/albums/album-1/tracks",
    );
}

// An artist play reads the artist's album list once, then each album's
// tracks in that list's order, concatenating them. The request paths pin that
// the album ids come from the album reply, not the artist id, and the song
// order pins the concatenation.
#[tokio::test]
async fn get_songs_by_artist_concatenates_each_albums_tracks_in_album_order() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}},{"id":"album-2","attributes":{"name":"Second Record","artistName":"The Sample Band"}}]}"#,
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000}},{"id":"song-2","attributes":{"name":"Middle","artistName":"The Sample Band","durationInMillis":240000}}]}"#,
        r#"{"data":[{"id":"song-4","attributes":{"name":"B-side","artistName":"The Sample Band","durationInMillis":95000}}]}"#,
    ]);
    let service = signed_in_service(&stub);

    let songs = service.get_songs_by_artist("artist-9").await.unwrap();

    assert_ids(
        &songs,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-4"],
    );
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/artists/artist-9/albums",
            "https://api.music.apple.com/v1/me/library/albums/album-1/tracks",
            "https://api.music.apple.com/v1/me/library/albums/album-2/tracks",
        ],
    );
}

// Any album's tracks failure fails the whole artist load rather than
// returning the albums read so far; the third request is not attempted.
#[tokio::test]
async fn get_songs_by_artist_fails_when_an_albums_tracks_request_fails() {
    let stub = StubTransport::returning_results(&[
        Ok(
            r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}},{"id":"album-2","attributes":{"name":"Second Record","artistName":"The Sample Band"}}]}"#
                .to_string(),
        ),
        Err(AppleMusicError::new("tracks down")),
        Ok(r#"{"data":[]}"#.to_string()),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_songs_by_artist("artist-9").await.unwrap_err();

    assert_eq!(error.to_string(), "tracks down");
    assert!(
        stub.calls().len() == 2,
        "no album read follows a failed tracks request: {:?}",
        stub.calls()
    );
}

// The search box's backend routes through the REST client when a session is
// stored, so a signed-in user searches the real library rather than the
// sample one. The stub returns a song whose id is not a sample id, so the
// result can only have come from the REST search envelope; the URL pins the
// search endpoint, the term, and the documented page-size maximum.
#[tokio::test]
async fn search_songs_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_search_song_data());
    let service = signed_in_service(&stub);

    let songs = service.search_songs("remote").await.unwrap();

    assert_eq!(songs, vec![rest_song()]);
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/search?term=remote&types=library-songs&limit=25",
    );
}

// A signed-in search has no sample-library fallback: it answers from the
// sample library only when no session is stored, so a failed REST search must
// surface the error for the UI's Retry path. The query matches a sample title
// case-insensitively, so a fallback on failure would return that song instead
// of the error. The surrounding whitespace is trimmed from the term the
// request carries, as the signed-out sample path trims it for matching.
#[tokio::test]
async fn search_songs_fails_when_the_rest_search_fails() {
    let stub = StubTransport::failing("search down");
    let service = signed_in_service(&stub);

    let error = service.search_songs("  OPENING  ").await.unwrap_err();

    assert_eq!(error.to_string(), "search down");
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/search?term=OPENING&types=library-songs&limit=25",
    );
}

// A signed-in search that matched nothing is an ordinary empty result, not a
// reason to fall back to the sample library: the term matches a sample title
// case-insensitively, so a regression that treated an empty REST result as
// "fall back" would return "Opening" for a signed-in user. Apple omits the
// `library-songs` key for a no-match search, so this also drives the
// missing-key branch of the search envelope through the public query. The URL
// pins the trimmed term and the search endpoint, proving the answer came from
// the REST search rather than the in-memory samples.
#[tokio::test]
async fn search_songs_returns_no_songs_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(r#"{"results":{}}"#);
    let service = signed_in_service(&stub);

    let songs = service.search_songs("  opening  ").await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in search must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/search?term=opening&types=library-songs&limit=25",
    );
}

// The catalog search routes through the REST client when a session is
// stored, reaching the storefront the user token's payload claims. The stub
// returns a song whose id is not a sample id, so the result can only have
// come from the catalog collection; the URL pins both the storefront path
// segment (decoded from the seeded token) and the endpoint.
#[tokio::test]
async fn search_catalog_songs_queries_the_storefront_the_user_token_names() {
    let stub = StubTransport::returning(&format!(
        r#"{{"results":{{"songs":{{"data":[{}]}}}}}}"#,
        rest_song_json()
    ));
    let service = signed_in_service_with_session(&stub, catalog_session());

    let songs = service.search_catalog_songs("remote").await.unwrap();

    assert_eq!(songs, vec![rest_song()]);
    assert_single_call_with_session(
        &stub,
        "https://api.music.apple.com/v1/catalog/us/search?term=remote&types=songs&limit=25",
        &catalog_session(),
    );
}

// A catalog search is a signed-in query with no sample fallback: the catalog
// is not the sample library, and the sample songs carry no previews to stand
// in for catalog songs, so a signed-out service must report the sign-in
// requirement and touch no transport call. A regression that routed the
// query through the sample fallback would return sample rows here.
#[tokio::test]
async fn search_catalog_songs_fails_without_a_session_and_never_touches_the_transport() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(stub.clone()),
    );

    let error = service.search_catalog_songs("remote").await.unwrap_err();

    assert!(
        error
            .to_string()
            .contains("catalog search needs an Apple Music sign-in"),
        "{error}"
    );
    assert!(stub.calls().is_empty());
}

// The storefront comes from the user token's payload claim, so a token
// minted without one cannot name a catalog: the query must fail before any
// transport call and report the claim, not a URL the client guessed.
#[tokio::test]
async fn search_catalog_songs_fails_when_the_user_token_has_no_storefront_claim() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let session = MusicKitSession {
        developer_token: "developer-token".to_string(),
        user_token: user_token_without_storefront(),
    };
    let service = signed_in_service_with_session(&stub, session);

    let error = service.search_catalog_songs("remote").await.unwrap_err();

    assert!(error.to_string().contains("storefront claim"), "{error}");
    assert!(stub.calls().is_empty());
}

// The All Songs view routes through the REST client when a session is stored,
// so a signed-in user sees the real library rather than the sample one. The
// stub returns a song whose id is not a sample id, so the result can only
// have come from the REST collection; the URL pins the endpoint.
#[tokio::test]
async fn get_all_songs_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let songs = service.get_all_songs().await.unwrap();

    assert_eq!(songs, vec![rest_song()]);
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// Replacing the stored session must drop the whole-library rows cached for the
// previous account before the new session becomes visible. The UI refetches the
// artists list and the showing flat list as separate tasks, so a flat list's
// read could otherwise answer from the cache of the account that just signed
// out and show its songs under the new account.
#[tokio::test]
async fn storing_a_new_session_drops_the_previous_whole_library_cache() {
    let old = r#"{"data":[{"id":"old-song","attributes":{"name":"Old Song","artistName":"Old Artist","albumName":"Old Album","durationInMillis":1000}}]}"#;
    let new = r#"{"data":[{"id":"new-song","attributes":{"name":"New Song","artistName":"New Artist","albumName":"New Album","durationInMillis":2000}}]}"#;
    let stub = StubTransport::returning_bodies(&[old, new]);
    let service = signed_in_service(&stub);

    let first = service.get_all_songs().await.unwrap();
    assert_eq!(first[0].id, "old-song");

    service.store_session(sign_in_session());

    let second = service.get_all_songs().await.unwrap();
    assert_eq!(second[0].id, "new-song");
    assert_eq!(
        stub.calls().len(),
        2,
        "the new session must not read the previous session's cached songs"
    );
}

// A signed-in All Songs load has no sample-library fallback: it answers from
// the sample library only when no session is stored, so a failed collection
// request must surface the error for the UI's Retry path. The sample library
// has songs, so a fallback on failure would return them instead of the error.
#[tokio::test]
async fn get_all_songs_fails_when_the_songs_request_fails() {
    let stub = StubTransport::failing("songs down");
    let service = signed_in_service(&stub);

    let error = service.get_all_songs().await.unwrap_err();

    assert_eq!(error.to_string(), "songs down");
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// The All Albums view routes through the REST client when a session is
// stored, so a signed-in user sees the real library rather than the sample
// one. The stub returns an album whose id is not a sample id, so the result
// can only have come from the REST collection; the URL pins the endpoint.
#[tokio::test]
async fn get_all_albums_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"rest-album","attributes":{"name":"Remote Record","artistName":"The Sample Band"}}]}"#,
        r#"{"data":[
            {"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":210000}},
            {"id":"song-2","attributes":{"name":"Middle","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":1000}}
        ]}"#,
    ]);
    let service = signed_in_service(&stub);

    let albums = service.get_all_albums().await.unwrap();

    assert_eq!(
        albums,
        vec![Album {
            id: "rest-album".to_string(),
            title: "Remote Record".to_string(),
            artist_id: String::new(),
            artist: "The Sample Band".to_string(),
            duration_ms: 211_000,
            year: None,
            artwork_url: None,
        }]
    );
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/albums",
            "https://api.music.apple.com/v1/me/library/songs",
        ],
    );
}

// The signed-in all-albums load reads the songs collection after the album
// list so it can total each album's running time. A failure there must fail
// the whole load (the Retry path) instead of quietly leaving every duration
// at zero.
#[tokio::test]
async fn get_all_albums_fails_when_the_album_durations_request_fails() {
    let stub = StubTransport::returning_results(&[
        Ok(
            r#"{"data":[{"id":"rest-album","attributes":{"name":"Remote Record","artistName":"The Sample Band"}}]}"#
                .to_string(),
        ),
        Err(AppleMusicError::new("songs down")),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_all_albums().await.unwrap_err();

    assert_eq!(error.to_string(), "songs down");
    let calls = stub.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[1].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
}

// The documented guarantee is that a failure in *either* signed-in request
// fails the whole album load. The durations request is pinned above; this
// covers the albums collection itself. The songs body is left successful, so
// a regression that swallowed the album error (say with `unwrap_or_default`)
// would return an empty album list instead of an error, and the single
// recorded call pins that the songs request is not attempted after the first
// failure.
#[tokio::test]
async fn get_all_albums_fails_when_the_albums_request_fails() {
    let stub = StubTransport::returning_results(&[
        Err(AppleMusicError::new("albums down")),
        Ok(
            r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":210000}}]}"#
                .to_string(),
        ),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_all_albums().await.unwrap_err();

    assert_eq!(error.to_string(), "albums down");
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/albums");
}

#[tokio::test]
async fn a_transport_error_propagates_from_a_signed_in_browse_query() {
    let service = signed_in_service(&StubTransport::failing("network down"));

    let error = service.get_favorite_artists().await.unwrap_err();

    assert_eq!(error.to_string(), "network down");
}

// The signed-in artists load reads the albums collection after the artist
// list so it can count them. A failure there must fail the whole load (the
// Retry path) instead of quietly leaving every count at zero.
#[tokio::test]
async fn get_favorite_artists_fails_when_the_albums_request_fails() {
    let stub = StubTransport::returning_results(&[
        Ok(r#"{"data":[{"id":"artist-1","attributes":{"name":"The Sample Band"}}]}"#.to_string()),
        Err(AppleMusicError::new("albums down")),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_favorite_artists().await.unwrap_err();

    assert_eq!(error.to_string(), "albums down");
    let calls = stub.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[1].0,
        "https://api.music.apple.com/v1/me/library/albums"
    );
}

// The documented guarantee is that a failure in either signed-in request
// fails the whole artists load. The albums request is pinned above; this
// covers the artist collection itself. The albums body is left successful, so
// a regression that swallowed the artist error (say with `unwrap_or_default`)
// would attempt it and return an empty artist list instead of an error. The
// single recorded call also pins that the albums request is not attempted
// after the first failure.
#[tokio::test]
async fn get_favorite_artists_fails_when_the_artists_request_fails() {
    let stub = StubTransport::returning_results(&[
        Err(AppleMusicError::new("artists down")),
        Ok(EMPTY_DATA_BODY.to_string()),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_favorite_artists().await.unwrap_err();

    assert_eq!(error.to_string(), "artists down");
    let calls = stub.calls();
    assert_eq!(
        calls.len(),
        1,
        "the albums request must not follow a failed artists request"
    );
    assert_eq!(
        calls[0].0,
        "https://api.music.apple.com/v1/me/library/artists"
    );
}

#[tokio::test]
async fn a_signed_out_service_ignores_the_transport_and_returns_sample_data() {
    let stub = StubTransport::failing("must not be called");
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(stub.clone()),
    );

    assert_eq!(
        service.get_favorite_artists().await.unwrap(),
        sample_library().artists.clone()
    );
    assert_eq!(
        service.get_albums_by_artist("artist-1").await.unwrap(),
        sample_library().albums_by_artist["artist-1"].clone()
    );
    assert_eq!(
        service.get_songs_from_album("album-1").await.unwrap(),
        sample_library().songs_by_album["album-1"].clone()
    );
    assert!(stub.calls().is_empty());
}

// The documented guarantee is that an artist whose name matches no album
// gets a count of 0. Both artists in the test above match at least one
// album, so this pins the missing-key fallback itself.
#[tokio::test]
async fn get_favorite_artists_gives_an_artist_with_no_matching_album_a_count_of_zero() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"artist-1","attributes":{"name":"Mono Tones"}}]}"#,
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#,
    ]);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();

    assert_eq!(
        artists,
        vec![Artist {
            id: "artist-1".to_string(),
            name: "Mono Tones".to_string(),
            album_count: 0,
        }]
    );
    let calls = stub.calls();
    assert_eq!(calls.len(), 2);
}

// The songs are grouped by the exact `(album title, artist display name)`
// pair, and an album no song names keeps the `0` the row renders as `--:--`.
// Two albums sharing a title but not an artist must not pick up each other's
// running time, and the unmatched one must not fail or borrow the total: the
// map miss is the placeholder path, not an error.
#[tokio::test]
async fn get_all_albums_leaves_an_album_without_matching_songs_at_zero_duration() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[
            {"id":"album-one","attributes":{"name":"Shared Title","artistName":"Artist One"}},
            {"id":"album-two","attributes":{"name":"Shared Title","artistName":"Artist Two"}}
        ]}"#,
        r#"{"data":[
            {"id":"song-1","attributes":{"name":"Only Track","artistName":"Artist One","albumName":"Shared Title","durationInMillis":210000}}
        ]}"#,
    ]);
    let service = signed_in_service(&stub);

    let albums = service.get_all_albums().await.unwrap();

    assert_eq!(albums.len(), 2);
    assert_eq!(albums[0].id, "album-one");
    assert_eq!(
        albums[0].duration_ms, 210_000,
        "an album whose title and artist both match a song takes its total"
    );
    assert_eq!(albums[1].id, "album-two");
    assert_eq!(
        albums[1].duration_ms, 0,
        "a same-title album by another artist has no matching songs and keeps the placeholder duration"
    );
}

// The input guards run before the signed-in branch: a blank or
// control-character id, or a blank search query, is a caller bug that must be
// rejected without spending a request on it. The stub would answer any call,
// so a guard moved behind the session check would return data (or record a
// call) instead of the error.
#[tokio::test]
async fn a_signed_in_service_rejects_bad_input_without_sending_a_request() {
    let stub = StubTransport::returning(r#"{"data":[]}"#);
    let service = signed_in_service(&stub);

    assert!(service.get_albums_by_artist("  ").await.is_err());
    assert!(service.get_albums_by_artist("a\u{7}b").await.is_err());
    assert!(service.get_songs_from_album("").await.is_err());
    assert!(service.get_songs_from_playlist("\n").await.is_err());
    let error = service.search_songs("   ").await.unwrap_err();
    assert!(error.to_string().contains("must not be blank"));

    assert!(stub.calls().is_empty(), "calls: {:?}", stub.calls());
}

// Recently Added reads the `recently-added` endpoint, then the songs collection for running
// times, like All Albums.
#[tokio::test]
async fn get_recently_added_albums_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"rest-album","type":"library-albums","attributes":{"name":"Remote Record","artistName":"The Sample Band"}}]}"#,
        r#"{"data":[
            {"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":210000}},
            {"id":"song-2","attributes":{"name":"Middle","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":1000}}
        ]}"#,
    ]);
    let service = signed_in_service(&stub);

    let albums = service.get_recently_added_albums().await.unwrap();

    assert_eq!(
        albums,
        vec![Album {
            id: "rest-album".to_string(),
            title: "Remote Record".to_string(),
            artist_id: String::new(),
            artist: "The Sample Band".to_string(),
            duration_ms: 211_000,
            year: None,
            artwork_url: None,
        }]
    );
    assert_call_urls(
        &stub,
        &[
            "https://api.music.apple.com/v1/me/library/recently-added",
            "https://api.music.apple.com/v1/me/library/songs",
        ],
    );
}

#[tokio::test]
async fn get_recently_added_albums_fails_when_the_album_durations_request_fails() {
    let stub = StubTransport::returning_results(&[
        Ok(
            r#"{"data":[{"id":"rest-album","type":"library-albums","attributes":{"name":"Remote Record"}}]}"#
                .to_string(),
        ),
        Err(AppleMusicError::new("songs down")),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_recently_added_albums().await.unwrap_err();

    assert_eq!(error.to_string(), "songs down");
}

#[tokio::test]
async fn get_recently_played_songs_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","type":"library-songs","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"Remote Record","durationInMillis":210000}}]}"#,
    );
    let service = signed_in_service(&stub);

    let songs = service.get_recently_played_songs().await.unwrap();

    assert_eq!(songs.len(), 1);
    assert_eq!(songs[0].title, "Opening");
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/recent/played/tracks"],
    );
}

// A failed `recently-added` request surfaces as the query's error, and the songs request for
// running times is not attempted after it.
#[tokio::test]
async fn get_recently_added_albums_fails_when_the_albums_request_fails() {
    let stub = StubTransport::returning_results(&[
        Err(AppleMusicError::new("recent down")),
        Ok(r#"{"data":[]}"#.to_string()),
    ]);
    let service = signed_in_service(&stub);

    let error = service.get_recently_added_albums().await.unwrap_err();

    assert_eq!(error.to_string(), "recent down");
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/recently-added"],
    );
}

#[tokio::test]
async fn get_recently_played_songs_fails_when_the_request_fails() {
    let stub = StubTransport::returning_results(&[Err(AppleMusicError::new("played down"))]);
    let service = signed_in_service(&stub);

    let error = service.get_recently_played_songs().await.unwrap_err();

    assert_eq!(error.to_string(), "played down");
}

#[tokio::test]
async fn get_recently_played_songs_returns_no_songs_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(r#"{"data":[]}"#);
    let service = signed_in_service(&stub);

    let songs = service.get_recently_played_songs().await.unwrap();

    assert!(songs.is_empty());
}

// The id lookup routes through the REST library when a session is stored, so
// a signed-in user's restored last-played id resolves against their real
// library rather than the sample one: the stub returns a song whose id is not
// a sample id, so the hit can only have come from the REST collection, and a
// sample id that the library does not carry answers `None`.
//
// `assert_single_call` also pins the shape of the request: the lookup asks
// the id-scoped endpoint for the one resource, so it never follows the
// whole-library songs collection's pages (which would be a second call, and
// up to `MAX_PAGES` of them).
#[tokio::test]
async fn get_song_by_id_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let found = service.get_song_by_id(REST_SONG_ID).await.unwrap();

    assert_eq!(found, Some(rest_song()));
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/rest-song",
    );

    // A signed-in library that answers a different song than the id asked for
    // stays empty rather than falling back to the sample songs or returning
    // the wrong song.
    let found = service.get_song_by_id("song-1").await.unwrap();
    assert!(
        found.is_none(),
        "an id outside the signed-in library must not fall back to the sample songs: {found:?}"
    );
}

// A signed-in id lookup that the library refuses — a stale id Apple answers
// 404 for — surfaces the error rather than quietly returning a sample song:
// the caller's replay path logs it and leaves the transport stopped, so a
// silent fallback would play the wrong track. The id asked for is a sample
// id, so a fallback-on-error regression would return the sample song
// "Opening".
#[tokio::test]
async fn get_song_by_id_fails_when_the_signed_in_lookup_fails() {
    let stub = StubTransport::failing("song lookup down");
    let service = signed_in_service(&stub);

    let error = service.get_song_by_id("song-1").await.unwrap_err();

    assert_eq!(error.to_string(), "song lookup down");
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/song-1",
    );
}

// A signed-in service resolves a non-sample id through the REST client: the
// stub's song owns a non-sample id, so the answer can only have come from the
// library lookup, and the URL pins the id-scoped endpoint.
#[tokio::test]
async fn resolve_song_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let song = service.resolve_song(REST_SONG_ID).await;

    assert_eq!(song, Some(rest_song()));
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/rest-song",
    );
}

// Without a session the sample library answers, and the transport is never
// touched: the offline launch resolves a saved sample id with no network.
#[tokio::test]
async fn resolve_song_falls_back_to_the_sample_library_without_a_session() {
    let stub = StubTransport::failing("must not be called");
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(stub.clone()),
    );

    let song = service.resolve_song("song-2").await;

    assert_eq!(song.as_ref().map(|song| song.id.as_str()), Some("song-2"));
    assert!(stub.calls().is_empty());
}

// A sample id answers before the REST library would: sample ids and Apple
// Music ids never collide, so a signed-in user launching offline-still gets
// the sample song immediately, with no request.
#[tokio::test]
async fn resolve_song_answers_a_sample_id_before_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let song = service.resolve_song("song-1").await;

    assert_eq!(song.as_ref().map(|song| song.id.as_str()), Some("song-1"));
    assert!(stub.calls().is_empty());
}

// A failed fetch — a transport failure, such as being offline with a session
// stored — folds to a quiet `None` rather than an error: resolution is a
// read-only courtesy lookup, not a browse error surface.
#[tokio::test]
async fn resolve_song_returns_none_when_the_request_fails() {
    let stub = StubTransport::failing("library song down");
    let service = signed_in_service(&stub);

    let song = service.resolve_song(REST_SONG_ID).await;

    assert_eq!(song, None);
}

// A 404 names a song the library no longer holds, so a saved-list walk drops
// that row and still succeeds; the 404 is the one lookup failure that is not a
// failed list.
#[tokio::test]
async fn try_resolve_songs_keeps_a_not_found_id_as_an_absent_row() {
    let stub = StubTransport::returning_results(&[Err(
        crate::music_error::AppleMusicError::new_not_found("HTTP 404 Not Found"),
    )]);
    let service = signed_in_service(&stub);

    let songs = service.try_resolve_songs(&[REST_SONG_ID.to_string()]).await;

    assert_eq!(songs, Ok(vec![None]));
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/rest-song",
    );
}

// Every other lookup failure is reported rather than folded to an absent row:
// otherwise opening a saved list on a failing network would show a silently
// shortened list with no error. The cause names the id the walk failed on.
#[tokio::test]
async fn try_resolve_songs_reports_a_transport_failure_with_its_id() {
    let stub = StubTransport::failing("library song down");
    let service = signed_in_service(&stub);

    let error = service
        .try_resolve_songs(&[REST_SONG_ID.to_string()])
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Other);
    assert_eq!(
        error.to_string(),
        "library song down (resolving song id \"rest-song\")"
    );
}

// A batch large enough to be worth a whole-library read resolves from that
// one collection request instead of one round trip per id: opening a long
// saved list would otherwise wait on hundreds of sequential chunks.
#[tokio::test]
async fn resolve_songs_reads_a_large_batch_from_one_whole_library_request() {
    let ids: Vec<String> = (0..100)
        .map(|index| format!("rest-batch-{index}"))
        .collect();
    let stub = StubTransport::returning(&collection_body(&ids));
    let service = signed_in_service(&stub);

    let songs = service.resolve_songs(&ids).await;

    let resolved: Vec<&str> = songs
        .iter()
        .map(|song| song.as_ref().expect("every batch id resolves").id.as_str())
        .collect();
    let expected: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// A large resolve indexes the client's cached whole-library rows instead of
// cloning every song into a private copy before answering only the ids it was
// asked for. The two shared reads must therefore name the same allocation,
// and the second must not fetch the collection again.
#[tokio::test]
async fn a_large_resolve_shares_the_cached_whole_library_songs() {
    let ids: Vec<String> = (0..100)
        .map(|index| format!("rest-batch-{index}"))
        .collect();
    let stub = StubTransport::returning(&collection_body(&ids));
    let service = signed_in_service(&stub);

    let first = service.all_songs_shared().await.unwrap();
    let second = service.all_songs_shared().await.unwrap();

    assert!(
        std::sync::Arc::ptr_eq(&first, &second),
        "the second whole-library read must share the cached rows"
    );
    assert_eq!(first.len(), ids.len());
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// The whole-library fast path is a shortcut, not a replacement: an id the
// capped collection read omits still gets its own lookup, in its original
// position, so a batch mixing answered and unread ids stays ordered.
#[tokio::test]
async fn try_resolve_songs_looks_up_an_id_the_whole_library_read_omits() {
    let ids: Vec<String> = (0..100)
        .map(|index| format!("rest-batch-{index}"))
        .collect();
    let omitted = "rest-batch-50";
    let present: Vec<String> = ids
        .iter()
        .filter(|id| id.as_str() != omitted)
        .cloned()
        .collect();
    let missing_body = format!(
        r#"{{"data":[{{"id":"{omitted}","attributes":{{"name":"Missing","artistName":"Artist"}}}}]}}"#
    );
    let stub = StubTransport::returning_results(&[Ok(collection_body(&present)), Ok(missing_body)]);
    let service = signed_in_service(&stub);

    let songs = service.try_resolve_songs(&ids).await.unwrap();

    assert_eq!(
        songs[50].as_ref().map(|song| song.id.as_str()),
        Some(omitted)
    );
    assert_eq!(songs.len(), ids.len());
    let calls = stub.calls();
    assert_eq!(
        calls.len(),
        2,
        "calls: {:?}",
        calls.iter().map(|(url, _)| url).collect::<Vec<_>>()
    );
    assert_eq!(
        calls[0].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
    assert_eq!(
        calls[1].0,
        "https://api.music.apple.com/v1/me/library/songs/rest-batch-50"
    );
}

/// The JSON collection body a library songs request returns for `ids`, so a
/// batch test can make the whole-library read answer exactly the ids it asks
/// about.
fn collection_body(ids: &[String]) -> String {
    let songs: Vec<String> = ids
        .iter()
        .map(|id| {
            format!(r#"{{"id":"{id}","attributes":{{"name":"Name {id}","artistName":"Artist"}}}}"#)
        })
        .collect();
    format!(r#"{{"data":[{}]}}"#, songs.join(","))
}

// A blank id, or one carrying a terminal control character, is rejected
// before any library is consulted: no song carries such an id, so the answer
// is `None` with no request.
#[tokio::test]
async fn resolve_song_rejects_a_blank_or_control_id_as_none() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let blank = service.resolve_song("   ").await;
    let control = service.resolve_song("rest-song\u{0}").await;

    assert_eq!(blank, None);
    assert_eq!(control, None);
    assert!(stub.calls().is_empty());
}

// A batch of ids is looked up concurrently, so opening a saved list does not
// wait for one round trip per row, while the answers keep the ids' order. The
// transport pauses in every request and records how many overlapped, so a
// sequential walk (one request at a time) fails the overlap assertion.
#[tokio::test]
async fn resolve_songs_overlaps_lookups_and_keeps_id_order() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct OverlapTransport {
        in_flight: Arc<AtomicUsize>,
        peak: Arc<AtomicUsize>,
    }

    impl crate::apple_music::rest::HttpTransport for OverlapTransport {
        fn get(&self, url: &str, _session: &MusicKitSession) -> Result<String, AppleMusicError> {
            let active = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(active, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(30));
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            let id = url.rsplit('/').next().unwrap_or_default();
            Ok(format!(
                r#"{{"data":[{{"id":"{id}","attributes":{{"name":"Name {id}","artistName":"Artist"}}}}]}}"#
            ))
        }

        fn post(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never posts"))
        }

        fn delete(
            &self,
            _url: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never deletes"))
        }

        fn patch(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never patches"))
        }
    }

    let peak = Arc::new(AtomicUsize::new(0));
    let transport = OverlapTransport {
        in_flight: Arc::new(AtomicUsize::new(0)),
        peak: Arc::clone(&peak),
    };
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(transport),
    );
    service
        .authenticate_with("developer-token", &|_| Ok(rest_session()))
        .unwrap();

    let ids: Vec<String> = (0..8).map(|index| format!("rest-{index}")).collect();
    let songs = service.resolve_songs(&ids).await;

    let resolved: Vec<&str> = songs
        .iter()
        .map(|song| song.as_ref().map_or("<none>", |song| song.id.as_str()))
        .collect();
    let expected: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    assert!(
        peak.load(Ordering::SeqCst) > 1,
        "lookups overlapped at most {} request(s) at a time",
        peak.load(Ordering::SeqCst)
    );
}

// A batch longer than one chunk must still stay bounded: the doc comment
// promises at most `RESOLVE_CONCURRENCY` lookups in flight at once, and the
// ids after the first chunk must come back in order like the rest. The
// transport pauses every request and records the peak, so an unbounded walk
// (every id launched together) fails the cap assertion even though it keeps
// the order. The batch is two full chunks plus a partial one, so a regression
// that drops or repeats ids at a chunk boundary fails too.
#[tokio::test]
async fn resolve_songs_caps_a_long_batch_and_keeps_every_id_in_order() {
    use crate::apple_music::browse::RESOLVE_CONCURRENCY;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct BoundedTransport {
        in_flight: Arc<AtomicUsize>,
        peak: Arc<AtomicUsize>,
    }

    impl crate::apple_music::rest::HttpTransport for BoundedTransport {
        fn get(&self, url: &str, _session: &MusicKitSession) -> Result<String, AppleMusicError> {
            let active = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(active, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(30));
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            let id = url.rsplit('/').next().unwrap_or_default();
            Ok(format!(
                r#"{{"data":[{{"id":"{id}","attributes":{{"name":"Name {id}","artistName":"Artist"}}}}]}}"#
            ))
        }

        fn post(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never posts"))
        }

        fn delete(
            &self,
            _url: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never deletes"))
        }

        fn patch(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never patches"))
        }
    }

    let peak = Arc::new(AtomicUsize::new(0));
    let transport = BoundedTransport {
        in_flight: Arc::new(AtomicUsize::new(0)),
        peak: Arc::clone(&peak),
    };
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(transport),
    );
    service
        .authenticate_with("developer-token", &|_| Ok(rest_session()))
        .unwrap();

    let ids: Vec<String> = (0..RESOLVE_CONCURRENCY * 2 + 2)
        .map(|index| format!("rest-{index}"))
        .collect();
    let songs = service.resolve_songs(&ids).await;

    let resolved: Vec<&str> = songs
        .iter()
        .map(|song| song.as_ref().map_or("<none>", |song| song.id.as_str()))
        .collect();
    let expected: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    let peak = peak.load(Ordering::SeqCst);
    assert!(peak > 1, "the lookups must overlap, saw at most {peak}");
    assert!(
        peak <= RESOLVE_CONCURRENCY,
        "at most {RESOLVE_CONCURRENCY} lookups may overlap, saw {peak}"
    );
}

// The per-artist Albums view's load reads the albums collection and then —
// only when there are albums to fill — the whole-library songs collection for
// the running times. An empty signed-in album result is an ordinary empty
// result, not the sample fallback (`artist-9` has no sample albums), and it
// must not pay for a paginated songs collection it cannot fill.
#[tokio::test]
async fn get_albums_by_artist_skips_the_songs_request_for_an_empty_album_list() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_albums_by_artist("artist-9").await.unwrap();

    assert!(albums.is_empty());
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/artists/artist-9/albums"],
    );
}

// An empty All Albums load likewise skips the songs collection — the flat
// view has no rows to fill. Pinned so a regression that always ran the
// durations request would fail here, not only in the All Albums twin test.
#[tokio::test]
async fn get_all_albums_skips_the_songs_request_for_an_empty_album_list() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_all_albums().await.unwrap();

    assert!(albums.is_empty());
    assert_call_urls(&stub, &["https://api.music.apple.com/v1/me/library/albums"]);
}

// An empty Recently Added load likewise skips the songs collection.
#[tokio::test]
async fn get_recently_added_albums_skips_the_songs_request_for_an_empty_album_list() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_recently_added_albums().await.unwrap();

    assert!(albums.is_empty());
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/recently-added"],
    );
}

// An empty Artists load likewise skips the whole albums collection, which
// exists only to count the albums each artist's display name owns.
#[tokio::test]
async fn get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();

    assert!(artists.is_empty());
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/artists"],
    );
}

// The service's one write routes through the REST client's POST on a worker
// thread; a signed-in create surfaces the transport's answer, so the URL
// pins the library-playlists endpoint through the stub's POST recording.
#[tokio::test]
async fn create_playlist_posts_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(r#"{"data":[{"id":"p.1"}]}"#);
    let service = signed_in_service(&stub);

    let id = service
        .create_playlist("Road trip", &["song-1".to_string()])
        .await
        .expect("a successful create reply maps to the created id");
    assert_eq!(id, "p.1");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
}

// A signed-out service has no library to write to; the UI skips the call,
// and a direct call still fails with the `Auth` kind rather than silently
// succeeding — no request is issued.
#[tokio::test]
async fn create_playlist_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service
        .create_playlist("Road trip", &["song-1".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.posts().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}

// The service's cleanup write routes through the REST client's DELETE on a
// worker thread; a signed-in delete surfaces `Ok` and the URL pins the
// library-playlists endpoint through the stub's DELETE recording.
#[tokio::test]
async fn delete_playlist_deletes_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning("");
    let service = signed_in_service(&stub);

    service
        .delete_playlist("p.1")
        .await
        .expect("a successful delete maps to Ok");

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1);
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
}

// A signed-out service has no library to write to; a direct cleanup call fails
// with the `Auth` kind rather than silently succeeding — no request is issued.
#[tokio::test]
async fn delete_playlist_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service.delete_playlist("p.1").await.unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.deletes().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}

// The service's append write routes through the REST client's POST on a worker
// thread; the URL pins the playlist-tracks endpoint through the stub's POST
// recording.
#[tokio::test]
async fn add_playlist_tracks_posts_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning("");
    let service = signed_in_service(&stub);

    service
        .add_playlist_tracks("p.1", &["song-1".to_string()])
        .await
        .expect("a successful append maps to Ok");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([{"id": "song-1", "type": "songs"}])
    );
}

// A signed-out service has no library to write to; a direct append fails with
// the `Auth` kind rather than silently succeeding — no request is issued.
#[tokio::test]
async fn add_playlist_tracks_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service
        .add_playlist_tracks("p.1", &["song-1".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.posts().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}

// The service's rename write routes through the REST client's PATCH on a
// worker thread; a signed-in rename surfaces `Ok` and the URL plus the body
// pin the endpoint and the new name through the stub's PATCH recording.
#[tokio::test]
async fn rename_playlist_patches_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning("");
    let service = signed_in_service(&stub);

    service
        .rename_playlist("p.1", "New name")
        .await
        .expect("a successful rename maps to Ok");

    let patches = stub.patches();
    assert_eq!(patches.len(), 1);
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(
        body,
        serde_json::json!({ "attributes": { "name": "New name" } })
    );
}

// A signed-out service has no library to rename in; a direct call fails with
// the `Auth` kind rather than silently succeeding — no request is issued.
#[tokio::test]
async fn rename_playlist_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service
        .rename_playlist("p.1", "New name")
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.patches().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}
