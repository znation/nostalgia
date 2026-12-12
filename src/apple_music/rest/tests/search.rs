//! It pins how the client reads the library and catalog search envelopes,
//! follows their `next` links, and reports a malformed envelope or a bare
//! transport failure.

use super::library::assert_follows_next_page;
use super::*;

// The library search wraps its songs in `results.library-songs`, so the
// client must reach one level deeper than a browse collection. The requested
// URL pins the endpoint, the percent-encoded term, the `library-songs` type,
// and the documented page-size maximum; the mapped song pins the fields the
// model reads, with the empty `album_id` a search result carries.
#[test]
fn search_library_maps_the_search_envelope_and_percent_encodes_the_term() {
    let stub = StubTransport::returning(
        r#"{"results":{"library-songs":{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000,"previews":[{"url":"https://example.test/preview.m4a"}]}}]}}}"#,
    );
    let library = library_over(&stub);

    let songs = library
        .search_library(&rest_session(), "open ing&x")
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
        "https://api.music.apple.com/v1/me/library/search?term=open%20ing%26x&types=library-songs&limit=25",
    );
}

// Apple omits `results.library-songs` entirely for a search that matched
// nothing, so an absent key is a valid empty result rather than a parse
// failure; an explicit empty `data` array is the other no-match shape. Both
// must return an empty list, not an error.
#[test]
fn search_library_returns_no_songs_when_the_results_carry_no_library_songs() {
    for body in [
        r#"{"results":{}}"#,
        r#"{"results":{"library-songs":{"data":[]}}}"#,
    ] {
        let stub = StubTransport::returning(body);
        let library = library_over(&stub);

        let songs = library
            .search_library(&rest_session(), "nothing matches")
            .unwrap();

        assert!(songs.is_empty(), "{body}");
    }
}

// Like a browse collection, a search response can be valid JSON and still
// not match the `{ "results": { ... } }` envelope the client expects. The
// report must name the search envelope, not the collection one, so a
// malformed search response points at the shape that failed; a regression
// that passed `"collection"` from `parse_search_envelope` would still produce
// a plausible-looking message for every other test.
#[test]
fn valid_json_that_is_not_the_search_envelope_names_the_search_envelope() {
    for body in [EMPTY_DATA_BODY, r#"{"results":[]}"#] {
        let error = error_over(body, |library| library.search_library(&rest_session(), "x"));

        assert!(
            error.starts_with("response did not match the Apple Music search envelope:"),
            "{body}: {error}"
        );
    }
}

// A search matching more than one page is read in full: the client follows
// the same-origin `next` link with the same pagination rules as a browse
// collection.
#[test]
fn search_library_follows_a_next_page() {
    assert_follows_next_page(
        r#"{"results":{"library-songs":{"data":[{"id":"song-1","attributes":{"name":"Opening"}}],"next":"/v1/me/library/search?term=x&types=library-songs&limit=25&offset=25"}}}"#,
        r#"{"results":{"library-songs":{"data":[{"id":"song-2","attributes":{"name":"Second"}}]}}}"#,
        "https://api.music.apple.com/v1/me/library/search?term=x&types=library-songs&limit=25&offset=25",
        |library| library.search_library(&rest_session(), "x"),
        |song| song.id.as_str(),
        &["song-1", "song-2"],
    );
}

#[test]
fn search_library_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| library.search_library(&rest_session(), "x"));

    assert_eq!(error, "network down");
}

// The catalog search reaches the storefront-scoped endpoint and wraps its
// songs in `results.songs` instead of `results.library-songs`, so both the
// URL — with the storefront in the path and the percent-encoded term — and
// the parsed key are pinned. The mapped song keeps the preview URL a catalog
// resource carries, which is what makes a catalog hit playable.
#[test]
fn search_catalog_names_the_storefront_and_maps_the_catalog_envelope() {
    let stub = StubTransport::returning(
        r#"{"results":{"songs":{"data":[{"id":"cat-1","attributes":{"name":"Catalog Hit","artistName":"Catalog Band","previews":[{"url":"https://example.test/hit.m4a"}]}}]}}}"#,
    );
    let library = library_over(&stub);

    let songs = library
        .search_catalog(&rest_session(), "us", "open ing&x")
        .unwrap();

    assert_eq!(
        songs,
        vec![Song {
            id: "cat-1".to_string(),
            title: "Catalog Hit".to_string(),
            artist: "Catalog Band".to_string(),
            album: String::new(),
            year: None,
            genre: String::new(),
            track_number: None,
            disc_number: None,
            composer: String::new(),
            content_rating: None,
            album_id: String::new(),
            duration_ms: 0,
            preview_url: Some("https://example.test/hit.m4a".to_string()),
            artwork_url: None,
        }]
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/catalog/us/search?term=open%20ing%26x&types=songs&limit=25",
    );
}

// Like the library search, a catalog query that matched nothing omits the
// `songs` key entirely; an explicit empty `data` array is the other no-match
// shape. Both are empty results, not parse failures.
#[test]
fn search_catalog_returns_no_songs_when_the_results_carry_no_songs() {
    for body in [r#"{"results":{}}"#, r#"{"results":{"songs":{"data":[]}}}"#] {
        let stub = StubTransport::returning(body);
        let library = library_over(&stub);

        let songs = library
            .search_catalog(&rest_session(), "us", "nothing matches")
            .unwrap();

        assert!(songs.is_empty(), "{body}");
    }
}

// A catalog response that is valid JSON but not the search envelope names the
// search envelope, like the library search's report does.
#[test]
fn valid_catalog_json_that_is_not_the_search_envelope_names_the_search_envelope() {
    for body in [r#"{"data":[]}"#, r#"{"results":[]}"#] {
        let error = error_over(body, |library| {
            library.search_catalog(&rest_session(), "us", "x")
        });

        assert!(
            error.starts_with("response did not match the Apple Music search envelope:"),
            "{body}: {error}"
        );
    }
}

// A catalog transport failure propagates bare, like a library search's.
#[test]
fn search_catalog_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| library.search_catalog(&rest_session(), "us", "x"));

    assert_eq!(error, "network down");
}

#[test]
fn search_library_rejects_a_nameless_song() {
    let error = error_over(
        r#"{"results":{"library-songs":{"data":[{"id":"song-7","attributes":{}}]}}}"#,
        |library| library.search_library(&rest_session(), "x"),
    );

    assert!(error.contains("without a name"), "{error}");
    assert!(error.contains("song-7"), "{error}");
}
