use super::*;

// `artist`, `select`, and the `ROW`/`PAD` scroll-geometry constants are the
// shared helpers in `super`.

#[test]
fn move_down_swaps_a_song_with_the_next_and_bumps_the_epoch() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    let old_epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);
    let titles = player.songs.titles.clone();
    let labels = player.songs.labels.clone();
    select(&mut player, old_epoch, 0);

    let _ = update(&mut player, Message::MoveSelectedRowDown);

    let got = song_ids_owned(&player.songs);
    assert_eq!(got[0], ids[1]);
    assert_eq!(got[1], ids[0]);
    assert_eq!(
        player.songs.titles[..2],
        [titles[1].clone(), titles[0].clone()]
    );
    assert_eq!(
        player.songs.labels[..2],
        [labels[1].clone(), labels[0].clone()]
    );
    assert_eq!(player.songs.selected(), Some(1));
    assert_ne!(player.songs.epoch, old_epoch);
    select(&mut player, old_epoch, 2);
    assert_eq!(player.songs.selected(), Some(1));
}

#[test]
fn two_moves_up_carry_an_artist_up_two_places() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 2);

    let _ = update(&mut player, Message::MoveSelectedRowUp);
    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(artist_names(&player), ["c", "a", "b"]);
    assert_eq!(player.artists.selected(), Some(0));
}

#[test]
fn back_restores_a_moved_artists_list_to_library_order() {
    let mut player = player_in_albums();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 1);
    let _ = update(&mut player, Message::MoveSelectedRowDown);
    assert_eq!(artist_names(&player), ["a", "c", "b"]);
    player.current_view = CurrentView::Albums;

    let _ = update(&mut player, Message::Back);

    assert_view(&player, CurrentView::Artists);
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
}

// The Artists list caches only its album-count labels, not its titles, so a
// move takes the labels-only path. A move that carried the labels on the same
// condition as the titles would leave every artist showing a neighbour's
// count. Pin the alignment through a move and through Back's restore.
#[test]
fn a_moved_artist_keeps_its_cached_album_label_and_back_restores_it() {
    let mut player = player_in_albums();
    let artist = |id: &str, name: &str, album_count: usize| Artist {
        id: id.to_string(),
        name: name.to_string(),
        album_count,
    };
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![
            artist("banana", "banana", 0),
            artist("apple", "Apple", 2),
            artist("cherry", "cherry", 1),
        ]),
    );
    assert_eq!(player.artists.labels, ["", "2 albums", "1 album"]);
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 0);

    let _ = update(&mut player, Message::MoveSelectedRowDown);

    assert_eq!(artist_names(&player), ["Apple", "banana", "cherry"]);
    assert_eq!(
        player.artists.labels,
        ["2 albums", "", "1 album"],
        "each moved artist row keeps its own cached album count"
    );
    assert_eq!(player.artists.selected(), Some(1));

    player.current_view = CurrentView::Albums;
    let _ = update(&mut player, Message::Back);

    assert_eq!(artist_names(&player), ["banana", "Apple", "cherry"]);
    assert_eq!(
        player.artists.labels,
        ["", "2 albums", "1 album"],
        "Back restores each artist's own cached album count"
    );
}

#[test]
fn a_move_leaves_the_view_and_the_other_lists_alone() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 0);
    let songs_epoch = player.songs.epoch;

    let _ = update(&mut player, Message::MoveSelectedRowDown);

    assert_view(&player, CurrentView::Artists);
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(artist_names(&player), ["b", "a"]);
}

// `twenty_artists_with_row_ten_selected` is the shared fixture in `super`.

#[tokio::test]
async fn a_move_past_the_viewport_bottom_scrolls_the_row_into_view() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::MoveSelectedRowDown);

    assert_task_reveals_browse_row(
        task,
        "a move past the viewport bottom",
        5.0 * ROW,
        0.0,
        PAD + 12.0 * ROW - 5.0 * ROW,
    )
    .await;
}

#[tokio::test]
async fn a_move_within_the_viewport_does_not_scroll() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::MoveSelectedRowDown);

    let effects =
        browse_scroll_effects_at(task, "a move within the viewport", 100.0 * ROW, 0.0).await;

    assert!(!effects.any());
}

#[tokio::test]
async fn a_move_above_the_viewport_top_scrolls_up_to_the_row() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::MoveSelectedRowUp);

    assert_task_reveals_browse_row(
        task,
        "a move above the viewport top",
        5.0 * ROW,
        PAD + 12.0 * ROW,
        PAD + 9.0 * ROW,
    )
    .await;
}

