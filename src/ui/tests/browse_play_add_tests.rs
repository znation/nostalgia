//! Tests for the actions a browse selection starts: Play album, Play artist,
//! Play list, Open, and Add artist to list, including stale replies and no-ops.

use super::*;

#[test]
fn play_album_loads_the_albums_songs_and_plays_the_first() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });

    let task = update(&mut player, Message::PlayAlbumSelected);
    let reply = futures::executor::block_on(task_output(task, "load album songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::AlbumPlaybackLoaded(_))
        ),
        "a Play album must fetch through the album playback reply"
    );
    let play = update(&mut player, reply);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Album);

    let completion = futures::executor::block_on(task_output(play, "play first album song"));
    assert!(
        matches!(
            completion,
            Message::TrackPlayed {
                committed: true,
                ..
            }
        ),
        "the first album song's play must commit"
    );
    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing, "the album play must start playing");
}

#[test]
fn play_album_from_each_album_list_fetches_that_albums_songs() {
    for view in [
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
    ] {
        let (mut player, _state) = test_player();
        player.current_view = view;
        let epoch = match view {
            CurrentView::Albums => {
                player.albums.items = vec![sample_album()];
                player.albums.epoch
            }
            CurrentView::AllAlbums => {
                player.all_albums.items = vec![sample_album()];
                player.all_albums.epoch
            }
            CurrentView::RecentlyAdded => {
                player.recently_added.items = vec![sample_album()];
                player.recently_added.epoch
            }
            other => panic!("{other:?} is not an album level"),
        };
        let origin = match view {
            CurrentView::Albums => SongsOrigin::Album,
            CurrentView::AllAlbums => SongsOrigin::AllAlbums,
            CurrentView::RecentlyAdded => SongsOrigin::RecentlyAdded,
            other => panic!("{other:?} is not an album level"),
        };
        let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });

        let task = update(&mut player, Message::PlayAlbumSelected);
        let reply = futures::executor::block_on(task_output(task, "load album songs"));
        assert!(
            matches!(
                &reply,
                Message::BrowseReply { reply, .. }
                    if matches!(reply.as_ref(), Message::AlbumPlaybackLoaded(_))
            ),
            "{view:?} must fetch through the album playback reply"
        );
        assert_view(&player, CurrentView::Songs);
        assert_eq!(player.songs_origin, origin, "{view:?}");
    }
}

#[test]
fn play_album_with_no_songs_plays_nothing() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Songs;
    let issued = player.songs.begin_fetch().issued();

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::AlbumPlaybackLoaded(Vec::new())),
        },
    );

    assert_no_task(task);
    assert!(player.songs.items.is_empty());
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn a_play_album_reply_after_leaving_songs_is_dropped() {
    let (mut player, state) = test_player();
    player.songs.items = stepping_songs();
    let issued = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Artists;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::AlbumPlaybackLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn play_artist_loads_every_album_song_in_order_and_plays_the_first() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(&mut player, Message::PlayArtistSelected);
    let reply = futures::executor::block_on(task_output(task, "load artist songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::ArtistPlaybackLoaded(_))
        ),
        "a Play artist must fetch through the artist playback reply"
    );
    let play = update(&mut player, reply);
    // artist-1's two albums in library order: album-1's three songs, then
    // album-2's one.
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4"],
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);

    let completion = futures::executor::block_on(task_output(play, "play first artist song"));
    assert!(
        matches!(
            completion,
            Message::TrackPlayed {
                committed: true,
                ..
            }
        ),
        "the first artist song's play must commit"
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );

    let _ = update(&mut player, Message::Back);
    assert_view(&player, CurrentView::Artists);
    assert_eq!(
        player.artists.selected(),
        Some(0),
        "Back must keep the artist row selected"
    );
}

#[test]
fn play_artist_is_a_no_op_off_artists_or_with_no_selected_row() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];

    // No selected row: nothing to play.
    assert_message_schedules_no_work(&mut player, Message::PlayArtistSelected);
    assert_view(&player, CurrentView::Artists);

    // A selected artist row while another view shows is still not the Artists
    // view's press, so it schedules nothing and changes no view.
    let epoch = player.artists.epoch;
    assert!(player.artists.select_row(epoch, 0).is_some());
    player.current_view = CurrentView::Albums;
    assert_message_schedules_no_work(&mut player, Message::PlayArtistSelected);
    assert_view(&player, CurrentView::Albums);
    assert!(state.blocking_lock().current_track.is_none());
}

