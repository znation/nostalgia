//! The `ADD TO LIST` panel's whole-list submit, its one mirrored request, the failure repair,
//! and the album- and artist-append remote replies that append the fetched ids.

use super::*;

// `Add all to list` on a signed-in mirrored list sends one request carrying
// every showing id in order; the settled success changes no state.
#[test]
fn a_signed_in_bulk_append_posts_every_id_in_one_request() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let _ = update(&mut player, Message::AddAllToListSelected);
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1"]);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"],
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
    assert_eq!(*appended, 2);
    result.as_ref().expect("the fake transport answers success");

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.7"),
        "a successful bulk append changes no recorded id"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-0", "type": "songs"},
            {"id": "song-1", "type": "songs"}
        ]),
        "the one request must list the appended ids in showing order"
    );
}

// A bulk append to an unmirrored list, or from a signed-out player, stays
// local: no POST is issued and the submit schedules no sync task.
#[test]
fn a_bulk_append_to_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let _ = update(&mut player, Message::AddAllToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"]
    );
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
    let _ = update(&mut player, Message::AddAllToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"]
    );
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
}

// An album-level append opens the panel for the fetched album's ids and
// submits them through the same bulk path as `Add all to list`, in album
// order; signed out it stays local.
#[test]
fn an_album_append_panel_submits_every_album_id_in_order() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let _ = update(
        &mut player,
        Message::AlbumSongsToAddLoaded(numbered_songs(2)),
    );
    assert!(player.add_to_list_open, "the reply must open the panel");
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1"]);
    assert_eq!(player.add_to_list_name, "");
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"],
        "the earlier id stays first, then the album ids in album order"
    );

    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the album append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 2);
    result.as_ref().expect("the fake transport answers success");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-0", "type": "songs"},
            {"id": "song-1", "type": "songs"}
        ]),
        "the one request must list the album ids in order"
    );

    // Signed out, even a mirrored list stays local: no POST and no task.
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let _ = update(
        &mut player,
        Message::AlbumSongsToAddLoaded(numbered_songs(2)),
    );
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"]
    );
}

// A group-level append opens the panel for the selected group's ids and
// submits them through the same bulk path as `Add all to list`, in the group's
// stored order.
#[test]
fn a_group_append_panel_submits_every_group_id_in_order() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Genres;
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(numbered_songs(2))),
    );
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });

    let _ = update(&mut player, Message::AddGroupToListSelected);
    assert!(
        player.add_to_list_open,
        "the group add row must open the panel"
    );
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1"]);
    assert_eq!(player.add_to_list_name, "");
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"],
        "the earlier id stays first, then the group ids in stored order"
    );

    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the group append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 2);
    result.as_ref().expect("the fake transport answers success");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-0", "type": "songs"},
            {"id": "song-1", "type": "songs"}
        ]),
        "the one request must list the group ids in stored order"
    );
}

// The bulk report names the saved list, the appended count, and the cause, so
// a failed whole-list append is diagnosable from stderr alone.
#[test]
fn bulk_append_failure_report_names_the_list_count_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::bulk_append_failure_report("Mix", 3, &err),
        "appending 3 songs to saved playlist \"Mix\" failed: HTTP 403: Forbidden"
    );
}

// A failed bulk append resyncs the mirrored list's copy once from the stored
// ids, the same repair a failed one-id append makes.
#[test]
fn a_failed_bulk_append_resyncs_the_mirrored_lists_copy_once() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec![
            "song-9".to_string(),
            "song-0".to_string(),
            "song-1".to_string(),
        ],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let local_ids = player.saved_playlists[0].song_ids.clone();

    let task = handlers::save_list::saved_list_bulk_append_synced(
        &mut player,
        "Mix",
        2,
        Err(crate::apple_music::AppleMusicError::new(
            "the request failed",
        )),
    );

    let reply = futures::executor::block_on(task_output(task, "bulk append failure resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("a failed bulk append must schedule the copy resync, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &local_ids, "the replacement holds the stored ids");
    assert_eq!(old_id, "p.7");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));
    assert_eq!(
        stub.posts().len(),
        1,
        "one create makes the replacement, so the failure resyncs once"
    );
}

