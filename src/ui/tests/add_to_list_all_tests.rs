//! The `Add all to list` route: the panel opening over a whole showing song
//! list, the submitted local append, and the remote `add-all-to-list` command.

use super::add_to_list_tests::saved;
use super::*;

/// A player showing three loaded songs on `view` (the three song levels) with a
/// saved list `Mix` holding one earlier id, the shape `Add all to list` acts on.
fn add_all_player(view: CurrentView) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    player.current_view = view;
    let _ = update(
        &mut player,
        match view {
            CurrentView::Songs => Message::SongsLoaded(numbered_songs(3)),
            CurrentView::AllSongs => Message::AllSongsLoaded(numbered_songs(3)),
            CurrentView::RecentlyPlayed => Message::RecentlyPlayedLoaded(numbered_songs(3)),
            other => panic!("{other:?} is not a song level"),
        },
    );
    (player, state)
}

/// The showing song list under `view`, for tests that need to drain or fail it.
fn song_list_mut(player: &mut WinampPlayer, view: CurrentView) -> &mut BrowseList<Song> {
    match view {
        CurrentView::Songs => &mut player.songs,
        CurrentView::AllSongs => &mut player.all_songs,
        CurrentView::RecentlyPlayed => &mut player.recently_played,
        other => panic!("{other:?} is not a song level"),
    }
}

#[test]
fn add_all_to_list_opens_the_panel_carrying_every_showing_id() {
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let (mut player, _state) = add_all_player(view);
        assert_eq!(
            song_list_mut(&mut player, view).selected(),
            None,
            "{view:?}: the fixture must start with no selected row"
        );

        let task = update(&mut player, Message::AddAllToListSelected);

        assert!(player.add_to_list_open, "{view:?}: the panel must open");
        assert_eq!(
            player.add_to_list_songs,
            ["song-0", "song-1", "song-2"],
            "{view:?}: the panel must carry every showing id in showing order"
        );
        assert_eq!(player.add_to_list_name, "");
        assert_eq!(player.add_to_list_note, None);
        assert!(
            iced_runtime::task::into_stream(task).is_some(),
            "{view:?}: opening must focus and select the name box"
        );
    }
}

#[test]
fn add_all_to_list_is_a_noop_on_a_loading_failed_or_empty_song_list() {
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        for state in ["loading", "failed", "empty"] {
            let (mut player, _state) = add_all_player(view);
            let list = song_list_mut(&mut player, view);
            match state {
                "loading" => list.loading = true,
                "failed" => list.error = Some("offline".to_string()),
                "empty" => list.items.clear(),
                other => panic!("unexpected state {other}"),
            }
            let before = player.saved_playlists.clone();

            let task = update(&mut player, Message::AddAllToListSelected);

            assert_no_task(task);
            assert!(
                !player.add_to_list_open,
                "{view:?}/{state}: an incomplete list must open no panel"
            );
            assert!(player.add_to_list_songs.is_empty());
            assert_eq!(
                player.saved_playlists, before,
                "{view:?}/{state}: an incomplete list changed a saved list"
            );
        }
    }
}

#[test]
fn add_all_to_list_submitted_appends_every_id_in_showing_order() {
    let (mut player, _state) = add_all_player(CurrentView::Songs);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let before = player.saved_playlists.clone();

    let _ = update(&mut player, Message::AddAllToListSelected);
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1", "song-2"]);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("  mix  ".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);

    assert!(!player.add_to_list_open, "the panel must close");
    assert!(player.add_to_list_songs.is_empty(), "the ids must clear");
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-0", "song-1", "song-2"],
        "the earlier ids keep their order and the showing ids follow in order"
    );
    assert_eq!(
        player.saved_playlists.len(),
        1,
        "a list was added or removed"
    );
    assert_eq!(
        player.saved_playlists[0].name, "Mix",
        "the stored name changed"
    );
    assert!(
        before[0].song_ids == ["old"],
        "the fixture must keep one earlier id"
    );

    let row = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Mix")
        .expect("the Playlists list must hold a sentinel row for the saved list");
    assert_eq!(
        row.song_count,
        Some(4),
        "the sentinel row must count every appended id once"
    );

    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    let saved = snapshots
        .last()
        .expect("the bulk append must persist a settings snapshot");
    assert_eq!(
        saved.saved_playlists()[0].song_ids,
        ["old", "song-0", "song-1", "song-2"],
        "the saved snapshot must store the whole appended list"
    );
}

