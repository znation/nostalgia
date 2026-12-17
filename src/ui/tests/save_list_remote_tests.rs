//! The save's Apple Music half: the create POST and the playlist id it
//! records, boot adoption of saved remote ids, the auth and throttle notes,
//! the stale-reply guard, the failure report, and the remote save-list
//! command.

use super::*;

// Signed out there is no library to write to: the save closes the panel as
// it always has, commits the local list, and issues no POST.
#[test]
fn a_signed_out_save_closes_the_panel_and_issues_no_post() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning(crate::test_support::EMPTY_DATA_BODY);
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let _ = update(&mut player, Message::SaveListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(stub.posts().len(), 0);
}

// Signed in, the save keeps the panel open with the in-flight note, commits
// the local list, and one POST carries the name and the ids to the
// library-playlists endpoint; the settled message puts the success note on
// the panel's line.
#[test]
fn a_signed_in_save_posts_once_and_reports_the_created_playlist() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);

    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let Message::SaveListSynced { name, result, .. } = &synced else {
        panic!("the sync task must map onto SaveListSynced, got {synced:?}");
    };
    assert_eq!(name, "Mix");
    result.as_ref().expect("the fake transport answers success");
    let cleanup = update(&mut player, synced);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "a first save has no old remote copy to remove"
    );

    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
    assert!(player.save_list_open);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "the success reply's playlist id is remembered against the saved list"
    );
    assert!(
        stub.deletes().is_empty(),
        "a first save has no old copy to remove"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-1");
}

// The remote save's signed-in half is the panel save's: one create POST
// carrying the trimmed name and showing ids, the created playlist id recorded
// against the saved list, and the panel never opened by the remote command.
#[test]
fn a_signed_in_save_list_as_posts_once_and_records_the_created_playlist() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let task = update(
        &mut player,
        Message::SaveListAsRemote("  Morning Drive ".to_string()),
    );

    assert!(!player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list as sync"));
    let Message::SaveListSynced { name, result, .. } = &synced else {
        panic!("the sync task must map onto SaveListSynced, got {synced:?}");
    };
    assert_eq!(name, "Morning Drive");
    result.as_ref().expect("the fake transport answers success");
    let cleanup = update(&mut player, synced);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "a first save has no old remote copy to remove"
    );

    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
    assert!(!player.save_list_open);
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Morning Drive")
            .map(String::as_str),
        Some("p.1")
    );
    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Morning Drive");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-1");
}

// Adopting a saved snapshot at boot restores the remote-id map beside the
// saved lists when the launch reseeded the session from the same saved token,
// so the next save rewrites the lines a past run stored.
#[test]
fn adopting_saved_settings_restores_the_remote_ids() {
    let (mut player, _state) = player_showing_songs();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let mut saved = crate::settings::Settings::default();
    saved.set_music_kit_user_token(Some("ey1.user.ey".to_string()));
    saved.set_saved_playlists(vec![saved_playlist("Mix", &["song-1"])]);
    saved.set_saved_playlist_remotes(std::collections::BTreeMap::from([(
        "Mix".to_string(),
        "p.1".to_string(),
    )]));

    player.adopt_saved_settings(saved);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1")
    );
}

// A browser sign-in can replace the session before the boot snapshot is
// adopted, and a launch with no session has no account at all. Neither proves
// the saved remote ids name the current account, so adoption drops them while
// keeping the saved lists themselves.
#[test]
fn adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own() {
    let (mut player, _state) = player_showing_songs();
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();
    let mut saved = crate::settings::Settings::default();
    saved.set_music_kit_user_token(Some("ey1.user.ey".to_string()));
    saved.set_saved_playlists(vec![saved_playlist("Mix", &["song-1"])]);
    saved.set_saved_playlist_remotes(std::collections::BTreeMap::from([(
        "Mix".to_string(),
        "p.1".to_string(),
    )]));

    player.adopt_saved_settings(saved);

    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the previous account's remote id must not survive a session it does not name"
    );
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Mix");
}

// A 401 (a developer token without the write scope) is reported on the
// panel's note line and never retried — exactly one POST — while the local
// save stands and the panel stays open.
#[test]
fn a_401_save_reports_the_auth_failure_and_keeps_the_local_save() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning_results(&[Err(
            crate::apple_music::AppleMusicError::new_auth(
                "HTTP 401 Unauthorized: Invalid developer token",
            ),
        )]));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(player.save_list_note, Some(views::SAVE_LIST_SYNC_AUTH_NOTE));
    assert!(player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(stub.posts().len(), 1, "the failure must not be retried");
}

// A 429 (Apple Music rate-limited the create request) is reported on the
// panel's note line with the recovery the panel offers — saving again — while
// the local save stands and the panel stays open. The wording is spelled out
// as a literal so the user-visible sentence cannot drift silently; unlike the
// auth note, it must not read as a hard rejection with nothing to do.
#[test]
fn a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning_results(&[Err(
            crate::apple_music::AppleMusicError::new_throttled(
                "HTTP 429 Too Many Requests (retry after 5 s)",
            ),
        )]));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(
        player.save_list_note,
        Some("Apple Music save failed — rate-limited, try again"),
        "a throttle is transient, so the note names saving again"
    );
    assert!(player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(stub.posts().len(), 1, "the failure must not be retried");
}

// A reply for an earlier save is stale once a newer save has been issued:
// it must not settle the newer save's note, or the panel would report the
// wrong list's outcome.
#[test]
fn a_superseded_sync_reply_is_dropped() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let first_task = update(&mut player, Message::SaveListSubmitted);
    let first = futures::executor::block_on(task_output(first_task, "first save list sync"));

    let _ = update(&mut player, Message::SaveListNameChanged("Other".into()));
    let second_task = update(&mut player, Message::SaveListSubmitted);
    let _ = update(&mut player, first);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE),
        "the first reply must not settle the second save"
    );

    let second = futures::executor::block_on(task_output(second_task, "second save list sync"));
    let _ = update(&mut player, second);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
}

// A reply that lands after the panel was closed and reopened belongs to the
// panel state that was replaced, so it must not put its note on the fresh
// panel.
#[test]
fn a_sync_reply_after_reopening_the_panel_is_dropped() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let reply = futures::executor::block_on(task_output(task, "save list sync"));

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::ToggleSaveList);
    assert_eq!(player.save_list_note, None);

    let _ = update(&mut player, reply);
    assert_eq!(
        player.save_list_note, None,
        "the stale reply must not note a reopened panel"
    );
}

// The stderr report a failed Apple Music save logs: it names the list the
// create request was about and carries the verbatim error, the write twin
// of the fetch and transport failure reports.
#[test]
fn the_sync_failure_report_names_the_playlist_and_carries_the_error() {
    let report = handlers::save_list::sync_failure_report(
        "Mix",
        &crate::apple_music::AppleMusicError::new_auth(
            "HTTP 401 Unauthorized: Invalid developer token",
        ),
    );

    assert_eq!(
        report,
        "saving playlist \"Mix\" to Apple Music failed: HTTP 401 Unauthorized: Invalid developer token"
    );
}

// The remote `save-list` command is Ctrl+S's route: over a loaded songs list
// it opens the empty naming panel, a second invocation closes it, and with no
// saveable Songs list showing it does nothing.
#[test]
fn remote_save_list_toggles_like_ctrl_s() {
    use crate::ipc::Command;

    let (mut player, _state) = player_showing_songs();
    let _ = update(
        &mut player,
        Command::SaveList
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "");
    let _ = update(
        &mut player,
        Command::SaveList
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.save_list_open);

    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Command::SaveList
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.save_list_open);
}
