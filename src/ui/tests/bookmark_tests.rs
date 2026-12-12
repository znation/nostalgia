//! The Play URL panel's `Bookmark` button: saving a stream URL to the settings
//! file without playing it, and the four refusals that write nothing.

use super::*;

/// A player with the Play URL panel open, over the built-in sample backend.
fn player_with_play_url_open() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::TogglePlayUrl);
    (player, state)
}

// The `Bookmark` button keeps the panel open, shows `Bookmarked`, appends the
// box's trimmed URL to the player's saved list, and the shared save point
// writes it as the snapshot's bookmark.
#[test]
fn bookmarking_the_box_url_stores_it_and_shows_the_note() {
    let (mut player, _state) = player_with_play_url_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let url = "https://radio.example.com/live".to_string();

    let _ = update(&mut player, Message::PlayUrlChanged(format!("  {url}  ")));
    let _ = update(&mut player, Message::BookmarkUrl);

    assert!(player.play_url_open, "bookmarking keeps the panel open");
    assert_eq!(player.bookmarks, vec![url.clone()]);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_SAVED_NOTE)
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].bookmarks(), player.bookmarks.as_slice());
}

// A blank or whitespace-only box asks for a URL and writes no bookmark.
#[test]
fn a_blank_bookmark_box_asks_for_a_url() {
    let (mut player, _state) = player_with_play_url_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    assert_message_schedules_no_work(&mut player, Message::BookmarkUrl);
    assert!(player.play_url_open);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::PLAY_URL_EMPTY_NOTE)
    );
    assert!(player.bookmarks.is_empty());

    let _ = update(&mut player, Message::PlayUrlChanged("   ".to_string()));
    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::PLAY_URL_EMPTY_NOTE)
    );
    assert!(player.bookmarks.is_empty());
    assert!(store.snapshots().is_empty());
}

// A URL the play seam refuses shows the same wording a refused play does, and
// no entry is saved. The box keeps its text so the user can fix it.
#[test]
fn a_refused_bookmark_uses_the_play_seams_wording() {
    let (mut player, _state) = player_with_play_url_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    for (url, expected) in [
        (
            "http://example.com/live",
            "preview URL must use the https scheme (got \"http://example.com/live\")",
        ),
        (
            "https://127.0.0.1/live",
            "preview URL must not target an internal address (got \"https://127.0.0.1/live\")",
        ),
    ] {
        let _ = update(&mut player, Message::PlayUrlChanged(url.to_string()));
        let _ = update(&mut player, Message::BookmarkUrl);

        assert_eq!(player.play_url_note.as_deref(), Some(expected));
        assert_eq!(player.play_url_url, url);
        assert!(player.bookmarks.is_empty());
    }
    assert!(player.play_url_open);
    assert!(store.snapshots().is_empty());
}

// Pressing `Bookmark` again on a saved URL shows `Already bookmarked` and
// keeps a single entry and a single saved snapshot.
#[test]
fn a_duplicate_bookmark_is_refused_without_a_second_entry() {
    let (mut player, _state) = player_with_play_url_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let url = "https://radio.example.com/live".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));

    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(player.bookmarks, vec![url.clone()]);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(player.bookmarks, vec![url]);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_DUPLICATE_NOTE)
    );
    assert_eq!(
        store.snapshots().len(),
        1,
        "a duplicate changes no saved value"
    );
}

// A launch's saved bookmarks seed the player's list, and the next save carries
// them in saved order even though an unrelated setting changed.
#[test]
fn a_saved_bookmark_seeds_the_player_and_the_next_snapshot() {
    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_bookmarks(vec![
        "https://one.example/live".to_string(),
        "https://two.example/stream".to_string(),
    ]);
    player.adopt_saved_settings(saved);
    assert_eq!(
        player.bookmarks,
        vec![
            "https://one.example/live".to_string(),
            "https://two.example/stream".to_string()
        ]
    );

    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let _ = update(&mut player, Message::ToggleTimeDisplay);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].bookmarks(),
        &[
            "https://one.example/live".to_string(),
            "https://two.example/stream".to_string()
        ]
    );
}

// With the panel closed the button acts on nothing, even if the box happens to
// hold a valid URL.
#[test]
fn bookmarking_is_a_no_op_while_the_panel_is_closed() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://radio.example.com/live".to_string()),
    );

    assert_message_schedules_no_work(&mut player, Message::BookmarkUrl);

    assert!(!player.play_url_open);
    assert!(player.bookmarks.is_empty());
    assert!(player.play_url_note.is_none());
    assert!(store.snapshots().is_empty());
}
