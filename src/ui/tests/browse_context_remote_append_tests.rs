//! The remote `add-album-to-list` and `add-artist-to-list` commands fetch the
//! selected row's songs without changing the view, report a failed or timed-out
//! fetch, no-op off the level or without a usable row or name, and drop a reply
//! after Back or another view.

use super::browse_context_tests::{album_list_mut, songs_view};
use super::*;

#[test]
fn a_remote_album_append_fetches_the_selected_album_without_changing_the_view() {
    for view in [
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
    ] {
        let (mut player, state) = test_player();
        player.saved_playlists = vec![crate::settings::SavedPlaylist {
            name: "Commute".to_string(),
            song_ids: Vec::new(),
        }];
        player.current_view = view;
        let list = album_list_mut(&mut player, &view);
        list.items = vec![sample_album()];
        let epoch = list.epoch;
        let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
        let before_view = player.current_view;
        let before_selection = album_list_mut(&mut player, &view).selected();
        assert_eq!(before_selection, Some(0), "the test must select a row");
        let before_rows: Vec<String> = album_list_mut(&mut player, &view)
            .items
            .iter()
            .map(|album| album.id.clone())
            .collect();
        let before_songs: Vec<String> = player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect();

        let task = update(
            &mut player,
            Message::AddAlbumToListRemote("commute".to_string()),
        );

        assert_eq!(
            player.current_view, before_view,
            "{view:?}: the view changed"
        );
        assert_eq!(
            album_list_mut(&mut player, &view).selected(),
            before_selection,
            "{view:?}: the selection changed"
        );
        assert_eq!(
            album_list_mut(&mut player, &view)
                .items
                .iter()
                .map(|album| album.id.clone())
                .collect::<Vec<_>>(),
            before_rows,
            "{view:?}: the showing rows changed"
        );
        assert_eq!(
            player
                .songs
                .items
                .iter()
                .map(|song| song.id.clone())
                .collect::<Vec<_>>(),
            before_songs,
            "{view:?}: the songs list changed"
        );
        assert!(!player.add_to_list_open, "{view:?}: the panel opened");
        assert_eq!(
            state.blocking_lock().current_track,
            None,
            "{view:?}: the command started playback"
        );

        let reply = futures::executor::block_on(task_output(task, "load album songs"));
        let Message::AlbumSongsToAddRemoteLoaded {
            name,
            session,
            songs,
        } = &reply
        else {
            panic!(
                "{view:?}: the command must fetch through the remote album reply, got {reply:?}"
            );
        };
        assert_eq!(
            name, "commute",
            "{view:?}: the reply names the requested list"
        );
        assert_eq!(
            session,
            &player.apple_music_service.session(),
            "{view:?}: the reply carries the session the fetch was issued under"
        );
        assert_ids(
            songs,
            |song| song.id.as_str(),
            &["song-1", "song-2", "song-3"],
        );
        assert!(
            !player.add_to_list_open,
            "{view:?}: the reply opened the panel"
        );
    }
}

#[test]
fn a_remote_artist_append_fetches_the_selected_artist_without_changing_the_view() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let before_rows: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|artist| artist.id.clone())
        .collect();
    assert_eq!(
        player.artists.selected(),
        Some(0),
        "the test must select a row"
    );
    assert!(player.songs.items.is_empty());

    let task = update(
        &mut player,
        Message::AddArtistToListRemote("morning drive".to_string()),
    );

    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "the command changed the view"
    );
    assert_eq!(
        player.artists.selected(),
        Some(0),
        "the command changed the selection"
    );
    assert_eq!(
        player
            .artists
            .items
            .iter()
            .map(|artist| artist.id.clone())
            .collect::<Vec<_>>(),
        before_rows,
        "the showing rows changed"
    );
    assert!(
        player.songs.items.is_empty(),
        "the command stored songs in the songs list"
    );
    assert!(
        !player.songs.loading,
        "the command marked the songs list loading"
    );
    assert!(!player.add_to_list_open, "the panel opened");
    assert_eq!(
        state.blocking_lock().current_track,
        None,
        "the command started playback"
    );

    let reply = futures::executor::block_on(task_output(task, "load artist songs"));
    let Message::ArtistSongsToAddRemoteLoaded {
        name,
        session,
        songs,
    } = &reply
    else {
        panic!("the command must fetch through the remote artist reply, got {reply:?}");
    };
    assert_eq!(name, "morning drive", "the reply names the requested list");
    assert_eq!(
        session,
        &player.apple_music_service.session(),
        "the reply carries the session the fetch was issued under"
    );
    // artist-1's two albums in library order: album-1's three songs, then
    // album-2's one.
    assert_ids(
        songs,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4"],
    );
    assert!(!player.add_to_list_open, "the reply opened the panel");
}

