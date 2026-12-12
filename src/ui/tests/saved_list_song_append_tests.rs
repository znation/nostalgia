//! The `ADD TO LIST` panel's one-song append to a saved list: its one mirrored request
//! when the list has a recorded Apple Music id, and the failure repair.

use super::*;

// An append to a signed-in list with a recorded Apple Music id also adds the
// one song to the remote playlist: the local append and panel close happen
// first, exactly one POST reaches the playlist's tracks endpoint with the
// `songs` entry, and the settled message changes no state.
#[test]
fn a_signed_in_append_to_a_mirrored_list_posts_the_song() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0"],
        "the local append must land before the request"
    );

    let reply = futures::executor::block_on(task_output(task, "saved list append sync"));
    let Message::SavedListAppendSynced {
        name,
        song_id,
        result,
    } = &reply
    else {
        panic!("the append task must map onto SavedListAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(song_id, "song-0");
    result.as_ref().expect("the fake transport answers success");

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.7"),
        "a successful append changes no recorded id"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([{"id": "song-0", "type": "songs"}])
    );
}

// Signed out, or signed in with an unmirrored list, the append stays local:
// no POST is issued and the submit schedules no sync task.
#[test]
fn an_append_to_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9", "song-0"]);
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9", "song-0"]);
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
}

// The append failure report names the song, the saved list, and the cause, so
// the stderr line is diagnosable without the panel.
#[test]
fn append_failure_report_names_the_song_list_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::append_failure_report("Mix", "song-0", &err),
        "appending song \"song-0\" to saved playlist \"Mix\" failed: HTTP 403: Forbidden"
    );
}

// A failed mirrored append must not leave the Apple Music copy permanently
// missing the song the local list already committed: the handler replaces the
// copy from the stored ids through the same create-then-delete resync a
// removal or reorder uses, so the two copies converge.
#[test]
fn a_failed_append_replaces_the_mirrored_lists_apple_music_copy() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string(), "song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let local_ids = player.saved_playlists[0].song_ids.clone();

    let task = handlers::save_list::saved_list_append_synced(
        &mut player,
        "Mix",
        "song-0",
        Err(crate::apple_music::AppleMusicError::new(
            "the request failed",
        )),
    );

    let reply = futures::executor::block_on(task_output(task, "append failure resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("a failed append must schedule the copy resync, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &local_ids, "the replacement holds the stored ids");
    assert_eq!(old_id, "p.7");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-9");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-0");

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
    assert_eq!(old_id, "p.7");
    result.as_ref().expect("the fake transport answers success");
    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7"
    );
}
