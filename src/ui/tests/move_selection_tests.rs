use super::*;

// `artist`, `select`, `ROW`/`PAD`, and `twenty_artists_with_row_ten_selected`
// are the shared helpers in `super`.

#[test]
fn the_chords_step_the_selection_to_the_neighbour_row() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 0);
    let order: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|a| a.name.clone())
        .collect();

    let _ = update(&mut player, Message::MoveBrowseSelectionDown);
    assert_eq!(player.artists.selected(), Some(1));
    let after: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|a| a.name.clone())
        .collect();
    assert_eq!(after, order, "the selection step reorders nothing");

    let _ = update(&mut player, Message::MoveBrowseSelectionUp);
    assert_eq!(player.artists.selected(), Some(0));
}

// Unlike the Alt row move a selection step names the showing list itself, so
// it bumps no epoch: an index-carrying press rendered before the step still
// resolves against the list.
#[test]
fn a_selection_step_bumps_no_epoch_so_rendered_presses_stay_valid() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 0);

    let _ = update(&mut player, Message::MoveBrowseSelectionDown);

    assert_eq!(player.artists.epoch, epoch);
    select(&mut player, epoch, 2);
    assert_eq!(player.artists.selected(), Some(2));
}

#[tokio::test]
async fn a_step_past_the_viewport_bottom_scrolls_the_row_into_view() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::MoveBrowseSelectionDown);

    assert_task_reveals_browse_row(
        task,
        "a step past the viewport bottom",
        5.0 * ROW,
        0.0,
        PAD + 12.0 * ROW - 5.0 * ROW,
    )
    .await;
}

#[tokio::test]
async fn a_step_within_the_viewport_does_not_scroll() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::MoveBrowseSelectionDown);

    let effects =
        browse_scroll_effects_at(task, "a step within the viewport", 100.0 * ROW, 0.0).await;

    assert!(!effects.any());
}

#[tokio::test]
async fn a_step_above_the_viewport_top_scrolls_up_to_the_row() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::MoveBrowseSelectionUp);

    assert_task_reveals_browse_row(
        task,
        "a step above the viewport top",
        5.0 * ROW,
        PAD + 10.0 * ROW,
        PAD + 9.0 * ROW,
    )
    .await;
}

#[test]
fn a_step_on_a_list_with_no_selection_is_a_no_op() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist("a")]));
    assert_no_task(update(&mut player, Message::MoveBrowseSelectionDown));
    assert_eq!(player.artists.selected(), None);
}

#[test]
fn a_step_at_the_edge_is_a_no_op_that_keeps_the_selection() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;

    select(&mut player, epoch, 0);
    assert_no_task(update(&mut player, Message::MoveBrowseSelectionUp));
    assert_eq!(player.artists.selected(), Some(0));

    select(&mut player, epoch, 2);
    assert_no_task(update(&mut player, Message::MoveBrowseSelectionDown));
    assert_eq!(player.artists.selected(), Some(2));
}

// A list that is loading or failed has no rows the bar can step over, even
// with a selection carried over from a previous list.
#[test]
fn a_step_on_a_loading_or_failed_list_is_a_no_op() {
    for failed in [false, true] {
        let (mut player, _state) = test_player();
        let _ = update(
            &mut player,
            Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
        );
        let epoch = player.artists.epoch;
        select(&mut player, epoch, 1);
        if failed {
            player.artists.error = Some("browse failed".to_string());
        } else {
            player.artists.loading = true;
        }
        assert_no_task(update(&mut player, Message::MoveBrowseSelectionDown));
        assert_eq!(player.artists.selected(), Some(1));
        assert_no_task(update(&mut player, Message::MoveBrowseSelectionUp));
        assert_eq!(player.artists.selected(), Some(1));
    }
}

// The routing matches over all eleven views; pin a second arm to a flat list
// so a refactor that drops one view falls here too.
#[test]
fn the_chords_step_the_all_songs_list_too() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let order: Vec<String> = player
        .all_songs
        .items
        .iter()
        .map(|s| s.id.clone())
        .collect();

    let epoch = player.all_songs.epoch;
    select(&mut player, epoch, order.len().saturating_sub(1));
    let _ = update(&mut player, Message::MoveBrowseSelectionUp);

    assert_eq!(player.all_songs.selected(), Some(order.len() - 2));
}

// The remote command carries the same message as the chord, so it must run the
// same one-shot step: the rows and epoch stay as they were, and nothing outside
// the showing list changes.
#[test]
fn remote_selection_steps_run_the_same_handler() {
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
    select(&mut player, epoch, 0);

    let _ = update(
        &mut player,
        crate::ipc::Command::MoveSelectionDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.artists.selected(), Some(1));
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
    assert_eq!(player.artists.epoch, epoch);

    let _ = update(
        &mut player,
        crate::ipc::Command::MoveSelectionUp
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.artists.selected(), Some(0));
    assert_eq!(artist_names(&player), ["a", "b", "c"]);
    assert_eq!(player.artists.epoch, epoch);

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
        crate::ipc::Command::MoveSelectionDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(unselected.artists.selected(), None);
    assert_eq!(unselected.artists.epoch, epoch);

    select(&mut unselected, epoch, 0);
    let _ = update(
        &mut unselected,
        crate::ipc::Command::MoveSelectionUp
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(unselected.artists.selected(), Some(0));

    select(&mut unselected, epoch, 2);
    let _ = update(
        &mut unselected,
        crate::ipc::Command::MoveSelectionDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(unselected.artists.selected(), Some(2));
    assert_eq!(artist_names(&unselected), ["a", "b", "c"]);
    assert_eq!(unselected.artists.epoch, epoch);
}
