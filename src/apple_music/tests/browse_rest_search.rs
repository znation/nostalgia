//! Pins the signed-in service's library and catalog search: the REST endpoint
//! each query uses, the trimmed term it carries, the empty-result and failure
//! behavior that never falls back to the sample library, and the catalog's
//! sign-in and storefront-claim guards.

use super::*;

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
