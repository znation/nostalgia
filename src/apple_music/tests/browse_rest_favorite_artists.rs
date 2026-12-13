//! The signed-in favorite-artists read: it counts each artist's albums from
//! the whole-library albums collection, fails the whole load when either
//! request fails, and returns an empty list when there are no artists.

use super::*;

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
