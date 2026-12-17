//! Reordering saved lists: the Playlists context menu's move rows and
//! their remote `move-list-*` twins.

use super::*;

// The Playlists context menu's `Move list down` and `Move list up` rows swap
// the selected saved list with its stored neighbour, rebuild the sentinel rows,
// and keep the moved row selected at its new position. The other stored lists,
// their ids, the library row, and the remote ids are untouched.
#[test]
fn move_selected_saved_list_swaps_neighbours_and_keeps_the_moved_row_selected() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Alpha".to_string(), "p.1".to_string()),
        ("Beta".to_string(), "p.2".to_string()),
        ("Gamma".to_string(), "p.3".to_string()),
    ]);
    let library_row = player.playlists.items[0].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });

    let task = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_no_task(task);

    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Gamma", "Beta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Gamma", "Beta"]);
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.selected(), Some(3));
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([
            ("Alpha".to_string(), "p.1".to_string()),
            ("Beta".to_string(), "p.2".to_string()),
            ("Gamma".to_string(), "p.3".to_string()),
        ])
    );

    let task = update(&mut player, Message::MoveSelectedSavedListUp);
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Beta", "Gamma"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Beta", "Gamma"]);
    assert_eq!(player.playlists.selected(), Some(2));
}

// The Playlists context menu's `Move list to top` and `Move list to bottom`
// rows move the selected saved list to the stored edge, shift the lists it
// passes, and keep the moved row selected at the edge. Every other list keeps
// its ids, position order, and remote id; the view and playback are unchanged.
#[test]
fn move_selected_saved_list_to_edges_shifts_and_reselects() {
    let (mut player, state) = player_showing_playlists(&["Alpha", "Beta", "Gamma", "Delta"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Alpha".to_string(), "p.1".to_string()),
        ("Beta".to_string(), "p.2".to_string()),
        ("Gamma".to_string(), "p.3".to_string()),
        ("Delta".to_string(), "p.4".to_string()),
    ]);
    let library_row = player.playlists.items[0].clone();
    let ids: std::collections::BTreeMap<String, Vec<String>> = player
        .saved_playlists
        .iter()
        .map(|saved| (saved.name.clone(), saved.song_ids.clone()))
        .collect();
    let remotes = player.saved_playlist_remotes.clone();
    let playback = state.blocking_lock().current_track.clone();

    // Gamma is the third saved list; its row follows the library row.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(&mut player, Message::MoveSelectedSavedListToTop);
    assert_no_task(task);

    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Beta", "Delta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Gamma", "Alpha", "Beta", "Delta"]);
    assert_eq!(player.playlists.selected(), Some(1));
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.saved_playlist_remotes, remotes);
    assert_eq!(
        player
            .saved_playlists
            .iter()
            .map(|saved| (saved.name.clone(), saved.song_ids.clone()))
            .collect::<std::collections::BTreeMap<_, _>>(),
        ids
    );
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(state.blocking_lock().current_track, playback);

    // Beta is now the third saved list again; move it to the bottom.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(&mut player, Message::MoveSelectedSavedListToBottom);
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Delta", "Beta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Gamma", "Alpha", "Delta", "Beta"]);
    assert_eq!(player.playlists.selected(), Some(4));
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.saved_playlist_remotes, remotes);
    assert_eq!(
        player
            .saved_playlists
            .iter()
            .map(|saved| (saved.name.clone(), saved.song_ids.clone()))
            .collect::<std::collections::BTreeMap<_, _>>(),
        ids
    );
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(state.blocking_lock().current_track, playback);
}

// The remote `move-list-up`/`move-list-down` commands reach the same Playlists
// move rows: the selected saved list swaps with its stored neighbour and stays
// selected, and no task is scheduled.
#[test]
fn remote_move_list_commands_reorder_the_selected_saved_list() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    let library_row = player.playlists.items[0].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });

    let task = update(
        &mut player,
        crate::ipc::Command::MoveListDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_no_task(task);

    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Gamma", "Beta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Gamma", "Beta"]);
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.selected(), Some(3));

    let task = update(
        &mut player,
        crate::ipc::Command::MoveListUp
            .message()
            .expect("action commands map to a player message"),
    );
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Beta", "Gamma"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Beta", "Gamma"]);
    assert_eq!(player.playlists.selected(), Some(2));
}

