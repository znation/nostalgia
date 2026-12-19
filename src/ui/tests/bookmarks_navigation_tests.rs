//! BOOKMARKS panel keyboard row navigation driven through `update`: the
//! Up/Down clamp over the saved URL rows, the reset when the panel opens, the
//! activation and delete parity of a row with the row's own mouse messages,
//! the stale-highlight behavior a list that shrinks while the panel is open
//! leaves behind, and the inert states — a closed panel and an empty list.

use super::*;

use crate::ipc::Command;

/// A blank full-size base for an overlay-only layout capture.
fn base<'a>() -> iced::Element<'a, Message> {
    iced::widget::Space::new()
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
}

/// Three saved URLs in saved order — the navigation's standing list.
fn three_urls() -> Vec<String> {
    vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/live".to_string(),
    ]
}

/// Open the panel over `urls` and park the highlight at `selected`.
fn open_with(player: &mut WinampPlayer, urls: Vec<String>, selected: usize) {
    player.bookmarks = urls;
    let _ = update(player, Message::ToggleBookmarks);
    player.bookmarks_selected = selected;
}

// Up holds the first row and Down walks to the last saved row, clamping at
// both ends; the highlight never leaves the drawn rows.
#[test]
fn bookmarks_up_and_down_clamp_at_the_first_and_last_row() {
    let (mut player, _state) = test_player();
    open_with(&mut player, three_urls(), 0);
    assert!(player.bookmarks_open);
    assert_eq!(player.bookmarks_selected, 0);

    let _ = update(&mut player, Message::BookmarksSelectionUp);
    assert_eq!(player.bookmarks_selected, 0, "Up at the first row holds it");

    let last = player.bookmarks.len() - 1;
    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::BookmarksSelectionDown);
    }
    assert_eq!(
        player.bookmarks_selected, last,
        "Down clamps at the last saved row"
    );

    for _ in 0..last + 3 {
        let _ = update(&mut player, Message::BookmarksSelectionUp);
    }
    assert_eq!(player.bookmarks_selected, 0, "Up clamps at the first row");
}

// Closing and reopening starts the highlight over, even when a previous open
// left an index behind.
#[test]
fn bookmarks_reopening_starts_the_highlight_at_the_first_row() {
    let (mut player, _state) = test_player();
    open_with(&mut player, three_urls(), 0);
    let _ = update(&mut player, Message::BookmarksSelectionDown);
    let _ = update(&mut player, Message::BookmarksSelectionDown);
    assert_eq!(player.bookmarks_selected, 2);

    let _ = update(&mut player, Message::ToggleBookmarks);
    assert!(!player.bookmarks_open);
    // A stale index, as a shrunken list could leave behind.
    player.bookmarks_selected = 7;
    let _ = update(&mut player, Message::ToggleBookmarks);
    assert!(player.bookmarks_open);
    assert_eq!(player.bookmarks_selected, 0, "opening resets the highlight");
}

// The navigation messages do nothing while the panel is closed: they neither
// move a hidden highlight nor open the panel, play a URL, or delete a row.
#[test]
fn bookmarks_navigation_messages_do_nothing_while_the_panel_is_closed() {
    let (mut player, _state) = test_player();
    player.bookmarks = three_urls();

    let _ = update(&mut player, Message::BookmarksSelectionUp);
    let _ = update(&mut player, Message::BookmarksSelectionDown);
    assert_eq!(player.bookmarks_selected, 0);
    let _ = update(&mut player, Message::BookmarksSelectionActivate);
    assert!(!player.bookmarks_open, "activation opens no panel");
    assert!(!player.play_url_open, "activation plays nothing");
    let _ = update(&mut player, Message::BookmarksSelectionDelete);
    assert_eq!(
        player.bookmarks.len(),
        3,
        "deletion removes nothing while closed"
    );
}

