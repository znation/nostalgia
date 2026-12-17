//! The Play URL panel's `Bookmark` button: saving a stream URL to the settings
//! file without playing it, and the four refusals that write nothing.

use super::*;
use crate::settings::{MAX_BOOKMARK_URL_BYTES, MAX_BOOKMARKS};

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

// The saved list has a byte bound per URL and a count bound so it can never
// push the settings file past the loader's one-MiB read cap: a URL at the
// bound is saved, one byte over is refused, and a list at the count bound
// refuses a fresh URL.
#[test]
fn a_url_over_the_byte_bound_or_a_full_list_is_refused() {
    let (mut player, _state) = player_with_play_url_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let prefix = "https://radio.example/";
    let at_bound = format!(
        "{prefix}{}",
        "a".repeat(MAX_BOOKMARK_URL_BYTES - prefix.len())
    );
    assert_eq!(at_bound.len(), MAX_BOOKMARK_URL_BYTES);
    let _ = update(&mut player, Message::PlayUrlChanged(at_bound.clone()));
    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(player.bookmarks, vec![at_bound.clone()]);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_SAVED_NOTE)
    );
    assert_eq!(store.snapshots().len(), 1);

    let over_bound = format!("{at_bound}a");
    assert_eq!(over_bound.len(), MAX_BOOKMARK_URL_BYTES + 1);
    let _ = update(&mut player, Message::PlayUrlChanged(over_bound));
    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_TOO_LONG_NOTE)
    );
    assert_eq!(player.bookmarks, vec![at_bound]);
    assert_eq!(store.snapshots().len(), 1, "an over-long URL is not saved");
}

// A list already holding the maximum number of bookmarks refuses a fresh one,
// keeping every saved URL and the file as it was.
#[test]
fn adding_past_the_bookmark_count_bound_is_refused() {
    let (mut player, _state) = player_with_play_url_open();
    let mut saved = Settings::default();
    saved.set_bookmarks(
        (1..MAX_BOOKMARKS)
            .map(|index| format!("https://radio.example/{index}"))
            .collect(),
    );
    player.adopt_saved_settings(saved);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let last = format!("https://radio.example/{MAX_BOOKMARKS}");
    let _ = update(&mut player, Message::PlayUrlChanged(last.clone()));
    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(player.bookmarks.len(), MAX_BOOKMARKS);
    assert_eq!(player.bookmarks.last(), Some(&last));
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_SAVED_NOTE)
    );
    assert_eq!(store.snapshots().len(), 1);

    let overflow = "https://radio.example/overflow".to_string();
    assert_ne!(overflow, last);
    let _ = update(&mut player, Message::PlayUrlChanged(overflow));
    let _ = update(&mut player, Message::BookmarkUrl);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARKS_FULL_NOTE)
    );
    assert_eq!(player.bookmarks.len(), MAX_BOOKMARKS);
    assert_eq!(player.bookmarks.last(), Some(&last));
    assert_eq!(
        store.snapshots().len(),
        1,
        "a full list saves nothing further"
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

/// A fresh player over the sample backend, ready for a remote bookmark: the
/// settings writes go to the returned in-memory store.
fn player_with_recording_settings() -> (WinampPlayer, Arc<Mutex<AppState>>, MemorySettingsStore) {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    (player, state, store)
}

// A remote bookmark saves the trimmed URL as the panel button does, in saved
// order, through the shared save point — and opens no panel, plays nothing,
// records no last-played URL, and schedules no follow-up work.
#[test]
fn remote_bookmark_saves_the_trimmed_url_without_opening_panels() {
    let (mut player, state, store) = player_with_recording_settings();

    assert_message_schedules_no_work(
        &mut player,
        Message::BookmarkStreamUrl("  https://radio.example.com/live  ".to_string()),
    );

    assert_eq!(
        player.bookmarks,
        vec!["https://radio.example.com/live".to_string()]
    );
    assert!(!player.play_url_open);
    assert!(!player.bookmarks_open);
    assert!(player.play_url_note.is_none());
    assert!(player.play_url_url.is_empty());
    assert!(player.last_play_url.is_none());
    assert!(!state.blocking_lock().is_playing);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].bookmarks(), player.bookmarks.as_slice());
}

// A repeat, a blank, and a URL the play seam refuses each leave the saved list
// and the settings file alone and schedule no work: the remote route has no
// inline note to show, so the player simply ignores them.
#[test]
fn a_repeated_blank_or_refused_remote_bookmark_changes_nothing() {
    let (mut player, _state, store) = player_with_recording_settings();
    let url = "https://radio.example.com/live".to_string();
    let _ = update(&mut player, Message::BookmarkStreamUrl(url.clone()));
    assert_eq!(store.snapshots().len(), 1);

    for value in [
        url.clone(),
        "   ".to_string(),
        "http://example.com/live".to_string(),
        "https://127.0.0.1/live".to_string(),
    ] {
        assert_message_schedules_no_work(&mut player, Message::BookmarkStreamUrl(value));
    }

    assert_eq!(player.bookmarks, vec![url]);
    assert_eq!(
        store.snapshots().len(),
        1,
        "a refused or duplicate bookmark writes nothing"
    );
    assert!(!player.play_url_open);
    assert!(!player.bookmarks_open);
}

// The remote route acts on the saved list only: a Play URL panel left open
// with typed text and a note keeps all of them when a bookmark arrives.
#[test]
fn a_remote_bookmark_leaves_an_open_play_url_panel_alone() {
    let (mut player, _state, store) = player_with_recording_settings();
    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://typed.example/live".to_string()),
    );
    let _ = update(&mut player, Message::BookmarkUrl);
    assert!(player.play_url_open);
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_SAVED_NOTE)
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::BookmarkStreamUrl("https://other.example/live".to_string()),
    );

    assert!(
        player.play_url_open,
        "the remote route opens and closes no panel"
    );
    assert!(!player.bookmarks_open);
    assert_eq!(player.play_url_url, "https://typed.example/live");
    assert_eq!(
        player.play_url_note.as_deref(),
        Some(crate::ui::views::BOOKMARK_SAVED_NOTE)
    );
    assert_eq!(
        player.bookmarks,
        vec![
            "https://typed.example/live".to_string(),
            "https://other.example/live".to_string()
        ]
    );
    assert_eq!(store.snapshots().len(), 2);
    assert_eq!(
        store.snapshots()[1].bookmarks(),
        player.bookmarks.as_slice()
    );
}

// The wire line the listener parses routes to the same save the panel button
// uses, so a `bookmark <url>` line adds the URL through the player's update.
#[test]
fn the_remote_bookmark_command_adds_the_url_through_update() {
    let (mut player, _state, store) = player_with_recording_settings();
    let command = crate::ipc::Command::Bookmark("https://radio.example/live".to_string());
    let line = command.line();
    let parsed = crate::ipc::parse_line(&line).expect("the bookmark wire line parses");

    let _ = update(
        &mut player,
        parsed
            .message()
            .expect("action commands map to a player message"),
    );

    assert_eq!(
        player.bookmarks,
        vec!["https://radio.example/live".to_string()]
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].bookmarks(), player.bookmarks.as_slice());
}
