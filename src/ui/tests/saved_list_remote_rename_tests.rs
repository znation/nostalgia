//! The Apple Music PATCH half of renaming a mirrored saved list: the request it
//! sends, the cases that must send nothing, and the stale-success guards.

use super::*;

// The signed-in rename's Apple Music half. The stub is the shared recording
// stub, so the test keeps a handle and reads the PATCHes it saw.

/// A signed-in player showing the Playlists view over `stub`: one fetched
/// library playlist, then one sentinel row per saved list name in `names`.
fn signed_in_player_showing_playlists(
    stub: StubTransport,
    names: &[&str],
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    player.saved_playlists = names
        .iter()
        .map(|name| crate::settings::SavedPlaylist {
            name: (*name).to_string(),
            song_ids: vec!["song-1".to_string()],
        })
        .collect();
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    (player, stub)
}

// A rename to a new name on a signed-in, mirrored list sends exactly one PATCH
// to the recorded id's endpoint with the new name, while the local rename, the
// moved remote id, and the closed panel are committed first; the settled
// message schedules no further work.
#[test]
fn a_signed_in_rename_of_a_mirrored_list_renames_the_remote_playlist() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );

    let task = update(&mut player, Message::RenameListSubmitted);

    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the remote id must follow the local rename"
    );
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert!(!player.save_list_open, "the panel must close");
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);

    let reply = futures::executor::block_on(task_output(task, "saved list rename sync"));
    let Message::SavedListRenamed {
        name,
        playlist_id,
        result,
    } = &reply
    else {
        panic!("the rename task must map onto SavedListRenamed, got {reply:?}");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");
    result.as_ref().expect("the fake transport answers success");

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Commute")
            .map(String::as_str),
        Some("p.7")
    );

    let patches = stub.patches();
    assert_eq!(patches.len(), 1, "exactly one rename request");
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7"
    );
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Commute");
}

// The remote `rename-list` command drives the same mirrored rename as the
// panel: one PATCH to the recorded id with the new name, while the local
// rename and the moved remote id commit first and no panel state changes.
#[test]
fn a_signed_in_remote_rename_of_a_mirrored_list_renames_the_remote_playlist() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );

    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the remote id must follow the local rename"
    );
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);

    let reply = futures::executor::block_on(task_output(task, "saved list rename sync"));
    let Message::SavedListRenamed {
        name,
        playlist_id,
        result,
    } = &reply
    else {
        panic!("the rename task must map onto SavedListRenamed, got {reply:?}");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");
    result.as_ref().expect("the fake transport answers success");
    assert_no_task(update(&mut player, reply));

    let patches = stub.patches();
    assert_eq!(patches.len(), 1, "exactly one rename request");
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7"
    );
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Commute");
}

// A remote rename of a signed-in unmirrored list, and of a signed-out mirrored
// list, renames locally and schedules or sends nothing.
#[test]
fn a_remote_rename_of_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert!(player.saved_playlist_remotes.is_empty());
    assert!(
        stub.patches().is_empty(),
        "an unmirrored list sends nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the signed-out local rename still moves the recorded id"
    );
    assert!(
        stub.patches().is_empty(),
        "a signed-out player sends nothing"
    );
}

// Submitting the prefilled stored name unchanged commits nothing new and
// sends no request, even signed in with a mirrored list.
#[test]
fn a_rename_to_the_same_name_sends_no_request() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);

    let task = update(&mut player, Message::RenameListSubmitted);

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())])
    );
    assert!(stub.patches().is_empty(), "an unchanged name sends nothing");
}

// A signed-in unmirrored list, and a signed-out mirrored list, each rename
// locally but send no request and schedule no sync task.
#[test]
fn a_rename_of_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert!(player.saved_playlist_remotes.is_empty());
    assert!(
        stub.patches().is_empty(),
        "an unmirrored list sends nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the signed-out local rename still moves the recorded id"
    );
    assert!(
        stub.patches().is_empty(),
        "a signed-out player sends nothing"
    );
}

// A refused rename — blank or another list's name — leaves the remote map
// untouched and sends no request.
#[test]
fn a_refused_rename_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_playlists(
        StubTransport::returning(""),
        &["Morning Drive", "Evening Drive"],
    );
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.7".to_string()),
        ("Evening Drive".to_string(), "p.8".to_string()),
    ]);
    let remotes = player.saved_playlist_remotes.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);

    for name in ["", "Evening Drive"] {
        let _ = update(&mut player, Message::SaveListNameChanged(name.to_string()));
        let task = update(&mut player, Message::RenameListSubmitted);
        assert_no_task(task);
        assert!(player.save_list_open, "{name:?} must keep the panel open");
        assert_eq!(player.saved_playlists[0].name, "Morning Drive", "{name:?}");
        assert_eq!(player.saved_playlist_remotes, remotes, "{name:?}");
        assert!(stub.patches().is_empty(), "{name:?} must send nothing");
    }
}

