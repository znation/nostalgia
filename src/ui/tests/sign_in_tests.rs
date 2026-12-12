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

// A failed flow stores no fresh session, so the account the press cleared the
// remote ids for is still the stored one. The press must therefore put those
// ids back instead of leaving every local saved list without its Apple Music
// copy, which the next save would turn into a duplicate playlist. The restored
// map must also reach the saved snapshot again: the press's own persist wrote
// the empty map while the flow was pending.
#[test]
fn a_failed_re_sign_in_restores_the_remote_playlist_ids_it_cleared() {
    let (mut player, _state) = signed_in_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "playlist-1".to_string());
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Morning Drive")),
        Some(&"playlist-1".to_string()),
        "the baseline save must carry the recorded remote id"
    );

    let _task = update(&mut player, Message::SignInAgain);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the press must clear the previous account's remote ids while the flow runs"
    );

    let _ = update(
        &mut player,
        Message::SignInAgainFinished(Err(AppleMusicError::new("flow failed"))),
    );

    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Morning Drive")
            .map(String::as_str),
        Some("playlist-1"),
        "a failed flow must restore the remote ids the press cleared"
    );
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Morning Drive"))
            .map(String::as_str),
        Some("playlist-1"),
        "the failed flow's reply must persist the restored remote id"
    );
}

// A saved list can be deleted while the browser flow is waiting. The press
// moved the live remote-id map into the pre-flow snapshot, so deleting the
// list must forget its id there too: otherwise the pending save keeps the
// stale line on disk and a failed flow restores a mapping for a list that no
// longer exists, which a later list of the same name would inherit.
#[test]
fn deleting_a_saved_list_during_a_failed_re_sign_in_forgets_its_remote_id() {
    let (mut player, _state) = signed_in_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![
        saved_playlist("Morning Drive", &["song-1"]),
        saved_playlist("Evening Drive", &["song-2"]),
    ];
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "playlist-1".to_string()),
        ("Evening Drive".to_string(), "playlist-2".to_string()),
    ]);
    let _ = update(&mut player, Message::Ignored);
    let _ = update(&mut player, Message::SignInAgain);

    player.save_list_open = true;
    player.save_list_name = "Morning Drive".to_string();
    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Morning Drive")),
        None,
        "the pending save must not keep a remote id for the deleted list"
    );

    let _ = update(
        &mut player,
        Message::SignInAgainFinished(Err(AppleMusicError::new("flow failed"))),
    );

    assert!(
        !player.saved_playlist_remotes.contains_key("Morning Drive"),
        "a failed flow must not restore the deleted list's remote id"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Evening Drive")
            .map(String::as_str),
        Some("playlist-2")
    );
    let saved = store
        .snapshots()
        .last()
        .cloned()
        .expect("the failed reply must persist the merged map");
    assert!(
        saved
            .saved_playlist_remotes()
            .get("Morning Drive")
            .is_none(),
        "the degraded save must not keep the deleted list's remote id"
    );
    assert_eq!(
        saved
            .saved_playlist_remotes()
            .get("Evening Drive")
            .map(String::as_str),
        Some("playlist-2")
    );
}

// Renaming a saved list while the browser flow is waiting must move its remote
// id in the pre-flow snapshot too. Otherwise a failed flow restores the id
// under the old name, leaving the renamed list unmirrored and a stale mapping
// that a later list of the old name could inherit.
#[test]
fn renaming_a_saved_list_during_a_failed_re_sign_in_moves_its_remote_id() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "playlist-1".to_string())]);
    let _ = update(&mut player, Message::Ignored);
    let _ = update(&mut player, Message::SignInAgain);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Commute")),
        Some(&"playlist-1".to_string()),
        "the pending save must name the renamed list, not its old name"
    );

    let _ = update(
        &mut player,
        Message::SignInAgainFinished(Err(AppleMusicError::new("flow failed"))),
    );

    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Commute")
            .map(String::as_str),
        Some("playlist-1"),
        "a failed flow must restore the id under the list's current name"
    );
    assert!(
        !player.saved_playlist_remotes.contains_key("Morning Drive"),
        "a failed flow must not restore the id under the list's old name"
    );
}