// With the panel open on an empty list, every navigation message is inert:
// Up and Down move nothing, Enter plays nothing, and Delete deletes nothing.
#[test]
fn bookmarks_navigation_is_inert_on_an_empty_list() {
    let (mut player, _state) = test_player();
    open_with(&mut player, Vec::new(), 0);
    assert!(player.bookmarks_open);

    let _ = update(&mut player, Message::BookmarksSelectionUp);
    let _ = update(&mut player, Message::BookmarksSelectionDown);
    assert_eq!(player.bookmarks_selected, 0);
    let _ = update(&mut player, Message::BookmarksSelectionActivate);
    assert!(!player.play_url_open, "Enter on no row plays nothing");
    let _ = update(&mut player, Message::BookmarksSelectionDelete);
    assert!(
        player.bookmarks.is_empty(),
        "Delete on no row deletes nothing"
    );
    assert!(player.bookmarks_open, "the panel stays open");
}

// Enter on a highlighted row lands on exactly the state the row's own play
// button produces on an identically prepared player: the same `PlayUrlRemote`
// route — the transient panels close, the Play URL panel opens seeded with the
// URL — with the saved list, the highlight, and the remembered last URL
// untouched.
#[test]
fn bookmarks_activate_plays_the_highlighted_url_exactly_like_its_row_click() {
    let urls = three_urls();

    let (mut keyboard, _state) = test_player();
    open_with(&mut keyboard, urls.clone(), 1);
    let _ = update(&mut keyboard, Message::BookmarksSelectionActivate);

    let (mut mouse, _state) = test_player();
    open_with(&mut mouse, urls.clone(), 1);
    let _ = update(&mut mouse, Message::PlayUrlRemote(urls[1].clone()));

    assert!(
        !keyboard.bookmarks_open && !mouse.bookmarks_open,
        "the click route closes the panel through the shared closer"
    );
    assert!(keyboard.play_url_open && mouse.play_url_open);
    assert_eq!(keyboard.play_url_url, urls[1]);
    assert_eq!(
        (
            keyboard.play_url_url.clone(),
            keyboard.play_url_note,
            keyboard.play_url_epoch,
            keyboard.last_play_url.clone(),
            keyboard.bookmarks.clone(),
            keyboard.bookmarks_selected,
        ),
        (
            mouse.play_url_url.clone(),
            mouse.play_url_note,
            mouse.play_url_epoch,
            mouse.last_play_url.clone(),
            mouse.bookmarks.clone(),
            mouse.bookmarks_selected,
        ),
        "the keyboard route must land exactly on the click route's state"
    );
    assert_eq!(
        keyboard.bookmarks, urls,
        "activation touches no saved bookmark"
    );
}

// An index past the drawn rows — a stale one a shrunken list left behind —
// runs nothing on Enter and leaves the panel open.
#[test]
fn bookmarks_activate_with_a_stale_index_runs_nothing() {
    let (mut player, _state) = test_player();
    let urls = three_urls();
    open_with(&mut player, urls.clone(), 5);

    let _ = update(&mut player, Message::BookmarksSelectionActivate);

    assert!(player.bookmarks_open, "a stale index leaves the panel open");
    assert!(!player.play_url_open, "a stale index plays nothing");
    assert_eq!(player.bookmarks, urls, "a stale index changes no list");
    assert_eq!(player.bookmarks_selected, 5);
}

