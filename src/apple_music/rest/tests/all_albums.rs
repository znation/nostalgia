//! The flat whole-library album list: how `get_all_albums` reads the
//! library-albums collection, what it maps and sorts, how it caches, and how
//! it reports a failed read.

use super::library::assert_follows_next_page;
use super::*;

// The flat whole-library album list reads the library-albums collection
// directly: the requested URL pins the endpoint, and the mapped album pins
// the fields the model reads, with the empty `artist_id` a library album
// carries in this collection response.
#[test]
fn get_all_albums_maps_the_library_albums_collection() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_eq!(
        albums,
        vec![Album {
            id: "album-1".to_string(),
            title: "First Record".to_string(),
            artist_id: String::new(),
            artist: "The Sample Band".to_string(),
            duration_ms: 0,
            year: None,
            artwork_url: None,
        }]
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/albums");
}

// The all-albums list is sorted after mapping by the album's own title, then
// artist, ignoring case, so the order it shows does not depend on the sequence
// the server returned. Equal keys keep the server's order. `album-e` and the
// `album-f`/`album-g` pair place a later letter in upper case, so a comparator
// that stopped folding case (or dropped the artist tiebreak) would order them
// differently: `Apple` sorts after `alpha` here, and `alice` before `Bob`.
#[test]
fn get_all_albums_sorts_out_of_order_albums_by_title_then_artist() {
    let stub = StubTransport::returning(
        r#"{"data":[
            {"id":"album-b","attributes":{"name":"beta","artistName":"Zed"}},
            {"id":"album-c","attributes":{"name":"alpha","artistName":"zed"}},
            {"id":"album-a","attributes":{"name":"Alpha","artistName":"Ann"}},
            {"id":"album-d","attributes":{"name":"Alpha","artistName":"Ann"}},
            {"id":"album-e","attributes":{"name":"Apple","artistName":"Ann"}},
            {"id":"album-f","attributes":{"name":"Gamma","artistName":"Bob"}},
            {"id":"album-g","attributes":{"name":"Gamma","artistName":"alice"}}
        ]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_ids(
        &albums,
        |album| album.id.as_str(),
        &[
            "album-a", "album-d", "album-c", "album-e", "album-b", "album-g", "album-f",
        ],
    );
}

// A `releaseDate` maps to the album's release year; an absent one maps to
// `None`.
#[test]
fn get_all_albums_maps_the_release_year() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"a1","attributes":{"name":"One","releaseDate":"2003-05-01"}},{"id":"a2","attributes":{"name":"Two"}}]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_eq!(albums[0].year, Some(2003));
    assert_eq!(albums[1].year, None);
}

// An album's `attributes.artwork.url` maps onto `Album::artwork_url` with
// Apple's `{w}x{h}` template resolved to the fixed panel size, the same rule a
// song's artwork follows.
#[test]
fn get_all_albums_maps_the_artwork_url_at_the_fixed_panel_size() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artwork":{"url":"https://example.test/{w}x{h}bb.jpg","width":640,"height":640}}}]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_eq!(
        albums[0].artwork_url.as_deref(),
        Some("https://example.test/300x300bb.jpg")
    );
}

// An album resource without `attributes.artistName` must map to the model's
// `""` "no artist supplied" sentinel rather than dropping the album, so a
// library album that carries no artist still shows its bare title.
#[test]
fn get_all_albums_leaves_a_missing_album_artist_empty() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record"}}]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_eq!(albums[0].artist, "");
}

// A whitespace-only artist name is as useless as a missing one, so it must map
// to the same empty sentinel instead of rendering a blank prefix.
#[test]
fn get_all_albums_leaves_a_blank_album_artist_empty() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"   "}}]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_eq!(albums[0].artist, "");
}

// A library larger than one page is read in full: the flat album list follows
// the same-origin `next` link with the same pagination rules as the other
// browse collections.
#[test]
fn get_all_albums_follows_a_next_page() {
    assert_follows_next_page(
        r#"{"data":[{"id":"album-1","attributes":{"name":"Opening"}}],"next":"/v1/me/library/albums?offset=100"}"#,
        r#"{"data":[{"id":"album-2","attributes":{"name":"Second"}}]}"#,
        "https://api.music.apple.com/v1/me/library/albums?offset=100",
        |library| library.get_all_albums(&rest_session()),
        |album| album.id.as_str(),
        &["album-1", "album-2"],
    );
}

#[test]
fn get_all_albums_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| library.get_all_albums(&rest_session()));

    assert_eq!(error, "network down");
}

#[test]
fn get_all_albums_rejects_a_nameless_album() {
    let error = error_over(
        r#"{"data":[{"id":"album-7","attributes":{}}]}"#,
        |library| library.get_all_albums(&rest_session()),
    );

    assert!(error.contains("without a name"), "{error}");
    assert!(error.contains("album-7"), "{error}");
}

// The whole-library albums collection is cached like the whole-library songs:
// a repeated All Albums read reuses it, and a library refresh drops it so the
// next open reads the library's current albums.
#[test]
fn all_albums_are_cached_until_the_artists_load_refreshes_them() {
    let body = r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#;
    let stub = StubTransport::returning(body);
    let library = library_over(&stub);
    let session = rest_session();

    let first = library.get_all_albums(&session).unwrap();
    let second = library.get_all_albums(&session).unwrap();
    assert_eq!(first, second);
    assert_eq!(
        stub.calls().len(),
        1,
        "the second All Albums load reused the first read"
    );

    library.clear_library_caches();
    library.get_all_albums(&session).unwrap();

    assert_eq!(
        stub.calls().len(),
        2,
        "a library refresh must make the next All Albums load read again"
    );
}

// A failed albums read must leave the cache empty: Retry has to reach the
// library again instead of treating one network blip as an empty library for
// the rest of the process.
#[test]
fn a_failed_all_albums_read_is_not_cached() {
    let stub = StubTransport::returning_results(&[
        Err(AppleMusicError::new("network down")),
        Ok(EMPTY_DATA_BODY.to_string()),
    ]);
    let library = library_over(&stub);
    let session = rest_session();

    let error = library.get_all_albums(&session).unwrap_err();
    assert_eq!(error.to_string(), "network down");
    assert!(library.get_all_albums(&session).unwrap().is_empty());
    assert_eq!(
        stub.calls().len(),
        2,
        "the retry must read the collection again"
    );
}
