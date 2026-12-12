//! The library's playlists and one playlist's tracks: how `get_all_playlists`
//! and `get_songs_from_playlist` read, map, paginate, and report them.

use super::library::assert_follows_next_page;
use super::*;

#[test]
fn get_all_playlists_maps_the_library_playlists_collection() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"playlist-1","attributes":{"name":"Morning Drive"}}]}"#,
    );
    let library = library_over(&stub);

    let playlists = library.get_all_playlists(&rest_session()).unwrap();

    assert_eq!(playlists, vec![sample_playlist()]);
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/playlists");
}

// A library larger than one page is read in full: the flat playlist list
// follows the same-origin `next` link with the same pagination rules as the
// other browse collections.
#[test]
fn get_all_playlists_follows_a_next_page() {
    assert_follows_next_page(
        r#"{"data":[{"id":"playlist-1","attributes":{"name":"Morning Drive"}}],"next":"/v1/me/library/playlists?offset=100"}"#,
        r#"{"data":[{"id":"playlist-2","attributes":{"name":"Focus"}}]}"#,
        "https://api.music.apple.com/v1/me/library/playlists?offset=100",
        |library| library.get_all_playlists(&rest_session()),
        |playlist| playlist.id.as_str(),
        &["playlist-1", "playlist-2"],
    );
}

#[test]
fn get_all_playlists_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| library.get_all_playlists(&rest_session()));

    assert_eq!(error, "network down");
}

#[test]
fn get_all_playlists_rejects_a_nameless_playlist() {
    let error = error_over(
        r#"{"data":[{"id":"playlist-7","attributes":{}}]}"#,
        |library| library.get_all_playlists(&rest_session()),
    );

    assert!(error.contains("without a name"), "{error}");
    assert!(error.contains("playlist-7"), "{error}");
}

// A playlist's tracks are read from the id-scoped collection: the requested
// URL pins the endpoint, and the mapped song pins the fields the model reads,
// with the empty `album_id` a library playlist track carries.
#[test]
fn get_songs_from_playlist_maps_the_playlist_tracks_collection() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000,"previews":[{"url":"https://example.test/preview.m4a"}]}}]}"#,
    );
    let library = library_over(&stub);

    let songs = library
        .get_songs_from_playlist(&rest_session(), "playlist-9")
        .unwrap();

    assert_eq!(
        songs,
        vec![Song {
            id: "song-1".to_string(),
            title: "Opening".to_string(),
            artist: "The Sample Band".to_string(),
            album: String::new(),
            year: None,
            genre: String::new(),
            track_number: None,
            disc_number: None,
            composer: String::new(),
            content_rating: None,
            album_id: String::new(),
            duration_ms: 210_000,
            preview_url: Some(PREVIEW_URL.to_string()),
            artwork_url: None,
        }]
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/playlists/playlist-9/tracks",
    );
}

#[test]
fn get_songs_from_playlist_percent_encodes_the_playlist_id() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let library = library_over(&stub);

    library
        .get_songs_from_playlist(&rest_session(), "a/b c?d#e")
        .unwrap();

    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/playlists/a%2Fb%20c%3Fd%23e/tracks",
    );
}

#[test]
fn get_songs_from_playlist_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| {
        library.get_songs_from_playlist(&rest_session(), "playlist-9")
    });

    assert_eq!(error, "network down");
}

#[test]
fn get_songs_from_playlist_follows_a_next_page() {
    assert_follows_next_page(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening"}}],"next":"/v1/me/library/playlists/playlist-9/tracks?offset=100"}"#,
        r#"{"data":[{"id":"song-2","attributes":{"name":"Second"}}]}"#,
        "https://api.music.apple.com/v1/me/library/playlists/playlist-9/tracks?offset=100",
        |library| library.get_songs_from_playlist(&rest_session(), "playlist-9"),
        |song| song.id.as_str(),
        &["song-1", "song-2"],
    );
}

#[test]
fn get_songs_from_playlist_rejects_a_nameless_song() {
    let error = error_over(r#"{"data":[{"id":"song-7","attributes":{}}]}"#, |library| {
        library.get_songs_from_playlist(&rest_session(), "playlist-9")
    });

    assert!(error.contains("without a name"), "{error}");
    assert!(error.contains("song-7"), "{error}");
}
