use super::*;

#[test]
fn visualization_window_settings_are_undecorated_and_fixed_size() {
    use crate::ui::handlers::window::visualization_window_settings;

    let settings = visualization_window_settings();
    assert_eq!(settings.size, iced::Size::new(480.0, 270.0));
    assert!(!settings.decorations);
    assert!(!settings.resizable);
    assert!(
        !settings.exit_on_close_request,
        "a window-manager close must reach the update loop to clear the saved open state"
    );
}

#[test]
fn toggle_visualization_window_opens_then_closes() {
    let (mut player, _state) = test_player();

    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    let id = player
        .visualization_window
        .expect("opening must store the window id at once");

    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    assert_eq!(player.visualization_window, None);
    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.visualization_window, None);
}

#[test]
fn visualization_window_opened_confirms_the_id_only_while_open() {
    let (mut player, _state) = test_player();
    let stored = iced::window::Id::unique();
    player.visualization_window = Some(stored);
    let opened = iced::window::Id::unique();

    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowOpened(opened));
    assert_eq!(player.visualization_window, Some(opened));

    player.visualization_window = None;
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowOpened(stored));
    assert_eq!(player.visualization_window, None);
}

#[test]
fn window_closed_clears_the_visualization_id_and_ignores_foreign_ids() {
    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.visualization_window = Some(id);

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowClosed(iced::window::Id::unique()),
    );
    assert_eq!(player.visualization_window, Some(id));

    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.visualization_window, None);
}

#[test]
fn a_close_request_for_the_visualization_window_closes_only_it() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    assert_message_schedules_work(&mut player, Message::WindowCloseRequested(visualization));
    assert_eq!(player.visualization_window, None);
    assert_eq!(player.window_id, Some(main));
}

#[test]
fn the_close_button_closes_only_the_visualization_window() {
    let (mut player, _state) = player_with_window_id();
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    assert_message_schedules_work(&mut player, Message::CloseVisualizationWindow);
    assert_eq!(player.visualization_window, None);

    assert_message_schedules_no_work(&mut player, Message::CloseVisualizationWindow);
}

#[test]
fn dragging_the_title_band_needs_an_open_visualization_window() {
    let (mut player, _state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowDragged);

    player.visualization_window = Some(iced::window::Id::unique());
    assert_message_schedules_work(&mut player, Message::VisualizationWindowDragged);
}

#[test]
fn the_visualization_window_is_titled_for_its_id_only() {
    use crate::ui::handlers::window::{VISUALIZATION_WINDOW_TITLE, window_title};

    let (mut player, _state) = test_player();
    let visualization = iced::window::Id::unique();
    let main = iced::window::Id::unique();
    player.visualization_window = Some(visualization);
    player.window_id = Some(main);

    assert_eq!(
        window_title(&player, visualization),
        VISUALIZATION_WINDOW_TITLE
    );
    assert_eq!(window_title(&player, main), player.window_title());
}

#[test]
fn view_for_routes_the_visualization_window_to_its_own_tree() {
    let (mut player, _state) = test_player();
    let visualization = iced::window::Id::unique();
    let main = iced::window::Id::unique();
    player.visualization_window = Some(visualization);
    player.window_id = Some(main);
    let renderer = layout_capture::headless_renderer();

    let mut visualization_view = screen::view_for(&player, visualization);
    let captured = layout_capture::capture_text(&mut visualization_view, &renderer);
    let visualization_text: Vec<&str> = captured.texts().collect();
    assert!(
        visualization_text.contains(&"NOSTALGIA VISUALIZATION"),
        "the visualization window must draw its own title band: {visualization_text:?}"
    );
    assert!(
        !visualization_text.contains(&"NOSTALGIA LIBRARY"),
        "the visualization window must not draw the main tree: {visualization_text:?}"
    );

    let mut main_view = screen::view_for(&player, main);
    let captured = layout_capture::capture_text(&mut main_view, &renderer);
    let main_text: Vec<&str> = captured.texts().collect();
    assert!(
        main_text.contains(&"NOSTALGIA LIBRARY"),
        "the main window must keep drawing the main tree: {main_text:?}"
    );
    assert!(
        !main_text.contains(&"NOSTALGIA VISUALIZATION"),
        "the main window must not draw the visualization tree: {main_text:?}"
    );
}

#[test]
fn opening_and_closing_the_visualization_window_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleVisualizationWindow);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].visualization_window_visible());

    let _ = update(&mut player, Message::ToggleVisualizationWindow);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert!(!snapshots[1].visualization_window_visible());
}

#[test]
fn the_saved_visualization_state_ignores_the_playlist_window() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::TogglePlaylistWindow);
    let _ = update(&mut player, Message::TogglePlaylistWindow);
    let snapshots = store.snapshots();
    assert!(
        !snapshots.is_empty(),
        "the playlist window's open state should still be saved"
    );
    assert!(
        snapshots
            .iter()
            .all(|snapshot| !snapshot.visualization_window_visible()),
        "the playlist window's open state must not change the visualization line"
    );
}

#[test]
fn restore_visualization_window_opens_only_when_saved_visible() {
    use crate::ui::handlers::window::restore_visualization_window;

    let (mut player, _state) = test_player();
    assert_no_task(restore_visualization_window(&mut player, false));
    assert_eq!(player.visualization_window, None);

    let task = restore_visualization_window(&mut player, true);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "a saved-open window must request the open"
    );
    assert!(
        player.visualization_window.is_some(),
        "the id must be stored before the open task lands"
    );
}