#[test]
fn add_all_to_list_submitted_appends_a_second_copy_of_an_existing_id() {
    let (mut player, _state) = add_all_player(CurrentView::Songs);
    player.saved_playlists[0].song_ids = vec!["song-1".to_string()];

    let _ = update(&mut player, Message::AddAllToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let _ = update(&mut player, Message::AddToListSubmitted);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-0", "song-1", "song-2"],
        "an id already in the list must append another copy in showing order"
    );
}

#[test]
fn add_all_to_list_remote_appends_every_showing_id_with_the_panel_closed() {
    let (mut player, _state) = add_all_player(CurrentView::AllSongs);
    player.saved_playlists.push(saved("Other", &["x"]));
    let epoch = player.all_songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let before_view = player.current_view;
    let before_selection = player.all_songs.selected();
    let before_showing: Vec<String> = player
        .all_songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let before_other = player.saved_playlists[1].clone();

    let task = update(&mut player, Message::AddAllToListRemote("mIX".to_string()));

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-0", "song-1", "song-2"],
        "the earlier id keeps its place and the showing ids follow in order"
    );
    assert_eq!(player.saved_playlists[0].name, "Mix");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another list changed"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(
        player.all_songs.selected(),
        before_selection,
        "the selection changed"
    );
    assert_eq!(
        player
            .all_songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        before_showing,
        "the showing list changed"
    );
}

#[test]
fn add_all_to_list_remote_keeps_a_duplicate_and_the_showing_order() {
    let (mut player, _state) = add_all_player(CurrentView::RecentlyPlayed);
    player.saved_playlists[0].song_ids = vec!["song-1".to_string()];

    let _ = update(&mut player, Message::AddAllToListRemote("Mix".to_string()));

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-0", "song-1", "song-2"],
        "an id already in the list must append another copy in showing order"
    );
}

#[test]
fn add_all_to_list_remote_is_a_noop_for_unknown_names_other_views_and_empty_lists() {
    // An unknown saved-list name.
    let (mut player, _state) = add_all_player(CurrentView::Songs);
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddAllToListRemote("No Such List".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "an unknown name changed a list"
    );
    assert!(!player.add_to_list_open);

    // Another view, even with three loaded songs in a song list.
    let (mut player, _state) = add_all_player(CurrentView::Songs);
    player.current_view = CurrentView::Artists;
    let before = player.saved_playlists.clone();
    let task = update(&mut player, Message::AddAllToListRemote("Mix".to_string()));
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "another view changed a list"
    );

    // A loading, failed, or empty list on any song level.
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        for state in ["loading", "failed", "empty"] {
            let (mut player, _state) = add_all_player(view);
            let list = song_list_mut(&mut player, view);
            match state {
                "loading" => list.loading = true,
                "failed" => list.error = Some("offline".to_string()),
                "empty" => list.items.clear(),
                other => panic!("unexpected state {other}"),
            }
            let before = player.saved_playlists.clone();

            let task = update(&mut player, Message::AddAllToListRemote("Mix".to_string()));

            assert_no_task(task);
            assert_eq!(
                player.saved_playlists, before,
                "{view:?}/{state}: an incomplete list changed a saved list"
            );
            assert!(!player.add_to_list_open);
        }
    }
}

#[test]
fn add_all_to_list_remote_schedules_one_bulk_remote_append_and_none_signed_out() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![saved("Mix", &["old"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let task = update(&mut player, Message::AddAllToListRemote("mIX".to_string()));

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-0", "song-1", "song-2"],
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
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 3, "the reply counts every appended id");
    result.as_ref().expect("the fake transport answers success");
    assert!(!player.add_to_list_open, "the panel stays closed");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = add_all_player(CurrentView::Songs);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let task = update(&mut player, Message::AddAllToListRemote("Mix".to_string()));
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-0", "song-1", "song-2"]
    );

    // Signed in but unmirrored: the local append lands, no request runs.
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let task = update(&mut player, Message::AddAllToListRemote("Mix".to_string()));
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-0", "song-1", "song-2"]
    );
    assert!(
        stub.posts().is_empty(),
        "an unmirrored list sent a remote append"
    );
}