/// A signed-in player over a REST transport whose every request fails, so a
/// remote append's fetch reaches its failure arm instead of the sample
/// library's answer.
fn signed_in_failing_player() -> (WinampPlayer, StubTransport) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::failing("library lookup down");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (WinampPlayer::new(state, service), stub)
}

// A failed remote album append used to map its error to an empty song list, so
// the command was indistinguishable from an album with no songs and nothing
// reached stderr. The failure must instead come back as the explicit
// `RemoteSongsToAddFailed` reply naming the list, the album, and the cause,
// while still appending nothing.
#[test]
fn a_failed_remote_album_append_fetch_is_reported_not_an_empty_album() {
    let (mut player, stub) = signed_in_failing_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(
        &mut player,
        Message::AddAlbumToListRemote("Commute".to_string()),
    );
    let reply = futures::executor::block_on(task_output(task, "fetch the remote album append"));
    let Message::RemoteSongsToAddFailed { report } = &reply else {
        panic!("a failed append fetch must report, not look like an empty album: {reply:?}");
    };
    assert!(
        !stub.calls().is_empty(),
        "the command must attempt the album fetch"
    );
    assert!(
        report.contains("Commute")
            && report.contains("album-1")
            && report.contains("library lookup down"),
        "the report must name the saved list, the album, and the cause: {report}"
    );
    assert!(
        player.saved_playlists[0].song_ids.is_empty(),
        "a failed fetch must append nothing"
    );
    assert!(!player.add_to_list_open, "the reply opened the panel");
}

// The artist twin: a failed artist fetch must not look like an artist whose
// albums hold no songs.
#[test]
fn a_failed_remote_artist_append_fetch_is_reported_not_an_empty_artist() {
    let (mut player, stub) = signed_in_failing_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(
        &mut player,
        Message::AddArtistToListRemote("morning drive".to_string()),
    );
    let reply = futures::executor::block_on(task_output(task, "fetch the remote artist append"));
    let Message::RemoteSongsToAddFailed { report } = &reply else {
        panic!("a failed append fetch must report, not look like an empty artist: {reply:?}");
    };
    assert!(
        !stub.calls().is_empty(),
        "the command must attempt the artist fetch"
    );
    assert!(
        report.contains("morning drive")
            && report.contains("artist-1")
            && report.contains("library lookup down"),
        "the report must name the saved list, the artist, and the cause: {report}"
    );
    assert!(
        player.saved_playlists[0].song_ids.is_empty(),
        "a failed fetch must append nothing"
    );
    assert!(!player.add_to_list_open, "the reply opened the panel");
}

