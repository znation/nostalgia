//! The signed-in album queries and the whole-library reads and cache they
//! share: each artist's albums, the flat All Albums and Recently Added lists,
//! and the song totals that fill in their running times.

use super::*;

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
