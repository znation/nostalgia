//! BROWSE context menu keyboard row navigation driven through `update`: the
//! Up/Down clamp over the menu's drawn rows, the reset when it opens on
//! either open route, and the activation parity of every row — including
//! `Close` — with the row's own mouse message.

use super::browse_context_tests::{right_press, songs_view};
use super::*;
use crate::ui::message::BrowseContextRow;

/// The menu's drawn rows for the player's current state — the same list the
/// overlay draws, through the same arguments it passes, so a test highlight
/// index names the row the user sees.
fn context_rows(player: &WinampPlayer) -> Vec<BrowseContextRow> {
    let (saved_list, saved_lists_exist, queued_here, row_move) =
        handlers::browse::context::context_menu_args(player);
    handlers::browse::context::context_rows_for(
        &player.current_view,
        saved_list,
        saved_lists_exist,
        queued_here,
        row_move,
    )
}

// Up holds the first row and Down walks to the last row — `Close`, whose
// index is the action rows' count — clamping at both ends, over a song list
// whose menu carries the level's rows (Play next, the row moves, the edits)
// beyond the shared ones.
#[test]
fn browse_context_up_and_down_clamp_at_the_first_and_last_row() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.browse_context_open);
    assert_eq!(player.browse_context_selected, 0);

    let _ = update(&mut player, Message::BrowseContextSelectionUp);
    assert_eq!(
        player.browse_context_selected, 0,
        "Up at the first row holds it"
    );

    let last = context_rows(&player).len();
    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::BrowseContextSelectionDown);
    }
    assert_eq!(player.browse_context_selected, last, "Down clamps at Close");

    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::BrowseContextSelectionUp);
    }
    assert_eq!(
        player.browse_context_selected, 0,
        "Up clamps at the first row"
    );
}

// Closing and reopening on either route — a right press or the Shift+F10
// chord — starts the highlight over, even when a previous open of a
// differently shaped menu left an index behind.
#[test]
fn browse_context_reopening_starts_the_highlight_at_the_first_row() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let _ = update(&mut player, Message::BrowseContextSelectionDown);
    let _ = update(&mut player, Message::BrowseContextSelectionDown);
    assert_eq!(player.browse_context_selected, 2);

    let _ = update(&mut player, Message::EscapePressed);
    assert!(!player.browse_context_open);
    // A stale index, as the song levels' longer menu could leave behind.
    player.browse_context_selected = 9;
    let _ = update(&mut player, Message::OpenBrowseContext);
    assert!(player.browse_context_open);
    assert_eq!(
        player.browse_context_selected, 0,
        "opening resets the highlight"
    );
}

// Every drawn row — each action row and `Close` — activated by keyboard lands
// on exactly the state the row's own mouse message produces, on an
// identically prepared player.
#[test]
fn browse_context_activate_runs_each_row_exactly_like_its_mouse_click() {
    let (mut probe, _state) = test_player();
    let epoch = songs_view(&mut probe);
    let _ = right_press(&mut probe, epoch, 1);
    let rows = context_rows(&probe);
    assert!(
        rows.len() > 4,
        "the song menu must carry level rows to test"
    );

    for (index, row) in rows.iter().enumerate() {
        let (mut keyboard, _state) = test_player();
        songs_view(&mut keyboard);
        let epoch = keyboard.songs.epoch;
        let _ = right_press(&mut keyboard, epoch, 1);
        keyboard.browse_context_selected = index;
        let _ = update(&mut keyboard, Message::BrowseContextSelectionActivate);
        assert!(
            !keyboard.browse_context_open,
            "row {index} ({}) must close the menu",
            row.label
        );

        let (mut mouse, _state) = test_player();
        songs_view(&mut mouse);
        let epoch = mouse.songs.epoch;
        let _ = right_press(&mut mouse, epoch, 1);
        let _ = update(&mut mouse, Message::BrowseContextAction(row.action));
        assert_eq!(
            keyboard
                .songs
                .items
                .iter()
                .map(|s| s.id.clone())
                .collect::<Vec<_>>(),
            mouse
                .songs
                .items
                .iter()
                .map(|s| s.id.clone())
                .collect::<Vec<_>>(),
            "row {index} ({}) must act like its click",
            row.label
        );
        assert_eq!(
            keyboard.browse_context_open, mouse.browse_context_open,
            "row {index} ({})",
            row.label
        );
    }
}

// `Close` activated by keyboard closes the menu without acting: the list,
// its selection, and the queue are all untouched.
#[test]
fn browse_context_activate_on_close_closes_without_acting() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let before = player
        .songs
        .items
        .iter()
        .map(|s| s.id.clone())
        .collect::<Vec<_>>();
    player.browse_context_selected = context_rows(&player).len();
    let _ = update(&mut player, Message::BrowseContextSelectionActivate);
    assert!(!player.browse_context_open);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>(),
        before,
        "Close runs no action"
    );
    assert_eq!(
        player.songs.selected(),
        Some(1),
        "Close keeps the selection"
    );
}

// An index past the drawn rows — a stale one a differently shaped menu left
// behind — runs nothing and leaves the menu open.
#[test]
fn browse_context_activate_with_a_stale_index_runs_nothing() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let before = player
        .songs
        .items
        .iter()
        .map(|s| s.id.clone())
        .collect::<Vec<_>>();
    player.browse_context_selected = context_rows(&player).len() + 1;
    let _ = update(&mut player, Message::BrowseContextSelectionActivate);
    assert!(
        player.browse_context_open,
        "a stale index must leave the menu open"
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>(),
        before,
        "a stale index runs nothing"
    );
}

// The navigation messages do nothing while the menu is closed: they neither
// move a hidden highlight nor open the menu.
#[test]
fn browse_context_navigation_messages_do_nothing_while_the_menu_is_closed() {
    let (mut player, _state) = test_player();
    songs_view(&mut player);
    let _ = update(&mut player, Message::BrowseContextSelectionUp);
    let _ = update(&mut player, Message::BrowseContextSelectionDown);
    assert_eq!(player.browse_context_selected, 0);
    let _ = update(&mut player, Message::BrowseContextSelectionActivate);
    assert!(!player.browse_context_open);
    assert_eq!(player.songs.items.len(), 3, "activation acts on nothing");
}
