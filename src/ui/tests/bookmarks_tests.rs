//! The OPTIONS menu's `Bookmarks...` row and its BOOKMARKS panel: listing the
//! saved stream URLs, playing one through the Play URL route, deleting one,
//! and the panel's own toggling.

use super::*;

use crate::ipc::Command;
use crate::ui::layout_capture;

/// A blank full-size base for an overlay-only layout capture.
fn base<'a>() -> iced::Element<'a, Message> {
    iced::widget::Space::new()
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
}

fn bookmarks_element<'a>(bookmarks: &[String]) -> iced::Element<'a, Message> {
    views::view_bookmarks_overlay(base(), bookmarks)
}

// The label drops the scheme and clips a long URL, keeping exactly 28
// characters even when it appends the ellipsis.
#[test]
fn bookmark_label_strips_the_scheme_and_clips_long_urls() {
    assert_eq!(
        views::bookmark_label("https://radio.example/live"),
        "radio.example/live"
    );

    let exactly_28 = "abcdefghijklmnopqrstuvwx1234";
    assert_eq!(exactly_28.chars().count(), 28);
    assert_eq!(views::bookmark_label(exactly_28), exactly_28);

    let longer = "abcdefghijklmnopqrstuvwx12345";
    assert_eq!(longer.chars().count(), 29);
    assert_eq!(
        views::bookmark_label(longer),
        "abcdefghijklmnopqrstuvwx123…"
    );
}

// Opening the panel closes another transient panel and restores a shaded
// window; the row toggles it closed again.
#[test]
fn opening_bookmarks_closes_other_panels_and_restores_a_shaded_window() {
    let (mut player, _state) = player_with_window_id();
    player.about_visible = true;
    shade_with_known_size(&mut player);

    let _ = update(&mut player, Message::ToggleBookmarks);

    assert!(player.bookmarks_open);
    assert!(!player.about_visible);
    assert!(!player.shaded);
    assert!(player.transient_panel_open());

    let _ = update(&mut player, Message::ToggleBookmarks);
    assert!(!player.bookmarks_open);
    assert!(!player.transient_panel_open());
}

// Every saved URL draws one row by its clipped label, with a Delete button;
// an empty list draws the empty note instead. Both states draw `Clear all`
// and `Close`.
#[test]
fn the_bookmarks_panel_lists_every_saved_url_and_an_empty_note() {
    let urls = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
    ];
    let mut element = bookmarks_element(&urls);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        "BOOKMARKS",
        "one.example/live",
        "two.example/stream",
        "Delete",
        "Clear all",
        "Close",
    ] {
        assert!(
            texts.contains(&expected),
            "the BOOKMARKS panel must draw {expected:?}: {texts:?}"
        );
    }

    let empty: Vec<String> = Vec::new();
    let mut element = bookmarks_element(&empty);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&"No bookmarks"),
        "an empty list must draw its note: {texts:?}"
    );
    assert!(
        !texts.contains(&"Delete"),
        "an empty list must draw no Delete button: {texts:?}"
    );
    assert!(
        texts.contains(&"Clear all"),
        "an empty list must still draw Clear all: {texts:?}"
    );
}

// Pressing Clear all publishes the panel's clear message.
#[test]
fn pressing_clear_all_publishes_the_clear_message() {
    let urls = vec!["https://radio.example/live".to_string()];
    let mut renderer = layout_capture::headless_renderer();
    let mut element = bookmarks_element(&urls);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("Clear all");
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());

    let messages = layout_capture::click_at(element, &mut renderer, point);

    assert!(
        matches!(messages.as_slice(), [Message::ClearBookmarks]),
        "the Clear all button must publish ClearBookmarks: {messages:?}"
    );
}

