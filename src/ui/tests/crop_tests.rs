//! The context menu's `Crop` row: keeping only the selected row of the shared
//! songs buffer, with Delete's one-shot rules and saved-list persistence.

use super::super::message::BrowseContextAction;
use super::*;

fn song_ids(list: &BrowseList<Song>) -> Vec<&str> {
    list.items.iter().map(|song| song.id.as_str()).collect()
}

fn saved_list(name: &str, ids: &[&str]) -> crate::settings::SavedPlaylist {
    crate::settings::SavedPlaylist {
        name: name.to_string(),
        song_ids: ids.iter().map(|id| id.to_string()).collect(),
    }
}

fn saved_ids(saved: &crate::settings::SavedPlaylist) -> Vec<&str> {
    saved.song_ids.iter().map(String::as_str).collect()
}

/// The sentinel Playlists row for `name`, or `None` before the Playlists
/// list has loaded.
fn sentinel_song_count(player: &WinampPlayer, name: &str) -> Option<usize> {
    player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name.eq_ignore_ascii_case(name))
        .and_then(|row| row.song_count)
}

#[test]
fn crop_keeps_only_the_selected_row_at_the_top_and_selected() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::CropBrowse);

    assert_eq!(song_ids(&player.songs), ["song-2"]);
    assert_eq!(
        player.songs.selected(),
        Some(0),
        "the kept row must stay selected at the top"
    );
    assert_ne!(player.songs.epoch, epoch);
    assert_eq!(player.current_view, CurrentView::Songs);
    // A press rendered before the crop carries the old epoch and must not
    // select a row of the shortened list.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    assert_eq!(player.songs.selected(), Some(0));
}

#[test]
fn the_remote_crop_command_crops_like_the_context_menu_row() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, crate::ipc::Command::Crop.message());

    assert_eq!(song_ids(&player.songs), ["song-2"]);
    assert_eq!(player.songs.selected(), Some(0));
    assert_ne!(player.songs.epoch, epoch);
    assert_eq!(player.current_view, CurrentView::Songs);
}

#[test]
fn the_context_menu_lists_crop_after_remove_and_choosing_it_crops() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 1 });
    assert!(player.browse_context_open);

    let task = update(
        &mut player,
        Message::BrowseContextAction(BrowseContextAction::Crop),
    );
    let message = futures::executor::block_on(task_output(task, "Crop row"));
    assert_eq!(format!("{message:?}"), "CropBrowse");
    let _ = update(&mut player, message);

    assert!(
        !player.browse_context_open,
        "the Crop row left the menu open"
    );
    assert_eq!(song_ids(&player.songs), ["song-2"]);
    assert_eq!(player.songs.selected(), Some(0));
}

#[test]
fn crop_leaves_playback_and_the_played_history_alone() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::TrackSelected { epoch, index: 0 });
    {
        let mut shared = state.blocking_lock();
        shared.current_track = Some("song-1".to_string());
        shared.is_playing = true;
    }
    let generation = player
        .plays_generation
        .load(std::sync::atomic::Ordering::SeqCst);
    let _ = update(
        &mut player,
        Message::TrackPlayed {
            generation,
            committed: true,
        },
    );
    let songs_before = player.played_songs.newest_first_ids();
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::CropBrowse);

    assert_eq!(song_ids(&player.songs), ["song-2"]);
    let shared = state.blocking_lock();
    assert_eq!(shared.current_track.as_deref(), Some("song-1"));
    assert!(shared.is_playing);
    assert_eq!(
        player.played_songs.newest_first_ids(),
        songs_before,
        "the played history changed with the crop"
    );
    assert_eq!(
        player.now_playing_label(shared.current_track.as_deref()),
        "One"
    );
}

#[test]
fn crop_of_a_saved_lists_songs_shortens_and_reopens_that_list() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![
        saved_list("Morning Drive", &["song-1", "song-2", "song-3"]),
        saved_list("Evening Drive", &["song-2", "song-3"]),
    ];
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::UserPlaylist("Morning Drive".to_string());
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::CropBrowse);

    assert_eq!(song_ids(&player.songs), ["song-2"]);
    assert_eq!(saved_ids(&player.saved_playlists[0]), ["song-2"]);
    assert_eq!(
        saved_ids(&player.saved_playlists[1]),
        ["song-2", "song-3"],
        "a different saved list changed"
    );
    assert_eq!(
        sentinel_song_count(&player, "Morning Drive"),
        Some(1),
        "the Playlists row must read one song"
    );

    // Reopening the list resolves its shortened stored ids into the songs
    // buffer: the one kept song is what the user sees.
    let task = handlers::save_list::open_saved_list(&mut player, "Morning Drive");
    let message = futures::executor::block_on(task_output(task, "reopen"));
    let _ = update(&mut player, message);
    assert_eq!(player.current_view, CurrentView::Songs);
    assert_eq!(song_ids(&player.songs), ["song-2"]);
}

