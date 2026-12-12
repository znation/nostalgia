//! The browse context menu's `Add to list` row and its `ADD TO LIST` panel:
//! capturing the right-clicked song, appending it to a saved list by name, the
//! refusals, and the panel's open/close state.

use super::*;

/// A saved-list fixture in stored order.
fn saved(name: &str, ids: &[&str]) -> crate::settings::SavedPlaylist {
    crate::settings::SavedPlaylist {
        name: name.to_string(),
        song_ids: ids.iter().map(|id| (*id).to_string()).collect(),
    }
}

/// A player showing three loaded song rows on `Songs` with row `index`
/// selected, the shape the context menu's `Add to list` row acts on.
fn songs_player_with_selection(index: usize) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![
        saved("Commute", &["song-a", "song-b"]),
        saved("Mid", &["song-c"]),
        saved("Evening", &["song-d"]),
    ];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index });
    (player, state)
}

#[test]
fn the_add_to_list_row_opens_the_panel_for_the_selected_song() {
    let (mut player, _state) = songs_player_with_selection(1);
    // Another transient panel is open; the append opener must replace it.
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);
    assert!(!player.browse_context_open);

    let task = update(&mut player, Message::AddToListSelected);

    assert!(player.add_to_list_open, "the panel must open");
    assert_eq!(
        player.add_to_list_songs.first().map(String::as_str),
        Some("song-1"),
        "the target must be the selected row's song"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(!player.browse_context_open, "the menu must be closed");
    assert!(!player.sort_menu_open, "another panel must be closed");
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "opening must focus and select the name box"
    );
}

#[test]
fn add_to_list_selected_is_a_noop_on_other_views_or_without_a_selection() {
    // No selection on the Songs level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let task = update(&mut player, Message::AddToListSelected);
    assert_no_task(task);
    assert!(!player.add_to_list_open, "no selection opened the panel");

    // A selected row on a non-song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![Artist {
            id: "artist-1".to_string(),
            name: "Alpha".to_string(),
            album_count: 1,
        }]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    assert_eq!(player.artists.selected(), Some(0));
    let task = update(&mut player, Message::AddToListSelected);
    assert_no_task(task);
    assert!(
        !player.add_to_list_open,
        "a non-song view opened the append panel"
    );
}

#[test]
fn add_to_list_submitted_appends_the_id_keeping_name_and_order() {
    let (mut player, _state) = songs_player_with_selection(2);
    let before = player.saved_playlists.clone();
    let _ = update(&mut player, Message::AddToListSelected);

    let _ = update(
        &mut player,
        Message::AddToListNameChanged("  mid  ".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);

    assert!(!player.add_to_list_open, "the panel must close");
    assert!(player.add_to_list_songs.is_empty(), "the target must clear");
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player.saved_playlists.len(),
        3,
        "a list was added or removed"
    );
    assert_eq!(player.saved_playlists[0], before[0], "another list changed");
    assert_eq!(player.saved_playlists[2], before[2], "another list changed");
    let target = &player.saved_playlists[1];
    assert_eq!(target.name, "Mid", "the stored name must not change");
    assert_eq!(
        target.song_ids,
        ["song-c", "song-2"],
        "the id must append last, keeping earlier ids in order"
    );
}

#[test]
fn add_to_list_submitted_appends_a_second_copy_of_an_existing_id() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-0".to_string(), "song-c".to_string()];
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mid".to_string()),
    );

    let _ = update(&mut player, Message::AddToListSubmitted);

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-0", "song-c", "song-0"],
        "a duplicate id must append a second copy"
    );
}

#[test]
fn add_to_list_submitted_refuses_blank_colon_line_break_and_unknown_names() {
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();
    let _ = update(&mut player, Message::AddToListSelected);
    let target = player.add_to_list_songs.clone();

    for (input, note) in [
        ("", crate::ui::naming::EMPTY_NAME_NOTE),
        ("Mid:Drive", crate::ui::naming::COLON_NAME_NOTE),
        ("Mid\nDrive", crate::ui::naming::LINE_BREAK_NAME_NOTE),
        ("No Such List", crate::ui::views::SAVE_LIST_NO_SUCH_NOTE),
    ] {
        let _ = update(
            &mut player,
            Message::AddToListNameChanged(input.to_string()),
        );
        let task = update(&mut player, Message::AddToListSubmitted);
        assert_no_task(task);
        assert!(player.add_to_list_open, "{input:?} closed the panel");
        assert_eq!(player.add_to_list_note, Some(note), "{input:?}");
        assert_eq!(
            player.add_to_list_songs, target,
            "{input:?} changed the captured song"
        );
        assert_eq!(
            player.saved_playlists, before,
            "{input:?} changed a saved list"
        );
    }
}

#[test]
fn add_to_list_submitted_is_a_noop_with_the_panel_closed_or_no_target() {
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();

    // The panel closed: the same name that would append does nothing.
    player.add_to_list_name = "Mid".to_string();
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, before);
    assert!(!player.add_to_list_open);

    // The panel open but with no captured song id.
    player.add_to_list_open = true;
    player.add_to_list_songs.clear();
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, before);
}

