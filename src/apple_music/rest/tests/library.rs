use super::*;

#[test]
fn favorite_artists_map_library_json() {
    // The extra `genres` attribute is real-payload noise: serde must tolerate
    // it rather than fail the whole parse.
    let stub = StubTransport::returning(
        r#"{"data":[
            {"id":"artist-1","attributes":{"name":"The Sample Band","genres":["rock"]}},
            {"id":"artist-2","attributes":{"name":"Second Act"}}
        ]}"#,
    );
    let library = library_over(&stub);

    let artists = library.get_favorite_artists(&rest_session()).unwrap();

    assert_eq!(
        artists,
        vec![
            sample_artist(),
            Artist {
                id: "artist-2".to_string(),
                name: "Second Act".to_string(),
                album_count: 0,
            },
        ]
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/artists");
}

#[test]
fn albums_by_artist_map_library_json_and_set_the_artist_id() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#,
    );
    let library = library_over(&stub);

    let albums = library
        .get_albums_by_artist(&rest_session(), "artist-9")
        .unwrap();

    assert_eq!(
        albums,
        vec![Album {
            artist_id: "artist-9".to_string(),
            ..sample_album()
        }]
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/artists/artist-9/albums",
    );
}

#[test]
fn songs_from_album_map_library_json_and_set_the_album_id() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000}}]}"#,
    );
    let library = library_over(&stub);

    let songs = library
        .get_songs_from_album(&rest_session(), "album-9")
        .unwrap();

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

#[test]
fn albums_by_artist_percent_encodes_the_id() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let library = library_over(&stub);

    library
        .get_albums_by_artist(&rest_session(), "a/b c?d#e")
        .unwrap();

    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/artists/a%2Fb%20c%3Fd%23e/albums",
    );
}

#[test]
fn songs_from_album_percent_encodes_the_id() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let library = library_over(&stub);

    library
        .get_songs_from_album(&rest_session(), "caf\u{e9}")
        .unwrap();

    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/albums/caf%C3%A9/tracks",
    );
}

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

/// A two-page query is read in full: `first` answers the initial request and
/// its same-origin `next` link is followed to `second`. The library search and
/// the four flat-list and playlist-track pagination tests all run this
/// scaffold, differing only in the response bodies, the followed URL, and the
/// expected ids.
fn assert_follows_next_page<T>(
    first: &str,
    second: &str,
    next_url: &str,
    query: impl FnOnce(&RestLibrary) -> Result<Vec<T>, AppleMusicError>,
    id: impl Fn(&T) -> &str,
    expected: &[&str],
) {
    let stub = StubTransport::returning_bodies(&[first, second]);
    let library = library_over(&stub);

    let items = query(&library).unwrap();

    assert_ids(&items, id, expected);
    let calls = stub.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].0, next_url);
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