#[test]
fn crop_of_a_duplicated_saved_id_stores_a_single_id() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved_list("Morning Drive", &["song-1", "song-1"])];
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::UserPlaylist("Morning Drive".to_string());
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![
            stepping_songs()[0].clone(),
            stepping_songs()[0].clone(),
        ]),
    );
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::CropBrowse);

    assert_eq!(song_ids(&player.songs), ["song-1"]);
    assert_eq!(saved_ids(&player.saved_playlists[0]), ["song-1"]);
}

#[test]
fn crop_outside_a_saved_list_keeps_every_saved_lists_ids() {
    for origin in [
        SongsOrigin::Album,
        SongsOrigin::Playlist,
        SongsOrigin::Artist,
        SongsOrigin::Genre,
        SongsOrigin::Year,
        SongsOrigin::Composer,
        SongsOrigin::UserPlaylist("Morning Drive".to_string()),
    ] {
        let origin_name = format!("{origin:?}");
        let (mut player, _state) = test_player();
        player.saved_playlists = vec![saved_list("Morning Drive", &["song-1", "song-2", "song-3"])];
        player.current_view = CurrentView::Songs;
        player.songs_origin = origin;
        // A search result over a saved list is not that saved list either.
        let saved_list_origin = matches!(
            player.songs_origin,
            SongsOrigin::UserPlaylist(ref name) if name == "Morning Drive"
        );
        player.search_active = saved_list_origin;
        let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
        let epoch = player.songs.epoch;
        let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

        let _ = update(&mut player, Message::CropBrowse);

        assert_eq!(song_ids(&player.songs), ["song-2"], "{origin_name}");
        assert_eq!(
            saved_ids(&player.saved_playlists[0]),
            ["song-1", "song-2", "song-3"],
            "{origin_name} changed a saved list"
        );
    }
}

#[test]
fn crop_without_a_selection_on_one_row_or_while_loading_or_failed_is_a_noop() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let epoch = player.songs.epoch;

    // Nothing selected.
    let _ = update(&mut player, Message::CropBrowse);
    assert_eq!(song_ids(&player.songs), ["song-1", "song-2", "song-3"]);
    assert_eq!(player.songs.selected(), None);
    assert_eq!(player.songs.epoch, epoch);

    // A one-row list.
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![stepping_songs()[0].clone()]),
    );
    let one_row_epoch = player.songs.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: one_row_epoch,
            index: 0,
        },
    );
    let _ = update(&mut player, Message::CropBrowse);
    assert_eq!(song_ids(&player.songs), ["song-1"]);
    assert_eq!(player.songs.selected(), Some(0));
    assert_eq!(player.songs.epoch, one_row_epoch);

    // A loading list.
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let loading_epoch = player.songs.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: loading_epoch,
            index: 1,
        },
    );
    player.songs.loading = true;
    let _ = update(&mut player, Message::CropBrowse);
    player.songs.loading = false;
    assert_eq!(song_ids(&player.songs), ["song-1", "song-2", "song-3"]);
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(player.songs.epoch, loading_epoch);

    // A failed list.
    player.songs.fail("boom".to_string());
    let failed_epoch = player.songs.epoch;
    let _ = update(&mut player, Message::CropBrowse);
    assert!(player.songs.items.is_empty());
    assert_eq!(player.songs.epoch, failed_epoch);
}

#[test]
fn crop_is_a_noop_on_every_view_but_the_shared_songs_buffer() {
    for view in [
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllSongs,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::RecentlyPlayed,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        let view_name = format!("{view:?}");
        let (mut player, _state) = test_player();
        player.current_view = CurrentView::Songs;
        let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
        let epoch = player.songs.epoch;
        let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
        player.current_view = view;

        let _ = update(&mut player, Message::CropBrowse);

        assert_eq!(
            song_ids(&player.songs),
            ["song-1", "song-2", "song-3"],
            "{view_name} cropped the songs list"
        );
        assert_eq!(player.songs.selected(), Some(1), "{view_name}");
        assert_eq!(player.songs.epoch, epoch, "{view_name} bumped the epoch");
    }
}
