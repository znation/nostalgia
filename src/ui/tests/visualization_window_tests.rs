use super::*;

#[test]
fn visualization_window_settings_are_undecorated_and_resizable() {
    use crate::ui::handlers::window::{
        VISUALIZATION_WINDOW_MIN_SIZE, visualization_window_settings,
    };

    let size = iced::Size::new(640.0, 400.0);
    let settings = visualization_window_settings(iced::window::Position::Default, size);
    assert_eq!(settings.size, size);
    assert!(!settings.decorations);
    assert!(
        settings.resizable,
        "the windowed visualization must resize from its corner grip"
    );
    assert_eq!(
        settings.min_size,
        Some(VISUALIZATION_WINDOW_MIN_SIZE),
        "the visualization window must never shrink below its minimum"
    );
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
fn visualization_window_opened_ignores_a_stale_id() {
    let (mut player, _state) = test_player();
    let newer = iced::window::Id::unique();
    let stale = iced::window::Id::unique();
    player.visualization_window = Some(newer);

    // A close and reopen can leave an earlier open's confirmation in flight;
    // it must not replace the newer window's id.
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowOpened(stale));
    assert_eq!(player.visualization_window, Some(newer));

    // The matching confirmation leaves the stored id in place.
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowOpened(newer));
    assert_eq!(player.visualization_window, Some(newer));

    // A close before the open task lands leaves the window closed.
    player.visualization_window = None;
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowOpened(newer));
    assert_eq!(player.visualization_window, None);

    // Nor may a late reply from an older open replace a newer window's id.
    let reopened = iced::window::Id::unique();
    player.visualization_window = Some(reopened);
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowOpened(newer));
    assert_eq!(player.visualization_window, Some(reopened));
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
    let mut saved = Settings::default();
    saved.set_visualization_window_position(Some((16.0, 24.0)));
    player.adopt_saved_settings(saved);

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
    assert_eq!(
        player.visualization_window_position,
        Some((16.0, 24.0)),
        "the restored window must keep the saved launch point"
    );
}

// A double click on the visualization field is the fullscreen gesture; a
// single click publishes nothing. The center point lands in the field below
// the title band, not on the title band's own press region.
#[test]
fn double_clicking_the_visualization_field_toggles_fullscreen() {
    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.visualization_window = Some(id);
    let mut renderer = layout_capture::headless_renderer();
    // The window's field spans 480 px below the 12 px title band; the root
    // column is height-Fill, so its laid-out size is taller than the field.
    let field_center = iced::Point::new(240.0, 12.0 + 129.0);

    let single =
        layout_capture::click_at(screen::view_for(&player, id), &mut renderer, field_center);
    assert!(
        !single
            .iter()
            .any(|message| matches!(message, Message::ToggleVisualizationFullscreen)),
        "a single click on the field must not toggle fullscreen: {single:?}"
    );

    let double_click = [
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )),
    ];
    let messages = layout_capture::publish_at(
        screen::view_for(&player, id),
        &mut renderer,
        &double_click,
        field_center,
    );
    let toggles = messages
        .iter()
        .filter(|message| matches!(message, Message::ToggleVisualizationFullscreen))
        .count();
    assert_eq!(
        toggles, 1,
        "a double click on the field must publish exactly one ToggleVisualizationFullscreen: {messages:?}"
    );
}

/// The single window action a fullscreen task schedules, awaited under
/// [`TASK_TIMEOUT`].
async fn fullscreen_window_action(task: Task<Message>) -> iced_runtime::Action<Message> {
    use futures::StreamExt;

    let mut stream =
        iced_runtime::task::into_stream(task).expect("the fullscreen handler must schedule work");
    await_or_timeout("visualization window mode", TASK_TIMEOUT, stream.next())
        .await
        .expect("the fullscreen handler must schedule one window action")
}

