//! Mirrored saved-list song deletion and duplicate removal, and the replacement copy each sends.

use super::*;

// Deleting a song from a mirrored saved list replaces its Apple Music copy:
// one POST names the list and the surviving ids in stored order, the reply's
// new id is recorded, and only then is the old copy removed by one DELETE.
#[test]
fn deleting_a_song_from_a_mirrored_saved_list_replaces_its_apple_music_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        1,
    );

    let task = update(&mut player, Message::RemoveSelectedBrowse);

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-2"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "the old id stands until the replacement's reply lands"
    );
    let reply = futures::executor::block_on(task_output(task, "removal resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the removal task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &["song-0", "song-2"]);
    assert_eq!(old_id, "p.0");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert!(
        stub.deletes().is_empty(),
        "the old copy is removed only once the replacement exists and the cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-2");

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
    assert_eq!(old_id, "p.0");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.0"
    );
}

// An unmirrored list, and any signed-out list, keeps the removal local: no
// request is issued and the shortened list is the whole result.
#[test]
fn a_delete_on_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1"],
        "p.0",
        0,
    );
    player.saved_playlist_remotes.clear();

    assert_no_task(update(&mut player, Message::RemoveSelectedBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "an unmirrored list removes nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string(), "song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist("Mix".to_string());
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    assert_no_task(update(&mut player, Message::RemoveSelectedBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out player removes nothing"
    );
}

// Removing duplicates from a mirrored saved list replaces its Apple Music
// copy with one holding the surviving ids: the replacement is created and
// recorded first, then the old copy is removed.
#[test]
fn removing_duplicates_from_a_mirrored_saved_list_replaces_its_apple_music_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "p.0",
    );

    let task = update(&mut player, Message::RemoveDuplicatesBrowse);

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-0", "song-1"],
        "the showing rows drop the repeat with the stored ids"
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "the old id stands until the replacement's reply lands"
    );
    let reply = futures::executor::block_on(task_output(task, "dedupe resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the dedupe task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &["song-0", "song-1"]);
    assert_eq!(old_id, "p.0");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert!(
        stub.deletes().is_empty(),
        "the old copy is removed only once the replacement exists and the cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-1");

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
    assert_eq!(old_id, "p.0");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.0"
    );
}

// An unmirrored list, and any signed-out list, keeps the deduplication local:
// no request is issued and the shortened list is the whole result.
#[test]
fn a_duplicates_removal_on_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning(""),
        "p.0",
    );
    player.saved_playlist_remotes.clear();

    assert_no_task(update(&mut player, Message::RemoveDuplicatesBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "an unmirrored list removes nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: ["song-0", "song-1", "song-0"].map(str::to_string).to_vec(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist("Mix".to_string());
    player.current_view = CurrentView::Songs;
    let first = numbered_songs(2);
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![first[0].clone(), first[1].clone(), first[0].clone()]),
    );

    assert_no_task(update(&mut player, Message::RemoveDuplicatesBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out player removes nothing"
    );
}

// A search result over a saved list is not that saved list: the showing rows
// dedupe, but the stored ids and the remote copy stay as they were.
#[test]
fn a_duplicates_removal_in_a_search_over_a_mirrored_saved_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning(""),
        "p.0",
    );
    player.search_active = true;

    assert_no_task(update(&mut player, Message::RemoveDuplicatesBrowse));

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-1", "song-0"],
        "a search result leaves the saved list's stored ids alone"
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a search result leaves the recorded remote id alone"
    );
    assert!(stub.posts().is_empty(), "a search result sends nothing");
    assert!(stub.deletes().is_empty(), "a search result removes nothing");
}

// A signed-in player showing a saved list whose stored ids repeat one song,
// over `stub`: the list stores `song-0, song-1, song-0`, records remote
// playlist `remote_id`, and the showing rows carry the same repeat.
fn signed_in_player_showing_a_saved_lists_duplicated_songs(
    stub: StubTransport,
    remote_id: &str,
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: ["song-0", "song-1", "song-0"].map(str::to_string).to_vec(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), remote_id.to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist("Mix".to_string());
    player.current_view = CurrentView::Songs;
    let first = numbered_songs(2);
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![first[0].clone(), first[1].clone(), first[0].clone()]),
    );
    (player, stub)
}

// A failed deduplication replacement create keeps the old remote id and old
// copy, leaves the shortened local list, schedules no DELETE, and changes no
// state.
#[test]
fn a_failed_duplicates_removal_resync_keeps_the_old_remote_id() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        ))]),
        "p.0",
    );

    let task = update(&mut player, Message::RemoveDuplicatesBrowse);
    let reply = futures::executor::block_on(task_output(task, "dedupe resync"));
    let Message::SavedListCopyResynced { result, .. } = &reply else {
        panic!("the dedupe task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert!(result.is_err());
    assert_no_task(update(&mut player, reply));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert!(stub.deletes().is_empty(), "a failed create removes no copy");
}

// A failed replacement create keeps the old remote id and old copy, leaves the
// shortened local list, schedules no DELETE, and changes no state.
#[test]
fn a_failed_removal_resync_keeps_the_old_remote_id() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        ))]),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        1,
    );

    let task = update(&mut player, Message::RemoveSelectedBrowse);
    let reply = futures::executor::block_on(task_output(task, "removal resync"));
    let Message::SavedListCopyResynced { result, .. } = &reply else {
        panic!("the removal task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert!(result.is_err());
    assert_no_task(update(&mut player, reply));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-2"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert!(stub.deletes().is_empty(), "a failed create removes no copy");
}

// A reply whose recorded id changed before it landed stores nothing and
// removes the copy it created, so a superseded create leaves no extra copy.
#[test]
fn a_removal_resync_whose_remote_id_changed_removes_its_new_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        1,
    );

    let task = update(&mut player, Message::RemoveSelectedBrowse);
    let reply = futures::executor::block_on(task_output(task, "removal resync"));

    // Another save replaced the recorded id between issuing and applying.
    player
        .saved_playlist_remotes
        .insert("Mix".to_string(), "p.5".to_string());
    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.5"),
        "a superseded reply stores no new id"
    );
    assert!(
        stub.deletes().is_empty(),
        "the superseded create waits to be removed"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "superseded copy removal"));
    let Message::SaveListOldCopyRemoved { old_id, .. } = &removed else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(
        old_id, "p.9",
        "the copy this reply created is the one removed"
    );
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1);
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.9"
    );
}

// Removing a saved list's last song removes the list itself, so there is no
// replacement to create: no request is issued and the remote copy is left
// alone.
#[test]
fn deleting_a_lists_last_song_sends_no_apple_music_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0"],
        "p.0",
        0,
    );

    assert_no_task(update(&mut player, Message::RemoveSelectedBrowse));

    assert!(player.saved_playlists.is_empty());
    assert!(
        player.saved_playlist_remotes.contains_key("Mix"),
        "the removed list's remote id is left as it was"
    );
    assert!(stub.posts().is_empty(), "no replacement is created");
    assert!(stub.deletes().is_empty(), "the old copy is left alone");
}

// The removal sync's failure report names the saved list and the cause, so the
// stderr line is diagnosable without the panel.
#[test]
fn saved_list_copy_failure_report_names_the_list_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::saved_list_copy_failure_report("Mix", &err),
        "updating the Apple Music copy of saved playlist \"Mix\" after a change failed: HTTP 403: Forbidden"
    );
}