#[test]
fn closing_the_panel_clears_its_song_name_and_note() {
    let (mut player, _state) = songs_player_with_selection(1);
    let _ = update(&mut player, Message::AddToListSelected);
    player.add_to_list_name = "Mid".to_string();
    player.add_to_list_note = Some(crate::ui::naming::EMPTY_NAME_NOTE);
    assert!(!player.add_to_list_songs.is_empty());

    let task = update(&mut player, Message::CloseAddToList);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert!(player.add_to_list_songs.is_empty());
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
}

#[test]
fn add_selected_to_list_appends_the_selected_id_case_insensitively() {
    let (mut player, _state) = songs_player_with_selection(2);
    let before = player.saved_playlists.clone();

    let task = update(&mut player, Message::AddSelectedToList("mID".to_string()));

    assert_no_task(task);
    assert!(
        !player.add_to_list_open,
        "the command must not open the panel"
    );
    assert_eq!(
        player.saved_playlists.len(),
        3,
        "a list was added or removed"
    );
    assert_eq!(player.saved_playlists[0], before[0], "another list changed");
    assert_eq!(player.saved_playlists[2], before[2], "another list changed");
    assert_eq!(
        player.saved_playlists[1].name, "Mid",
        "the stored name changed"
    );
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-c", "song-2"],
        "the selected id must append last, keeping earlier ids in order"
    );
}

#[test]
fn add_selected_to_list_appends_a_second_copy_of_an_existing_id() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-0".to_string()];

    let _ = update(&mut player, Message::AddSelectedToList("Mid".to_string()));

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-0", "song-0"],
        "a duplicate id must append a second copy"
    );
}

#[test]
fn add_selected_to_list_updates_the_showing_playlists_sentinel_count() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mid", &["song-c"])];
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::AddSelectedToList("Mid".to_string()));

    let row = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Mid")
        .expect("the Playlists list must hold a sentinel row for the saved list");
    assert_eq!(
        row.song_count,
        Some(2),
        "the sentinel row must count the appended id without a refetch"
    );
    assert_eq!(
        player.playlists.items.len(),
        2,
        "no row was fetched or added"
    );
}

#[test]
fn add_selected_to_list_schedules_the_mirrored_append_when_signed_in() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![saved("Mix", &["song-9"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(&mut player, Message::AddSelectedToList("mIX".to_string()));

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

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    assert!(!player.add_to_list_open, "the panel stays closed");
}

#[test]
fn add_selected_to_list_sends_no_request_when_signed_out() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-9".to_string()];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mid".to_string(), "p.7".to_string())]);

    let task = update(&mut player, Message::AddSelectedToList("Mid".to_string()));

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-9", "song-0"],
        "the local append still lands"
    );
}

#[test]
fn add_selected_to_list_is_a_noop_for_unknown_names_other_views_or_no_selection() {
    // An unknown saved-list name.
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddSelectedToList("No Such List".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "an unknown name changed a list"
    );
    assert!(!player.add_to_list_open);

    // A selected row on a non-song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![Artist {
            id: "artist-1".to_string(),
            name: "Alpha".to_string(),
            album_count: 1,
        }]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddSelectedToList("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "another view changed a list"
    );

    // No selected row on a song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddSelectedToList("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "no selection changed a list"
    );
}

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

/// A player showing a loaded `Genres` level with the first group row selected;
/// `stepping_songs`'s `Zydeco`/`zydeco` rows group into that first row.
fn genres_player_with_selection() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["song-1"]), saved("Other", &["x"])];
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    (player, state)
}

#[test]
fn add_group_to_list_remote_appends_the_selected_groups_ids_with_the_panel_closed() {
    let (mut player, state) = genres_player_with_selection();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let before_view = player.current_view;
    let before_selection = player.genres.selected();
    let before_showing: Vec<String> = player
        .genres
        .items
        .iter()
        .map(|group| group.name.clone())
        .collect();
    let before_songs: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let before_songs_epoch = player.songs.epoch;
    let playback_before = state.blocking_lock().current_track.clone();
    let before_other = player.saved_playlists[1].clone();

    let task = update(
        &mut player,
        Message::AddGroupToListRemote("mIX".to_string()),
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-1", "song-3"],
        "the earlier id keeps its place and the group's ids follow in stored order, a duplicate adding a copy"
    );
    assert_eq!(player.saved_playlists[0].name, "Mix");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another list changed"
    );
    let row = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Mix")
        .expect("the Playlists list must hold a sentinel row for the saved list");
    assert_eq!(
        row.song_count,
        Some(3),
        "the sentinel row must count every appended id once"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(
        player.genres.selected(),
        before_selection,
        "the selection changed"
    );
    assert_eq!(
        player
            .genres
            .items
            .iter()
            .map(|group| group.name.clone())
            .collect::<Vec<_>>(),
        before_showing,
        "the showing group rows changed"
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        before_songs,
        "the shared songs list changed"
    );
    assert_eq!(player.songs.epoch, before_songs_epoch);
    assert_eq!(
        state.blocking_lock().current_track,
        playback_before,
        "playback changed"
    );
}