// A remote album append's reply appends every fetched id, in album order,
// after the list's earlier ids, without opening the panel or touching the
// showing view, its rows, or another saved list.
#[test]
fn an_album_append_remote_reply_appends_every_album_id_in_order() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Commute".to_string(),
            song_ids: vec!["song-9".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Other".to_string(),
            song_ids: vec!["song-8".to_string()],
        },
    ];
    player.current_view = CurrentView::Songs;
    player.songs.items = second_album_songs();
    let before_view = player.current_view;
    let before_songs = player.songs.items.clone();
    let before_other = player.saved_playlists[1].clone();
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "commute".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the earlier id keeps its place and the album ids follow in album order"
    );
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another saved list changed"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(player.songs.items, before_songs, "the showing rows changed");
}

// A song already in the list appends another copy, exactly as the panel's bulk
// append does; an empty reply changes nothing.
#[test]
fn an_album_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: vec!["song-2".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an id already in the list must append another copy in album order"
    );

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session,
            songs: Vec::new(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an empty reply appended something"
    );
}

// A reply whose named list was renamed away, or whose session no longer
// matches the player's, appends nothing: both are checked at reply time.
#[test]
fn an_album_append_remote_reply_drops_a_renamed_list_or_a_changed_session() {
    // The list was renamed while the fetch was in flight, so the reply's old
    // name matches nothing.
    let (mut player, _state, _stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Drive".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9"]);

    // The player signed out while the fetch was in flight.
    player.saved_playlists[0].name = "Commute".to_string();
    player.apple_music_service.sign_out();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9"],
        "a reply from a superseded session appended something"
    );
}

// A signed-in mirrored list receives one bulk append carrying every album id;
// a signed-out player or an unmirrored list schedules no request.
#[test]
fn an_album_append_remote_reply_mirrors_one_bulk_request() {
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "mIX".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the album append must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 3, "the reply counts every album id");
    result.as_ref().expect("the fake transport answers success");
    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-1", "type": "songs"},
            {"id": "song-2", "type": "songs"},
            {"id": "song-3", "type": "songs"}
        ]),
        "the one request must list the album ids in order"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );

    // Signed in but unmirrored: the local append lands, no request runs.
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );
    assert!(
        stub.posts().is_empty(),
        "an unmirrored list sent a remote append"
    );
}

// A remote artist append's reply appends every fetched id, in the artist
// fetch's album order, after the list's earlier ids, without opening the panel
// or touching the showing view, its rows, or another saved list.
#[test]
fn an_artist_append_remote_reply_appends_every_artist_id_in_order() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Morning Drive".to_string(),
            song_ids: vec!["song-9".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Other".to_string(),
            song_ids: vec!["song-8".to_string()],
        },
    ];
    player.current_view = CurrentView::Songs;
    player.songs.items = second_album_songs();
    let before_view = player.current_view;
    let before_songs = player.songs.items.clone();
    let before_other = player.saved_playlists[1].clone();
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "morning drive".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the earlier id keeps its place and the fetched ids follow in order"
    );
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another saved list changed"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(player.songs.items, before_songs, "the showing rows changed");
}

// An artist id already in the list appends another copy, preserving the
// artist fetch's order; an empty reply changes nothing.
#[test]
fn an_artist_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-2".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an id already in the list must append another copy in order"
    );

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session,
            songs: Vec::new(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an empty reply appended something"
    );
}

// An artist reply whose named list was renamed away, or whose session no
// longer matches the player's, appends nothing: both are checked at reply time.
#[test]
fn an_artist_append_remote_reply_drops_a_renamed_list_or_a_changed_session() {
    // The list was renamed while the fetch was in flight, so the reply's old
    // name matches nothing.
    let (mut player, _state, _stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Drive".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9"]);

    // The player signed out while the fetch was in flight.
    player.saved_playlists[0].name = "Morning Drive".to_string();
    player.apple_music_service.sign_out();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9"],
        "a reply from a superseded session appended something"
    );
}

// A signed-in mirrored list receives one bulk append carrying every artist id;
// a signed-out player or an unmirrored list schedules no request.
#[test]
fn an_artist_append_remote_reply_mirrors_one_bulk_request() {
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "mIX".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the artist append must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 3, "the reply counts every fetched id");
    result.as_ref().expect("the fake transport answers success");
    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-1", "type": "songs"},
            {"id": "song-2", "type": "songs"},
            {"id": "song-3", "type": "songs"}
        ]),
        "the one request must list the fetched ids in order"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );

    // Signed in but unmirrored: the local append lands, no request runs.
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );
    assert!(
        stub.posts().is_empty(),
        "an unmirrored list sent a remote append"
    );
}
