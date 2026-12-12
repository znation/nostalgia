//! How the client reports a transport failure, a malformed or
//! wrong-envelope body, and a nameless or blank-id resource.

use super::*;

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