#[test]
fn a_no_op_move_schedules_no_task() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist("a")]));
    assert_no_task(update(&mut player, Message::MoveSelectedRowDown));
}

// A move records its swap in the saved library permutation, so a later
// reorder composes with it. Back must still undo both.
#[test]
fn back_restores_library_order_after_a_move_then_a_reverse() {
    let mut player = player_in_albums();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 0);
    let _ = update(&mut player, Message::MoveSelectedRowDown);
    assert_eq!(artist_names(&player), ["b", "a", "c"]);
    let _ = update(&mut player, Message::ReverseBrowse);
    assert_eq!(artist_names(&player), ["c", "a", "b"]);
    player.current_view = CurrentView::Albums;

    let _ = update(&mut player, Message::Back);

    assert_eq!(artist_names(&player), ["a", "b", "c"]);
}

// A row already at the list's edge cannot move past it: the order, the
// selection, and the epoch stay as they were, so rendered presses stay valid.
#[test]
fn a_move_past_either_edge_changes_nothing() {
    let mut player = player_in_albums();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;

    select(&mut player, epoch, 0);
    let _ = update(&mut player, Message::MoveSelectedRowUp);
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
    assert_eq!(player.artists.selected(), Some(0));
    assert_eq!(player.artists.epoch, epoch);

    select(&mut player, epoch, 2);
    let _ = update(&mut player, Message::MoveSelectedRowDown);
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
    assert_eq!(player.artists.selected(), Some(2));
    assert_eq!(player.artists.epoch, epoch);
}

// A list that is loading or failed keeps its order even with a row selected.
#[test]
fn a_move_on_a_loading_or_failed_list_changes_nothing() {
    for failed in [false, true] {
        let mut player = player_in_albums();
        let _ = update(
            &mut player,
            Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
        );
        player.current_view = CurrentView::Artists;
        let epoch = player.artists.epoch;
        select(&mut player, epoch, 1);
        if failed {
            player.artists.error = Some("offline".to_string());
        } else {
            player.artists.loading = true;
        }

        let _ = update(&mut player, Message::MoveSelectedRowDown);
        let _ = update(&mut player, Message::MoveSelectedRowUp);

        assert_eq!(artist_names(&player), ["a", "b", "c"], "failed={failed}");
        assert_eq!(player.artists.selected(), Some(1), "failed={failed}");
        assert_eq!(player.artists.epoch, epoch, "failed={failed}");
    }
}

// The edge move carries the selection all the way to the list's first or last
// row in one press, keeping the row's cached title and label beside it and
// the selection on the moved row.
#[test]
fn an_edge_move_carries_the_selected_row_to_each_edge() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    let old_epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);
    let titles = player.songs.titles.clone();
    select(&mut player, old_epoch, 2);

    let _ = update(&mut player, Message::MoveSelectedRowToTop);

    let got = song_ids_owned(&player.songs);
    assert_eq!(got, [ids[2].clone(), ids[0].clone(), ids[1].clone()]);
    assert_eq!(
        player.songs.titles,
        [titles[2].clone(), titles[0].clone(), titles[1].clone()]
    );
    assert_eq!(player.songs.selected(), Some(0));
    assert_ne!(player.songs.epoch, old_epoch);

    let moved_epoch = player.songs.epoch;
    select(&mut player, moved_epoch, 0);
    let _ = update(&mut player, Message::MoveSelectedRowToBottom);
    let got = song_ids_owned(&player.songs);
    assert_eq!(got, [ids[0].clone(), ids[1].clone(), ids[2].clone()]);
    assert_eq!(player.songs.selected(), Some(2));
    assert_ne!(player.songs.epoch, moved_epoch);
}

// A held-key repeat after an edge move presses a row already at the edge, so
// the second message changes nothing.
#[test]
fn a_second_edge_move_after_the_first_changes_nothing() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 1);
    let _ = update(&mut player, Message::MoveSelectedRowToTop);
    assert_eq!(artist_names(&player), ["b", "a", "c"]);

    let _ = update(&mut player, Message::MoveSelectedRowToTop);

    assert_eq!(artist_names(&player), ["b", "a", "c"]);
    assert_eq!(player.artists.selected(), Some(0));
}

// Sort, an edge move, and Back's restore compose: the parent list returns to
// library order with every row intact.
#[test]
fn back_restores_library_order_after_a_sort_then_an_edge_move() {
    let mut player = player_in_albums();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("banana"), artist("apple"), artist("cherry")]),
    );
    player.current_view = CurrentView::Artists;
    let _ = update(&mut player, Message::SortBrowse);
    assert_eq!(artist_names(&player), ["apple", "banana", "cherry"]);
    // Sort bumps the epoch the selection must carry.
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 2);
    let _ = update(&mut player, Message::MoveSelectedRowToTop);
    assert_eq!(artist_names(&player), ["cherry", "apple", "banana"]);
    player.current_view = CurrentView::Albums;

    let _ = update(&mut player, Message::Back);

    assert_view(&player, CurrentView::Artists);
    assert_eq!(artist_names(&player), ["banana", "apple", "cherry"]);
}