// A row's play button publishes the saved URL through the remote Play URL
// route, which is the same task a typed Play URL submit takes.
#[test]
fn playing_a_bookmark_row_publishes_play_url_remote() {
    let url = "https://radio.example/live".to_string();
    let urls = vec![url.clone()];
    let mut renderer = layout_capture::headless_renderer();
    let mut element = bookmarks_element(&urls);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("radio.example/live");
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());

    let messages = layout_capture::click_at(element, &mut renderer, point);

    assert!(
        matches!(messages.as_slice(), [Message::PlayUrlRemote(played)] if played == &url),
        "the play row must publish its URL: {messages:?}"
    );
}

// Deleting one row removes only that URL, keeps the panel open with the other
// rows in order, and the next save carries the shortened list.
#[test]
fn deleting_a_bookmark_removes_only_that_url_and_persists() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let urls = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/stream".to_string(),
    ];
    player.bookmarks = urls.clone();
    let _ = update(&mut player, Message::ToggleBookmarks);

    let _ = update(
        &mut player,
        Message::DeleteBookmark("https://two.example/stream".to_string()),
    );

    assert!(player.bookmarks_open, "deleting keeps the panel open");
    assert_eq!(
        player.bookmarks,
        vec![urls[0].clone(), urls[2].clone()],
        "only the matching URL is removed, in saved order"
    );

    let _ = update(
        &mut player,
        Message::DeleteBookmark("https://unknown.example/live".to_string()),
    );
    assert_eq!(player.bookmarks, vec![urls[0].clone(), urls[2].clone()]);

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the save point wrote a snapshot");
    assert_eq!(last.bookmarks(), &[urls[0].clone(), urls[2].clone()]);
}

// Clearing empties the list in place, keeps the panel open, leaves playback
// state and the other panels alone, and the next save carries no bookmark.
#[test]
fn clearing_bookmarks_empties_the_list_stays_open_and_persists() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.bookmarks = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/stream".to_string(),
    ];
    player.last_play_url = Some("https://last.example/live".to_string());
    let _ = update(&mut player, Message::ToggleBookmarks);
    player.play_url_open = true;
    player.play_url_url = "https://typed.example/live".to_string();

    let _ = update(&mut player, Message::ClearBookmarks);

    assert!(player.bookmarks_open, "clearing keeps the panel open");
    assert!(
        player.bookmarks.is_empty(),
        "clearing empties the saved list"
    );
    assert!(
        player.play_url_open,
        "clearing leaves the Play URL panel open"
    );
    assert_eq!(
        player.play_url_url, "https://typed.example/live",
        "clearing leaves the Play URL box's text alone"
    );
    assert_eq!(
        player.last_play_url.as_deref(),
        Some("https://last.example/live"),
        "clearing changes no playback memory"
    );

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the save point wrote a snapshot");
    assert!(
        last.bookmarks().is_empty(),
        "the next save writes no bookmark rows"
    );
}

// Clearing while the panel is closed is a no-op: the saved URLs survive and
// no panel opens.
#[test]
fn clear_bookmarks_is_a_no_op_while_the_panel_is_closed() {
    let (mut player, _state) = test_player();
    let urls = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
    ];
    player.bookmarks = urls.clone();
    assert!(!player.bookmarks_open, "the panel starts closed");

    let _ = update(&mut player, Message::ClearBookmarks);

    assert!(!player.bookmarks_open, "clearing opens no panel");
    assert_eq!(player.bookmarks, urls, "the saved list is untouched");
}

// Clearing an already-empty list keeps the open panel on its empty note.
#[test]
fn clearing_an_empty_bookmarks_list_keeps_the_panel_open_on_the_empty_note() {
    let (mut player, _state) = test_player();
    player.bookmarks.clear();
    let _ = update(&mut player, Message::ToggleBookmarks);

    let _ = update(&mut player, Message::ClearBookmarks);

    assert!(player.bookmarks_open, "clearing keeps the panel open");
    assert!(player.bookmarks.is_empty());
    let mut element = bookmarks_element(&player.bookmarks);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    assert!(
        capture.texts().any(|text| text == "No bookmarks"),
        "the open panel still reads its empty note"
    );
}

