//! The Apple Music copy a saved-list save replaces or orphans: the new id it
//! records, the old or orphaned copy it removes, and the failed removal it
//! reports.

use super::*;

// A create reply for a list deleted before it landed has no saved list to
// name, so it stores no remote id: no `user_playlist_remote=` line can survive
// for a list that is gone. The playlist the create made is still real, so the
// reply removes it rather than leaving an unreferenced copy in the library.
#[test]
fn a_save_sync_for_a_deleted_list_stores_no_remote_id_and_removes_the_copy() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    // Delete the list through the still-open panel before the reply lands.
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.saved_playlists.is_empty());

    let cleanup = update(&mut player, synced);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "a reply for a list deleted before it landed must store no id"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "created copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the orphaned copy's removal must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.1");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(
        deletes.len(),
        1,
        "the orphaned copy is removed exactly once"
    );
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
}

// Saving over an existing list with a new successful create replaces its
// remote id; a failed create leaves the prior id — and the local save — in
// place.
#[test]
fn a_resave_replaces_the_remote_id_and_a_failed_resave_keeps_it() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    player.saved_playlists = vec![saved_playlist("Mix", &["song-0"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "a new successful create replaces the old remote id"
    );

    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning_results(&[Err(
            crate::apple_music::AppleMusicError::new_auth(
                "HTTP 401 Unauthorized: Invalid developer token",
            ),
        )]));
    player.saved_playlists = vec![saved_playlist("Mix", &["song-0"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert_eq!(player.saved_playlists.len(), 1, "the local save stands");
    assert!(
        stub.deletes().is_empty(),
        "a failed create removes no old remote copy"
    );
}

// A resave over a list with a stored remote id creates the replacement first
// and only then removes the old copy: one POST, then one DELETE naming the old
// id. The new id is recorded before the cleanup runs, the panel keeps
// `Saved to Apple Music`, and the next persist writes the new id's line.
#[test]
fn a_resave_creates_the_replacement_then_deletes_the_old_remote_copy() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning(r#"{"data":[{"id":"p.2"}]}"#));
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![saved_playlist("Mix", &["song-0"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let Message::SaveListSynced { result, .. } = &synced else {
        panic!("the sync task must map onto SaveListSynced, got {synced:?}");
    };
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.2"));

    let cleanup = update(&mut player, synced);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.2"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
    assert_eq!(stub.posts().len(), 1, "one create makes the replacement");
    assert!(
        stub.deletes().is_empty(),
        "nothing is removed until the new copy exists"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.1");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE),
        "a successful cleanup leaves the panel note alone"
    );

    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    let snapshot = snapshots.last().expect("the save changed the remote id");
    assert_eq!(
        snapshot
            .saved_playlist_remotes()
            .get("Mix")
            .map(String::as_str),
        Some("p.2")
    );
    assert!(
        snapshot
            .to_text()
            .contains("user_playlist_remote=Mix:p.2\n"),
        "got {:?}",
        snapshot.to_text()
    );
}

// A failed removal is reported on stderr while the new copy and its recorded
// id stay: the save is not rolled back and the panel note is not rewritten.
#[test]
fn a_failed_old_copy_removal_keeps_the_new_copy_and_its_id() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning_results(&[
        Ok(r#"{"data":[{"id":"p.2"}]}"#.to_string()),
        Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        )),
    ]));
    player.saved_playlists = vec![saved_playlist("Mix", &["song-0"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let cleanup = update(&mut player, synced);
    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved { result, .. } = &removed else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert!(result.is_err());
    let _ = update(&mut player, removed);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.2"),
        "a failed cleanup keeps the new copy recorded"
    );
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE),
        "a failed cleanup rewrites no panel note"
    );
    assert_eq!(stub.deletes().len(), 1, "the cleanup is not retried");
}

// The removal report names the saved list and the old playlist id alongside
// the cause, the cleanup twin of the create-failure report.
#[test]
fn the_old_copy_removal_report_names_the_list_and_the_old_id() {
    let report = handlers::save_list::remote_copy_removal_report(
        "Mix",
        "p.1",
        &crate::apple_music::AppleMusicError::new("HTTP 500: the server is having a bad day"),
    );

    assert_eq!(
        report,
        "removing the replaced Apple Music copy \"p.1\" of saved playlist \"Mix\" failed: HTTP 500: the server is having a bad day"
    );
}

// The press-time clear runs before the browser flow, but the old session
// stays stored while the flow waits, so a save started before the press can
// still land during it and record its created playlist id. That id names the
// previous account's playlist. The successful flow must drop it before any
// append, rename, or delete under the new session can use it, exactly as it
// drops browse rows a during-flow reply wrote back to the cache.
#[test]
fn a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));

    // Start the save under the old account, but let its reply land only after
    // the sign-in flow has begun waiting on the browser.
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced =
        futures::executor::block_on(task_output(task, "save list sync during the sign-in flow"));

    let _ = update(&mut player, Message::SignInAgain);
    assert!(player.sign_in_pending);
    let _ = update(&mut player, synced);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "the during-flow reply records the old account's playlist id"
    );

    // The flow succeeds as another account. Its success must not leave that
    // id behind for an append, rename, or delete under the new session.
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));

    assert!(
        player.saved_playlist_remotes.is_empty(),
        "a successful sign-in must drop a remote id a during-flow save recorded"
    );
}