#[test]
fn an_edge_move_leaves_the_view_and_the_other_lists_alone() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 1);
    let songs_epoch = player.songs.epoch;

    let _ = update(&mut player, Message::MoveSelectedRowToTop);

    assert_view(&player, CurrentView::Artists);
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(artist_names(&player), ["b", "a", "c"]);
}

// Nothing selected, already at the target edge, loading, or failed: no edge
// move changes anything or bumps the epoch, on either side.
#[test]
fn an_edge_move_with_nothing_to_do_changes_nothing() {
    for edge_message in [
        Message::MoveSelectedRowToTop,
        Message::MoveSelectedRowToBottom,
    ] {
        let mut player = player_in_albums();
        let _ = update(
            &mut player,
            Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
        );
        player.current_view = CurrentView::Artists;
        let epoch = player.artists.epoch;

        assert_no_task(update(&mut player, edge_message)); // no selection
        select(&mut player, epoch, 0);
        let _ = update(&mut player, Message::MoveSelectedRowToTop);
        assert_eq!(artist_names(&player), ["a", "b", "c"]);
        assert_eq!(player.artists.epoch, epoch);
        select(&mut player, epoch, 2);
        let _ = update(&mut player, Message::MoveSelectedRowToBottom);
        assert_eq!(artist_names(&player), ["a", "b", "c"]);
        assert_eq!(player.artists.epoch, epoch);

        select(&mut player, epoch, 1);
        player.artists.loading = true;
        let _ = update(&mut player, Message::MoveSelectedRowToTop);
        player.artists.loading = false;
        player.artists.error = Some("offline".to_string());
        let _ = update(&mut player, Message::MoveSelectedRowToBottom);
        assert_eq!(artist_names(&player), ["a", "b", "c"]);
        assert_eq!(
            (player.artists.epoch, player.artists.selected()),
            (epoch, Some(1))
        );
    }
}

// The four remote row-move commands map to the same messages as the Alt
// chords, so a remote press runs the existing one-shot handler: it reorders
// only the showing list, keeps the moved row selected, and leaves the view,
// the search state, the other lists, and the current track alone. A press
// without a selection or repeated at an edge changes nothing.
#[test]
fn remote_row_moves_run_the_same_handlers() {
    let (mut player, state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    player.current_view = CurrentView::Artists;
    player.search_query = "echo".to_string();
    player.search_active = true;
    state.blocking_lock().current_track = Some("song-2".to_string());
    let state_before = format!("{:?}", *state.blocking_lock());
    let songs_epoch = player.songs.epoch;
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 2);

    let _ = update(
        &mut player,
        crate::ipc::Command::MoveRowUp
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(artist_names(&player), ["a", "c", "b"]);
    assert_eq!(player.artists.selected(), Some(1));

    let _ = update(
        &mut player,
        crate::ipc::Command::MoveRowDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
    assert_eq!(player.artists.selected(), Some(2));

    let _ = update(
        &mut player,
        crate::ipc::Command::MoveRowToTop
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(artist_names(&player), ["c", "a", "b"]);
    assert_eq!(player.artists.selected(), Some(0));

    let _ = update(
        &mut player,
        crate::ipc::Command::MoveRowToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
    assert_eq!(player.artists.selected(), Some(2));

    assert_view(&player, CurrentView::Artists);
    assert_eq!(player.search_query, "echo");
    assert!(player.search_active);
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(format!("{:?}", *state.blocking_lock()), state_before);

    let (mut unselected, _state) = test_player();
    let _ = update(
        &mut unselected,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = unselected.artists.epoch;
    let _ = update(
        &mut unselected,
        crate::ipc::Command::MoveRowUp
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(artist_names(&unselected), ["a", "b", "c"]);
    assert_eq!(unselected.artists.epoch, epoch);
    assert_eq!(unselected.artists.selected(), None);

    select(&mut unselected, epoch, 0);
    let _ = update(
        &mut unselected,
        crate::ipc::Command::MoveRowToTop
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(artist_names(&unselected), ["a", "b", "c"]);
    assert_eq!(unselected.artists.epoch, epoch);
    assert_eq!(unselected.artists.selected(), Some(0));
}
