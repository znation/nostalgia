//! Recently Added and Recently Played query tests: the `recently-added`
//! endpoint plus its running-time songs read, and the played-tracks endpoint,
//! with their mapped rows, call URLs, failure propagation, and empty results.

use super::*;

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
        Ok(EMPTY_DATA_BODY.to_string()),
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
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_recently_played_songs().await.unwrap();

    assert!(songs.is_empty());
}