// The flat whole-library list reads the library-songs collection directly:
// the requested URL pins the endpoint, and the mapped song pins the fields
// the model reads, with the empty `album_id` a library song carries.
#[test]
fn get_all_songs_maps_the_library_songs_collection() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000,"previews":[{"url":"https://example.test/preview.m4a"}]}}]}"#,
    );
    let library = library_over(&stub);

    let songs = library.get_all_songs(&rest_session()).unwrap();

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
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// The four flat levels that build from the whole-library songs collection
// (All Songs, Genres, Years, Composers) must reuse one read: the second call
// is a cache hit, and the artists fetch (boot, Reload, or a new session) drops
// the cache so the next flat level reads the library again.
#[test]
fn all_songs_are_cached_until_the_artists_load_refreshes_them() {
    let songs_body = r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000}}]}"#;
    let stub = StubTransport::returning_bodies(&[songs_body, EMPTY_DATA_BODY, songs_body]);
    let library = library_over(&stub);
    let session = rest_session();

    let first = library.get_all_songs(&session).unwrap();
    let second = library.get_all_songs(&session).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 1);
    assert_eq!(
        stub.calls().len(),
        1,
        "the second flat list reused the whole-library songs"
    );

    library.get_favorite_artists(&session).unwrap();
    library.get_all_songs(&session).unwrap();

    let calls = stub.calls();
    assert_eq!(calls.len(), 3);
    assert_eq!(
        calls[0].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
    assert_eq!(
        calls[1].0,
        "https://api.music.apple.com/v1/me/library/artists"
    );
    assert_eq!(
        calls[2].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
}

// A failed read must leave the cache empty: Retry has to reach the library
// again instead of treating one network blip as an empty library for the rest
// of the process.
#[test]
fn a_failed_all_songs_read_is_not_cached() {
    let stub = StubTransport::returning_results(&[
        Err(AppleMusicError::new("network down")),
        Ok(EMPTY_DATA_BODY.to_string()),
    ]);
    let library = library_over(&stub);
    let session = rest_session();

    let error = library.get_all_songs(&session).unwrap_err();
    assert_eq!(error.to_string(), "network down");
    assert!(library.get_all_songs(&session).unwrap().is_empty());
    assert_eq!(
        stub.calls().len(),
        2,
        "the retry must read the collection again"
    );
}

/// A transport whose first whole-library songs request signals when it
/// starts and then waits for the test to release it, so a refresh can land
/// while that read is in flight. Later songs requests answer from `songs`;
/// the artists request answers empty.
#[derive(Clone)]
struct GatedSongsTransport {
    songs: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<&'static str>>>,
    started: std::sync::Arc<std::sync::Mutex<Option<std::sync::mpsc::Sender<()>>>>,
    release: std::sync::Arc<std::sync::Mutex<Option<std::sync::mpsc::Receiver<()>>>>,
}

impl GatedSongsTransport {
    fn new(
        songs: &[&'static str],
        started: std::sync::mpsc::Sender<()>,
        release: std::sync::mpsc::Receiver<()>,
    ) -> Self {
        Self {
            songs: std::sync::Arc::new(std::sync::Mutex::new(songs.iter().copied().collect())),
            started: std::sync::Arc::new(std::sync::Mutex::new(Some(started))),
            release: std::sync::Arc::new(std::sync::Mutex::new(Some(release))),
        }
    }
}

impl HttpTransport for GatedSongsTransport {
    fn get(
        &self,
        url: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, AppleMusicError> {
        if url.ends_with("/me/library/songs") {
            let body = self
                .songs
                .lock()
                .expect("the songs queue is not poisoned")
                .pop_front()
                .expect("the test queued a songs response");
            let started = self
                .started
                .lock()
                .expect("the start gate is not poisoned")
                .take();
            if let Some(started) = started {
                started.send(()).expect("the test waits for the read");
            }
            let release = self
                .release
                .lock()
                .expect("the release gate is not poisoned")
                .take();
            if let Some(release) = release {
                release.recv().expect("the test releases the read");
            }
            return Ok(body.to_string());
        }
        if url.ends_with("/me/library/artists") {
            return Ok(EMPTY_DATA_BODY.to_string());
        }
        Err(AppleMusicError::new(format!("unexpected URL {url}")))
    }

    fn post(
        &self,
        _url: &str,
        _body: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, AppleMusicError> {
        Err(AppleMusicError::new("unexpected POST"))
    }

    fn delete(
        &self,
        _url: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, AppleMusicError> {
        Err(AppleMusicError::new("unexpected DELETE"))
    }

    fn patch(
        &self,
        _url: &str,
        _body: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, AppleMusicError> {
        Err(AppleMusicError::new("unexpected PATCH"))
    }
}

// A songs read that started before a library refresh must not repopulate the
// cache that refresh cleared: the next flat list has to see the refreshed
// library, not the rows the older read returned.
#[test]
fn a_songs_read_in_flight_when_the_artists_load_refreshes_is_not_cached() {
    let old_song = r#"{"data":[{"id":"old-song","attributes":{"name":"Old","artistName":"Old Artist","albumName":"Old Album","durationInMillis":1000}}]}"#;
    let new_song = r#"{"data":[{"id":"new-song","attributes":{"name":"New","artistName":"New Artist","albumName":"New Album","durationInMillis":2000}}]}"#;
    let (started_sender, started_receiver) = std::sync::mpsc::channel();
    let (release_sender, release_receiver) = std::sync::mpsc::channel();
    let library = std::sync::Arc::new(RestLibrary::new(Box::new(GatedSongsTransport::new(
        &[old_song, new_song],
        started_sender,
        release_receiver,
    ))));

    let in_flight = {
        let library = std::sync::Arc::clone(&library);
        std::thread::spawn(move || library.get_all_songs(&rest_session()))
    };
    started_receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the songs read should reach the transport");

    library.get_favorite_artists(&rest_session()).unwrap();
    release_sender.send(()).expect("the read is waiting");
    let old = in_flight
        .join()
        .expect("the songs read should finish")
        .unwrap();
    assert_eq!(old[0].id, "old-song");

    let refreshed = library.get_all_songs(&rest_session()).unwrap();
    assert_eq!(
        refreshed
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        vec!["new-song"],
        "the pre-refresh read must not fill the cleared songs cache"
    );
}

// One library song by id fetches the same `library-songs` resource shape at
// the id-scoped endpoint: the URL pins the id in the path, and the mapped
// song pins the fields the model reads, with the empty `album_id` a library
// song carries.
#[test]
fn get_library_song_maps_the_single_resource() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000,"previews":[{"url":"https://example.test/preview.m4a"}]}}]}"#,
    );
    let library = library_over(&stub);

    let song = library.get_library_song(&rest_session(), "song-1").unwrap();

    assert_eq!(
        song,
        Some(Song {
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
        })
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/song-1",
    );
}