// After a clear, a URL that was just cleared can be saved again because the
// duplicate check reads the now-empty list.
#[test]
fn clear_bookmarks_accepts_a_previously_saved_url_again() {
    let (mut player, _state) = test_player();
    let url = "https://radio.example/live".to_string();
    player.bookmarks = vec![url.clone()];
    let _ = update(&mut player, Message::ToggleBookmarks);
    let _ = update(&mut player, Message::ClearBookmarks);

    let _ = update(&mut player, Message::BookmarkStreamUrl(url.clone()));

    assert_eq!(
        player.bookmarks,
        vec![url],
        "the cleared URL is saved again"
    );
}

// The remote delete works while the panel is closed, removes only the trimmed
// matching URL, ignores an unknown or blank URL, and the next save carries the
// shortened list.
#[test]
fn remote_delete_removes_only_the_matching_url_with_the_panel_closed() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let urls = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/live".to_string(),
    ];
    player.bookmarks = urls.clone();
    assert!(!player.bookmarks_open, "the panel starts closed");

    let _ = update(
        &mut player,
        Message::DeleteBookmarkRemote("  https://two.example/stream  ".to_string()),
    );

    assert!(!player.bookmarks_open, "the remote delete opens no panel");
    assert_eq!(
        player.bookmarks,
        vec![urls[0].clone(), urls[2].clone()],
        "only the matching URL is removed, in saved order"
    );

    let _ = update(
        &mut player,
        Message::DeleteBookmarkRemote("https://unknown.example/live".to_string()),
    );
    assert_eq!(player.bookmarks, vec![urls[0].clone(), urls[2].clone()]);

    let _ = update(
        &mut player,
        Message::DeleteBookmarkRemote("   ".to_string()),
    );
    assert_eq!(player.bookmarks, vec![urls[0].clone(), urls[2].clone()]);

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the save point wrote a snapshot");
    assert_eq!(last.bookmarks(), &[urls[0].clone(), urls[2].clone()]);
}

// The remote delete leaves an open BOOKMARKS panel open with its other rows in
// saved order, and touches neither the Play URL panel nor the last-played URL.
#[test]
fn remote_delete_keeps_an_open_panel_open_and_its_other_rows() {
    let (mut player, _state) = test_player();
    let urls = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/live".to_string(),
    ];
    player.bookmarks = urls.clone();
    player.last_play_url = Some("https://last.example/live".to_string());
    let _ = update(&mut player, Message::ToggleBookmarks);
    assert!(player.bookmarks_open);

    let _ = update(
        &mut player,
        Message::DeleteBookmarkRemote("https://two.example/stream".to_string()),
    );

    assert!(player.bookmarks_open, "an open panel stays open");
    assert_eq!(
        player.bookmarks,
        vec![urls[0].clone(), urls[2].clone()],
        "the other rows keep their saved order"
    );
    assert!(
        !player.play_url_open,
        "the remote delete opens no Play URL panel"
    );
    assert_eq!(
        player.last_play_url.as_deref(),
        Some("https://last.example/live"),
        "the remote delete changes no playback memory"
    );
}

// The remote clear empties the list while the panel is closed, opens nothing,
// and the next save carries no bookmark rows.
#[test]
fn remote_clear_empties_the_list_with_the_panel_closed() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.bookmarks = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/live".to_string(),
    ];
    assert!(!player.bookmarks_open, "the panel starts closed");

    let _ = update(
        &mut player,
        Command::ClearBookmarks
            .message()
            .expect("action commands map to a player message"),
    );

    assert!(player.bookmarks.is_empty(), "the saved list is emptied");
    assert!(!player.bookmarks_open, "the remote clear opens no panel");
    assert!(
        !player.play_url_open,
        "the remote clear opens no Play URL panel"
    );
    assert!(
        player.last_play_url.is_none(),
        "the remote clear records no playback memory"
    );

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the save point wrote a snapshot");
    assert!(
        last.bookmarks().is_empty(),
        "the save carries no bookmark rows"
    );
}

