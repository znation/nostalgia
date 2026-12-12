//! The browse context menu's `Add list to list` row and its remote
//! `add-list-to-list` command: the panel, the submitted append of every
//! stored source id to the named target, the signed-in one-request mirror,
//! and the remote append with the panel closed.

use super::add_to_list_tests::saved;
use super::*;

/// A player showing the Playlists level with a saved source and target, the
/// library playlist row first, the source sentinel second, and the target
/// sentinel third — the shape `Add list to list` acts on.
fn add_list_to_list_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![
        saved("Source", &["song-a", "song-b"]),
        saved("Target", &["song-d"]),
    ];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    (player, state)
}

#[test]
fn add_list_to_list_submitted_appends_every_source_id_to_the_named_target() {
    let (mut player, _state) = add_list_to_list_player();
    let source_before = player.saved_playlists[0].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::AddListToListSelected);
    assert_eq!(player.add_to_list_songs, ["song-a", "song-b"]);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("target".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);

    assert!(!player.add_to_list_open, "the panel must close");
    assert!(player.add_to_list_songs.is_empty(), "the ids must clear");
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player.saved_playlists[0], source_before,
        "the source saved list changed"
    );
    assert_eq!(
        player.saved_playlists[1].name, "Target",
        "the stored name changed"
    );
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-d", "song-a", "song-b"],
        "the earlier target id keeps its place and the source ids follow in order"
    );
    let target = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Target")
        .expect("the Playlists list must hold a sentinel row for the target");
    assert_eq!(
        target.song_count,
        Some(3),
        "the target's sentinel row must count every appended id"
    );
    let source = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Source")
        .expect("the Playlists list must hold a sentinel row for the source");
    assert_eq!(
        source.song_count,
        Some(2),
        "the source sentinel row must be unchanged"
    );
}

#[test]
fn add_list_to_list_submitted_sends_one_bulk_append_for_a_mirrored_target() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    player.saved_playlists = vec![
        saved("Source", &["song-a", "song-b"]),
        saved("Target", &["song-d"]),
    ];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Target".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::AddListToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Target".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-d", "song-a", "song-b"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the bulk append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(
        name, "Target",
        "the reply names the list by its stored casing"
    );
    assert_eq!(*appended, 2, "the reply counts every appended id");
    result.as_ref().expect("the fake transport answers success");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
}

#[test]
fn add_list_to_list_is_a_noop_off_playlists_on_a_library_row_with_no_selection_or_for_an_empty_list()
 {
    // Off `Playlists`, even with a selected saved-playlist row behind it.
    let (mut player, _state) = add_list_to_list_player();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let before = player.saved_playlists.clone();
    assert_no_task(update(&mut player, Message::AddListToListSelected));
    assert!(
        !player.add_to_list_open,
        "off Playlists the row must open nothing"
    );
    assert_eq!(
        player.saved_playlists, before,
        "off Playlists the row changed a list"
    );

    // A library playlist row: the library is read-only.
    let (mut player, _state) = add_list_to_list_player();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let before = player.saved_playlists.clone();
    assert_no_task(update(&mut player, Message::AddListToListSelected));
    assert!(!player.add_to_list_open, "a library row must open nothing");
    assert_eq!(
        player.saved_playlists, before,
        "a library row changed a list"
    );

    // No selected row on the Playlists level.
    let (mut player, _state) = add_list_to_list_player();
    let before = player.saved_playlists.clone();
    assert_no_task(update(&mut player, Message::AddListToListSelected));
    assert!(!player.add_to_list_open, "no selection must open nothing");
    assert_eq!(
        player.saved_playlists, before,
        "no selection changed a list"
    );

    // A selected saved list that stores no ids.
    let (mut player, _state) = add_list_to_list_player();
    player.saved_playlists[0].song_ids.clear();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    assert_no_task(update(&mut player, Message::AddListToListSelected));
    assert!(!player.add_to_list_open, "an empty list must open nothing");
}

