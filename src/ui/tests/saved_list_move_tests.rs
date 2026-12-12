//! Moving a saved list's song: the rewritten stored order, the mirrored
//! copy replacement, and the one-shot guards for sorted, reversed, searched,
//! and unresolved-id views.

use super::*;

use crate::ui::message::{SortField, SortOrder};

// A move in a signed-out saved list's songs, shown in stored order, rewrites
// the stored ids so a reopen and the next launch keep the new order; the move
// stays local and the next settings save carries the new order.
#[test]
fn moving_a_saved_lists_song_rewrites_its_stored_order() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.apple_music_service.sign_out();

    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-2", "song-1"]
    );
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(
        player.songs.items[1].id, "song-2",
        "the moved row stays selected at its new index"
    );
    assert!(stub.posts().is_empty(), "a signed-out move sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out move removes nothing"
    );

    let snapshots = store.snapshots();
    let snapshot = snapshots.last().expect("the move changed the stored ids");
    assert!(
        snapshot
            .to_text()
            .contains("user_playlist=Mix:song-0,song-2,song-1\n"),
        "got {:?}",
        snapshot.to_text()
    );
}

// A move in a mirrored saved list's songs replaces its Apple Music copy: one
// POST names the list and the new order, the reply's new id is recorded, and
// only then is the old copy removed by one DELETE.
#[test]
fn moving_a_mirrored_saved_lists_song_replaces_its_apple_music_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );

    let task = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-2", "song-1"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "the old id stands until the replacement's reply lands"
    );
    let replies = task_outputs(task, "reorder resync");
    let reply = replies
        .into_iter()
        .next()
        .expect("the move schedules the copy resync");
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the reorder task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &["song-0", "song-2", "song-1"]);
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
        "the old copy is removed only once replacement cleanup runs"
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
    assert_eq!(body["relationships"]["tracks"]["data"][2]["id"], "song-1");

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

// An edge move rewrites a saved list's stored order exactly like the one-place
// move, so Alt+Shift+Up/Down keeps the list's new order too.
#[test]
fn an_edge_move_of_a_saved_lists_song_rewrites_the_stored_order() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        0,
    );
    player.apple_music_service.sign_out();

    let _ = update(&mut player, Message::MoveSelectedRowToBottom);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-0"]
    );
    assert_eq!(player.songs.selected(), Some(2));
    assert!(
        stub.posts().is_empty(),
        "a signed-out edge move sends nothing"
    );
    assert!(
        stub.deletes().is_empty(),
        "a signed-out edge move removes nothing"
    );
}

// A sorted or reversed view no longer matches the stored order, so a move in
// it stays one-shot: the stored ids and recorded remote id are untouched and
// no request is issued.
#[test]
fn a_move_in_a_sorted_or_reversed_saved_list_stays_one_shot() {
    for reorder in [
        Message::SortFieldSelected(SortField::Name, SortOrder::Descending),
        Message::ReverseBrowse,
    ] {
        let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
            StubTransport::returning(""),
            "Mix",
            &["song-0", "song-1", "song-2"],
            "p.0",
            2,
        );
        let _ = update(&mut player, reorder);
        let epoch = player.songs.epoch;
        let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

        let _ = update(&mut player, Message::MoveSelectedRowUp);

        assert_eq!(
            player.saved_playlists[0].song_ids,
            ["song-0", "song-1", "song-2"],
            "a reordered view must not rewrite the stored order"
        );
        assert_eq!(
            player.saved_playlist_remotes.get("Mix").map(String::as_str),
            Some("p.0")
        );
        assert!(stub.posts().is_empty(), "no replacement is created");
        assert!(stub.deletes().is_empty(), "no old copy is removed");
    }
}

// A search result over a saved list is not the list in stored order, so a move
// in it stays one-shot.
#[test]
fn a_move_in_a_search_over_a_saved_list_stays_one_shot() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );
    player.search_active = true;

    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-1", "song-2"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0")
    );
    assert!(stub.posts().is_empty(), "a search move sends nothing");
    assert!(stub.deletes().is_empty(), "a search move removes nothing");
}

// A stored id that did not resolve into a showing row means the rows are not
// the whole list, so a move stays one-shot instead of rewriting the list from
// an incomplete view.
#[test]
fn a_saved_list_with_an_unresolved_id_keeps_a_move_one_shot() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );
    player.saved_playlists[0]
        .song_ids
        .push("song-9".to_string());

    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-1", "song-2", "song-9"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0")
    );
    assert!(stub.posts().is_empty(), "an unresolved id sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "an unresolved id removes nothing"
    );
}

// A failed reorder resync keeps the new local order and the old remote id and
// schedules no DELETE, exactly like a failed removal resync.
#[test]
fn a_failed_reorder_resync_keeps_the_old_remote_id() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        ))]),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );

    let task = update(&mut player, Message::MoveSelectedRowUp);
    let replies = task_outputs(task, "reorder resync");
    let reply = replies
        .into_iter()
        .next()
        .expect("the move schedules the copy resync");
    let Message::SavedListCopyResynced { result, .. } = &reply else {
        panic!("the reorder task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert!(result.is_err());
    let _ = update(&mut player, reply);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-2", "song-1"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert!(stub.deletes().is_empty(), "a failed create removes no copy");
}