// The remote clear leaves an open BOOKMARKS panel open on its empty note, and
// touches neither the Play URL panel and its box nor the last-played URL.
#[test]
fn remote_clear_keeps_an_open_panel_open_and_leaves_play_url_alone() {
    let (mut player, _state) = test_player();
    player.bookmarks = vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
        "https://three.example/live".to_string(),
    ];
    player.last_play_url = Some("https://last.example/live".to_string());
    let _ = update(&mut player, Message::ToggleBookmarks);
    player.play_url_open = true;
    player.play_url_url = "https://typed.example/live".to_string();
    assert!(player.bookmarks_open);

    let _ = update(
        &mut player,
        Command::ClearBookmarks
            .message()
            .expect("action commands map to a player message"),
    );

    assert!(player.bookmarks.is_empty(), "the saved list is emptied");
    assert!(player.bookmarks_open, "an open panel stays open");
    assert!(player.play_url_open, "the Play URL panel stays open");
    assert_eq!(
        player.play_url_url, "https://typed.example/live",
        "the Play URL box keeps its text"
    );
    assert_eq!(
        player.last_play_url.as_deref(),
        Some("https://last.example/live"),
        "the remembered last URL is unchanged"
    );
    let mut element = bookmarks_element(&player.bookmarks);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    assert!(
        capture.texts().any(|text| text == "No bookmarks"),
        "the open panel reads its empty note"
    );
}

// Clearing an already-empty list changes nothing and writes no settings.
#[test]
fn remote_clear_on_an_empty_list_changes_nothing() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    assert!(player.bookmarks.is_empty());
    assert!(!player.bookmarks_open);

    let _ = update(
        &mut player,
        Command::ClearBookmarks
            .message()
            .expect("action commands map to a player message"),
    );

    assert!(player.bookmarks.is_empty());
    assert!(!player.bookmarks_open);
    assert!(!player.play_url_open);
    assert_eq!(player.last_play_url, None);
    assert!(store.snapshots().is_empty(), "the clear writes no settings");
}

// The OPTIONS row sits directly after Play URL and publishes the panel's own
// toggle.
#[test]
fn options_row_for_bookmarks_maps_to_toggle_bookmarks() {
    let rows = OptionsRow::ALL;
    let index = rows
        .iter()
        .position(|row| matches!(row, OptionsRow::Bookmarks))
        .expect("Bookmarks is listed in OptionsRow::ALL");

    assert!(matches!(rows[index - 1], OptionsRow::PlayUrl));
    assert!(matches!(rows[index + 1], OptionsRow::Preferences));
    assert!(matches!(rows[index].message(), Message::ToggleBookmarks));
}

// The panel starts closed, stays closed when saved bookmarks load at launch,
// and is not persisted.
#[test]
fn bookmarks_is_closed_on_a_fresh_player() {
    let (mut player, _state) = test_player();
    assert!(!player.bookmarks_open);

    let mut saved = Settings::default();
    saved.set_bookmarks(vec!["https://radio.example/live".to_string()]);
    player.adopt_saved_settings(saved);

    assert!(!player.bookmarks_open);
    assert_eq!(
        player.bookmarks,
        vec!["https://radio.example/live".to_string()]
    );
}

// The remote `bookmarks` command toggles the panel through the same message
// the OPTIONS `Bookmarks...` row sends: it closes another transient panel and
// restores a shaded window, and a second command closes it again.
#[test]
fn remote_bookmarks_command_toggles_the_panel_like_the_options_row() {
    let (mut player, _state) = player_with_window_id();
    player.about_visible = true;
    shade_with_known_size(&mut player);

    let _ = update(
        &mut player,
        Command::Bookmarks
            .message()
            .expect("action commands map to a player message"),
    );

    assert!(player.bookmarks_open);
    assert!(!player.about_visible);
    assert!(!player.shaded);

    let _ = update(
        &mut player,
        Command::Bookmarks
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.bookmarks_open);
}
