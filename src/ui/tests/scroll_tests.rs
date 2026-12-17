use super::*;

#[tokio::test]
async fn back_schedules_the_restored_list_to_the_top() {
    let mut player = player_in_albums();

    assert_task_snaps_browse_list_to_top(update(&mut player, Message::Back), "back").await;

    assert_view(&player, CurrentView::Artists);
}

#[tokio::test]
async fn back_reveals_the_parent_row_the_child_was_opened_from() {
    let mut player = twenty_artists_with_row_ten_selected();
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::ArtistSelected { epoch, index: 10 });

    let task = update(&mut player, Message::Back);
    assert_task_reveals_browse_row(
        task,
        "back to the opened artist",
        5.0 * ROW,
        PAD + 11.0 * ROW,
        PAD + 10.0 * ROW,
    )
    .await;

    assert_view(&player, CurrentView::Artists);
    assert_eq!(player.artists.selected(), Some(10));
}

#[tokio::test]
async fn back_from_a_search_still_snaps_to_the_top() {
    let mut player = twenty_artists_with_row_ten_selected();
    let _ = update(&mut player, Message::SearchChanged("echo".to_string()));
    let _ = update(&mut player, Message::SearchSubmitted);

    assert_task_snaps_browse_list_to_top(update(&mut player, Message::Back), "back from a search")
        .await;

    assert_view(&player, CurrentView::Artists);
}

#[tokio::test]
async fn back_without_a_parent_selection_still_snaps_to_the_top() {
    let (mut player, _state) = test_player();
    let names: Vec<Artist> = (0..20).map(|i| artist(&format!("a{i:02}"))).collect();
    let _ = update(&mut player, Message::ArtistsLoaded(names));
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::ArtistSelected { epoch, index: 10 });

    assert_task_snaps_browse_list_to_top(
        update(&mut player, Message::Back),
        "back without a parent selection",
    )
    .await;

    assert_view(&player, CurrentView::Artists);
    assert_eq!(player.artists.selected(), None);
}

// The eight arms that open a fresh browse list must each batch the
// snap-to-top scroll with their fetch; dropping one leaves that navigation
// (or search) showing the previous list's scroll offset.
#[tokio::test]
async fn every_browse_navigation_batches_a_snap_to_top_task() {
    let (mut player, _state) = test_player();
    player.artists.items = vec![sample_artist()];
    assert_task_snaps_browse_list_to_top(
        update(&mut player, Message::ArtistSelected { epoch: 0, index: 0 }),
        "artist selection",
    )
    .await;

    let (mut player, _state) = test_player();
    player.albums.items = vec![sample_album()];
    assert_task_snaps_browse_list_to_top(
        update(&mut player, Message::AlbumSelected { epoch: 0, index: 0 }),
        "album selection",
    )
    .await;

    let (mut player, _state) = test_player();
    player.playlists.items = vec![sample_playlist()];
    assert_task_snaps_browse_list_to_top(
        update(
            &mut player,
            Message::PlaylistSelected { epoch: 0, index: 0 },
        ),
        "playlist selection",
    )
    .await;

    let (mut player, _state) = test_player();
    assert_task_snaps_browse_list_to_top(update(&mut player, Message::ShowAllSongs), "all songs")
        .await;

    let (mut player, _state) = test_player();
    assert_task_snaps_browse_list_to_top(update(&mut player, Message::ShowAllAlbums), "all albums")
        .await;

    let (mut player, _state) = test_player();
    assert_task_snaps_browse_list_to_top(update(&mut player, Message::ShowPlaylists), "playlists")
        .await;

    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SearchChanged("echo".to_string()));
    assert_task_snaps_browse_list_to_top(update(&mut player, Message::SearchSubmitted), "search")
        .await;

    let (mut player, _state) = test_player();
    assert_task_snaps_browse_list_to_top(update(&mut player, Message::ReloadLibrary), "reload")
        .await;
}

