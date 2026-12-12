//! Signed-in playlist-write tests for the service: create, delete, append
//! tracks, and rename each go through the REST library on a worker thread,
//! and each call fails with the `Auth` kind when no session is stored.

use super::*;

// The service's one write routes through the REST client's POST on a worker
// thread; a signed-in create surfaces the transport's answer, so the URL
// pins the library-playlists endpoint through the stub's POST recording.
#[tokio::test]
async fn create_playlist_posts_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(r#"{"data":[{"id":"p.1"}]}"#);
    let service = signed_in_service(&stub);

    let id = service
        .create_playlist("Road trip", &["song-1".to_string()])
        .await
        .expect("a successful create reply maps to the created id");
    assert_eq!(id, "p.1");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
}

// A signed-out service has no library to write to; the UI skips the call,
// and a direct call still fails with the `Auth` kind rather than silently
// succeeding — no request is issued.
#[tokio::test]
async fn create_playlist_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service
        .create_playlist("Road trip", &["song-1".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.posts().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}

// The service's cleanup write routes through the REST client's DELETE on a
// worker thread; a signed-in delete surfaces `Ok` and the URL pins the
// library-playlists endpoint through the stub's DELETE recording.
#[tokio::test]
async fn delete_playlist_deletes_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning("");
    let service = signed_in_service(&stub);

    service
        .delete_playlist("p.1")
        .await
        .expect("a successful delete maps to Ok");

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1);
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
}

// A signed-out service has no library to write to; a direct cleanup call fails
// with the `Auth` kind rather than silently succeeding — no request is issued.
#[tokio::test]
async fn delete_playlist_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service.delete_playlist("p.1").await.unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.deletes().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}

// The service's append write routes through the REST client's POST on a worker
// thread; the URL pins the playlist-tracks endpoint through the stub's POST
// recording.
#[tokio::test]
async fn add_playlist_tracks_posts_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning("");
    let service = signed_in_service(&stub);

    service
        .add_playlist_tracks("p.1", &["song-1".to_string()])
        .await
        .expect("a successful append maps to Ok");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([{"id": "song-1", "type": "songs"}])
    );
}

// A signed-out service has no library to write to; a direct append fails with
// the `Auth` kind rather than silently succeeding — no request is issued.
#[tokio::test]
async fn add_playlist_tracks_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service
        .add_playlist_tracks("p.1", &["song-1".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.posts().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}

// The service's rename write routes through the REST client's PATCH on a
// worker thread; a signed-in rename surfaces `Ok` and the URL plus the body
// pin the endpoint and the new name through the stub's PATCH recording.
#[tokio::test]
async fn rename_playlist_patches_through_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning("");
    let service = signed_in_service(&stub);

    service
        .rename_playlist("p.1", "New name")
        .await
        .expect("a successful rename maps to Ok");

    let patches = stub.patches();
    assert_eq!(patches.len(), 1);
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(
        body,
        serde_json::json!({ "attributes": { "name": "New name" } })
    );
}

// A signed-out service has no library to rename in; a direct call fails with
// the `Auth` kind rather than silently succeeding — no request is issued.
#[tokio::test]
async fn rename_playlist_without_a_session_is_an_auth_error_and_issues_no_request() {
    let stub = StubTransport::returning("");
    let state = Arc::new(tokio::sync::Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state, Box::new(stub.clone()));

    let error = service
        .rename_playlist("p.1", "New name")
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
    assert_eq!(stub.patches().len(), 0);
    assert_eq!(stub.calls().len(), 0);
}