// An unknown id — one that names no library song of this user's — answers as
// `Ok(None)` rather than an error, because the id is merely unknown: the same
// envelope the collection endpoints answer with for an empty library.
#[test]
fn get_library_song_reports_none_for_an_empty_collection() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let library = library_over(&stub);

    let song = library.get_library_song(&rest_session(), "song-9").unwrap();

    assert_eq!(song, None);
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/song-9",
    );
}

// The album running times are grouped from the whole-library songs collection
// by exact `(albumName, artistName)`, summing each album's songs. A resource
// without a non-blank album name is skipped, an album missing from the map is
// left to the caller's `0`, a blank artist maps to the empty sentinel, and a
// missing duration counts as `0`. The URL pins the songs endpoint.
#[test]
fn get_album_durations_groups_and_sums_library_songs() {
    let stub = StubTransport::returning(
        r#"{"data":[
            {"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"First Record","durationInMillis":210000}},
            {"id":"song-2","attributes":{"name":"Middle","artistName":"The Sample Band","albumName":"First Record","durationInMillis":240000}},
            {"id":"song-3","attributes":{"name":"B-side","artistName":"The Sample Band","albumName":"Second Record","durationInMillis":95000}},
            {"id":"song-4","attributes":{"name":"Orphan","artistName":"Nobody","durationInMillis":1000}},
            {"id":"song-5","attributes":{"name":"Blank","artistName":"Nobody","albumName":"   ","durationInMillis":1000}},
            {"id":"song-6","attributes":{"name":"Headliner","artistName":"   ","albumName":"Debut","durationInMillis":200000}},
            {"id":"song-7","attributes":{"name":"Unknown","artistName":"The Sample Band","albumName":"Unknown Record"}}
        ]}"#,
    );
    let library = library_over(&stub);

    let durations = library.get_album_durations(&rest_session()).unwrap();

    assert_eq!(
        durations,
        std::collections::HashMap::from([
            (
                ("First Record".to_string(), "The Sample Band".to_string()),
                450_000,
            ),
            (
                ("Second Record".to_string(), "The Sample Band".to_string()),
                95_000,
            ),
            (("Debut".to_string(), String::new()), 200_000),
            (
                ("Unknown Record".to_string(), "The Sample Band".to_string()),
                0,
            ),
        ])
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// Browsing from one album level to another must reuse the whole-library walk:
// the totals are cached until the artists fetch (boot, Reload, or a new
// session) refreshes the library, and that fetch drops the cache so the next
// album load reads the songs collection again.
#[test]
fn album_durations_are_cached_until_the_artists_load_refreshes_them() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let library = library_over(&stub);
    let session = rest_session();

    library.get_album_durations(&session).unwrap();
    library.get_album_durations(&session).unwrap();
    assert_eq!(
        stub.calls().len(),
        1,
        "the second album load reused the totals"
    );

    library.get_favorite_artists(&session).unwrap();
    library.get_album_durations(&session).unwrap();

    let calls = stub.calls();
    assert_eq!(calls.len(), 3);
    assert_eq!(
        calls[0].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
    assert_eq!(
        calls[1].0,
        "https://api.music.apple.com/v1/me/library/artists"
    );
    assert_eq!(
        calls[2].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
}

// Album totals derived from a songs read that started before a refresh must
// not be cached either, even though that read's own songs are no longer
// cached: the next album load has to read the refreshed library.
#[test]
fn an_album_durations_read_in_flight_when_the_artists_load_refreshes_is_not_cached() {
    let old_song = r#"{"data":[{"id":"old-song","attributes":{"name":"Old","artistName":"Old Artist","albumName":"Old Album","durationInMillis":1000}}]}"#;
    let new_song = r#"{"data":[{"id":"new-song","attributes":{"name":"New","artistName":"New Artist","albumName":"New Album","durationInMillis":2000}}]}"#;
    let (started_sender, started_receiver) = std::sync::mpsc::channel();
    let (release_sender, release_receiver) = std::sync::mpsc::channel();
    let library = std::sync::Arc::new(RestLibrary::new(Box::new(GatedSongsTransport::new(
        &[old_song, new_song],
        started_sender,
        release_receiver,
    ))));

    let in_flight = {
        let library = std::sync::Arc::clone(&library);
        std::thread::spawn(move || library.get_album_durations(&rest_session()))
    };
    started_receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the songs read should reach the transport");

    library.get_favorite_artists(&rest_session()).unwrap();
    release_sender.send(()).expect("the read is waiting");
    in_flight
        .join()
        .expect("the album read should finish")
        .unwrap();

    let refreshed = library.get_album_durations(&rest_session()).unwrap();
    assert_eq!(
        refreshed[&("New Album".to_string(), "New Artist".to_string())],
        2_000,
        "the pre-refresh totals must not fill the cleared cache"
    );
    assert!(
        !refreshed.contains_key(&("Old Album".to_string(), "Old Artist".to_string())),
        "the refreshed totals must not still carry the old album"
    );
}

// The album running-time totals and the flat song lists build from the same
// whole-library songs read: whichever loads first fills the cache, so the
// other repeats no paginated request in either browsing order.
#[test]
fn album_durations_and_all_songs_share_one_whole_library_read() {
    let body = r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"First Record","durationInMillis":210000}}]}"#;
    let session = rest_session();

    let stub = StubTransport::returning(body);
    let library = library_over(&stub);
    library.get_album_durations(&session).unwrap();
    let songs = library.get_all_songs(&session).unwrap();
    assert_eq!(songs.len(), 1);
    assert_eq!(
        stub.calls().len(),
        1,
        "the flat list reused the album load's songs read"
    );

    let stub = StubTransport::returning(body);
    let library = library_over(&stub);
    library.get_all_songs(&session).unwrap();
    let durations = library.get_album_durations(&session).unwrap();
    assert_eq!(
        durations[&("First Record".to_string(), "The Sample Band".to_string())],
        210_000
    );
    assert_eq!(
        stub.calls().len(),
        1,
        "the album load reused the flat list's songs read"
    );
}