// The two failure tests above drive a returned error through the real fetch.
// The fetch is also bounded by `FETCH_TIMEOUT`, and the timeout arm must
// report through `RemoteSongsToAddFailed` too rather than load an empty song
// list, which is the indistinguishable-from-no-songs failure the reply
// exists to prevent. Waiting out the real 30-second bound is not a unit test,
// so this pins the shared mapping the album and artist commands both use:
// a returned error and a timeout each build the failure reply naming the
// context, the timeout one naming its bound.
#[test]
fn a_remote_songs_to_add_reply_maps_an_error_and_a_timeout_to_the_report() {
    use crate::apple_music::AppleMusicError;
    use crate::ui::handlers::browse::selection::remote_songs_to_add_reply;

    fn loaded(songs: Vec<Song>) -> Message {
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session: None,
            songs,
        }
    }

    let context = "adding album \"First Record\" (id \"album-1\") songs to saved list \"Commute\"";

    match remote_songs_to_add_reply(context, Some(Ok(vec![sample_song()])), loaded) {
        Message::AlbumSongsToAddRemoteLoaded {
            name,
            session,
            songs,
        } => {
            assert_eq!(name, "Commute");
            assert!(session.is_none());
            assert_eq!(songs.len(), 1);
            assert_eq!(songs[0].id, "song-1");
        }
        other => panic!("a successful fetch must reply with the songs, got {other:?}"),
    }

    match remote_songs_to_add_reply(
        context,
        Some(Err(AppleMusicError::new("library lookup down"))),
        loaded,
    ) {
        Message::RemoteSongsToAddFailed { report } => assert_eq!(
            report,
            "music-library fetch failed (adding album \"First Record\" (id \"album-1\") songs to saved list \"Commute\"): library lookup down"
        ),
        other => panic!("a failed fetch must report its cause, got {other:?}"),
    }

    match remote_songs_to_add_reply(context, None, loaded) {
        Message::RemoteSongsToAddFailed { report } => assert_eq!(
            report,
            "music-library fetch failed (adding album \"First Record\" (id \"album-1\") songs to saved list \"Commute\"); timed out after 30s"
        ),
        other => panic!("a timed-out fetch must report, not load an empty list, got {other:?}"),
    }
}

#[test]
fn a_remote_album_append_is_a_no_op_off_the_album_levels_with_no_row_or_an_unknown_name() {
    // Off the album levels there is no album row to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    let _ = songs_view(&mut player);

    assert_no_task(update(
        &mut player,
        Message::AddAlbumToListRemote("Commute".to_string()),
    ));

    // On an album level with no selected row there is no album to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    assert_eq!(player.albums.selected(), None);

    assert_no_task(update(
        &mut player,
        Message::AddAlbumToListRemote("Commute".to_string()),
    ));

    // An unknown name is rejected before the album fetch is issued.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    assert_no_task(update(
        &mut player,
        Message::AddAlbumToListRemote("No Such List".to_string()),
    ));
    assert_eq!(player.current_view, CurrentView::Albums);
    assert_eq!(player.albums.selected(), Some(0));
}

#[test]
fn a_remote_artist_append_is_a_no_op_off_artists_with_no_row_or_an_unknown_name() {
    // Off Artists there is no artist row to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    let _ = songs_view(&mut player);

    assert_no_task(update(
        &mut player,
        Message::AddArtistToListRemote("Morning Drive".to_string()),
    ));

    // On Artists with no selected row there is no artist to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    assert_eq!(player.artists.selected(), None);

    assert_no_task(update(
        &mut player,
        Message::AddArtistToListRemote("Morning Drive".to_string()),
    ));

    // An unknown name is rejected before the artist fetch is issued.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    assert_no_task(update(
        &mut player,
        Message::AddArtistToListRemote("No Such List".to_string()),
    ));
    assert_eq!(player.current_view, CurrentView::Artists);
    assert_eq!(player.artists.selected(), Some(0));
}

#[test]
fn an_album_append_reply_after_back_or_another_view_opens_no_panel() {
    // A reply that lands after Back or another view replaced the Songs view is
    // dropped even though the songs list still holds its generation.
    let (mut player, _state) = test_player();
    player.songs.items = stepping_songs();
    let issued = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Artists;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::AlbumSongsToAddLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert!(!player.add_to_list_open, "a late reply must open no panel");
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );

    // A newer request for the same list supersedes the reply even while the
    // Songs view is still showing: the stale reply stores nothing.
    let (mut player, _state) = test_player();
    player.songs.items = stepping_songs();
    let stale = player.songs.begin_fetch().issued();
    let _current = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Songs;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued: stale,
            session: 0,
            reply: Box::new(Message::AlbumSongsToAddLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert!(!player.add_to_list_open, "a stale reply must open no panel");
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
}
