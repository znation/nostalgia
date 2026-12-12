//! A save reply that outlives the session, the panel, or a newer save that
//! issued it: the note it must not write, and the duplicate remote copy a
//! superseded reply removes.

use super::*;

// A saved-list Apple Music write is bound to the session it was issued under
// too. A create that answered after a re-sign-in stored another session must
// map to `Message::Ignored`, not to `SaveListSynced` carrying the old
// account's new playlist id; recording that id under the new account would
// point later appends, renames, and deletes at the old account's copy.
#[test]
fn a_saved_list_create_reply_mapped_after_a_session_replacement_is_ignored() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    let task = handlers::save_list::sync_into(
        &player.apple_music_service,
        player.save_list_sync_epoch,
        "Mix".to_string(),
        vec!["song-0".to_string()],
    );

    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();

    let reply = futures::executor::block_on(task_output(
        task,
        "save list sync across a session replacement",
    ));
    assert!(
        matches!(reply, Message::Ignored),
        "a reply from before the stored session must be dropped, got {reply:?}"
    );
    let cleanup = update(&mut player, reply);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "a dropped reply must schedule no cleanup"
    );
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the old account's playlist id must not be recorded against the new session"
    );
}

// A sync reply from a panel session that was closed and reopened names no
// save in the fresh panel, so it must not write its note there. The list it
// did create still exists and has no other remote copy, so the id is adopted
// rather than dropped: the save succeeded, and the list must not be offered
// again as a second playlist.
#[test]
fn a_save_sync_from_a_closed_and_reopened_panel_changes_no_note() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::ToggleSaveList);
    assert_eq!(player.save_list_note, None, "a reopened panel starts clean");

    let cleanup = update(&mut player, synced);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "the list's only remote copy is adopted, not removed"
    );
    assert_eq!(
        player.save_list_note, None,
        "a reply from the previous panel session must not write this panel's note"
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "a stale reply still records the copy it created when the list has none"
    );
}

// Two saves issued from one open panel: the older create request's reply must
// not replace the newer save's in-flight note. Each save names a different
// list, so both created playlists are recorded under their own list rather
// than one being dropped or removed.
#[test]
fn an_older_save_sync_does_not_replace_a_newer_saves_note() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning_results(&[
        Ok(r#"{"data":[{"id":"p.1"}]}"#.to_string()),
        Ok(r#"{"data":[{"id":"p.2"}]}"#.to_string()),
    ]));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("First".into()));
    let first = update(&mut player, Message::SaveListSubmitted);
    let first_synced = futures::executor::block_on(task_output(first, "first save sync"));

    let _ = update(&mut player, Message::SaveListNameChanged("Second".into()));
    let second = update(&mut player, Message::SaveListSubmitted);
    let second_synced = futures::executor::block_on(task_output(second, "second save sync"));

    let _ = update(&mut player, first_synced);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE),
        "the first save's reply is stale while the second is in flight"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("First")
            .map(String::as_str),
        Some("p.1"),
        "the superseded save's created copy is still recorded for its list"
    );

    let _ = update(&mut player, second_synced);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE),
        "the current save's reply still lands"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Second")
            .map(String::as_str),
        Some("p.2")
    );
    assert!(
        stub.deletes().is_empty(),
        "two different lists keep both of their created copies"
    );
}

// A stale reply for a list that already records a different remote copy made
// a playlist that the app will never record: it is a superseded duplicate of
// the copy already on the list, so the reply removes it instead of leaving it
// in the user's library forever. The recorded copy and the fresh panel's note
// are untouched.
#[test]
fn a_superseded_save_sync_removes_the_duplicate_copy_it_created() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    // Reopen the panel before the reply lands, so the reply is stale.
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::ToggleSaveList);
    assert_eq!(player.save_list_note, None, "a reopened panel starts clean");

    let cleanup = update(&mut player, synced);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a stale reply must not replace the copy the list already records"
    );
    assert_eq!(
        player.save_list_note, None,
        "a stale reply must not write the reopened panel's note"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "duplicate copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the duplicate's removal must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.1");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the duplicate is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
}

// The Rename list row opens the same naming panel, so it starts a fresh sync
// session too: a save reply issued before the rename panel opened must not
// write its note there, just as it must not into a reopened Save list panel.
#[test]
fn a_save_sync_from_before_a_rename_panel_opened_changes_no_note() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    // The save left a saved list; show the Playlists view and open Rename on
    // its sentinel row (index 1, after the fetched library playlist).
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(player.save_list_open);
    assert_eq!(player.rename_list_target, Some("Mix".to_string()));
    assert_eq!(player.save_list_note, None, "a rename panel starts clean");

    let _ = update(&mut player, synced);
    assert_eq!(
        player.save_list_note, None,
        "a reply from before the rename panel opened must not write its note"
    );
}