#[test]
fn add_group_to_list_remote_is_a_noop_off_group_levels_without_a_selection_for_empty_groups_and_for_unknown_names()
 {
    // Off `Genres`, `Years`, and `Composers`.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "off a group level the command changed a list"
    );
    assert!(
        !player.add_to_list_open,
        "off a group level the panel opened"
    );

    // No selected group row.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(stepping_songs())),
    );
    assert_eq!(player.genres.selected(), None);
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "no selection changed a list"
    );

    // A selected group with no songs.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(vec![Genre {
            name: "Empty".to_string(),
            songs: Vec::new(),
        }]),
    );
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "an empty group changed a list"
    );

    // An unknown saved-list name.
    let (mut player, _state) = genres_player_with_selection();
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("No Such List".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "an unknown name changed a list"
    );
    assert!(!player.add_to_list_open);
}

#[test]
fn add_group_to_list_remote_schedules_one_bulk_remote_append_and_none_signed_out() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    player.saved_playlists = vec![saved("Mix", &["old"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let task = update(
        &mut player,
        Message::AddGroupToListRemote("mIX".to_string()),
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-1", "song-3"],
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
    assert_eq!(*appended, 2, "the reply counts every appended id");
    result.as_ref().expect("the fake transport answers success");
    assert!(!player.add_to_list_open, "the panel stays closed");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = genres_player_with_selection();
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let task = update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-1", "song-3"]
    );
}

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

#[test]
fn options_add_to_list_opens_the_panel_for_the_current_track() {
    for by_keyboard in [false, true] {
        let (mut player, state) = songs_player_with_selection(2);
        // The playing track differs from the selected row, so the panel must
        // capture the current track, not `song-2`.
        state.blocking_lock().current_track = Some("song-1".to_string());
        let view = player.current_view;
        let rows = player.songs.items.clone();
        let selection = player.songs.selected();
        let playlists_before = player.saved_playlists.clone();
        let _ = update(&mut player, Message::ToggleSortMenu);
        player.options_visible = true;

        let context = format!("keyboard: {by_keyboard}");
        let task = if by_keyboard {
            player.options_selected = OptionsRow::ALL
                .iter()
                .position(|row| matches!(row, OptionsRow::AddToList))
                .expect("Add to list is listed in OptionsRow::ALL");
            update(&mut player, Message::OptionsActivate)
        } else {
            update(
                &mut player,
                Message::OptionsChoice(OptionsChoice::AddToList),
            )
        };

        assert!(player.add_to_list_open, "the panel must open ({context})");
        assert_eq!(
            player.add_to_list_songs,
            ["song-1"],
            "the target must be the current track, not the selected row ({context})"
        );
        assert_eq!(player.add_to_list_name, "", "the name box ({context})");
        assert_eq!(player.add_to_list_note, None, "the note ({context})");
        assert!(!player.options_visible, "the menu must close ({context})");
        assert!(
            !player.sort_menu_open,
            "another panel must close ({context})"
        );
        assert!(
            iced_runtime::task::into_stream(task).is_some(),
            "opening must focus and select the name box ({context})"
        );

        let _ = update(
            &mut player,
            Message::AddToListNameChanged("Commute".to_string()),
        );
        assert_no_task(update(&mut player, Message::AddToListSubmitted));

        assert!(!player.add_to_list_open, "the panel must close ({context})");
        assert_eq!(
            player.saved_playlists[0].song_ids,
            ["song-a", "song-b", "song-1"],
            "Save must append exactly the current track ({context})"
        );
        assert_eq!(
            player.saved_playlists[1], playlists_before[1],
            "another list changed ({context})"
        );
        assert_eq!(
            player.saved_playlists[2], playlists_before[2],
            "another list changed ({context})"
        );
        assert_eq!(player.current_view, view, "the view changed ({context})");
        assert_eq!(player.songs.items, rows, "the rows changed ({context})");
        assert_eq!(
            player.songs.selected(),
            selection,
            "the selection changed ({context})"
        );
    }
}

#[test]
fn options_add_to_list_is_a_noop_without_a_current_track_a_url_track_or_a_saved_list() {
    const URL: &str = "url:https://example.test/stream";
    let cases = [
        (None, true, "no current track"),
        (Some(URL), true, "a url stream"),
        (Some("song-1"), false, "no saved list"),
    ];
    for (current, saved_lists, context) in cases {
        let (mut player, state) = test_player();
        if saved_lists {
            player.saved_playlists = vec![saved("Commute", &["song-a"])];
        }
        state.blocking_lock().current_track = current.map(str::to_string);
        player.options_visible = true;

        assert_no_task(update(
            &mut player,
            Message::OptionsChoice(OptionsChoice::AddToList),
        ));
        assert!(!player.options_visible, "the menu must close ({context})");
        assert!(!player.add_to_list_open, "a panel opened ({context})");
        assert!(
            !player.transient_panel_open(),
            "another panel opened ({context})"
        );
    }
}
