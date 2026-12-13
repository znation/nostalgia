//! Pins what the sample-library fallback answers for a library search — title,
//! artist, album title, genre, composer, and release-year matches, with every
//! word matching a field — and the blank-query guard on both searches.

use super::*;

// The library search is the UI search box's backend: it answers with the
// sample songs whose title or artist contains the query, case-insensitively,
// so a user can find a track by either field without matching the exact case.
// The album-title match and the genre/composer match have their own tests.
#[tokio::test]
async fn search_songs_matches_the_sample_library_by_title_or_artist() {
    let service = test_service();

    // A title-only match, case-insensitively, with surrounding whitespace
    // trimmed off the query.
    let by_title = service.search_songs("  OPENING  ").await.unwrap();
    assert_ids(&by_title, |song| song.id.as_str(), &["song-1"]);

    // An artist-only match: "song-5" is the only Echo Chamber track.
    let by_artist = service.search_songs("echo").await.unwrap();
    assert_ids(&by_artist, |song| song.id.as_str(), &["song-5"]);

    // A match spanning two albums of one artist comes back in library order,
    // not the `songs_by_album` map's unspecified iteration order.
    let band = service.search_songs("sample band").await.unwrap();
    assert_ids(
        &band,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4"],
    );

    // A query matching nothing is an empty list, not an error.
    let none = service.search_songs("no such track").await.unwrap();
    assert!(none.is_empty());
}

// The search also finds a song by the title of the album it belongs to, so
// typing an album name the browse lists show returns that album's songs.
#[tokio::test]
async fn search_songs_matches_the_sample_library_by_album_title() {
    let service = test_service();

    // "song-4" is the only track on "Second Record"; the case and surrounding
    // whitespace are folded and trimmed like the other matches.
    let by_album = service.search_songs("  SECOND RECORD  ").await.unwrap();
    assert_ids(&by_album, |song| song.id.as_str(), &["song-4"]);

    // Every song on "First Record" comes back in library order.
    let first = service.search_songs("first record").await.unwrap();
    assert_ids(
        &first,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
}

// The search also finds a song by its genre or composer, so typing a name the
// Genres and Composers lists show returns that entry's songs offline.
#[tokio::test]
async fn search_songs_matches_the_sample_library_by_genre_or_composer() {
    let service = test_service();

    let rock = service.search_songs("  ROCK  ").await.unwrap();
    assert_ids(
        &rock,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );

    let electronic = service.search_songs("electronic").await.unwrap();
    assert_ids(&electronic, |song| song.id.as_str(), &["song-5"]);

    // Both words are in the composer "Sam Ample" and also in song-4's artist "Sample Band".
    let composer = service.search_songs("sam ample").await.unwrap();
    assert_ids(
        &composer,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4"],
    );

    let alternative = service.search_songs("alternative").await.unwrap();
    assert_ids(&alternative, |song| song.id.as_str(), &["song-4"]);
}

// The search also finds a song by its release year, written as a plain number.
#[tokio::test]
async fn search_songs_matches_the_sample_library_by_release_year() {
    let service = test_service();

    let first = service.search_songs("  2001  ").await.unwrap();
    assert_ids(
        &first,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );

    let b_side = service.search_songs("2003").await.unwrap();
    assert_ids(&b_side, |song| song.id.as_str(), &["song-4"]);

    let last = service.search_songs("2005").await.unwrap();
    assert_ids(&last, |song| song.id.as_str(), &["song-5"]);

    let decade = service.search_songs("200").await.unwrap();
    assert_ids(
        &decade,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4", "song-5"],
    );

    assert!(service.search_songs("1999").await.unwrap().is_empty());
}

// Each whitespace-separated word must match some field, and different words may match different
// fields.
#[tokio::test]
async fn search_songs_matches_every_word_across_fields() {
    let service = test_service();

    for (query, ids) in [
        ("sample 2003", &["song-4"][..]),
        ("  ROCK   ending ", &["song-3"]),
        ("debut echo", &["song-5"]),
        ("echo 2001", &[]),
        ("opening zzz", &[]),
    ] {
        let found = service.search_songs(query).await.unwrap();
        assert_ids(&found, |song| song.id.as_str(), ids);
    }
}

// A blank search has nothing to match; returning the whole library (or an
// empty list) would report the caller's empty input as an ordinary result.
// The error names the offending query, whitespace included.
#[tokio::test]
async fn search_songs_rejects_a_blank_query() {
    let service = test_service();

    for query in ["", "   "] {
        let error = service.search_songs(query).await.unwrap_err();
        let message = error.to_string();
        assert!(
            message.contains("search query must not be blank"),
            "unexpected message: {message}"
        );
        assert!(
            message.contains(&format!("{query:?}")),
            "the error must name the query: {message}"
        );
    }
}

// The catalog search rejects a blank query exactly as the library search
// does, so an empty box never reads as "everything matches" there either.
// The guard fires before the sign-in requirement, so a signed-out service is
// enough to drive it.
#[tokio::test]
async fn search_catalog_songs_rejects_a_blank_query() {
    let service = test_service();

    for query in ["", "   "] {
        let error = service.search_catalog_songs(query).await.unwrap_err();
        let message = error.to_string();
        assert!(
            message.contains("search query must not be blank"),
            "unexpected message: {message}"
        );
        assert!(
            message.contains(&format!("{query:?}")),
            "the error must name the query: {message}"
        );
    }
}
