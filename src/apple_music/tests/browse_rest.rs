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

#[tokio::test]
async fn a_transport_error_propagates_from_a_signed_in_browse_query() {
    let service = signed_in_service(&StubTransport::failing("network down"));

    let error = service.get_favorite_artists().await.unwrap_err();

    assert_eq!(error.to_string(), "network down");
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

// The input guards run before the signed-in branch: a blank or
// control-character id, or a blank search query, is a caller bug that must be
// rejected without spending a request on it. The stub would answer any call,
// so a guard moved behind the session check would return data (or record a
// call) instead of the error.
#[tokio::test]
async fn a_signed_in_service_rejects_bad_input_without_sending_a_request() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    assert!(service.get_albums_by_artist("  ").await.is_err());
    assert!(service.get_albums_by_artist("a\u{7}b").await.is_err());
    assert!(service.get_songs_from_album("").await.is_err());
    assert!(service.get_songs_from_playlist("\n").await.is_err());
    let error = service.search_songs("   ").await.unwrap_err();
    assert!(error.to_string().contains("must not be blank"));

    assert!(stub.calls().is_empty(), "calls: {:?}", stub.calls());
}
