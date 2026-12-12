use super::*;

#[test]
fn toggle_time_display_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].time_display_remaining());

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].time_display_remaining());
}

#[test]
fn saved_time_display_mode_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut remaining = Settings::default();
    remaining.set_time_display_remaining(true);

    player.adopt_saved_settings(remaining.clone());
    assert_eq!(player.time_display, views::TimeDisplay::Remaining);
    assert_eq!(player.saved_settings, remaining);

    player.adopt_saved_settings(Settings::default());
    assert_eq!(player.time_display, views::TimeDisplay::Elapsed);
    assert_eq!(player.saved_settings, Settings::default());
}

#[test]
fn toggle_always_on_top_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleAlwaysOnTop);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].always_on_top());

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleAlwaysOnTop);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].always_on_top());
}

#[test]
fn saved_always_on_top_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut pinned = Settings::default();
    pinned.set_always_on_top(true);

    player.adopt_saved_settings(pinned.clone());
    assert!(player.always_on_top);
    assert_eq!(player.saved_settings, pinned);

    player.adopt_saved_settings(Settings::default());
    assert!(!player.always_on_top);
    assert_eq!(player.saved_settings, Settings::default());
}

#[test]
fn toggle_visualizer_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleVisualizer);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].visualizer_mode(), VisualizerMode::Off);

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleVisualizer);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_eq!(snapshots[1].visualizer_mode(), VisualizerMode::Spectrum);
}

#[test]
fn saved_visualizer_visibility_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut hidden = Settings::default();
    hidden.set_visualizer_mode(VisualizerMode::Off);

    player.adopt_saved_settings(hidden.clone());
    assert!(!player.visualizer_visible);
    assert_eq!(player.saved_settings, hidden);

    player.adopt_saved_settings(Settings::default());
    assert!(player.visualizer_visible);
    assert_eq!(player.saved_settings, Settings::default());
}

// The row's mode cycle saves each mode, and a saved scope restores as the
// oscilloscope rather than merely as a shown visualizer.
#[test]
fn cycled_visualizer_mode_reaches_the_saved_snapshot_and_restores() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::CycleVisualizerMode);
    let snapshots = store.snapshots();
    assert_eq!(
        snapshots.last().unwrap().visualizer_mode(),
        VisualizerMode::Scope,
        "the first click must save the oscilloscope"
    );

    let _ = update(&mut player, Message::CycleVisualizerMode);
    let snapshots = store.snapshots();
    assert_eq!(
        snapshots.last().unwrap().visualizer_mode(),
        VisualizerMode::Off,
        "the second click must save the hidden mode"
    );

    let mut scoped = Settings::default();
    scoped.set_visualizer_mode(VisualizerMode::Scope);
    player.adopt_saved_settings(scoped.clone());
    assert!(player.visualizer_visible);
    assert!(player.visualizer_scope);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Scope);
    assert_eq!(player.saved_settings, scoped);
}

// The remote command is not a toggle: each of the three words saves exactly
// that mode (Off included), and a saved scope restores as the oscilloscope.
#[test]
fn remote_visualizer_mode_reaches_the_saved_snapshot_and_restores() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    for mode in [
        VisualizerMode::Scope,
        VisualizerMode::Off,
        VisualizerMode::Spectrum,
    ] {
        let _ = update(&mut player, Message::SetVisualizerMode(mode));
        assert_eq!(
            store.snapshots().last().unwrap().visualizer_mode(),
            mode,
            "{mode:?}"
        );
    }
    assert_eq!(store.snapshots().len(), 3);

    let mut scoped = Settings::default();
    scoped.set_visualizer_mode(VisualizerMode::Scope);
    player.adopt_saved_settings(scoped.clone());
    assert!(player.visualizer_visible);
    assert!(player.visualizer_scope);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Scope);
    assert_eq!(player.saved_settings, scoped);
}

#[test]
fn toggle_panels_reach_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleEqualizerPanel);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(!snapshots[0].eq_panel_visible());
    assert!(snapshots[0].library_panel_visible());

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleLibraryPanel);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].eq_panel_visible());
    assert!(!snapshots[1].library_panel_visible());
}

#[test]
fn saved_panel_visibility_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut hidden = Settings::default();
    hidden.set_eq_panel_visible(false);
    hidden.set_library_panel_visible(false);

    player.adopt_saved_settings(hidden.clone());
    assert!(!player.eq_panel_visible);
    assert!(!player.library_panel_visible);
    assert_eq!(player.saved_settings, hidden);

    player.adopt_saved_settings(Settings::default());
    assert!(player.eq_panel_visible);
    assert!(player.library_panel_visible);
    assert_eq!(player.saved_settings, Settings::default());
}

#[test]
fn toggle_window_shade_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleWindowShade);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].shaded());
    assert!(player.shaded);

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleWindowShade);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].shaded());
    assert!(!player.shaded);
}

