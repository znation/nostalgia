//! Drag-reordering a song-list row: the press that starts the drag, the hover
//! that follows the cursor, the drop that commits the move, the cancel that
//! abandons it, and the epoch and view guards that keep a drag from touching a
//! list it did not start on. Messages are dispatched directly — the repo's
//! handler-family convention — the way a rendered row press or the window-level
//! pointer listener delivers them.

use super::*;

use crate::ui::handlers::browse::row_drag::RowDrag;

// A press on an unselected song row selects it and starts a drag from it: the
// drag names the showing list's epoch at press time and the pressed row, and
// the press itself schedules no work — selecting a row fetches, plays, and
// navigates nothing.
#[test]
fn a_press_on_an_unselected_song_row_starts_a_drag_from_it() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);

    let task = update(&mut player, Message::SelectRow { epoch, index: 1 });

    assert_eq!(player.row_drag, Some(RowDrag { epoch, source: 1 }));
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(
        song_ids_owned(&player.songs),
        ids,
        "the press reorders nothing"
    );
    assert_eq!(player.songs.epoch, epoch, "the press bumps no epoch");
    assert_no_task(task);
}

// A press on a non-song level starts no drag — the drag reorder exists only on
// song-level lists — and the selection behavior on those rows stays exactly
// today's `select_row`: the first press selects, the second press opens.
#[test]
fn a_press_on_a_non_song_level_starts_no_drag() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b"), artist("c")]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;

    select(&mut player, epoch, 1);
    assert_eq!(player.artists.selected(), Some(1));
    assert!(player.row_drag.is_none(), "an artist press starts no drag");

    let task = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let opened = futures::executor::block_on(task_output(task, "the second artist press"));
    assert!(
        matches!(opened, Message::ArtistSelected { epoch: e, index: 1 } if e == epoch),
        "the second press still opens the row: {opened:?}"
    );
    assert!(player.row_drag.is_none());
}

// A press and release on one row reorders nothing, bumps no epoch, and
// schedules no work — and the row's second-press-to-open still works
// afterward, because the row stays selected and the drag cleared on the drop.
#[test]
fn a_press_and_release_on_one_row_reorders_nothing_and_the_second_press_still_opens() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);

    select(&mut player, epoch, 0);
    assert_eq!(player.row_drag, Some(RowDrag { epoch, source: 0 }));

    let task = update(&mut player, Message::RowDragDrop);
    assert_no_task(task);
    assert!(player.row_drag.is_none(), "the drop clears the drag");
    assert_eq!(
        song_ids_owned(&player.songs),
        ids,
        "a same-row drop reorders nothing"
    );
    assert_eq!(player.songs.epoch, epoch, "a same-row drop bumps no epoch");
    assert_eq!(player.songs.selected(), Some(0));

    // The row is still selected, so the next press is the second press: it opens.
    let task = update(&mut player, Message::SelectRow { epoch, index: 0 });
    assert_track_selected(task, epoch, 0);
}

// A hover moves the selection to the row under the cursor without reordering,
// bumping, or scheduling work — the draw-time selection cell restyles the
// cached rows, so the drag follows the cursor with no rebuild.
#[test]
fn a_hover_moves_the_selection_without_reordering_or_scheduling_work() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);
    select(&mut player, epoch, 0);

    assert_message_schedules_no_work(&mut player, Message::RowDragHovered { epoch, index: 2 });
    assert_eq!(player.songs.selected(), Some(2));
    assert_eq!(song_ids_owned(&player.songs), ids);
    assert_eq!(player.songs.epoch, epoch);
    assert_eq!(
        player.row_drag,
        Some(RowDrag { epoch, source: 0 }),
        "the drag survives the hover"
    );
}