#[test]
fn double_click_toggles_between_fullscreen_and_windowed_modes() {
    use iced::window::Mode;
    use iced_runtime::Action;
    use iced_runtime::window::Action as WindowAction;

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.visualization_window = Some(id);

    let task = update(&mut player, Message::ToggleVisualizationFullscreen);
    assert!(player.visualization_fullscreen);
    let action = futures::executor::block_on(fullscreen_window_action(task));
    assert!(
        matches!(
            action,
            Action::Window(WindowAction::SetMode(action_id, Mode::Fullscreen))
                if action_id == id
        ),
        "the first double click must request fullscreen: {action:?}"
    );

    let task = update(&mut player, Message::ToggleVisualizationFullscreen);
    assert!(!player.visualization_fullscreen);
    let action = futures::executor::block_on(fullscreen_window_action(task));
    assert!(
        matches!(
            action,
            Action::Window(WindowAction::SetMode(action_id, Mode::Windowed))
                if action_id == id
        ),
        "the second double click must request the windowed mode: {action:?}"
    );
}

#[test]
fn fullscreen_without_an_open_window_only_flips_the_flag() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::ToggleVisualizationFullscreen);
    assert!(player.visualization_fullscreen);

    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    assert!(
        !player.visualization_fullscreen,
        "a newly opened visualization window must start windowed"
    );
}

#[test]
fn escape_leaves_fullscreen_and_restores_the_windowed_mode() {
    use iced::window::Mode;
    use iced_runtime::Action;
    use iced_runtime::window::Action as WindowAction;

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.visualization_window = Some(id);
    player.visualization_fullscreen = true;

    let task = update(&mut player, Message::ExitVisualizationFullscreen);
    assert!(!player.visualization_fullscreen);
    let action = futures::executor::block_on(fullscreen_window_action(task));
    assert!(
        matches!(
            action,
            Action::Window(WindowAction::SetMode(action_id, Mode::Windowed))
                if action_id == id
        ),
        "Escape must restore the windowed mode: {action:?}"
    );
}

#[test]
fn remote_fullscreen_sets_and_clears_the_open_windows_mode() {
    use iced::window::Mode;
    use iced_runtime::Action;
    use iced_runtime::window::Action as WindowAction;

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.visualization_window = Some(id);

    let task = update(&mut player, Message::SetVisualizationFullscreen(true));
    assert!(player.visualization_fullscreen);
    let action = futures::executor::block_on(fullscreen_window_action(task));
    assert!(
        matches!(
            action,
            Action::Window(WindowAction::SetMode(action_id, Mode::Fullscreen))
                if action_id == id
        ),
        "the remote fullscreen command must request fullscreen: {action:?}"
    );

    assert_message_schedules_no_work(&mut player, Message::SetVisualizationFullscreen(true));
    assert!(player.visualization_fullscreen);

    let task = update(&mut player, Message::SetVisualizationFullscreen(false));
    assert!(!player.visualization_fullscreen);
    let action = futures::executor::block_on(fullscreen_window_action(task));
    assert!(
        matches!(
            action,
            Action::Window(WindowAction::SetMode(action_id, Mode::Windowed))
                if action_id == id
        ),
        "the remote windowed command must request the windowed mode: {action:?}"
    );

    assert_message_schedules_no_work(&mut player, Message::SetVisualizationFullscreen(false));
    assert!(!player.visualization_fullscreen);
}

#[test]
fn remote_fullscreen_without_an_open_window_changes_nothing() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::SetVisualizationFullscreen(true));
    assert!(!player.visualization_fullscreen);

    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    assert!(
        !player.visualization_fullscreen,
        "the next open after a remote fullscreen with no window must start windowed"
    );
}

#[test]
fn every_visualization_close_path_clears_fullscreen() {
    let (mut player, _state) = player_with_window_id();
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);
    player.visualization_fullscreen = true;
    assert_message_schedules_work(&mut player, Message::CloseVisualizationWindow);
    assert!(!player.visualization_fullscreen);

    player.visualization_window = Some(visualization);
    player.visualization_fullscreen = true;
    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    assert!(!player.visualization_fullscreen);

    player.visualization_window = Some(visualization);
    player.visualization_fullscreen = true;
    assert_message_schedules_no_work(&mut player, Message::WindowClosed(visualization));
    assert!(!player.visualization_fullscreen);

    player.visualization_window = Some(visualization);
    player.visualization_fullscreen = true;
    assert_message_schedules_work(&mut player, Message::WindowCloseRequested(visualization));
    assert!(!player.visualization_fullscreen);
}