#[test]
fn play_artist_with_no_songs_plays_nothing() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Artists;
    let mut artist = sample_artist();
    artist.id = "artist-3".to_string();
    artist.name = "Mono Tones".to_string();
    player.artists.items = vec![artist];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(&mut player, Message::PlayArtistSelected);
    let reply = futures::executor::block_on(task_output(task, "load artist songs"));
    let next = update(&mut player, reply);

    assert_no_task(next);
    assert!(player.songs.items.is_empty());
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn an_artist_playback_reply_after_leaving_songs_is_dropped() {
    let (mut player, state) = test_player();
    player.songs.items = stepping_songs();
    let issued = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Artists;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::ArtistPlaybackLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn add_artist_to_list_loads_every_album_song_and_opens_the_panel_for_them() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![saved_playlist("Morning Drive", &[])];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(&mut player, Message::AddArtistToListSelected);

    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
    assert!(!player.add_to_list_open);

    let reply = futures::executor::block_on(task_output(task, "load artist songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::ArtistSongsToAddLoaded(_))
        ),
        "an Add artist to list must fetch through the artist append reply"
    );
    let focus = update(&mut player, reply);
    // artist-1's two albums in library order: album-1's three songs, then
    // album-2's one.
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4"],
    );
    assert!(
        player.add_to_list_open,
        "the artist append reply must open the panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-2", "song-3", "song-4"],
        "the panel must carry every artist id in album order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(focus).is_some(),
        "opening the panel must run its focus work"
    );
    let state = state.blocking_lock();
    assert_eq!(
        state.current_track, None,
        "the append must not start a track"
    );
    assert!(!state.is_playing, "the append must not start playback");
    drop(state);

    let _ = update(&mut player, Message::Back);
    assert_view(&player, CurrentView::Artists);
    assert_eq!(
        player.artists.selected(),
        Some(0),
        "Back must keep the artist row selected"
    );
}

#[test]
fn add_artist_to_list_with_no_songs_opens_no_panel_and_plays_nothing() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Artists;
    let mut artist = sample_artist();
    artist.id = "artist-3".to_string();
    artist.name = "Mono Tones".to_string();
    player.artists.items = vec![artist];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(&mut player, Message::AddArtistToListSelected);
    let reply = futures::executor::block_on(task_output(task, "load artist songs"));
    let next = update(&mut player, reply);

    assert_no_task(next);
    assert!(player.songs.items.is_empty());
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn an_artist_songs_to_add_reply_after_leaving_songs_is_dropped() {
    let (mut player, state) = test_player();
    player.songs.items = stepping_songs();
    let issued = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Artists;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::ArtistSongsToAddLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn add_artist_to_list_is_a_no_op_off_artists_or_with_no_selected_row() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];

    // No selected row: nothing to fetch.
    assert_message_schedules_no_work(&mut player, Message::AddArtistToListSelected);
    assert_view(&player, CurrentView::Artists);

    // A selected artist row while another view shows is still not the Artists
    // view's press, so it schedules nothing and changes no view.
    let epoch = player.artists.epoch;
    assert!(player.artists.select_row(epoch, 0).is_some());
    player.current_view = CurrentView::Albums;
    assert_message_schedules_no_work(&mut player, Message::AddArtistToListSelected);
    assert_view(&player, CurrentView::Albums);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert!(state.blocking_lock().current_track.is_none());
}

#[test]
fn play_list_loads_the_library_playlists_songs_and_plays_the_first() {
    let (mut player, state) = test_player();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    player.current_view = CurrentView::Playlists;
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });

    let task = update(&mut player, Message::PlaySelectedPlaylist);
    let reply = futures::executor::block_on(task_output(task, "load playlist songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::PlaylistPlaybackLoaded(_))
        ),
        "a Play list must fetch through the playlist playback reply"
    );
    let play = update(&mut player, reply);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-4"],
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Playlist);

    let completion = futures::executor::block_on(task_output(play, "play first playlist song"));
    assert!(
        matches!(
            completion,
            Message::TrackPlayed {
                committed: true,
                ..
            }
        ),
        "the first playlist song's play must commit"
    );
    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing, "the playlist play must start playing");
}

#[test]
fn open_playlist_still_loads_without_playing() {
    let (mut player, state) = test_player();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    player.current_view = CurrentView::Playlists;
    let epoch = player.playlists.epoch;

    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 0 });
    let reply = futures::executor::block_on(task_output(task, "open playlist songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::SongsLoaded(_))
        ),
        "Open must keep the plain songs reply"
    );
    let play = update(&mut player, reply);
    assert_no_task(play);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-4"],
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn a_playlist_play_reply_after_leaving_songs_is_dropped() {
    let (mut player, state) = test_player();
    player.songs.items = stepping_songs();
    let issued = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Playlists;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::PlaylistPlaybackLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert_eq!(state.blocking_lock().current_track, None);
}