// A drop is equivalent, row for row, to the equivalent Alt+Down sequence from
// the same starting list: the same items, cached titles and labels, library
// permutation, and selection. The drag bumps the epoch once for the whole
// move, where the chord bumps once per press.
#[test]
fn a_drop_moves_the_pressed_row_to_the_hovered_row_exactly_like_the_alt_chords() {
    let (mut dragged, _state) = test_player();
    let _ = update(&mut dragged, Message::SongsLoaded(numbered_songs(4)));
    dragged.current_view = CurrentView::Songs;
    let epoch = dragged.songs.epoch;
    select(&mut dragged, epoch, 0);
    let _ = update(&mut dragged, Message::RowDragHovered { epoch, index: 2 });
    let _ = update(&mut dragged, Message::RowDragDrop);
    assert!(dragged.row_drag.is_none());

    let (mut stepped, _state) = test_player();
    let _ = update(&mut stepped, Message::SongsLoaded(numbered_songs(4)));
    stepped.current_view = CurrentView::Songs;
    let epoch = stepped.songs.epoch;
    select(&mut stepped, epoch, 0);
    let _ = update(&mut stepped, Message::MoveSelectedRowDown);
    let _ = update(&mut stepped, Message::MoveSelectedRowDown);

    assert_eq!(
        song_ids_owned(&dragged.songs),
        song_ids_owned(&stepped.songs)
    );
    assert_eq!(dragged.songs.titles, stepped.songs.titles);
    assert_eq!(dragged.songs.labels, stepped.songs.labels);
    assert_eq!(dragged.songs.selected(), stepped.songs.selected());
    assert_eq!(dragged.songs.selected(), Some(2));
    assert_eq!(
        dragged.songs.epoch,
        epoch + 1,
        "the drag bumps the epoch once"
    );
    assert_eq!(
        stepped.songs.epoch,
        epoch + 2,
        "the chords bump once per press"
    );
    // The same cumulative permutation: restoring either list returns library
    // order and hands back the same restored selection. The exact permutation
    // the drag's single move records is pinned by
    // `move_row_from_to_shifts_rows_cached_text_and_permutation_in_step` in
    // `src/ui/browse/tests.rs`.
    let dragged_selection = dragged.songs.restore_library_order();
    let stepped_selection = stepped.songs.restore_library_order();
    assert_eq!(dragged.songs.items, stepped.songs.items);
    assert_eq!(dragged_selection, stepped_selection);
}

// A drop scrolls the list only as far as needed to show the moved row — the
// same reveal the Alt chords schedule for a moved row past the viewport.
#[tokio::test]
async fn a_drop_reveals_the_moved_row() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(20)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    select(&mut player, epoch, 0);
    let _ = update(&mut player, Message::RowDragHovered { epoch, index: 19 });

    let task = update(&mut player, Message::RowDragDrop);

    assert_eq!(player.songs.selected(), Some(19));
    assert_task_reveals_browse_row(
        task,
        "a drop past the viewport bottom",
        5.0 * ROW,
        0.0,
        PAD + 20.0 * ROW - 5.0 * ROW,
    )
    .await;
}

// A drag whose list was replaced mid-drag — a fetch landing — is dead: the
// hover, drop, and cancel that arrive after the replacement change nothing and
// clear the drag, while the new list renders and selects normally.
#[test]
fn a_stale_epoch_clears_the_drag_and_changes_nothing() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    select(&mut player, epoch, 0);

    // A fetch lands mid-drag: the list's epoch moves past the drag's.
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    let current_epoch = player.songs.epoch;
    assert_ne!(current_epoch, epoch);
    let ids = song_ids_owned(&player.songs);
    assert_eq!(
        player.songs.selected(),
        None,
        "the reply cleared the selection"
    );

    // The rows rendered from the new list carry the new epoch, not the drag's.
    assert_message_schedules_no_work(
        &mut player,
        Message::RowDragHovered {
            epoch: current_epoch,
            index: 2,
        },
    );
    assert!(player.row_drag.is_none(), "the hover clears the stale drag");
    assert_eq!(song_ids_owned(&player.songs), ids);
    assert_eq!(
        player.songs.selected(),
        None,
        "the stale hover selects nothing"
    );

    // A press on the new list starts a fresh drag; replacing the list again
    // and dropping changes nothing on either.
    select(&mut player, current_epoch, 0);
    assert_eq!(
        player.row_drag,
        Some(RowDrag {
            epoch: current_epoch,
            source: 0
        })
    );
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    let latest_epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);
    assert_no_task(update(&mut player, Message::RowDragDrop));
    assert!(player.row_drag.is_none());
    assert_eq!(song_ids_owned(&player.songs), ids);
    assert_eq!(player.songs.epoch, latest_epoch);

    // A cancel on a drag the list has moved past changes nothing either.
    select(&mut player, latest_epoch, 1);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    let current_epoch = player.songs.epoch;
    assert_message_schedules_no_work(&mut player, Message::RowDragCancel);
    assert!(player.row_drag.is_none());
    assert_eq!(player.songs.selected(), None);
    assert_eq!(
        player.songs.epoch, current_epoch,
        "a stale cancel bumps no epoch"
    );
}