// The album running-time request reads the same duration field. An unusable
// value must count as zero for its album instead of failing the whole songs
// response, which would also break both album lists.
#[test]
fn get_album_durations_counts_an_unusable_duration_as_zero() {
    let stub = StubTransport::returning(
        r#"{"data":[
            {"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"First Record","durationInMillis":-1}},
            {"id":"song-2","attributes":{"name":"Middle","artistName":"The Sample Band","albumName":"First Record","durationInMillis":1234.5}},
            {"id":"song-3","attributes":{"name":"Closing","artistName":"The Sample Band","albumName":"First Record","durationInMillis":18446744073709551616}}
        ]}"#,
    );
    let library = library_over(&stub);

    let durations = library.get_album_durations(&rest_session()).unwrap();

    assert_eq!(
        durations,
        std::collections::HashMap::from([(
            ("First Record".to_string(), "The Sample Band".to_string()),
            0,
        )])
    );
}

// A library larger than one page is read in full: the flat list follows the
// same-origin `next` link with the same pagination rules as a browse
// collection.
#[test]
fn get_all_songs_follows_a_next_page() {
    assert_follows_next_page(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening"}}],"next":"/v1/me/library/songs?offset=100"}"#,
        r#"{"data":[{"id":"song-2","attributes":{"name":"Second"}}]}"#,
        "https://api.music.apple.com/v1/me/library/songs?offset=100",
        |library| library.get_all_songs(&rest_session()),
        |song| song.id.as_str(),
        &["song-1", "song-2"],
    );
}

#[test]
fn get_all_songs_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| library.get_all_songs(&rest_session()));

    assert_eq!(error, "network down");
}

#[test]
fn get_all_songs_rejects_a_nameless_song() {
    let error = error_over(r#"{"data":[{"id":"song-7","attributes":{}}]}"#, |library| {
        library.get_all_songs(&rest_session())
    });

    assert!(error.contains("without a name"), "{error}");
    assert!(error.contains("song-7"), "{error}");
}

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
// the server returned. Equal keys keep the server's order.
#[test]
fn get_all_albums_sorts_out_of_order_albums_by_title_then_artist() {
    let stub = StubTransport::returning(
        r#"{"data":[
            {"id":"album-b","attributes":{"name":"beta","artistName":"Zed"}},
            {"id":"album-c","attributes":{"name":"alpha","artistName":"zed"}},
            {"id":"album-a","attributes":{"name":"Alpha","artistName":"Ann"}},
            {"id":"album-d","attributes":{"name":"Alpha","artistName":"Ann"}}
        ]}"#,
    );
    let library = library_over(&stub);

    let albums = library.get_all_albums(&rest_session()).unwrap();

    assert_ids(
        &albums,
        |album| album.id.as_str(),
        &["album-a", "album-d", "album-c", "album-b"],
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

// An album whose songs straddle a page boundary still sums into one total.
#[test]
fn get_album_durations_sums_an_album_across_pages() {
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","albumName":"First Record","durationInMillis":210000}}],"next":"/v1/me/library/songs?offset=100"}"#,
        r#"{"data":[{"id":"song-2","attributes":{"name":"Middle","artistName":"The Sample Band","albumName":"First Record","durationInMillis":240000}}]}"#,
    ]);
    let library = library_over(&stub);

    let durations = library.get_album_durations(&rest_session()).unwrap();

    assert_eq!(
        durations,
        std::collections::HashMap::from([(
            ("First Record".to_string(), "The Sample Band".to_string()),
            450_000,
        )])
    );
    assert_eq!(stub.calls().len(), 2);
}

