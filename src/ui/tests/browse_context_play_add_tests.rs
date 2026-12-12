//! The browse context menu's Play and Add-to-list rows on the album, artist,
//! group, and saved-list levels, and their no-op guards.

use super::super::message::BrowseContextAction;
use super::browse_context_tests::{right_press, run_context_action, songs_view};
use super::*;

#[test]
fn a_play_album_row_closes_the_menu_and_switches_to_songs() {
    let mut player = player_in_albums();
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::PlayAlbum,
        "PlayAlbumSelected",
    );

    assert!(
        !player.browse_context_open,
        "a Play album row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Album);
    // The album fetch replaces the songs list before its reply lands, so the
    // previous album's rows cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
}

#[test]
fn a_play_artist_row_closes_the_menu_and_switches_to_songs() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::PlayArtist,
        "PlayArtistSelected",
    );

    assert!(
        !player.browse_context_open,
        "a Play artist row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    // The artist fetch replaces the songs list before its reply lands, so the
    // previous songs cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
}

#[test]
fn an_add_artist_to_list_row_closes_the_menu_and_switches_to_songs() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::AddArtistToList,
        "AddArtistToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add artist to list row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    // The artist fetch replaces the songs list before its reply lands, so the
    // previous songs cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
    assert!(!player.add_to_list_open);
}

#[test]
fn a_play_list_row_closes_the_menu_and_loads_the_playlists_songs() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    player.current_view = CurrentView::Playlists;
    let epoch = player.playlists.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let fetch = run_context_action(
        &mut player,
        BrowseContextAction::PlayList,
        "PlaySelectedPlaylist",
    );

    assert!(
        !player.browse_context_open,
        "a Play list row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Playlist);
    // The playlist fetch replaces the songs list before its reply lands, so
    // the previous list's rows cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);

    let reply = futures::executor::block_on(task_output(fetch, "load playlist songs"));
    let _play = update(&mut player, reply);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-4"],
    );
}

#[test]
fn a_play_group_row_closes_the_menu_and_switches_to_songs() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::PlayGroup,
        "PlayGroupSelected",
    );

    assert!(
        !player.browse_context_open,
        "a Play genre row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Genre);
    let ids: Vec<&str> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.as_str())
        .collect();
    assert_eq!(ids, ["song-1", "song-3"]);
    assert!(!player.songs.loading);
}

#[test]
fn an_add_group_to_list_row_opens_the_panel_for_the_selected_groups_songs() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = right_press(&mut player, epoch, 0);
    let songs_before: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let songs_epoch = player.songs.epoch;
    let playback_before = state.blocking_lock().current_track.clone();

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddGroupToList,
        "AddGroupToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add genre to list row left the menu open"
    );
    assert_view(&player, CurrentView::Genres);
    assert_eq!(
        player.genres.selected(),
        Some(0),
        "the right-clicked group must stay selected"
    );
    assert!(
        player.add_to_list_open,
        "an Add genre to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-3"],
        "the panel must carry the group's ids in stored order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        songs_before,
        "the shared songs list must be unchanged"
    );
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(
        state.blocking_lock().current_track,
        playback_before,
        "opening the panel must not change playback"
    );
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add genre to list row must run the panel opener's focus work"
    );
}

#[test]
fn an_add_group_to_list_row_is_a_no_op_off_a_group_view_with_no_selection_or_with_no_songs() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    assert_no_task(update(&mut player, Message::AddGroupToListSelected));
    assert!(
        !player.add_to_list_open,
        "off a group view the row must open nothing"
    );

    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(stepping_songs())),
    );
    assert_eq!(player.genres.selected(), None);
    assert_no_task(update(&mut player, Message::AddGroupToListSelected));
    assert!(
        !player.add_to_list_open,
        "with no selected row the row must open nothing"
    );

    let _ = update(
        &mut player,
        Message::GenresLoaded(vec![Genre {
            name: "Empty".to_string(),
            songs: Vec::new(),
        }]),
    );
    let epoch = player.genres.epoch;
    let _ = right_press(&mut player, epoch, 0);
    assert_no_task(update(&mut player, Message::AddGroupToListSelected));
    assert!(
        !player.add_to_list_open,
        "a group with no songs must open nothing"
    );
}

#[test]
fn an_add_album_to_list_row_fetches_the_album_and_opens_the_panel_for_its_songs() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let fetch = run_context_action(
        &mut player,
        BrowseContextAction::AddAlbumToList,
        "AddAlbumToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add album to list row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Album);
    // The album fetch replaces the songs list before its reply lands, so the
    // previous album's rows cannot be shown or pressed, and the panel waits
    // for the album's own songs.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
    assert!(!player.add_to_list_open);

    let reply = futures::executor::block_on(task_output(fetch, "load album songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::AlbumSongsToAddLoaded(_))
        ),
        "an Add album to list must fetch through the album append reply"
    );
    let focus = update(&mut player, reply);

    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert!(
        player.add_to_list_open,
        "the album append reply must open the panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-2", "song-3"],
        "the panel must carry every album id in album order"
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
}

#[test]
fn an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection() {
    // Off the album levels the message has no album row to fetch.
    let (mut player, state) = test_player();
    let _ = songs_view(&mut player);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];

    let task = update(&mut player, Message::AddAlbumToListSelected);

    assert_no_task(task);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_view(&player, CurrentView::Songs);
    assert_eq!(state.blocking_lock().current_track, None);

    // On an album level with no selected row there is no album to fetch.
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    assert_eq!(player.albums.selected(), None);

    let task = update(&mut player, Message::AddAlbumToListSelected);

    assert_no_task(task);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_view(&player, CurrentView::Albums);
}
