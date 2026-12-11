use super::*;

use crate::music_error::AppleMusicError;
use crate::test_support::EMPTY_DATA_BODY;
use crate::ui::loading::AUTH_RECOVERY_HINT;

/// The failed top-level artists fetch whose report names the stale sign-in —
/// the shape `fetch_failure_report` builds for an auth-kind error, the only
/// report the browse panel answers with its `Sign in again` button.
fn auth_failed_report() -> String {
    format!(
        "music-library fetch failed (loading favorite artists): HTTP 401 Unauthorized\
         {AUTH_RECOVERY_HINT}"
    )
}

/// A player whose service holds a session, so the press paths see the
/// developer token a real mid-run auth failure would have.
fn signed_in_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (player, state) = test_player();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    (player, state)
}

// The press arm arms the re-authentication: the pending flag goes up and the
// task that runs the blocking sign-in flow is scheduled. A second press while
// one is in flight schedules nothing — the browser flow must not run twice
// concurrently — and leaves the first one pending. Neither task is driven:
// with a session stored the real flow would open a browser.
#[test]
fn pressing_sign_in_again_marks_pending_and_a_second_press_is_a_no_op() {
    let (mut player, _state) = signed_in_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoadFailed(auth_failed_report()),
    );

    let task = update(&mut player, Message::SignInAgain);
    assert!(
        player.sign_in_pending,
        "the press must mark the flow pending"
    );
    assert_eq!(task.units(), 1, "the press must schedule the sign-in task");

    let second = update(&mut player, Message::SignInAgain);
    assert!(
        player.sign_in_pending,
        "a second press while pending must not clear the flag"
    );
    assert_eq!(
        second.units(),
        0,
        "a second press while pending must schedule nothing"
    );
}

// Without a stored session there is no developer token to repeat the flow
// with, so the service answers `Err` without touching the network or a
// browser. The task is safe to drive here, and the reply — whatever the
// outcome — must clear the pending flag, so a failed flow never leaves the
// button dead.
#[tokio::test]
async fn pressing_sign_in_again_without_a_stored_session_clears_pending_with_a_failed_reply() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoadFailed(auth_failed_report()),
    );

    let task = update(&mut player, Message::SignInAgain);
    assert!(player.sign_in_pending);

    let reply = task_output(task, "sign-in again without a session").await;
    assert!(
        matches!(reply, Message::SignInAgainFinished(Err(_))),
        "the reply must name the failure: {reply:?}"
    );
    let _ = update(&mut player, reply);
    assert!(!player.sign_in_pending);
}

// A failed flow was already reported by the service; the arm's job is only to
// clear the pending flag and leave the failed fetch's report exactly as it
// was — no refetch, so the button stays where the report is.
#[tokio::test]
async fn a_failed_sign_in_reply_clears_pending_without_refetching() {
    let (mut player, _state) = signed_in_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoadFailed(auth_failed_report()),
    );
    let _task = update(&mut player, Message::SignInAgain);

    let _refetch = update(
        &mut player,
        Message::SignInAgainFinished(Err(AppleMusicError::new("flow failed"))),
    );

    assert!(!player.sign_in_pending);
    assert!(
        player.artists.error.as_deref() == Some(auth_failed_report().as_str()),
        "a failed flow must leave the failed fetch's report showing"
    );
    assert!(
        !player.artists.loading,
        "a failed flow must not refetch the showing level"
    );
}

// A successful re-authentication replaces the failed report with a live
// refetch: the arm clears the pending flag, re-issues the artists fetch (the
// same arms a startup sign-in runs), and the fetch that lands fills the list.
// The stub transport serves a signed-in library, so the rows that render can
// only have come from the fresh session's fetch. The update calls stay on a
// plain thread — the session-ready arms read the shared state under a
// blocking lock — and only the fetch task is awaited.
#[test]
fn a_finished_sign_in_again_refetches_the_showing_level_and_renders_its_rows() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(
        state.clone(),
        Box::new(StubTransport::returning_bodies(&[
            r#"{"data":[{"id":"artist-1","attributes":{"name":"The Sample Band"}}]}"#,
            EMPTY_DATA_BODY,
        ])),
    );
    let mut player = WinampPlayer::new(state, service);
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();

    let _ = update(
        &mut player,
        Message::ArtistsLoadFailed(auth_failed_report()),
    );
    let _task = update(&mut player, Message::SignInAgain);
    assert!(player.sign_in_pending);

    let refetch = update(&mut player, Message::SignInAgainFinished(Ok(())));
    assert!(!player.sign_in_pending);
    assert!(
        player.artists.loading,
        "the success must re-issue the artists fetch"
    );
    assert!(
        player.artists.error.is_none(),
        "the success must drop the failed fetch's report"
    );

    let message =
        futures::executor::block_on(task_output(refetch, "artists refetch after sign-in"));
    // The fetch arrives generation-stamped (see `Message::BrowseReply`) and
    // `update` unwraps it the way the runtime would deliver it.
    let Message::BrowseReply { reply, .. } = &message else {
        panic!("the refetch must answer with the artists rows: {message:?}")
    };
    assert!(
        matches!(reply.as_ref(), Message::ArtistsLoaded(_)),
        "the refetch must answer with the artists rows: {message:?}"
    );
    let _ = update(&mut player, message);
    assert_ids(
        player.artists.items.as_slice(),
        |artist: &Artist| artist.id.as_str(),
        &["artist-1"],
    );
}