#[test]
fn get_album_durations_reports_a_transport_error_bare() {
    let error = transport_error_over(|library| library.get_album_durations(&rest_session()));

    assert_eq!(error, "network down");
}

#[test]
fn encode_path_segment_leaves_unreserved_bytes_and_encodes_the_rest() {
    assert_eq!(encode_path_segment("i.abc-123_~"), "i.abc-123_~");
    assert_eq!(encode_path_segment("a b/c?d#e"), "a%20b%2Fc%3Fd%23e");
    assert_eq!(encode_path_segment("caf\u{e9}"), "caf%C3%A9");
}

// The example test above pins a handful of bytes; the RFC 3986 rule covers
// all of them. Sweep the whole ASCII range so every byte's branch — the
// unreserved passthrough, the reserved/control escape, and the uppercase hex
// digits — is pinned, not just the samples a hand-written list happened to
// include. A regression that, say, lowercased the hex or forgot `~` would
// clear the example test's three inputs but fail here.
#[test]
fn encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte() {
    for byte in 0x00u8..=0x7F {
        let input = char::from(byte).to_string();
        let expected = if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
        {
            input.clone()
        } else {
            format!("%{byte:02X}")
        };
        assert_eq!(
            encode_path_segment(&input),
            expected,
            "ASCII byte {byte:#04X} must encode to {expected:?}"
        );
    }
}

#[test]
fn transport_error_propagates_the_bare_cause() {
    let error = transport_error_over(|library| library.get_favorite_artists(&rest_session()));

    // The cause is bare: the UI supplies the context naming the query, so
    // this layer does not repeat it.
    assert_eq!(error, "network down");
}

#[test]
fn albums_by_artist_transport_error_propagates_the_bare_cause() {
    let error =
        transport_error_over(|library| library.get_albums_by_artist(&rest_session(), "artist-9"));

    assert_eq!(error, "network down");
}

#[test]
fn songs_from_album_transport_error_propagates_the_bare_cause() {
    let error =
        transport_error_over(|library| library.get_songs_from_album(&rest_session(), "album-9"));

    assert_eq!(error, "network down");
}

#[test]
fn malformed_json_surfaces_the_parse_error() {
    let error = error_over("not json", |library| {
        library.get_albums_by_artist(&rest_session(), "artist-9")
    });

    assert!(error.starts_with("response was not valid JSON:"), "{error}");
}

// A response can be valid JSON and still not be the `{ "data": [ ... ] }`
// envelope the client expects (an unexpected shape, or an `errors` envelope on
// a 2xx the status check never inspected). `serde_json` classifies that as a
// `Data` error, distinct from a syntax error; the report must say the envelope
// does not match rather than mislabeling valid JSON as invalid. Pin the
// distinct wording, and that it still carries `serde_json`'s own detail.
#[test]
fn valid_json_that_is_not_the_collection_envelope_names_the_envelope() {
    let error = error_over(r#"{"artists":[]}"#, |library| {
        library.get_albums_by_artist(&rest_session(), "artist-9")
    });

    assert!(
        error.starts_with("response did not match the Apple Music collection envelope:"),
        "{error}"
    );
}

#[test]
fn nameless_artist_is_an_error_naming_its_id() {
    let error = error_over(
        r#"{"data":[{"id":"artist-1","attributes":{}}]}"#,
        |library| library.get_favorite_artists(&rest_session()),
    );

    assert_eq!(error, "response carried artist \"artist-1\" without a name");
}

#[test]
fn blank_album_name_is_an_error() {
    let error = error_over(
        r#"{"data":[{"id":"album-1","attributes":{"name":"   "}}]}"#,
        |library| library.get_albums_by_artist(&rest_session(), "artist-9"),
    );

    assert_eq!(error, "response carried album \"album-1\" without a name");
}