// A save whose create reply lands during a failed re-sign-in records a fresh
// remote copy for its list after the press cleared the map. The failure
// restore must not overwrite that newer copy with the snapshot's older id for
// the same list, while still restoring an id the flow's saves did not touch;
// otherwise the restored stale id would name a playlist the save's copy no
// longer replaces and the next save would create a duplicate.
#[test]
fn a_remote_id_saved_during_a_failed_re_sign_in_survives_the_restore() {
    let (mut player, _state) = signed_in_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "playlist-1".to_string());
    player
        .saved_playlist_remotes
        .insert("Evening".to_string(), "playlist-2".to_string());
    let _ = update(&mut player, Message::Ignored);

    let _ = update(&mut player, Message::SignInAgain);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the press must clear the previous account's remote ids while the flow runs"
    );
    // The map entry a save's `record_remote_copy` writes when its create reply
    // lands mid-flow: a new copy for one list, and a list the old account never
    // had.
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "playlist-9".to_string());
    player
        .saved_playlist_remotes
        .insert("Night".to_string(), "playlist-3".to_string());

    let _ = update(
        &mut player,
        Message::SignInAgainFinished(Err(AppleMusicError::new("flow failed"))),
    );

    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Morning Drive")
            .map(String::as_str),
        Some("playlist-9"),
        "the copy a save created during the flow must win over the snapshot's older id"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Evening")
            .map(String::as_str),
        Some("playlist-2"),
        "a list the flow's saves did not touch must get its snapshot id back"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Night")
            .map(String::as_str),
        Some("playlist-3"),
        "a list created during the flow must keep its remote id"
    );
    let saved = store
        .snapshots()
        .last()
        .cloned()
        .expect("the failed reply must persist the merged map");
    assert_eq!(
        saved
            .saved_playlist_remotes()
            .get("Morning Drive")
            .map(String::as_str),
        Some("playlist-9")
    );
    assert_eq!(
        saved
            .saved_playlist_remotes()
            .get("Evening")
            .map(String::as_str),
        Some("playlist-2")
    );
    assert_eq!(
        saved
            .saved_playlist_remotes()
            .get("Night")
            .map(String::as_str),
        Some("playlist-3")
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

// A successful re-authentication stores a fresh session, so the press-time
// snapshot of the previous account's remote ids is stale: the success must
// drop it rather than restore it. A save reply that landed during the flow
// ran under the previous session, so the id it recorded names that account's
// playlist too; the success must drop that as well, and its save point must
// persist the map without it, so a later append, rename, or delete under the
// new account cannot reach the old playlist.
#[test]
fn a_successful_re_sign_in_drops_the_snapshot_and_the_flows_recorded_id() {
    let (mut player, _state) = signed_in_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "playlist-1".to_string());
    let _ = update(&mut player, Message::Ignored);

    let _ = update(&mut player, Message::SignInAgain);
    assert!(player.saved_playlist_remotes.is_empty());
    // The map entry a save's `record_remote_copy` writes when its create reply
    // lands mid-flow, still under the previous session.
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "playlist-9".to_string());

    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));

    assert!(
        player.saved_playlist_remotes_before_sign_in.is_none(),
        "a successful reply must drop the previous account's snapshot"
    );
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the success must drop the id a during-flow save recorded under the previous account"
    );
    let saved = store.snapshots();
    let last = saved.last().expect("the success must persist a save point");
    assert!(
        last.saved_playlist_remotes().is_empty(),
        "the success's save point must persist no previous-account remote id"
    );
}

// The press clears the remote ids for the length of the browser flow and the
// failure reply restores them in memory — but only if the process outlives the
// flow. The press's own save point (and any save while the flow is pending)
// must therefore keep the file's ids instead of writing the cleared map, so a
// player killed or closed during the flow cannot cost every saved list its
// recorded Apple Music copy. A copy a save records mid-flow still reaches the
// file, because that is exactly what the failure restore produces; the
// success path drops the snapshot and writes the fresh session's map, which
// the test above pins.
#[test]
fn a_sign_in_flow_killed_before_its_reply_keeps_the_saved_remote_ids() {
    let (mut player, _state) = signed_in_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "playlist-1".to_string());
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Morning Drive"))
            .map(String::as_str),
        Some("playlist-1"),
        "the baseline save must carry the recorded remote id"
    );

    let _ = update(&mut player, Message::SignInAgain);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the press must clear the previous account's remote ids while the flow runs"
    );
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Morning Drive"))
            .map(String::as_str),
        Some("playlist-1"),
        "the press's own save point must keep the id a kill before the reply would otherwise lose"
    );

    // An unrelated change while the flow waits takes the save path for real;
    // it must still carry the press-time id rather than the cleared map.
    let _ = update(&mut player, Message::ToggleTimeDisplay);
    assert_eq!(
        store
            .snapshots()
            .last()
            .and_then(|saved| saved.saved_playlist_remotes().get("Morning Drive"))
            .map(String::as_str),
        Some("playlist-1"),
        "a save during the flow must not drop the press-time remote id"
    );

    // A create reply that lands mid-flow records a fresher copy: it belongs
    // to the stored map and must reach the file as well, unlike the snapshot's
    // entry for a list it does not name.
    player
        .saved_playlist_remotes
        .insert("Night".to_string(), "playlist-2".to_string());
    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let saved = store
        .snapshots()
        .last()
        .cloned()
        .expect("the flow's save point must write a snapshot");
    assert_eq!(
        saved
            .saved_playlist_remotes()
            .get("Morning Drive")
            .map(String::as_str),
        Some("playlist-1")
    );
    assert_eq!(
        saved
            .saved_playlist_remotes()
            .get("Night")
            .map(String::as_str),
        Some("playlist-2")
    );
}

