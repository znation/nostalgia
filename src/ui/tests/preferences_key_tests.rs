//! The Preferences panel's key row: the action it seeds, the typed keysym, and
//! the saved keymap override the row writes.

use super::*;

use crate::ui::views::{
    PREFERENCES_KEY_CLAIMED_NOTE, PREFERENCES_KEY_EMPTY_NOTE, PREFERENCES_KEY_MALFORMED_NOTE,
};

/// Builds a plain `KeyPressed` event for `key`, filling the fields the
/// shortcut mapper ignores with neutral values.
fn key_pressed(key: iced::keyboard::Key) -> iced::keyboard::Event {
    iced::keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::KeyA),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::NONE,
        text: None,
        repeat: false,
    }
}

/// The message `player`'s current keymap maps a plain character press to.
fn mapped_letter(player: &WinampPlayer, letter: &str) -> Option<Message> {
    super::shortcuts::message_for_with(
        &player.keymap,
        key_pressed(iced::keyboard::Key::Character(letter.into())),
    )
}

// Opening the Preferences panel seeds the key row from the settings keymap's
// first action, with an empty box and no note.
#[test]
fn toggle_preferences_seeds_the_first_key_action_and_an_empty_box() {
    let (_recording, player, _state) = player_with_preferences_open();
    let first = crate::settings::keymap::ACTIONS[0].name;
    assert_eq!(player.preferences_key_action, first);
    assert_eq!(
        player.keymap.binding_text(player.preferences_key_action),
        "z (default)"
    );
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
}

// Picking another action moves the row and clears the typed text and any
// stale note; a name outside the table changes nothing.
#[test]
fn picking_a_key_action_moves_the_row_and_clears_the_box_and_note() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    player.preferences_key_text = "j".to_string();
    player.preferences_key_note = Some("stale".to_string());

    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    assert_eq!(player.preferences_key_action, "next");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());

    let _ = update(
        &mut player,
        Message::PreferencesKeyActionPicked("not-an-action"),
    );
    assert_eq!(player.preferences_key_action, "next");
}

// The Bookmarks panel's chord is a pickable row in the key list, seeded with
// its classic default until the user moves it.
#[test]
fn bookmarks_is_pickable_and_seeds_its_default_binding() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(
        &mut player,
        Message::PreferencesKeyActionPicked("bookmarks"),
    );
    assert_eq!(player.preferences_key_action, "bookmarks");
    assert_eq!(player.keymap.binding_text("bookmarks"), "ctrl+d (default)");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
}

// `Set` stores the typed keysym through the settings parser, maps the new
// chord live, drops the action's classic chord, and reaches the next saved
// snapshot.
#[test]
fn setting_a_binding_applies_live_and_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    assert!(player.preferences_open);
    assert_eq!(player.keymap.binding_text("next"), "j");
    assert!(matches!(
        mapped_letter(&player, "j"),
        Some(Message::NextTrack)
    ));
    assert!(mapped_letter(&player, "b").is_none());
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
    let snapshot = store.snapshots().last().cloned().expect("a save");
    assert_eq!(snapshot.keymap().binding_text("next"), "j");
}

// A blank `Set` binds nothing and asks for a key; the `Clear` row is how an
// action is unbound.
#[test]
fn an_empty_set_shows_the_type_a_key_note_and_changes_nothing() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("   ".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    assert_eq!(
        player.preferences_key_note.as_deref(),
        Some(PREFERENCES_KEY_EMPTY_NOTE)
    );
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
}

// A malformed keysym leaves the map alone and names the parser's rule.
#[test]
fn a_malformed_keysym_shows_the_note_and_leaves_the_keymap_alone() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("hyper+j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    assert_eq!(
        player.preferences_key_note.as_deref(),
        Some(PREFERENCES_KEY_MALFORMED_NOTE)
    );
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
}

// A chord another saved override claims is refused with the claiming action
// named, and neither action's map entry changes.
#[test]
fn a_claimed_keysym_names_the_claiming_action_and_changes_nothing() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let expected = format!("{PREFERENCES_KEY_CLAIMED_NOTE} next");
    assert_eq!(
        player.preferences_key_note.as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(player.keymap.binding_text("next"), "j");
    assert_eq!(player.keymap.binding_text("play"), "x (default)");
}

