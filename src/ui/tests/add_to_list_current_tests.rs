//! The remote `add-current-to-list` command: it appends the playing track (not
//! the selected row) to a saved list by name with the `ADD TO LIST` panel closed,
//! keeping duplicates and the target's casing, refusing a missing track, a
//! `url:` stream or an unknown name, and scheduling the mirrored append.

use super::add_to_list_tests::{saved, songs_player_with_selection};
use super::*;

#[test]
fn add_current_to_list_remote_appends_the_current_id_with_the_panel_closed() {
    let (mut player, state) = songs_player_with_selection(0);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    // The playing track differs from the selected row, so the command must
    // capture the current track, not `song-0`.
    state.blocking_lock().current_track = Some("song-1".to_string());
    let view = player.current_view;
    let rows = player.songs.items.clone();
    let selection = player.songs.selected();
    let other_lists = [
        player.saved_playlists[1].clone(),
        player.saved_playlists[2].clone(),
    ];

    let task = update(
        &mut player,
        Message::AddCurrentToListRemote("commute".to_string()),
    );

    assert_no_task(task);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-a", "song-b", "song-1"],
        "the current id must append last, keeping earlier ids in order"
    );
    assert_eq!(
        player.saved_playlists[0].name, "Commute",
        "the stored name changed"
    );
    assert_eq!(
        player.saved_playlists.len(),
        3,
        "a list was added or removed"
    );
    assert_eq!(
        player.saved_playlists[1], other_lists[0],
        "another list changed"
    );
    assert_eq!(
        player.saved_playlists[2], other_lists[1],
        "another list changed"
    );
    assert_eq!(player.current_view, view, "the view changed");
    assert_eq!(player.songs.items, rows, "the showing rows changed");
    assert_eq!(player.songs.selected(), selection, "the selection changed");
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1"),
        "playback changed"
    );

    let snapshots = store.snapshots();
    let snapshot = snapshots.last().expect("the append changed the stored ids");
    assert!(
        snapshot
            .to_text()
            .contains("user_playlist=Commute:song-a,song-b,song-1\n"),
        "got {:?}",
        snapshot.to_text()
    );
}

#[test]
fn add_current_to_list_remote_keeps_a_duplicate_and_the_targets_casing() {
    let (mut player, state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-1".to_string()];
    state.blocking_lock().current_track = Some("song-1".to_string());

    let _ = update(
        &mut player,
        Message::AddCurrentToListRemote("mID".to_string()),
    );

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-1", "song-1"],
        "a duplicate id must append a second copy"
    );
    assert_eq!(
        player.saved_playlists[1].name, "Mid",
        "the stored name changed"
    );
}

#[test]
fn add_current_to_list_remote_is_a_noop_without_a_current_track_a_url_track_or_an_unknown_name() {
    const URL: &str = "url:https://example.test/stream";
    for (current, name, context) in [
        (None, "Commute", "no current track"),
        (Some(URL), "Commute", "a url stream"),
        (Some("song-1"), "No Such List", "an unknown name"),
    ] {
        let (mut player, state) = songs_player_with_selection(0);
        state.blocking_lock().current_track = current.map(str::to_string);
        let before = player.saved_playlists.clone();
        let view = player.current_view;
        let rows = player.songs.items.clone();
        let selection = player.songs.selected();

        assert_no_task(update(
            &mut player,
            Message::AddCurrentToListRemote(name.to_string()),
        ));

        assert!(!player.add_to_list_open, "a panel opened ({context})");
        assert_eq!(player.saved_playlists, before, "a list changed ({context})");
        assert_eq!(player.current_view, view, "the view changed ({context})");
        assert_eq!(player.songs.items, rows, "the rows changed ({context})");
        assert_eq!(
            player.songs.selected(),
            selection,
            "the selection changed ({context})"
        );
    }

    // No saved list at all.
    let (mut player, state) = test_player();
    state.blocking_lock().current_track = Some("song-1".to_string());
    assert_no_task(update(
        &mut player,
        Message::AddCurrentToListRemote("Commute".to_string()),
    ));
    assert!(player.saved_playlists.is_empty(), "a list was created");
    assert!(!player.add_to_list_open, "a panel opened");
}

#[test]
fn add_current_to_list_remote_schedules_one_remote_append_and_none_signed_out() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![saved("Mix", &["song-9"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    state.blocking_lock().current_track = Some("song-1".to_string());

    let task = update(
        &mut player,
        Message::AddCurrentToListRemote("mIX".to_string()),
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1"],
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
    assert_eq!(song_id, "song-1");
    result.as_ref().expect("the fake transport answers success");
    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    assert!(!player.add_to_list_open, "the panel stays closed");

    // A signed-in player's unmirrored list sends no request.
    player.saved_playlist_remotes.clear();
    assert_no_task(update(
        &mut player,
        Message::AddCurrentToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-1"],
        "the unmirrored local append still lands"
    );
    assert_eq!(stub.posts().len(), 1, "an unmirrored list sent a request");

    // A signed-out player sends no request.
    let (mut player, state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["song-9"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    state.blocking_lock().current_track = Some("song-1".to_string());
    assert_no_task(update(
        &mut player,
        Message::AddCurrentToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1"],
        "the signed-out local append still lands"
    );
}
