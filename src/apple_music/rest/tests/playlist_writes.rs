//! REST playlist-write request tests: the name and ids the client puts on the wire.

use super::*;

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