// `Clear` writes an unbound override for the selected action only.
#[test]
fn clear_unbinds_the_selected_action_and_leaves_the_others_alone() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("k".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(&mut player, Message::PreferencesKeyBindingCleared);

    assert_eq!(player.keymap.binding_text("next"), "Unbound");
    assert_eq!(player.keymap.binding_text("play"), "k");
    assert!(player.keymap.override_for("next").is_some());
    assert!(mapped_letter(&player, "b").is_none());
    assert!(!matches!(
        mapped_letter(&player, "j"),
        Some(Message::NextTrack)
    ));
}

// `Default` drops only the selected action's override, restoring its classic
// binding and leaving another action's saved chord in place.
#[test]
fn default_restores_one_classic_binding_and_keeps_the_other_overrides() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("k".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let _ = update(&mut player, Message::PreferencesKeyBindingDefaulted);
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    assert_eq!(player.keymap.binding_text("play"), "k");
}

// `Reset all` drops every override and the next saved snapshot carries none.
#[test]
fn reset_all_clears_every_override_and_the_next_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("k".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let _ = update(&mut player, Message::PreferencesKeymapReset);
    assert!(player.keymap.overrides().next().is_none());
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    let snapshot = store.snapshots().last().cloned().expect("a save");
    assert!(snapshot.keymap().overrides().next().is_none());
}

// An adopted `key-next=j` snapshot shows through the row's current binding.
#[test]
fn an_adopted_saved_binding_seeds_the_current_line() {
    let mut saved = Settings::default();
    let mut keymap = saved.keymap().clone();
    assert!(keymap.set("next", "j").is_ok());
    saved.set_keymap(keymap);
    let (mut player, _state) = test_player();
    player.adopt_saved_settings(saved);
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));

    assert_eq!(player.keymap.binding_text("next"), "j");
}

// Every key-row handler is a no-op while the panel is closed.
#[test]
fn key_row_handlers_are_noops_while_the_panel_is_closed() {
    let (mut player, _state) = test_player();
    assert!(!player.preferences_open);
    for message in [
        Message::PreferencesKeyActionPicked("next"),
        Message::PreferencesKeyBindingChanged("j".to_string()),
        Message::PreferencesKeyBindingSubmitted,
        Message::PreferencesKeyBindingCleared,
        Message::PreferencesKeyBindingDefaulted,
        Message::PreferencesKeymapReset,
    ] {
        let _ = update(&mut player, message);
    }

    assert!(player.keymap.overrides().next().is_none());
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
}

// The remote reset drops every override with the panel closed, and the next
// saved snapshot carries none; playback, panels, and the other settings stay
// untouched.
#[test]
fn reset_keys_remote_clears_every_override_with_the_panel_closed() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::TogglePreferences);
    assert!(!player.preferences_open, "the panel is closed first");
    let volume_before = state.blocking_lock().volume();

    let _ = update(&mut player, Message::ResetKeysRemote);

    assert!(player.keymap.overrides().next().is_none());
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    assert!(!player.preferences_open, "the command opens no panel");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
    assert_eq!(state.blocking_lock().volume(), volume_before);
    assert!(player.bookmarks.is_empty());
    assert!(!player.play_url_open);
    let snapshot = store.snapshots().last().cloned().expect("a save");
    assert!(snapshot.keymap().overrides().next().is_none());
}

// With the Preferences panel open the remote reset leaves the panel and its
// key row's box and note untouched while it drops the overrides; the row's
// `Current:` line re-renders from the restored map on the next draw.
#[test]
fn reset_keys_remote_with_the_panel_open_leaves_the_panel_and_row_alone() {
    let (mut player, _state) = test_player();
    open_preferences(&mut player);
    assert!(player.keymap.set("next", "j").is_ok());
    player.preferences_key_text = "typed".to_string();
    player.preferences_key_note = Some("stale".to_string());

    let _ = update(&mut player, Message::ResetKeysRemote);

    assert!(player.preferences_open);
    assert_eq!(player.preferences_key_text, "typed");
    assert_eq!(player.preferences_key_note.as_deref(), Some("stale"));
    assert!(player.keymap.overrides().next().is_none());
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
}

// Resetting a map with no overrides changes nothing and writes no settings.
#[test]
fn reset_keys_remote_with_no_overrides_writes_nothing() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ResetKeysRemote);

    assert!(player.keymap.overrides().next().is_none());
    assert!(store.snapshots().is_empty(), "the reset writes no settings");
}