// A failed rename reply leaves the local rename, the moved remote id, and the
// closed panel exactly as they were, schedules no work, and is not retried.
#[test]
fn a_failed_rename_keeps_the_local_rename_and_schedules_nothing() {
    let (mut player, stub) = signed_in_player_showing_playlists(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new_auth(
            "HTTP 403: Forbidden",
        ))]),
        &["Morning Drive"],
    );
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);

    let reply = futures::executor::block_on(task_output(task, "saved list rename sync"));
    let Message::SavedListRenamed {
        name,
        playlist_id,
        result,
    } = &reply
    else {
        panic!("the rename task must map onto SavedListRenamed, got {reply:?}");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");
    assert!(
        result.is_err(),
        "the fake transport answers the queued failure"
    );

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())])
    );
    assert!(!player.save_list_open);
    assert_eq!(
        stub.patches().len(),
        1,
        "a failed rename must not be retried"
    );
}

// The rename failure report names the saved list and the cause, so the stderr
// line is diagnosable without the panel.
#[test]
fn rename_failure_report_names_the_list_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::rename_failure_report("Commute", &err),
        "renaming the Apple Music copy of saved playlist \"Commute\" failed: HTTP 403: Forbidden"
    );
    let (player, _state) = test_player();
    assert_no_task(handlers::save_list::saved_list_renamed(
        &player,
        "Commute",
        "p.7",
        Err(err),
    ));
}

// Two quick renames of one mirrored list leave two requests in flight. When
// the newer one succeeds and the older one then succeeds too, the older reply
// must reconcile the remote copy to the list's current name: otherwise the
// slower older PATCH could have landed last, leaving Apple Music under the
// intermediate name while the local list shows the newest.
#[test]
fn an_older_rename_success_reconciles_the_remote_to_the_current_name() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Drive".to_string()),
    );
    let first = update(&mut player, Message::RenameListSubmitted);

    // The second rename starts from the first one's local name, so both
    // requests target the same remote id with different names.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let second = update(&mut player, Message::RenameListSubmitted);
    assert_eq!(player.saved_playlists[0].name, "Commute");

    // Both requests run now, in issue order: the older one sends "Drive"
    // and the newer one sends "Commute", but their replies are delivered
    // below in the opposite order.
    let older = futures::executor::block_on(task_output(first, "saved list rename sync"));
    let newer = futures::executor::block_on(task_output(second, "saved list rename sync"));

    // The newer request's reply arrives first; its success needs no follow-up.
    assert_no_task(update(&mut player, newer));

    // The older request's reply arrives last, still naming "Drive". Its
    // success must send the current name again so the remote cannot be left
    // on "Drive".
    let Message::SavedListRenamed { name, .. } = &older else {
        panic!("the rename task must map onto SavedListRenamed, got {older:?}");
    };
    assert_eq!(name, "Drive");
    let reconcile = update(&mut player, older);
    let reply = futures::executor::block_on(task_output(reconcile, "saved list rename reconcile"));
    let Message::SavedListRenamed {
        name, playlist_id, ..
    } = reply
    else {
        panic!("the reconcile task must map onto SavedListRenamed");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");

    let patches = stub.patches();
    assert_eq!(patches.len(), 3, "two renames and one reconcile");
    let bodies: Vec<serde_json::Value> = patches
        .iter()
        .map(|(_, body, _)| serde_json::from_str(body).unwrap())
        .collect();
    let names: Vec<&str> = bodies
        .iter()
        .map(|body| body["attributes"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Drive", "Commute", "Commute"]);
}

// A rename's success can arrive after the list it named was removed (the
// saved-list Delete path drops the remote id while a request is in flight).
// With no list carrying that id there is no current name to reconcile to, so
// the settlement schedules nothing instead of sending a request for a copy
// that no longer exists.
#[test]
fn a_rename_success_for_a_removed_playlist_id_schedules_nothing() {
    let (mut player, _stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);

    assert_no_task(handlers::save_list::saved_list_renamed(
        &player,
        "Drive",
        "p.9",
        Ok(()),
    ));
}

// A rename's success can also arrive after the user signed out. Even when the
// list has since been renamed again, the settlement must not schedule the
// reconciliation request from a signed-out player: the guard leaves only the
// local rename standing, exactly as a rename started while signed out does.
#[test]
fn a_rename_success_after_sign_out_schedules_nothing() {
    let (mut player, _stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]);
    player.apple_music_service.sign_out();

    assert_no_task(handlers::save_list::saved_list_renamed(
        &player,
        "Drive",
        "p.7",
        Ok(()),
    ));
}