// The cursor leaving the window mid-drag is the cancel: the selection returns
// to the pressed row, no row moves, and the drag clears.
#[test]
fn a_cancel_returns_the_selection_to_the_pressed_row() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let ids = song_ids_owned(&player.songs);
    select(&mut player, epoch, 0);
    let _ = update(&mut player, Message::RowDragHovered { epoch, index: 2 });
    assert_eq!(player.songs.selected(), Some(2));

    assert_message_schedules_no_work(&mut player, Message::RowDragCancel);
    assert!(player.row_drag.is_none());
    assert_eq!(
        player.songs.selected(),
        Some(0),
        "the selection returns to the pressed row"
    );
    assert_eq!(
        song_ids_owned(&player.songs),
        ids,
        "a cancel reorders nothing"
    );
    assert_eq!(player.songs.epoch, epoch);
}

// A drag exists only on song-level lists: once the view has moved off them, a
// hover, drop, or cancel clears the drag and changes nothing, so the other
// levels' selection behavior stays exactly today's `select_row`.
#[test]
fn a_drag_ends_when_the_view_moves_off_the_song_levels() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    select(&mut player, epoch, 0);
    assert_eq!(player.row_drag, Some(RowDrag { epoch, source: 0 }));

    // The view moves to Artists while the button is still held.
    player.current_view = CurrentView::Artists;

    // A hover there clears the drag and selects nothing.
    assert_message_schedules_no_work(&mut player, Message::RowDragHovered { epoch, index: 0 });
    assert!(player.row_drag.is_none());
    assert_eq!(player.artists.selected(), None);

    // A press on the new view starts no drag, and a drop that follows it
    // reorders neither list.
    let artists_epoch = {
        let _ = update(
            &mut player,
            Message::ArtistsLoaded(vec![artist("a"), artist("b")]),
        );
        player.artists.epoch
    };
    select(&mut player, artists_epoch, 0);
    assert!(player.row_drag.is_none());
    let ids = song_ids_owned(&player.songs);
    assert_no_task(update(&mut player, Message::RowDragDrop));
    assert!(player.row_drag.is_none());
    assert_eq!(song_ids_owned(&player.songs), ids);
}

// A cancel that arrives after the view moved off the song levels clears the
// drag and changes nothing on either list. The two lists' epochs align after
// one load each, so a cancel without the off-level guard would pass the epoch
// check against the new level's list and select its row 0.
#[test]
fn a_cancel_after_the_view_moves_off_the_song_levels_clears_the_drag_and_changes_nothing() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(4)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    select(&mut player, epoch, 0);
    assert_eq!(player.row_drag, Some(RowDrag { epoch, source: 0 }));

    // The view moves to Artists while the button is still held.
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![artist("a"), artist("b")]),
    );
    player.current_view = CurrentView::Artists;
    assert_eq!(
        player.artists.epoch, epoch,
        "the two lists' epochs align, so only the off-level guard protects the new level"
    );

    assert_message_schedules_no_work(&mut player, Message::RowDragCancel);
    assert!(player.row_drag.is_none(), "the cancel clears the drag");
    assert_eq!(
        player.artists.selected(),
        None,
        "the cancel selects nothing on the new level"
    );
    assert_eq!(
        player.songs.selected(),
        Some(0),
        "the songs selection stays where the press left it"
    );
    assert_eq!(player.artists.epoch, epoch, "the cancel bumps no epoch");
}

// A drop in a saved list shown in stored order rewrites the stored ids through
// the same path the Alt+Up/Down move uses, so a reopen and the next launch
// keep the new order — the existing saved-list move tests' pattern, driven by
// the drag messages. The helper's press on row 0 started the drag; dragging it
// over row 2 and releasing lands the row there.
#[test]
fn a_dragged_saved_list_row_rewrites_its_stored_order() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        0,
    );
    let store = attach_settings_store(&mut player);
    player.apple_music_service.sign_out();
    let epoch = player.songs.epoch;
    assert_eq!(
        player.row_drag,
        Some(RowDrag { epoch, source: 0 }),
        "the helper's press started the drag"
    );

    let _ = update(&mut player, Message::RowDragHovered { epoch, index: 2 });
    let _ = update(&mut player, Message::RowDragDrop);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-0"]
    );
    assert_eq!(player.songs.selected(), Some(2));
    assert!(stub.posts().is_empty(), "a signed-out drag sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out drag removes nothing"
    );

    let snapshots = store.snapshots();
    let snapshot = snapshots.last().expect("the drag changed the stored ids");
    assert!(
        snapshot
            .to_text()
            .contains("user_playlist=Mix:song-1,song-2,song-0\n"),
        "got {:?}",
        snapshot.to_text()
    );
}