// The Top button only asks iced to snap the browse scrollable back to its
// first row; it must leave the view and the shared playback state alone.
#[test]
fn scroll_browse_to_top_schedules_a_scroll_task() {
    let (mut player, state) = test_player();

    futures::executor::block_on(assert_task_snaps_browse_list_to_top(
        update(&mut player, Message::ScrollBrowseToTop),
        "top",
    ));

    assert_view(&player, CurrentView::Artists);
    assert!(state.blocking_lock().current_track.is_none());
    assert!(!state.blocking_lock().is_playing);
}

// The End key only asks iced to snap the browse scrollable to its last row;
// it must leave the view and the shared playback state alone.
#[test]
fn scroll_browse_to_bottom_schedules_a_scroll_task() {
    let (mut player, state) = test_player();

    futures::executor::block_on(assert_task_snaps_browse_list_to_end(
        update(&mut player, Message::ScrollBrowseToBottom),
        "bottom",
    ));

    assert_view(&player, CurrentView::Artists);
    assert!(state.blocking_lock().current_track.is_none());
    assert!(!state.blocking_lock().is_playing);
}

// The Page Up and Page Down keys only ask iced to scroll the browse list by
// one fixed page, relative to its current offset; they must leave the view and
// the shared playback state alone.
#[test]
fn scroll_browse_page_keys_schedule_page_sized_scrolls() {
    let (mut player, state) = test_player();

    futures::executor::block_on(assert_task_scrolls_browse_list_by(
        update(&mut player, Message::ScrollBrowsePageDown),
        "page down",
        BROWSE_PAGE_HEIGHT,
    ));
    assert_view(&player, CurrentView::Artists);
    assert!(state.blocking_lock().current_track.is_none());
    assert!(!state.blocking_lock().is_playing);

    futures::executor::block_on(assert_task_scrolls_browse_list_by(
        update(&mut player, Message::ScrollBrowsePageUp),
        "page up",
        -BROWSE_PAGE_HEIGHT,
    ));
    assert_view(&player, CurrentView::Artists);
    assert!(state.blocking_lock().current_track.is_none());
    assert!(!state.blocking_lock().is_playing);
}

// A remote scroll reaches the same message the keys and the Top button
// publish; it must schedule the same iced scroll and leave the showing list's
// rows, its selection, the view, and playback alone.
#[test]
fn remote_scroll_commands_schedule_the_showing_lists_scrolls() {
    use crate::ipc::Command;

    let (mut player, state) = test_player();
    player.artists.items = vec![sample_artist()];
    let _ = update(&mut player, Message::ArtistSelected { epoch: 0, index: 0 });
    let rows = player.albums.items.clone();
    let selection = player.albums.selected();

    futures::executor::block_on(assert_task_snaps_browse_list_to_top(
        update(
            &mut player,
            Command::ScrollTop
                .message()
                .expect("action commands map to a player message"),
        ),
        "remote scroll-top",
    ));
    futures::executor::block_on(assert_task_snaps_browse_list_to_end(
        update(
            &mut player,
            Command::ScrollBottom
                .message()
                .expect("action commands map to a player message"),
        ),
        "remote scroll-bottom",
    ));
    futures::executor::block_on(assert_task_scrolls_browse_list_by(
        update(
            &mut player,
            Command::ScrollPageDown
                .message()
                .expect("action commands map to a player message"),
        ),
        "remote scroll-page-down",
        BROWSE_PAGE_HEIGHT,
    ));
    futures::executor::block_on(assert_task_scrolls_browse_list_by(
        update(
            &mut player,
            Command::ScrollPageUp
                .message()
                .expect("action commands map to a player message"),
        ),
        "remote scroll-page-up",
        -BROWSE_PAGE_HEIGHT,
    ));

    assert_view(&player, CurrentView::Albums);
    assert_eq!(player.albums.items, rows);
    assert_eq!(player.albums.selected(), selection);
    assert!(state.blocking_lock().current_track.is_none());
    assert!(!state.blocking_lock().is_playing);
}

// A pressed row is already in view, so the direct-press path deliberately
// leaves the list where it is.
#[test]
fn a_row_press_does_not_scroll_the_list() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    player.current_view = CurrentView::Songs;

    futures::executor::block_on(assert_task_scrolls_nothing(
        update(&mut player, Message::TrackSelected { epoch: 0, index: 1 }),
        "row press",
    ));
}
