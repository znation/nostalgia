use super::*;

// The remote `select-row` command selects the numbered row (one-based, like
// the row numbers the lists draw) and schedules only the reveal a changed
// selection needs. With the row already visible the reveal scrolls nothing, so
// the task is a no-op; the view, the rows, the songs buffer, and playback stay
// as they were. The tall viewport makes row 2 visible.
#[test]
fn remote_select_row_selects_the_numbered_row_without_opening() {
    let (mut player, state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    let order: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|a| a.name.clone())
        .collect();

    let task = update(&mut player, Message::SelectRowRemote(2));

    assert_eq!(player.artists.selected(), Some(1));
    assert_eq!(player.artists.epoch, epoch);
    let after: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|a| a.name.clone())
        .collect();
    assert_eq!(after, order, "a remote selection reorders nothing");
    assert_view(&player, CurrentView::Artists);
    assert!(player.songs.items.is_empty());
    assert!(state.blocking_lock().current_track.is_none());

    let effects = futures::executor::block_on(browse_scroll_effects_at(
        task,
        "a visible remote selection",
        100.0 * ROW,
        0.0,
    ));
    assert!(!effects.any());

    // The same shared path over a song level selects the song row without
    // playing it: the choice stays in the list, not in the songs buffer.
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let task = update(&mut player, Message::SelectRowRemote(2));

    assert_eq!(player.all_songs.selected(), Some(1));
    assert_view(&player, CurrentView::AllSongs);
    assert!(state.blocking_lock().current_track.is_none());
    let effects = futures::executor::block_on(browse_scroll_effects_at(
        task,
        "a visible song-level selection",
        100.0 * ROW,
        0.0,
    ));
    assert!(!effects.any());
}

// Selecting the row that is already selected leaves it selected and opens
// nothing, unlike a second press on the row.
#[test]
fn remote_select_row_does_not_open_the_already_selected_row() {
    let (mut player, state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 0);
    assert_eq!(player.artists.selected(), Some(0));

    for _ in 0..2 {
        assert_message_schedules_no_work(&mut player, Message::SelectRowRemote(1));
        assert_eq!(player.artists.selected(), Some(0));
        assert_view(&player, CurrentView::Artists);
        assert!(player.songs.items.is_empty());
        assert!(state.blocking_lock().current_track.is_none());
    }
}

// A row number past the rows, an empty list, and a loading or failed list
// change nothing and schedule nothing, even with a selection carried over.
#[test]
fn remote_select_row_beyond_the_rows_changes_nothing() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 1);

    assert_message_schedules_no_work(&mut player, Message::SelectRowRemote(4));
    assert_eq!(player.artists.selected(), Some(1));
    assert_view(&player, CurrentView::Artists);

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
        assert_message_schedules_no_work(&mut player, Message::SelectRowRemote(2));
        assert_eq!(player.artists.selected(), Some(1));
        assert_view(&player, CurrentView::Artists);
    }

    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ArtistsLoaded(vec![]));
    assert_message_schedules_no_work(&mut player, Message::SelectRowRemote(1));
    assert_eq!(player.artists.selected(), None);
    assert_view(&player, CurrentView::Artists);
}

// A changed selection scrolls the list only as far as needed to show the row,
// the same reveal a selection step schedules.
#[tokio::test]
async fn remote_select_row_reveals_the_selected_row() {
    let mut player = twenty_artists_with_row_ten_selected();
    let task = update(&mut player, Message::SelectRowRemote(20));

    assert_eq!(player.artists.selected(), Some(19));
    assert_task_reveals_browse_row(
        task,
        "a remote selection past the viewport bottom",
        5.0 * ROW,
        0.0,
        PAD + 20.0 * ROW - 5.0 * ROW,
    )
    .await;
}