// The remote `move-list-to-top`/`move-list-to-bottom` commands reach the same
// edge moves as the Playlists menu rows, including the index-1 and len-2 moves
// whose menu rows the one-place rows cover, and keep the moved row selected.
#[test]
fn remote_move_list_to_edge_commands_shift_and_reselect() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma", "Delta"]);
    let library_row = player.playlists.items[0].clone();

    // Gamma moves to the top.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Beta", "Delta"]);
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.selected(), Some(1));

    // Beta moves to the bottom.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Delta", "Beta"]);
    assert_eq!(player.playlists.selected(), Some(4));

    // Alpha sits at index 1; its to-top move still changes the order even
    // though the menu hides that row behind Move list up.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Gamma", "Delta", "Beta"]);
    assert_eq!(player.playlists.selected(), Some(1));
}

// The remote edge-move commands are no-ops off the Playlists view, on a library
// playlist row, with no selection, at the requested edge, with a lone saved
// list, and while the Playlists rows are not in stored order.
#[test]
fn remote_move_list_to_edge_commands_are_noops_off_playlists_at_edges_and_out_of_order() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma", "Delta"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();

    // No selection: a freshly loaded Playlists list has none.
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), None);

    // A library playlist row has no saved list to move.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(0));

    // The first saved row is already at the top, the last already at the
    // bottom.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
    let _ = update(&mut player, Message::SelectRow { epoch, index: 4 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(4));

    // Another view has no saved-list sentinel.
    player.current_view = CurrentView::Songs;
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    player.current_view = CurrentView::Playlists;

    // Sorting the Playlists rows leaves neither stored-order edge.
    let _ = update(&mut player, Message::SortBrowse);
    let sorted_index = player
        .playlists
        .items
        .iter()
        .position(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the sorted Playlists rows must keep a saved-list sentinel");
    let sorted_epoch = player.playlists.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: sorted_epoch,
            index: sorted_index,
        },
    );
    let sorted_rows = player.playlists.items.clone();
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, sorted_rows);
    assert_eq!(player.playlists.selected(), Some(sorted_index));

    // A lone saved list is both edges already.
    let (mut player, _state) = player_showing_playlists(&["Alpha"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
}

// The remote move-list commands are no-ops on a library playlist row, an edge
// saved row, a lone saved list, and a sorted Playlists list, like the local
// move rows.
#[test]
fn remote_move_list_commands_are_noops_without_a_saved_neighbour() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;

    // A library playlist row has no saved list to move.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListUp
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(0));

    // The first saved row has nothing above it, the last nothing below.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListUp
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(3));

    // Sorting the Playlists rows leaves neither stored-order side.
    let _ = update(&mut player, Message::SortBrowse);
    let sorted_index = player
        .playlists
        .items
        .iter()
        .position(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the sorted Playlists rows must keep a saved-list sentinel");
    let sorted_epoch = player.playlists.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: sorted_epoch,
            index: sorted_index,
        },
    );
    let sorted_rows = player.playlists.items.clone();
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListUp
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, sorted_rows);
    assert_eq!(player.playlists.selected(), Some(sorted_index));

    // A lone saved list has no neighbour on either side.
    let (mut player, _state) = player_showing_playlists(&["Alpha"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListUp
            .message()
            .expect("action commands map to a player message"),
    );
    let _ = update(
        &mut player,
        crate::ipc::Command::MoveListDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
}

// A move is a no-op on a library playlist row, an edge saved row, a lone saved
// list, and any Playlists order other than the stored one.
#[test]
fn move_selected_saved_list_is_a_noop_without_a_neighbour_or_in_stored_order() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;

    // A library playlist row has no saved list to move.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(0));

    // The first saved row has nothing above it.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));

    // The last saved row has nothing below it.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(3));

    // Sorting the Playlists rows leaves neither stored-order side. The sort
    // drops the selection, so select a sentinel again and drive both moves.
    let _ = update(&mut player, Message::SortBrowse);
    let sorted_index = player
        .playlists
        .items
        .iter()
        .position(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the sorted Playlists rows must keep a saved-list sentinel");
    let sorted_epoch = player.playlists.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: sorted_epoch,
            index: sorted_index,
        },
    );
    let sorted_rows = player.playlists.items.clone();
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, sorted_rows);
    assert_eq!(player.playlists.selected(), Some(sorted_index));

    // A lone saved list has no neighbour on either side.
    let (mut player, _state) = player_showing_playlists(&["Alpha"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
}
