//! Sort panel keyboard row navigation driven through `update`: the Up/Down
//! clamp over the panel's drawn rows, the reset when it opens, and the
//! activation parity of every row — including `Close` — with the row's own
//! mouse message.

use super::browse_context_tests::songs_view;
use super::*;
use crate::ui::views::sort_rows_for;

/// The showing song list's ids, in order — the parity comparison's subject.
fn song_ids(player: &WinampPlayer) -> Vec<String> {
    player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect()
}

/// The row count the panel draws over the songs level: the field rows plus
/// the trailing `Close` row, whose highlight index is the field rows' count.
fn songs_panel_last_index() -> usize {
    sort_rows_for(&CurrentView::Songs).len()
}

// Up holds the first row and Down walks to the last row — `Close`, whose
// index is the field rows' count — clamping at both ends, over a song list
// whose panel carries Title, Artist, Album, Track #, and Length rows.
#[test]
fn sort_menu_up_and_down_clamp_at_the_first_and_last_row() {
    let (mut player, _state) = test_player();
    songs_view(&mut player);
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);
    assert_eq!(player.sort_menu_selected, 0);

    let _ = update(&mut player, Message::SortMenuSelectionUp);
    assert_eq!(player.sort_menu_selected, 0, "Up at the first row holds it");

    let last = songs_panel_last_index();
    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::SortMenuSelectionDown);
    }
    assert_eq!(player.sort_menu_selected, last, "Down clamps at Close");

    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::SortMenuSelectionUp);
    }
    assert_eq!(player.sort_menu_selected, 0, "Up clamps at the first row");
}

// Closing and reopening starts the highlight over, even when a previous open
// of a differently shaped menu left an index behind.
#[test]
fn sort_menu_reopening_starts_the_highlight_at_the_first_row() {
    let (mut player, _state) = test_player();
    songs_view(&mut player);
    let _ = update(&mut player, Message::ToggleSortMenu);
    let _ = update(&mut player, Message::SortMenuSelectionDown);
    let _ = update(&mut player, Message::SortMenuSelectionDown);
    assert_eq!(player.sort_menu_selected, 2);

    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(!player.sort_menu_open);
    // A stale index, as the song levels' longer panel could leave behind.
    player.sort_menu_selected = 7;
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);
    assert_eq!(player.sort_menu_selected, 0, "opening resets the highlight");
}

// Every drawn row — each field row and `Close` — activated by keyboard lands
// on exactly the state the row's own mouse message produces, on an
// identically prepared player.
#[test]
fn sort_menu_activate_runs_each_row_exactly_like_its_mouse_click() {
    let rows = sort_rows_for(&CurrentView::Songs);
    for (index, row) in rows.iter().enumerate() {
        let (mut keyboard, _state) = test_player();
        songs_view(&mut keyboard);
        let _ = update(&mut keyboard, Message::ToggleSortMenu);
        keyboard.sort_menu_selected = index;
        let _ = update(&mut keyboard, Message::SortMenuSelectionActivate);
        assert!(
            !keyboard.sort_menu_open,
            "row {index} ({}) must close the panel",
            row.label
        );

        let (mut mouse, _state) = test_player();
        songs_view(&mut mouse);
        let _ = update(&mut mouse, Message::SortFieldSelected(row.field, row.order));
        assert_eq!(
            song_ids(&keyboard),
            song_ids(&mouse),
            "row {index} ({}) must reorder like its click",
            row.label
        );
    }
}

// `Close` activated by keyboard closes the panel and reorders nothing.
#[test]
fn sort_menu_activate_on_close_closes_without_reordering() {
    let (mut player, _state) = test_player();
    songs_view(&mut player);
    let before = song_ids(&player);
    let _ = update(&mut player, Message::ToggleSortMenu);
    player.sort_menu_selected = songs_panel_last_index();
    let _ = update(&mut player, Message::SortMenuSelectionActivate);
    assert!(!player.sort_menu_open);
    assert_eq!(song_ids(&player), before, "Close reorders nothing");
}

// An index past the drawn rows — a stale one a differently shaped menu left
// behind — runs nothing and leaves the panel open.
#[test]
fn sort_menu_activate_with_a_stale_index_runs_nothing() {
    let (mut player, _state) = test_player();
    songs_view(&mut player);
    let before = song_ids(&player);
    let _ = update(&mut player, Message::ToggleSortMenu);
    player.sort_menu_selected = songs_panel_last_index() + 1;
    let _ = update(&mut player, Message::SortMenuSelectionActivate);
    assert!(
        player.sort_menu_open,
        "a stale index must leave the panel open"
    );
    assert_eq!(song_ids(&player), before, "a stale index runs nothing");
}

// The navigation messages do nothing while the panel is closed: they neither
// move a hidden highlight nor open the panel.
#[test]
fn sort_menu_navigation_messages_do_nothing_while_the_panel_is_closed() {
    let (mut player, _state) = test_player();
    songs_view(&mut player);
    let _ = update(&mut player, Message::SortMenuSelectionUp);
    let _ = update(&mut player, Message::SortMenuSelectionDown);
    assert_eq!(player.sort_menu_selected, 0);
    let _ = update(&mut player, Message::SortMenuSelectionActivate);
    assert!(!player.sort_menu_open);
    assert_eq!(song_ids(&player).len(), 3, "activation reorders nothing");
}