// A re-sign-in can end in a different Apple Music account than the rows on
// screen came from. A child level (an artist's Albums, an album's Songs) or a
// search result list renders the shared child buffers directly, and the
// success path only refetches the root flat lists, so without a reset the
// previous account's rows stay on screen and pressable. The success must drop
// both shared buffers and return to Artists; the artists fetch it already
// issues then replaces that list with the new session's rows.
#[test]
fn a_finished_re_sign_in_drops_a_showing_child_level_and_returns_to_artists() {
    // Songs: A's album songs are in the shared buffer.
    let (mut player, _state) = signed_in_player();
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Album;
    player.songs.items = vec![sample_song()];
    let epoch = player.songs.epoch;
    assert_eq!(player.songs.select_row(epoch, 0), Some(false));
    let _ = update(&mut player, Message::SignInAgain);
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));
    assert_eq!(player.current_view, CurrentView::Artists);
    assert!(player.songs.items.is_empty());
    assert_eq!(player.songs.selected(), None);
    assert!(player.artists.loading, "the artists refetch must still run");

    // Search: its result rows also live in the shared songs buffer.
    let (mut player, _state) = signed_in_player();
    player.current_view = CurrentView::Songs;
    player.search_active = true;
    player.songs.items = vec![sample_song()];
    let epoch = player.songs.epoch;
    assert_eq!(player.songs.select_row(epoch, 0), Some(false));
    let _ = update(&mut player, Message::SignInAgain);
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));
    assert_eq!(player.current_view, CurrentView::Artists);
    assert!(!player.search_active);
    assert!(player.songs.items.is_empty());
    assert_eq!(player.songs.selected(), None);

    // Albums: the per-artist album rows are in the shared albums buffer.
    let (mut player, _state) = signed_in_player();
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    assert_eq!(player.albums.select_row(epoch, 0), Some(false));
    let _ = update(&mut player, Message::SignInAgain);
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));
    assert_eq!(player.current_view, CurrentView::Artists);
    assert!(player.albums.items.is_empty());
    assert_eq!(player.albums.selected(), None);
}

// The known-track index names the current track on the Now Playing bar and in
// the window title. That entry came from the account whose library the track
// was resolved in, so a successful re-sign-in as another account must drop it;
// `session_ready` then re-resolves the id under the fresh session. Without
// the drop, B sees A's title, artist, album, and other cached metadata until a
// new track is played.
#[test]
fn a_finished_re_sign_in_drops_the_previous_accounts_known_track() {
    let (mut player, state) = signed_in_player();
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().is_playing = true;
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack::from_song(&sample_song(), "1. ".to_string()),
    );
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia",
        "the fixture must start with A's track named before the sign-in"
    );

    let _ = update(&mut player, Message::SignInAgain);
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));

    assert!(
        player.known_tracks.is_empty(),
        "a successful re-sign-in must drop the previous account's known track"
    );
    assert_eq!(
        player.window_title(),
        "nostalgia",
        "the window must not keep naming the previous account's track"
    );
}

// A resolution issued under account A can land after a re-sign-in stored B.
// Its song is A's library row, so applying it would put A's title back on the
// bar after the success arm cleared the index. The reply is stamped with the
// session generation it was issued under, so a session change maps it to
// `Ignored` before it can reach `current_track_resolved`.
#[test]
fn a_current_track_resolve_from_before_a_re_sign_in_is_dropped() {
    let (mut player, state) = signed_in_player();
    state.blocking_lock().current_track = Some("song-1".to_string());
    let resolve = handlers::playback::resolve::resolve_current_track(&mut player);

    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");

    let reply = futures::executor::block_on(task_output(
        resolve,
        "current-track resolve across a session replacement",
    ));
    assert!(
        matches!(reply, Message::Ignored),
        "a resolve issued under the previous session must be dropped, got {reply:?}"
    );
    let _ = update(&mut player, reply);
    assert!(
        player.known_tracks.is_empty(),
        "the stale reply must not name A's track under B's session"
    );
}