// Delete on a middle row removes exactly that URL through the row's own
// `Delete` message — the shortened list persists through the shared save
// point — keeps the panel open, and lands the highlight on the row that
// shifted into the deleted row's place, exactly as the button's press leaves
// the list.
#[test]
fn bookmarks_delete_removes_the_highlighted_row_like_its_button_and_clamps() {
    let urls = three_urls();

    let (mut keyboard, _state) = test_player();
    let store = attach_settings_store(&mut keyboard);
    open_with(&mut keyboard, urls.clone(), 1);
    let _ = update(&mut keyboard, Message::BookmarksSelectionDelete);

    let (mut mouse, _state) = test_player();
    open_with(&mut mouse, urls.clone(), 1);
    let _ = update(&mut mouse, Message::DeleteBookmark(urls[1].clone()));

    let expected = vec![urls[0].clone(), urls[2].clone()];
    assert_eq!(keyboard.bookmarks, expected);
    assert_eq!(
        keyboard.bookmarks, mouse.bookmarks,
        "the keyboard route must shorten the list exactly as the button does"
    );
    assert!(keyboard.bookmarks_open, "deleting keeps the panel open");
    assert_eq!(
        keyboard.bookmarks_selected, 1,
        "the highlight lands on the row that shifted into place"
    );

    let _ = update(&mut keyboard, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the save point wrote a snapshot");
    assert_eq!(
        last.bookmarks(),
        expected,
        "the shortened list persists through the shared save point"
    );
}

// Deleting the last row clamps the highlight to the new last row — standard
// list-delete behavior.
#[test]
fn bookmarks_delete_on_the_last_row_clamps_to_the_new_last_row() {
    let (mut player, _state) = test_player();
    let urls = three_urls();
    open_with(&mut player, urls.clone(), 2);

    let _ = update(&mut player, Message::BookmarksSelectionDelete);

    assert_eq!(player.bookmarks, vec![urls[0].clone(), urls[1].clone()]);
    assert!(player.bookmarks_open);
    assert_eq!(
        player.bookmarks_selected, 1,
        "the highlight lands on the new last row"
    );
}

// Deleting the final entry leaves the panel open on `No bookmarks`, the
// highlight back at the first row, and every navigation message inert.
#[test]
fn bookmarks_delete_on_the_final_entry_leaves_the_panel_open_on_no_bookmarks() {
    let (mut player, _state) = test_player();
    open_with(&mut player, vec![three_urls()[0].clone()], 0);

    let _ = update(&mut player, Message::BookmarksSelectionDelete);

    assert!(player.bookmarks.is_empty());
    assert!(player.bookmarks_open, "the panel stays open");
    assert_eq!(player.bookmarks_selected, 0, "the highlight returns home");

    let _ = update(&mut player, Message::BookmarksSelectionUp);
    let _ = update(&mut player, Message::BookmarksSelectionDown);
    let _ = update(&mut player, Message::BookmarksSelectionActivate);
    let _ = update(&mut player, Message::BookmarksSelectionDelete);
    assert!(player.bookmarks.is_empty());
    assert!(!player.play_url_open);
    assert!(player.bookmarks_open);
}

// An index past the drawn rows runs nothing on Delete and leaves both the
// list and the highlight alone.
#[test]
fn bookmarks_delete_with_a_stale_index_runs_nothing() {
    let (mut player, _state) = test_player();
    let urls = three_urls();
    open_with(&mut player, urls.clone(), 5);

    let _ = update(&mut player, Message::BookmarksSelectionDelete);

    assert_eq!(player.bookmarks, urls, "a stale index deletes nothing");
    assert!(player.bookmarks_open);
    assert_eq!(player.bookmarks_selected, 5);
}

// A remote `--delete-bookmark` on the highlighted row leaves the highlight
// stale while the panel stays open: Enter and Delete then run nothing, and Up
// and Down clamp back into the drawn rows.
#[test]
fn remote_delete_leaves_a_stale_highlight_that_navigation_clamps_back() {
    let (mut player, _state) = test_player();
    let urls = three_urls();
    open_with(&mut player, urls.clone(), 2);

    let _ = update(
        &mut player,
        command_message(Command::DeleteBookmark(urls[2].clone())),
    );

    assert_eq!(
        player.bookmarks.len(),
        2,
        "the remote delete removed the row"
    );
    assert!(
        player.bookmarks_open,
        "the remote delete keeps the panel open"
    );
    assert_eq!(player.bookmarks_selected, 2, "the highlight is stale");

    let _ = update(&mut player, Message::BookmarksSelectionActivate);
    assert!(
        !player.play_url_open,
        "Enter on a stale index plays nothing"
    );
    let _ = update(&mut player, Message::BookmarksSelectionDelete);
    assert_eq!(
        player.bookmarks.len(),
        2,
        "Delete on a stale index removes nothing"
    );

    let _ = update(&mut player, Message::BookmarksSelectionDown);
    assert_eq!(
        player.bookmarks_selected, 1,
        "Down clamps into the drawn rows"
    );
    let _ = update(&mut player, Message::BookmarksSelectionUp);
    assert_eq!(
        player.bookmarks_selected, 0,
        "Up clamps into the drawn rows"
    );
}

// The panel's own `Clear all` empties the list under an open panel and leaves
// the highlight stale; with no drawn rows every navigation message is inert
// and the panel stays open on `No bookmarks`.
#[test]
fn clear_all_leaves_a_stale_highlight_that_runs_nothing() {
    let (mut player, _state) = test_player();
    open_with(&mut player, three_urls(), 2);

    let _ = update(&mut player, Message::ClearBookmarks);

    assert!(player.bookmarks.is_empty());
    assert!(player.bookmarks_open);
    assert_eq!(player.bookmarks_selected, 2, "the highlight is stale");

    let _ = update(&mut player, Message::BookmarksSelectionUp);
    let _ = update(&mut player, Message::BookmarksSelectionDown);
    let _ = update(&mut player, Message::BookmarksSelectionActivate);
    let _ = update(&mut player, Message::BookmarksSelectionDelete);
    assert_eq!(
        player.bookmarks_selected, 2,
        "no drawn rows, so no movement and nothing runs"
    );
    assert!(!player.play_url_open);
    assert!(player.bookmarks_open);
}

// The highlight is style-only: the panel draws the same texts, and a row's
// play button publishes the same message, whether the highlight names that row
// or another — the navigation never changes what a click does.
#[test]
fn the_highlight_does_not_change_the_rows_drawn_text_or_messages() {
    let urls = three_urls();

    let mut plain = views::view_bookmarks_overlay(base(), &urls, 0);
    let mut highlighted = views::view_bookmarks_overlay(base(), &urls, 1);
    let plain_texts: Vec<String> =
        layout_capture::capture_text(&mut plain, &layout_capture::headless_renderer())
            .texts()
            .map(str::to_owned)
            .collect();
    let highlighted_texts: Vec<String> =
        layout_capture::capture_text(&mut highlighted, &layout_capture::headless_renderer())
            .texts()
            .map(str::to_owned)
            .collect();
    assert_eq!(
        plain_texts, highlighted_texts,
        "the highlight must not change the drawn texts"
    );

    // The highlight paints over the same geometry, so one point over the
    // second row's play button serves both states.
    let point = {
        let mut probe = views::view_bookmarks_overlay(base(), &urls, 0);
        let bounds = layout_capture::capture_text(&mut probe, &layout_capture::headless_renderer())
            .find("two.example/stream");
        iced::Point::new(bounds.center_x(), bounds.center_y())
    };
    let mut renderer = layout_capture::headless_renderer();
    let plain_messages = layout_capture::click_at(plain, &mut renderer, point);
    let mut renderer = layout_capture::headless_renderer();
    let highlighted_messages = layout_capture::click_at(highlighted, &mut renderer, point);
    assert!(
        matches!(plain_messages.as_slice(), [Message::PlayUrlRemote(played)] if played == &urls[1]),
        "the unhighlighted row's play button must publish its URL: {plain_messages:?}"
    );
    assert!(
        matches!(
            highlighted_messages.as_slice(),
            [Message::PlayUrlRemote(played)] if played == &urls[1]
        ),
        "the highlight must not change what a click publishes: {highlighted_messages:?}"
    );
}