#[test]
fn saved_shade_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut shaded = Settings::default();
    shaded.set_shaded(true);

    player.adopt_saved_settings(shaded.clone());
    assert!(player.shaded);
    assert_eq!(player.saved_settings, shaded);

    player.adopt_saved_settings(Settings::default());
    assert!(!player.shaded);
    assert_eq!(player.saved_settings, Settings::default());
}

#[test]
fn toggle_playlist_window_shade_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].playlist_window_shaded());
    assert!(player.playlist_window_shaded);

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].playlist_window_shaded());
    assert!(!player.playlist_window_shaded);
}

#[test]
fn set_playlist_window_shade_saves_only_when_the_state_changes() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::SetPlaylistWindowShade(true));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].playlist_window_shaded());
    assert!(player.playlist_window_shaded);

    let _ = update(&mut player, Message::SetPlaylistWindowShade(true));
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::SetPlaylistWindowShade(false));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].playlist_window_shaded());
    assert!(!player.playlist_window_shaded);
}

#[test]
fn a_playlist_window_resize_reaches_the_saved_snapshot_once() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);

    let resized = iced::Size::new(700.0, 420.0);
    let _ = update(&mut player, Message::WindowResized(playlist, resized));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].playlist_window_size(), Some((700.0, 420.0)));

    let _ = update(&mut player, Message::WindowResized(playlist, resized));
    assert_eq!(
        store.snapshots().len(),
        1,
        "a repeated identical size writes nothing"
    );
}

#[test]
fn a_visualization_window_resize_reaches_the_saved_snapshot_once() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let resized = iced::Size::new(700.0, 420.0);
    let _ = update(&mut player, Message::WindowResized(visualization, resized));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].visualization_window_size(),
        Some((700.0, 420.0))
    );

    let _ = update(&mut player, Message::WindowResized(visualization, resized));
    assert_eq!(
        store.snapshots().len(),
        1,
        "a repeated identical size writes nothing"
    );
}

#[test]
fn saved_playlist_window_shade_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut shaded = Settings::default();
    shaded.set_playlist_window_shaded(true);

    player.adopt_saved_settings(shaded.clone());
    assert!(player.playlist_window_shaded);
    assert_eq!(player.saved_settings, shaded);

    player.adopt_saved_settings(Settings::default());
    assert!(!player.playlist_window_shaded);
    assert_eq!(player.saved_settings, Settings::default());
}

#[test]
fn shaded_eq_toggle_saves_nothing() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.shaded = true;
    player.saved_settings.set_shaded(true);

    let _ = update(&mut player, Message::ToggleEqualizerPanel);
    assert!(player.eq_panel_visible);
    assert!(store.snapshots().is_empty());
}

// The `title_format=` line's round trip is driven through the field the
// launch adopts and the Preferences panel's title box writes.
#[test]
fn the_title_format_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.title_format = Some("%t [%l]".to_string());

    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].title_format(),
        Some("%t [%l]"),
        "the format must reach the saved snapshot"
    );

    player.title_format = None;
    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_eq!(snapshots[1].title_format(), None);
}

#[test]
fn saved_autoscroll_choice_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    assert!(player.marquee_autoscroll);
    let mut stopped = Settings::default();
    stopped.set_autoscroll(false);

    player.adopt_saved_settings(stopped);
    assert!(!player.marquee_autoscroll);

    player.adopt_saved_settings(Settings::default());
    assert!(player.marquee_autoscroll);
}

#[test]
fn saved_title_format_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut formatted = Settings::default();
    formatted.set_title_format(Some("%t [%l]".to_string()));

    player.adopt_saved_settings(formatted.clone());
    assert_eq!(player.title_format.as_deref(), Some("%t [%l]"));
    assert_eq!(player.saved_settings, formatted);

    player.adopt_saved_settings(Settings::default());
    assert_eq!(player.title_format, None);
    assert_eq!(player.saved_settings, Settings::default());
}

// Like `title_format=`, the `key-<action>=` rows have no menu editor; this
// drives the field the launch adopts and the persist that writes it back.
#[test]
fn the_keymap_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let mut keymap = player.keymap.clone();
    assert!(keymap.set("next", "j").is_ok());
    player.keymap = keymap.clone();

    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].keymap(), &keymap);

    player.keymap = Settings::default().keymap().clone();
    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(
        snapshots[1].keymap().overrides().next().is_none(),
        "clearing the overrides writes the classic table back"
    );
}

#[test]
fn saved_keymap_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    let mut keymap = saved.keymap().clone();
    assert!(keymap.set("next", "j").is_ok());
    saved.set_keymap(keymap);

    player.adopt_saved_settings(saved.clone());
    assert_eq!(player.keymap, *saved.keymap());
    assert_eq!(player.saved_settings, saved);

    player.adopt_saved_settings(Settings::default());
    assert!(player.keymap.overrides().next().is_none());
}

#[test]
fn toggle_autoscroll_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleAutoscroll);
    assert!(!player.marquee_autoscroll);
    assert!(
        !store.snapshots().last().expect("a snapshot").autoscroll(),
        "the autoscroll choice must reach the saved snapshot"
    );
}