#[test]
fn nameless_song_is_an_error() {
    let error = error_over(r#"{"data":[{"id":"song-1"}]}"#, |library| {
        library.get_songs_from_album(&rest_session(), "album-9")
    });

    assert_eq!(error, "response carried song \"song-1\" without a name");
}

// A resource that omits the whole `attributes` object (not just its `name`)
// has no name either. `into_album` takes its explicit `None` arm and the
// artist and playlist maps fold the missing object through `and_then`; every
// one must reject the response as nameless rather than panic on the missing
// object. The song map's missing-attributes case is `nameless_song_is_an_error`
// above.
#[test]
fn a_resource_without_attributes_is_rejected_as_nameless() {
    let artist = error_over(r#"{"data":[{"id":"artist-1"}]}"#, |library| {
        library.get_favorite_artists(&rest_session())
    });
    assert_eq!(
        artist,
        "response carried artist \"artist-1\" without a name"
    );

    let album = error_over(r#"{"data":[{"id":"album-1"}]}"#, |library| {
        library.get_albums_by_artist(&rest_session(), "artist-9")
    });
    assert_eq!(album, "response carried album \"album-1\" without a name");

    let playlist = error_over(r#"{"data":[{"id":"playlist-1"}]}"#, |library| {
        library.get_all_playlists(&rest_session())
    });
    assert_eq!(
        playlist,
        "response carried playlist \"playlist-1\" without a name"
    );
}

// A resource with a blank id and a valid name is the id twin of the
// `nameless_*` cases: an id is how the model links rows together and how the
// seam later resolves a browse, so a blank one can name nothing and must fail
// the response rather than become a row that errors when pressed. Each of the
// three maps calls `required_id`, so each query gets its own probe.
#[test]
fn blank_artist_id_is_an_error() {
    let error = error_over(
        r#"{"data":[{"id":"   ","attributes":{"name":"Ghost"}}]}"#,
        |library| library.get_favorite_artists(&rest_session()),
    );

    assert_eq!(
        error,
        "response carried artist with a blank id (got \"   \")"
    );
}

#[test]
fn blank_album_id_is_an_error() {
    let error = error_over(
        r#"{"data":[{"id":"","attributes":{"name":"Ghost"}}]}"#,
        |library| library.get_albums_by_artist(&rest_session(), "artist-9"),
    );

    assert_eq!(error, "response carried album with a blank id (got \"\")");
}

#[test]
fn blank_song_id_is_an_error() {
    let error = error_over(
        r#"{"data":[{"id":"","attributes":{"name":"Ghost"}}]}"#,
        |library| library.get_songs_from_album(&rest_session(), "album-9"),
    );

    assert_eq!(error, "response carried song with a blank id (got \"\")");
}

// The create-playlist write is the client's one POST: it must reach
// `/me/library/playlists` with the name and the ids in saved order — the
// shape the read queries never exercise, so the body is pinned here.
#[test]
fn create_playlist_posts_the_name_and_ids_to_the_library_playlists_endpoint() {
    let stub = StubTransport::returning(r#"{"data":[{"id":"p.1"}]}"#);
    let library = library_over(&stub);

    let id = library
        .create_playlist(
            &rest_session(),
            "Road trip",
            &["song-1".to_string(), "song-2".to_string()],
        )
        .expect("a successful create reply maps to the created id");
    assert_eq!(id, "p.1");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    assert_eq!(posts[0].2, rest_session());
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body,
        serde_json::json!({
            "attributes": {"name": "Road trip"},
            "relationships": {"tracks": {"data": [
                {"id": "song-1", "type": "songs"},
                {"id": "song-2", "type": "songs"},
            ]}},
        })
    );
}

// The read queries never see a POST; only the create does. Pin the wire
// builder itself so the body's shape cannot drift away from the endpoint's
// documented contract while every other test still answers from a stub.
#[test]
fn create_playlist_body_carries_the_name_and_the_ids_in_order() {
    let body: serde_json::Value = serde_json::from_str(&create_playlist_body(
        "Road trip",
        &["song-1".to_string(), "song-2".to_string()],
    ))
    .unwrap();

    assert_eq!(
        body,
        serde_json::json!({
            "attributes": {"name": "Road trip"},
            "relationships": {"tracks": {"data": [
                {"id": "song-1", "type": "songs"},
                {"id": "song-2", "type": "songs"},
            ]}},
        })
    );
}