#[test]
fn add_list_to_list_remote_appends_every_source_id_with_the_panel_closed() {
    let (mut player, state) = add_list_to_list_player();
    player.saved_playlists.push(saved("Other", &["x"]));
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Playlists;
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    state.blocking_lock().current_track = Some("song-d".to_string());
    let before_view = player.current_view;
    let before_selection = player.playlists.selected();
    let before_showing: Vec<String> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.clone())
        .collect();
    let before_songs: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let before_source = player.saved_playlists[0].clone();
    let before_other = player.saved_playlists[2].clone();

    let task = update(
        &mut player,
        Message::AddListToListRemote("tARGET".to_string()),
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-d", "song-a", "song-b"],
        "the earlier target id must keep its place and the source ids follow in order"
    );
    assert_eq!(
        player.saved_playlists[1].name, "Target",
        "the stored name changed"
    );
    assert_eq!(
        player.saved_playlists[0], before_source,
        "the source changed"
    );
    assert_eq!(
        player.saved_playlists[2], before_other,
        "another list changed"
    );
    let target = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Target")
        .expect("the Playlists list must hold a sentinel row for the target");
    assert_eq!(
        target.song_count,
        Some(3),
        "the target's sentinel row must count every appended id"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(
        player.playlists.selected(),
        before_selection,
        "the selection changed"
    );
    assert_eq!(
        player
            .playlists
            .items
            .iter()
            .map(|row| row.name.clone())
            .collect::<Vec<_>>(),
        before_showing,
        "the showing rows changed"
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        before_songs,
        "the shared Songs list changed"
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-d"),
        "playback changed"
    );
}

#[test]
fn add_list_to_list_remote_keeps_a_duplicate_and_appends_a_self_target_after_itself() {
    // A target that already stores a source id gains another copy.
    let (mut player, _state) = add_list_to_list_player();
    player.saved_playlists[1].song_ids = vec!["song-a".to_string()];
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(
        &mut player,
        Message::AddListToListRemote("target".to_string()),
    );

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-a", "song-a", "song-b"],
        "a duplicate source id must append another copy in stored order"
    );

    // Naming the source itself appends its ids after its existing ones.
    let (mut player, _state) = add_list_to_list_player();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(
        &mut player,
        Message::AddListToListRemote("source".to_string()),
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-a", "song-b", "song-a", "song-b"],
        "a self-target must append the stored ids after its existing ones"
    );
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-d"],
        "the other list changed"
    );
}

#[test]
fn add_list_to_list_remote_schedules_one_bulk_append_and_none_signed_out() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    player.saved_playlists = vec![
        saved("Source", &["song-a", "song-b"]),
        saved("Target", &["song-d"]),
    ];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Target".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::AddListToListRemote("tARGET".to_string()),
    );

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-d", "song-a", "song-b"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the bulk append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(
        name, "Target",
        "the reply names the list by its stored casing"
    );
    assert_eq!(*appended, 2, "the reply counts every appended id");
    result.as_ref().expect("the fake transport answers success");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = add_list_to_list_player();
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Target".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let task = update(
        &mut player,
        Message::AddListToListRemote("Target".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-d", "song-a", "song-b"]
    );
}

#[test]
fn add_list_to_list_remote_is_a_noop_off_playlists_on_a_library_row_with_no_selection_an_empty_source_or_an_unknown_target()
 {
    // Off `Playlists`, even with a selected saved-list row behind it.
    let (mut player, _state) = add_list_to_list_player();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddListToListRemote("Target".to_string()),
    ));
    assert!(
        !player.add_to_list_open,
        "off Playlists the command opened the panel"
    );
    assert_eq!(
        player.saved_playlists, before,
        "off Playlists a list changed"
    );

    // A library playlist row: the library is read-only.
    let (mut player, _state) = add_list_to_list_player();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddListToListRemote("Target".to_string()),
    ));
    assert!(!player.add_to_list_open, "a library row opened the panel");
    assert_eq!(
        player.saved_playlists, before,
        "a library row changed a list"
    );

    // No selected row on the Playlists level.
    let (mut player, _state) = add_list_to_list_player();
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddListToListRemote("Target".to_string()),
    ));
    assert!(!player.add_to_list_open, "no selection opened the panel");
    assert_eq!(
        player.saved_playlists, before,
        "no selection changed a list"
    );

    // A selected saved list that stores no ids.
    let (mut player, _state) = add_list_to_list_player();
    player.saved_playlists[0].song_ids.clear();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddListToListRemote("Target".to_string()),
    ));
    assert!(!player.add_to_list_open, "an empty source opened the panel");
    assert_eq!(
        player.saved_playlists, before,
        "an empty source changed a list"
    );

    // A name no saved list carries.
    let (mut player, _state) = add_list_to_list_player();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddListToListRemote("No Such List".to_string()),
    ));
    assert!(
        !player.add_to_list_open,
        "an unknown target opened the panel"
    );
    assert_eq!(
        player.saved_playlists, before,
        "an unknown target changed a list"
    );
}