// Apple Music answers a developer token without the write scope with a 401,
// which the transport classifies as `Auth`. The failure is reported
// verbatim and never retried: exactly one POST reaches the transport, and
// its error surfaces unchanged.
#[test]
fn create_playlist_reports_an_auth_failure_without_retrying() {
    let stub = StubTransport::returning_results(&[Err(AppleMusicError::new_auth(
        "HTTP 401: Invalid developer token",
    ))]);
    let library = library_over(&stub);

    let error = library
        .create_playlist(&rest_session(), "Road trip", &["song-1".to_string()])
        .unwrap_err();

    assert_eq!(error.to_string(), "HTTP 401: Invalid developer token");
    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.posts().len(), 1, "the failure must not be retried");
}

// A transport failure (network down) surfaces verbatim as well: the caller
// reads only whether the write happened, so the error text is not rewritten.
#[test]
fn create_playlist_surfaces_a_transport_failure_verbatim() {
    let error = transport_error_over(|library| {
        library.create_playlist(&rest_session(), "Road trip", &["song-1".to_string()])
    });

    assert_eq!(error, "network down");
}

// The append write's body carries only the `data` entries, each the same
// `songs` resource the create sends, in the order given.
#[test]
fn add_playlist_tracks_body_carries_the_ids_in_order() {
    let body: serde_json::Value = serde_json::from_str(&add_playlist_tracks_body(&[
        "song-1".to_string(),
        "song-2".to_string(),
    ]))
    .unwrap();

    assert_eq!(
        body,
        serde_json::json!({
            "data": [
                {"id": "song-1", "type": "songs"},
                {"id": "song-2", "type": "songs"},
            ],
        })
    );
}

// The append addresses the playlist by id as one percent-encoded path segment
// and posts the one song's `songs` entry to the tracks endpoint. The reply body
// is ignored: any successful status is the whole contract.
#[test]
fn add_playlist_tracks_posts_to_the_encoded_playlist_tracks_endpoint() {
    let stub = StubTransport::returning("");
    let library = library_over(&stub);

    library
        .add_playlist_tracks(&rest_session(), "a/b c?d#e", &["song-1".to_string()])
        .expect("a successful append reply maps to Ok");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/a%2Fb%20c%3Fd%23e/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([{"id": "song-1", "type": "songs"}])
    );
    assert!(stub.calls().is_empty(), "an append is a write, not a read");
}

// A 401/403 answering a developer token without the write scope is the `Auth`
// kind and is reported verbatim without a retry: exactly one POST reaches the
// transport.
#[test]
fn add_playlist_tracks_reports_an_auth_failure_without_retrying() {
    let stub =
        StubTransport::returning_results(&[Err(AppleMusicError::new_auth("HTTP 403: Forbidden"))]);
    let library = library_over(&stub);

    let error = library
        .add_playlist_tracks(&rest_session(), "p.1", &["song-1".to_string()])
        .unwrap_err();

    assert_eq!(error.to_string(), "HTTP 403: Forbidden");
    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.posts().len(), 1, "the failure must not be retried");
}

// A transport failure surfaces verbatim too: the caller only logs it.
#[test]
fn add_playlist_tracks_surfaces_a_transport_failure_verbatim() {
    let error = transport_error_over(|library| {
        library.add_playlist_tracks(&rest_session(), "p.1", &["song-1".to_string()])
    });

    assert_eq!(error, "network down");
}

// The delete half of a replacement save addresses the created playlist by id
// as one percent-encoded path segment, so an id carrying a slash, space, or
// query/fragment character cannot change the endpoint it reaches. It sends no
// body and returns `Ok(())` without parsing the reply.
#[test]
fn delete_playlist_deletes_the_encoded_library_playlist_endpoint() {
    let stub = StubTransport::returning("");
    let library = library_over(&stub);

    library
        .delete_playlist(&rest_session(), "a/b c?d#e")
        .expect("a successful delete reply maps to Ok");

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1);
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/a%2Fb%20c%3Fd%23e"
    );
    assert_eq!(deletes[0].1, rest_session());
    assert!(stub.posts().is_empty(), "a delete never posts");
}

// A 401 on the cleanup is the `Auth` kind and is reported verbatim without a
// retry: the caller logs it and keeps the newly created copy recorded.
#[test]
fn delete_playlist_reports_an_auth_failure_without_retrying() {
    let stub = StubTransport::returning_results(&[Err(AppleMusicError::new_auth(
        "HTTP 401: Invalid developer token",
    ))]);
    let library = library_over(&stub);

    let error = library.delete_playlist(&rest_session(), "p.1").unwrap_err();

    assert_eq!(error.to_string(), "HTTP 401: Invalid developer token");
    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.deletes().len(), 1, "the failure must not be retried");
}

// A transport failure on the cleanup surfaces verbatim too, so the caller's
// log line carries the underlying cause rather than a rewritten one.
#[test]
fn delete_playlist_surfaces_a_transport_failure_verbatim() {
    let error = transport_error_over(|library| library.delete_playlist(&rest_session(), "p.1"));

    assert_eq!(error, "network down");
}

// The rename body carries the new name under `attributes.name` and nothing
// else. A name with a quote and a newline must parse back to exactly that
// value, so `serde_json` escaping keeps the document valid and cannot add
// another attribute the endpoint would apply.
#[test]
fn rename_playlist_body_carries_only_the_name_attribute() {
    let body: serde_json::Value =
        serde_json::from_str(&rename_playlist_body("Drive \"Mix\"\nTwo")).unwrap();

    assert_eq!(
        body,
        serde_json::json!({ "attributes": { "name": "Drive \"Mix\"\nTwo" } })
    );
}

// The rename addresses the library playlist by id as one percent-encoded path
// segment, so an id carrying a slash, space, or query/fragment character
// cannot change the endpoint it reaches. It is one PATCH carrying the new
// name, and an empty reply maps to `Ok(())` without being parsed.
#[test]
fn rename_playlist_patches_the_encoded_library_playlist_endpoint() {
    let stub = StubTransport::returning("");
    let library = library_over(&stub);

    library
        .rename_playlist(&rest_session(), "a/b c?d#e", "Drive \"Mix\"\nTwo")
        .expect("a successful rename reply maps to Ok");

    let patches = stub.patches();
    assert_eq!(patches.len(), 1);
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/a%2Fb%20c%3Fd%23e"
    );
    assert_eq!(patches[0].2, rest_session());
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(
        body,
        serde_json::json!({ "attributes": { "name": "Drive \"Mix\"\nTwo" } })
    );
    assert!(stub.posts().is_empty(), "a rename never posts");
    assert!(stub.deletes().is_empty(), "a rename never deletes");
}

// A 401 on the rename is the `Auth` kind and is reported verbatim without a
// retry: the caller reports it and keeps the local rename.
#[test]
fn rename_playlist_reports_an_auth_failure_without_retrying() {
    let stub = StubTransport::returning_results(&[Err(AppleMusicError::new_auth(
        "HTTP 401: Invalid developer token",
    ))]);
    let library = library_over(&stub);

    let error = library
        .rename_playlist(&rest_session(), "p.1", "New name")
        .unwrap_err();

    assert_eq!(error.to_string(), "HTTP 401: Invalid developer token");
    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.patches().len(), 1, "the failure must not be retried");
}

// A transport failure on the rename surfaces verbatim too, so the caller's
// report carries the underlying cause rather than a rewritten one.
#[test]
fn rename_playlist_surfaces_a_transport_failure_verbatim() {
    let error =
        transport_error_over(|library| library.rename_playlist(&rest_session(), "p.1", "New name"));

    assert_eq!(error, "network down");
}

// The create reply's documented shape names the playlist the write created;
// the parser hands that id to the caller so the save can remember it.
#[test]
fn parse_created_playlist_id_reads_the_created_playlists_id() {
    let id = parse_created_playlist_id(r#"{"data":[{"id":"p.1"}]}"#)
        .expect("the documented reply carries an id");

    assert_eq!(id, "p.1");
}

// A reply that parses but names no usable playlist — an empty `data` array or
// a blank id — is refused with the same distinct message rather than an empty
// id the save would remember as if it were real.
#[test]
fn parse_created_playlist_id_refuses_replies_without_a_playlist_id() {
    for body in [r#"{"data":[]}"#, r#"{"data":[{"id":""}]}"#] {
        let error = parse_created_playlist_id(body).unwrap_err();

        assert_eq!(
            error.to_string(),
            "created playlist reply carried no playlist id",
            "body {body:?}"
        );
    }
}

// Bytes that are not JSON at all, and valid JSON that is not the create
// envelope, are reported as parse failures — never a panic — under their own
// wording so the two shapes stay distinguishable.
#[test]
fn parse_created_playlist_id_reports_a_parse_failure() {
    let not_json = parse_created_playlist_id("not json")
        .unwrap_err()
        .to_string();
    assert!(not_json.contains("not valid JSON"), "got {not_json:?}");

    let wrong_shape = parse_created_playlist_id(r#"{"nope":1}"#)
        .unwrap_err()
        .to_string();
    assert!(
        wrong_shape.contains("created playlist envelope"),
        "got {wrong_shape:?}"
    );
}
