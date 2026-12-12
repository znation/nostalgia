use super::*;

#[test]
fn window_id_resolved_applies_a_saved_always_on_top_level() {
    let (mut player, _state) = test_player();
    player.always_on_top = true;
    let id = iced::window::Id::unique();

    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));

    player.always_on_top = false;
    let id = iced::window::Id::unique();

    // The id arm now always queries the main window's position, so it schedules
    // work even without a saved level or a restored shade.
    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));
}

#[test]
fn window_moved_reaches_the_saved_snapshot() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].window_position(), Some((300.0, 200.0)));

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(store.snapshots().len(), 1);
}

// Each window's move lands in its own saved position: the playlist window's
// point never overwrites the main window's, and vice versa.
#[test]
fn window_moved_stores_the_playlist_and_main_positions_independently() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(player.playlist_window_position, None);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(10.0, 20.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(player.playlist_window_position, Some((10.0, 20.0)));

    let snapshots = store.snapshots();
    let last = snapshots.last().expect("both moves save a snapshot");
    assert_eq!(last.window_position(), Some((300.0, 200.0)));
    assert_eq!(last.playlist_window_position(), Some((10.0, 20.0)));
}

#[test]
fn playlist_window_restore_opens_only_when_the_saved_flag_holds() {
    let (mut player, _state) = test_player();
    player.playlist_window_visible = false;
    assert!(
        player.playlist_window.is_none(),
        "a fresh player has no playlist window"
    );

    let _ = crate::ui::handlers::window::restore_playlist_window(&mut player);
    assert!(
        player.playlist_window.is_none(),
        "a saved closed flag must leave the playlist window closed"
    );

    player.playlist_window_visible = true;
    player.playlist_window_shaded = true;
    let _ = crate::ui::handlers::window::restore_playlist_window(&mut player);
    assert!(
        player.playlist_window.is_some(),
        "a saved open flag must reopen the playlist window"
    );
    assert!(
        player.playlist_window_shaded,
        "a saved rolled-up window must reopen as the strip"
    );
}

#[test]
fn playlist_window_settings_size_to_the_saved_window_while_the_visualization_takes_its_own_size() {
    use crate::ui::handlers::window::{
        PLAYLIST_WINDOW_SIZE, VISUALIZATION_WINDOW_MIN_SIZE, playlist_window_settings,
        visualization_window_settings,
    };

    let size = iced::Size::new(700.0, 500.0);
    let settings = playlist_window_settings(iced::window::Position::Default, false, size);
    assert_eq!(settings.size, size);
    assert!(!settings.decorations);
    assert!(
        settings.resizable,
        "the unshaded playlist window must resize from its corner grip"
    );
    assert_eq!(
        settings.min_size,
        Some(PLAYLIST_WINDOW_SIZE),
        "the unshaded playlist window must never shrink below its original size"
    );
    assert!(
        !settings.exit_on_close_request,
        "a window-manager close must reach the update loop to clear the saved open state"
    );

    let shaded = playlist_window_settings(iced::window::Position::Default, true, size);
    assert_eq!(
        shaded.size,
        iced::Size::new(700.0, views::SHADED_HEIGHT),
        "a rolled-up resized window must keep its width at the strip height"
    );
    assert!(!shaded.decorations);
    assert!(!shaded.resizable);
    assert_eq!(shaded.min_size, None, "the strip is a fixed-size window");

    let visualization = visualization_window_settings(iced::window::Position::Default, size);
    assert!(
        visualization.resizable,
        "the windowed visualization must resize from its corner grip"
    );
    assert_eq!(
        visualization.min_size,
        Some(VISUALIZATION_WINDOW_MIN_SIZE),
        "the visualization window must never shrink below its minimum"
    );
    assert_eq!(visualization.size, size);
}

#[test]
fn toggle_playlist_window_opens_then_closes() {
    let (mut player, _state) = test_player();

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(player.playlist_window_visible);
    let id = player
        .playlist_window
        .expect("opening must store the window id at once");

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);

    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.playlist_window, None);
    assert!(!player.playlist_window_visible);
}

// The remote-control commands deliver the same toggle messages the local
// controls do, so a second invocation opens and closes each separate window
// through the path the PL button, OPTIONS rows, and keyboard already use.
#[test]
fn remote_window_commands_toggle_the_separate_windows() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, crate::ipc::Command::PlaylistWindow.message());
    assert!(player.playlist_window_visible);
    let playlist = player
        .playlist_window
        .expect("opening must store the playlist window id at once");

    let _ = update(&mut player, crate::ipc::Command::PlaylistWindow.message());
    assert!(!player.playlist_window_visible);
    let _ = update(&mut player, Message::WindowClosed(playlist));
    assert_eq!(player.playlist_window, None);

    let _ = update(
        &mut player,
        crate::ipc::Command::VisualizationWindow.message(),
    );
    assert!(player.visualization_window.is_some());
    player.visualization_fullscreen = true;

    let _ = update(
        &mut player,
        crate::ipc::Command::VisualizationWindow.message(),
    );
    assert_eq!(player.visualization_window, None);
    assert!(!player.visualization_fullscreen);
}

// Closing asks the window system to close the stored id and keeps that id
// until `WindowClosed` confirms it. A press in that interval must reopen the
// editor rather than close the already-closing id again: the PL button, Alt+E
// and the OPTIONS row are toggles in both directions.
#[test]
fn toggle_playlist_window_reopens_before_the_close_confirmation() {
    let (mut player, _state) = test_player();

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let first = player
        .playlist_window
        .expect("opening must store the window id at once");
    assert!(player.playlist_window_visible);

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);
    assert_eq!(
        player.playlist_window,
        Some(first),
        "the closed id stays stored until WindowClosed confirms the close"
    );

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(
        player.playlist_window_visible,
        "a press while the close is in flight must reopen the window"
    );
    let reopened = player
        .playlist_window
        .expect("reopening must store the new window id at once");
    assert_ne!(reopened, first);

    assert_message_schedules_no_work(&mut player, Message::WindowClosed(first));
    assert_eq!(
        player.playlist_window,
        Some(reopened),
        "the earlier close's confirmation must not clear the reopened id"
    );
    assert!(player.playlist_window_visible);
}

#[test]
fn window_opened_ignores_a_stale_playlist_id() {
    let (mut player, _state) = test_player();
    let newer = iced::window::Id::unique();
    let stale = iced::window::Id::unique();
    player.playlist_window = Some(newer);
    player.playlist_window_visible = true;

    // A close and reopen can leave an earlier open's confirmation in flight;
    // it must not replace the newer window's id.
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(stale));
    assert_eq!(player.playlist_window, Some(newer));

    // The matching confirmation leaves the stored id in place.
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(newer));
    assert_eq!(player.playlist_window, Some(newer));

    // A close before the open task lands leaves the state alone.
    player.playlist_window_visible = false;
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(newer));
    assert_eq!(player.playlist_window, Some(newer));
    assert!(!player.playlist_window_visible);
}

#[test]
fn window_closed_ignores_a_foreign_id() {
    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.playlist_window = Some(id);
    player.playlist_window_visible = true;

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowClosed(iced::window::Id::unique()),
    );
    assert_eq!(player.playlist_window, Some(id));
    assert!(player.playlist_window_visible);
}

#[test]
fn a_close_request_for_the_playlist_window_closes_only_it() {
    let (mut player, _state) = player_with_window_id();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    assert_message_schedules_work(&mut player, Message::WindowCloseRequested(playlist));
    assert!(!player.playlist_window_visible);
}

// The title-bar close button is a close request like the toggle and the window
// manager's: it must clear the open flag in the same message, because the save
// point follows that message. Waiting for `WindowClosed` would save the window
// as open, and an exit before the confirmation would reopen it at the next
// launch.
#[test]
fn the_playlist_close_button_saves_the_window_closed_at_once() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    // The last save recorded the window open, as every prior save point does.
    player.saved_settings.set_playlist_window_visible(true);

    assert_message_schedules_work(&mut player, Message::ClosePlaylistWindow);
    assert!(
        !player.playlist_window_visible,
        "the close button must clear the open flag before WindowClosed arrives"
    );
    let snapshots = store.snapshots();
    let last = snapshots
        .last()
        .expect("the close message saves a snapshot");
    assert!(
        !last.playlist_window_visible(),
        "the close message's snapshot must not record the window as open"
    );
}

#[test]
fn the_playlist_window_is_titled_for_its_id_only() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_TITLE, window_title};

    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    let main = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.window_id = Some(main);

    assert_eq!(window_title(&player, playlist), PLAYLIST_WINDOW_TITLE);
    assert_eq!(window_title(&player, main), player.window_title());
}

#[test]
fn view_for_routes_the_playlist_window_to_its_own_tree() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    let main = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.window_id = Some(main);
    let renderer = layout_capture::headless_renderer();

    let mut playlist_view = screen::view_for(&player, playlist);
    let captured = layout_capture::capture_text(&mut playlist_view, &renderer);
    let playlist_text: Vec<&str> = captured.texts().collect();
    assert!(
        playlist_text.contains(&"NOSTALGIA PLAYLIST"),
        "the playlist window must draw its own title band: {playlist_text:?}"
    );
    assert!(
        !playlist_text.contains(&"NOSTALGIA"),
        "the playlist window must not draw the main tree's title bar: {playlist_text:?}"
    );

    let mut main_view = screen::view_for(&player, main);
    let captured = layout_capture::capture_text(&mut main_view, &renderer);
    let main_text: Vec<&str> = captured.texts().collect();
    assert!(
        main_text.contains(&"NOSTALGIA LIBRARY"),
        "the main window must keep drawing the main tree: {main_text:?}"
    );
    assert!(
        !main_text.contains(&"NOSTALGIA PLAYLIST"),
        "the main window must not draw the playlist tree: {main_text:?}"
    );
}

#[test]
fn saved_window_position_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut moved = Settings::default();
    moved.set_window_position(Some((10.0, -20.0)));

    player.adopt_saved_settings(moved);
    assert_eq!(player.window_position, Some((10.0, -20.0)));

    player.adopt_saved_settings(Settings::default());
    assert_eq!(player.window_position, None);
}

#[test]
fn saved_visualization_window_position_is_adopted_at_boot() {
    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_visualization_window_position(Some((-5.0, 12.0)));

    player.adopt_saved_settings(saved);
    assert_eq!(player.visualization_window_position, Some((-5.0, 12.0)));

    player.adopt_saved_settings(Settings::default());
    assert_eq!(player.visualization_window_position, None);
}

#[test]
fn saved_visualization_window_size_is_adopted_at_boot() {
    use crate::ui::handlers::window::{
        VISUALIZATION_WINDOW_MIN_SIZE, VISUALIZATION_WINDOW_SIZE, visualization_window_settings,
    };

    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_visualization_window_size(Some((700.0, 420.0)));

    player.adopt_saved_settings(saved);
    assert_eq!(
        player.visualization_window_size,
        iced::Size::new(700.0, 420.0)
    );
    assert_eq!(
        visualization_window_settings(
            iced::window::Position::Default,
            player.visualization_window_size
        )
        .size,
        iced::Size::new(700.0, 420.0),
        "the open uses the adopted size"
    );

    player.adopt_saved_settings(Settings::default());
    assert_eq!(
        player.visualization_window_size, VISUALIZATION_WINDOW_SIZE,
        "an absent saved size falls back to the default"
    );

    let mut undersized = Settings::default();
    undersized.set_visualization_window_size(Some((100.0, 50.0)));
    player.adopt_saved_settings(undersized);
    assert_eq!(
        visualization_window_settings(
            iced::window::Position::Default,
            player.visualization_window_size
        )
        .size,
        VISUALIZATION_WINDOW_MIN_SIZE,
        "a saved size below the minimum opens at 240×135"
    );
}

#[test]
fn window_moved_stores_the_visualization_position_independently() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    let _ = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(10.0, 20.0), Some(false)),
    );
    assert_eq!(player.visualization_window_position, None);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(40.0, 50.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(player.playlist_window_position, Some((10.0, 20.0)));
    assert_eq!(player.visualization_window_position, Some((40.0, 50.0)));

    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the moves save a snapshot");
    assert_eq!(last.window_position(), Some((300.0, 200.0)));
    assert_eq!(last.playlist_window_position(), Some((10.0, 20.0)));
    assert_eq!(last.visualization_window_position(), Some((40.0, 50.0)));
}

// A window system can report a move when a window enters fullscreen (its
// fullscreen placement). That is not where the window sat windowed, so it must
// not overwrite the remembered spot: closing the fullscreen window later
// reopens it at the windowed position. A move reported after fullscreen ends
// is still the window's real windowed point and is saved.
#[test]
fn a_fullscreen_visualization_move_keeps_the_windowed_saved_position() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(40.0, 50.0), Some(false)),
    );
    assert_eq!(player.visualization_window_position, Some((40.0, 50.0)));
    let windowed_snapshots = store.snapshots().len();

    player.visualization_fullscreen = true;
    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(0.0, 0.0), Some(false)),
    );
    assert_eq!(
        player.visualization_window_position,
        Some((40.0, 50.0)),
        "the fullscreen placement must not replace the windowed spot"
    );
    assert_eq!(
        store.snapshots().len(),
        windowed_snapshots,
        "an ignored fullscreen move must not record a new settings snapshot"
    );

    player.visualization_fullscreen = false;
    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(12.0, 34.0), Some(false)),
    );
    assert_eq!(player.visualization_window_position, Some((12.0, 34.0)));
}

#[test]
fn snap_to_main_docks_each_side_at_the_distance_boundary() {
    use crate::ui::handlers::window::{WINDOW_SNAP_DISTANCE, snap_to_main};

    let main_position = iced::Point::new(100.0, 200.0);
    let main_size = iced::Size::new(1024.0, 768.0);
    let moving_size = iced::Size::new(550.0, 320.0);
    let distance = WINDOW_SNAP_DISTANCE;
    let main_right = 1124.0;
    let main_bottom = 968.0;
    let cases = [
        // Right side of the main window: the moved window's left edge is at
        // the distance boundary.
        (
            iced::Point::new(main_right + distance, 50.0),
            iced::Point::new(main_right, 50.0),
        ),
        // Left side: its right edge is at the boundary.
        (
            iced::Point::new(100.0 - moving_size.width - distance, 50.0),
            iced::Point::new(100.0 - moving_size.width, 50.0),
        ),
        // Bottom side: its top edge is at the boundary.
        (
            iced::Point::new(500.0, main_bottom + distance),
            iced::Point::new(500.0, main_bottom),
        ),
        // Top side: its bottom edge is at the boundary.
        (
            iced::Point::new(500.0, 200.0 - moving_size.height - distance),
            iced::Point::new(500.0, 200.0 - moving_size.height),
        ),
    ];

    for (point, expected) in cases {
        assert_eq!(
            snap_to_main(point, moving_size, main_position, main_size, distance),
            expected,
            "a near edge exactly at the distance must dock flush: {point:?}"
        );
    }
}

#[test]
fn snap_to_main_leaves_a_point_just_beyond_the_distance_alone() {
    use crate::ui::handlers::window::{WINDOW_SNAP_DISTANCE, snap_to_main};

    let main_position = iced::Point::new(100.0, 200.0);
    let main_size = iced::Size::new(1024.0, 768.0);
    let moving_size = iced::Size::new(550.0, 320.0);
    let distance = WINDOW_SNAP_DISTANCE;
    let main_right = 1124.0;
    let main_bottom = 968.0;
    let cases = [
        iced::Point::new(main_right + distance + 1.0, 50.0),
        iced::Point::new(100.0 - moving_size.width - distance - 1.0, 50.0),
        iced::Point::new(500.0, main_bottom + distance + 1.0),
        iced::Point::new(500.0, 200.0 - moving_size.height - distance - 1.0),
    ];

    for point in cases {
        assert_eq!(
            snap_to_main(point, moving_size, main_position, main_size, distance),
            point,
            "a near edge beyond the distance must keep its point: {point:?}"
        );
    }
}

#[test]
fn a_near_playlist_window_docks_and_schedules_a_move() {
    let (mut player, _state) = player_with_window_id();
    player.window_position = Some((100.0, 200.0));
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let task = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(1129.0, 50.0), Some(false)),
    );

    assert_eq!(player.playlist_window_position, Some((1124.0, 50.0)));
    assert_eq!(
        window_moves(task),
        vec![(playlist, iced::Point::new(1124.0, 50.0))],
        "the stored point is the flush one and the window is moved to it"
    );
}

#[test]
fn a_far_playlist_window_keeps_the_reported_point() {
    let (mut player, _state) = player_with_window_id();
    player.window_position = Some((100.0, 200.0));
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let task = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(500.0, 50.0), Some(false)),
    );

    assert_eq!(player.playlist_window_position, Some((500.0, 50.0)));
    assert!(
        iced_runtime::task::into_stream(task).is_none(),
        "a move that docks nowhere schedules no follow-up move"
    );
}

#[test]
fn a_shaded_playlist_window_docks_by_its_strip_height() {
    let (mut player, _state) = player_with_window_id();
    player.window_position = Some((100.0, 200.0));
    player.playlist_window_shaded = true;
    player.playlist_window_size = iced::Size::new(550.0, 320.0);
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let task = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(100.0, 191.0), Some(false)),
    );

    assert_eq!(
        player.playlist_window_position,
        Some((100.0, 186.0)),
        "a 14px strip docks by its own height, not the stored 320px one"
    );
    assert_eq!(
        window_moves(task),
        vec![(playlist, iced::Point::new(100.0, 186.0))]
    );
}

#[test]
fn a_shaded_main_window_is_a_14px_strip_for_docking() {
    let (mut player, _state) = player_with_window_id();
    player.window_position = Some((100.0, 200.0));
    player.shaded = true;
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let task = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(500.0, 220.0), Some(false)),
    );

    assert_eq!(
        player.playlist_window_position,
        Some((500.0, 214.0)),
        "a shaded main window's bottom is its 14px strip, not its full 768px height"
    );
    assert_eq!(
        window_moves(task),
        vec![(playlist, iced::Point::new(500.0, 214.0))]
    );
}

#[test]
fn a_windowed_visualization_move_docks_to_the_main_window() {
    let (mut player, _state) = player_with_window_id();
    player.window_position = Some((100.0, 200.0));
    player.visualization_window_size = iced::Size::new(480.0, 270.0);
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let task = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(1129.0, 50.0), Some(false)),
    );

    assert_eq!(player.visualization_window_position, Some((1124.0, 50.0)));
    assert_eq!(
        window_moves(task),
        vec![(visualization, iced::Point::new(1124.0, 50.0))]
    );
}

#[test]
fn a_fullscreen_visualization_move_is_not_snapped() {
    let (mut player, _state) = player_with_window_id();
    player.window_position = Some((100.0, 200.0));
    player.visualization_fullscreen = true;
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let task = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(1129.0, 50.0), Some(false)),
    );

    assert_eq!(
        player.visualization_window_position, None,
        "a fullscreen move is ignored, as before, and cannot be snapped"
    );
    assert!(iced_runtime::task::into_stream(task).is_none());
}

#[test]
fn main_window_position_resolved_adopts_only_the_current_epoch() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    player.window_position_epoch = 7;

    let _ = update(
        &mut player,
        Message::MainWindowPositionResolved {
            epoch: 7,
            point: Some(iced::Point::new(10.0, 20.0)),
        },
    );
    assert_eq!(player.window_position, Some((10.0, 20.0)));

    let _ = update(
        &mut player,
        Message::MainWindowPositionResolved {
            epoch: 7,
            point: None,
        },
    );
    assert_eq!(player.window_position, Some((10.0, 20.0)));

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(30.0, 40.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((30.0, 40.0)));
    assert_eq!(player.window_position_epoch, 8);

    let _ = update(
        &mut player,
        Message::MainWindowPositionResolved {
            epoch: 7,
            point: Some(iced::Point::new(90.0, 90.0)),
        },
    );
    assert_eq!(
        player.window_position,
        Some((30.0, 40.0)),
        "a boot reply from before the main-window move is dropped"
    );
}

#[test]
fn saved_playlist_window_state_is_adopted_at_boot() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, playlist_window_settings};

    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_playlist_window_visible(true);
    saved.set_playlist_window_shaded(true);
    saved.set_playlist_window_position(Some((10.0, -20.0)));
    saved.set_playlist_window_size(Some((700.0, 420.0)));

    player.adopt_saved_settings(saved);
    assert!(player.playlist_window_visible);
    assert!(player.playlist_window_shaded);
    assert_eq!(player.playlist_window_position, Some((10.0, -20.0)));
    assert_eq!(player.playlist_window_size, iced::Size::new(700.0, 420.0));
    assert_eq!(
        playlist_window_settings(
            iced::window::Position::Default,
            false,
            player.playlist_window_size
        )
        .size,
        iced::Size::new(700.0, 420.0),
        "an unshaded open uses the adopted size"
    );

    player.adopt_saved_settings(Settings::default());
    assert!(!player.playlist_window_visible);
    assert!(!player.playlist_window_shaded);
    assert_eq!(player.playlist_window_position, None);
    assert_eq!(
        player.playlist_window_size, PLAYLIST_WINDOW_SIZE,
        "an absent saved size falls back to the default"
    );
}

#[test]
fn visualization_launch_position_clamps_the_saved_point_or_uses_the_default() {
    use crate::ui::handlers::window::visualization_launch_position;

    let iced::window::Position::SpecificWith(clamp) =
        visualization_launch_position(Some((2000.0, 900.0)))
    else {
        panic!("a saved visualization point must use the clamping position");
    };
    assert_eq!(
        clamp(
            iced::Size::new(480.0, 270.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(800.0, 450.0)
    );
    assert!(matches!(
        visualization_launch_position(None),
        iced::window::Position::Default
    ));
}

#[test]
fn playlist_launch_position_clamps_the_saved_point_or_uses_the_default() {
    use crate::ui::handlers::window::playlist_launch_position;

    let iced::window::Position::SpecificWith(clamp) =
        playlist_launch_position(Some((2000.0, 60.0)))
    else {
        panic!("a saved playlist point must use the clamping position");
    };
    assert_eq!(
        clamp(
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(1080.0, 60.0)
    );
    assert!(matches!(
        playlist_launch_position(None),
        iced::window::Position::Default
    ));
}

#[test]
fn launch_position_clamps_the_saved_point_or_uses_the_default() {
    use crate::ui::handlers::window::launch_position;
    // Exercise the callback iced actually calls, not just the variant, so a
    // saved point that never reaches the clamp fails here.
    match launch_position(Some((5000.0, 5000.0))) {
        iced::window::Position::SpecificWith(clamped) => assert_eq!(
            clamped(
                iced::Size::new(200.0, 100.0),
                iced::Size::new(1280.0, 720.0)
            ),
            iced::Point::new(1080.0, 620.0),
            "the saved point must be clamped into the monitor the window opens on"
        ),
        other => panic!("a saved point must open through SpecificWith, got {other:?}"),
    }
    assert!(matches!(
        launch_position(None),
        iced::window::Position::Default
    ));
}

#[test]
fn clamp_into_monitor_passes_an_in_bounds_point_through() {
    use crate::ui::handlers::window::clamp_into_monitor;
    let point = iced::Point::new(40.0, 60.0);
    assert_eq!(
        clamp_into_monitor(
            point,
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        point
    );
}

#[test]
fn clamp_into_monitor_snaps_points_beyond_each_edge_independently() {
    use crate::ui::handlers::window::clamp_into_monitor;
    // x is past the right edge, y is fine: only x clamps.
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(2000.0, 60.0),
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(1080.0, 60.0)
    );
    // y is past the bottom edge, x is fine: only y clamps.
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(40.0, 2000.0),
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(40.0, 620.0)
    );
}

#[test]
fn clamp_into_monitor_snaps_a_negative_coordinate_to_zero() {
    use crate::ui::handlers::window::clamp_into_monitor;
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(-50.0, -1.0),
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::ORIGIN
    );
}

#[test]
fn clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero() {
    use crate::ui::handlers::window::clamp_into_monitor;
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(960.0, 540.0),
            iced::Size::new(1280.0, 720.0),
            iced::Size::new(800.0, 600.0)
        ),
        iced::Point::ORIGIN
    );
}

#[test]
fn window_id_resolved_stores_the_window_id() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    let id = iced::window::Id::unique();
    let _ = update(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));

    let _ = update(&mut player, Message::WindowIdResolved(None));
    assert_eq!(player.window_id, None);
}

#[test]
fn title_bar_window_actions_are_noops_without_a_window_id() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    for message in TITLE_BAR_WINDOW_ACTIONS {
        assert_message_schedules_no_work(&mut player, message);
    }
}

#[test]
fn title_bar_window_actions_schedule_work_with_a_window_id() {
    let (mut player, _state) = player_with_window_id();

    for message in TITLE_BAR_WINDOW_ACTIONS {
        assert_message_schedules_work(&mut player, message);
    }
}

// The close button exits the daemon rather than closing a window, so unlike
// the other title-bar actions it needs no resolved id: a daemon whose only
// window closed would keep running.
#[test]
fn close_button_exits_with_or_without_a_window_id() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);
    assert_message_schedules_work(&mut player, Message::CloseWindow);

    let (mut player, _state) = player_with_window_id();
    assert_message_schedules_work(&mut player, Message::CloseWindow);
}

// Quitting while a secondary window is still being created must wait for that
// open to resolve: exiting then makes iced's runner poll its completed
// instance inside the window-creation handler, panicking on the way out.
#[test]
fn close_waits_for_a_pending_playlist_window_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");
    assert_eq!(player.playlist_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::WindowOpened(id));
    assert_eq!(player.playlist_window_opening, None);
    assert!(!player.quit_pending, "the confirmed open releases the quit");
}

#[test]
fn close_waits_for_a_pending_visualization_window_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    let id = player
        .visualization_window
        .expect("opening must store the visualization window id at once");
    assert_eq!(player.visualization_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::VisualizationWindowOpened(id));
    assert_eq!(player.visualization_window_opening, None);
    assert!(!player.quit_pending, "the confirmed open releases the quit");
}

// A window closed before its open lands still resolves that open: the late
// confirmation must clear the pending marker, so a later quit does not wait
// forever for a window nobody wants.
#[test]
fn a_late_open_confirmation_clears_a_closed_windows_pending_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);
    assert_eq!(player.playlist_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::WindowOpened(id));
    assert_eq!(player.playlist_window_opening, None);
    assert_message_schedules_work(&mut player, Message::CloseWindow);
}

// The window system can confirm a window closed before its open task has
// resolved. That confirmation resolves the open, so a quit deferred on it must
// exit rather than wait forever for a window that is already gone.
#[test]
fn a_playlist_close_confirmation_releases_a_quit_waiting_on_its_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");
    assert_eq!(player.playlist_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.playlist_window_opening, None);
    assert_eq!(player.playlist_window, None);
    assert!(
        !player.quit_pending,
        "the close confirmation releases the deferred quit"
    );
}

#[test]
fn a_visualization_close_confirmation_releases_a_quit_waiting_on_its_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    let id = player
        .visualization_window
        .expect("opening must store the visualization window id at once");
    assert_eq!(player.visualization_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.visualization_window_opening, None);
    assert_eq!(player.visualization_window, None);
    assert!(
        !player.quit_pending,
        "the close confirmation releases the deferred quit"
    );
}

// A confirmation for some other window must not resolve a pending open: the
// deferred quit would then exit inside iced's window-creation handler, the
// collision the deferral exists to avoid.
#[test]
fn a_foreign_close_confirmation_keeps_a_deferred_quit_waiting() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending);

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowClosed(iced::window::Id::unique()),
    );
    assert_eq!(player.playlist_window_opening, Some(id));
    assert!(
        player.quit_pending,
        "a foreign close must not release the quit"
    );
}

// A window manager close request is forwarded (the main window's settings turn
// off iced's own close) and exits the daemon. Before the main id resolves there
// is nothing else to keep the process alive for, so that request exits too.
#[test]
fn a_close_request_exits_before_the_main_id_resolves() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_work(
        &mut player,
        Message::WindowCloseRequested(iced::window::Id::unique()),
    );
}

#[test]
fn a_close_request_for_the_main_window_exits() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");

    assert_message_schedules_work(&mut player, Message::WindowCloseRequested(main));
}

// Part 2 routes a playlist window's close request to that window; a foreign id
// still cannot end the process.
#[test]
fn a_close_request_for_another_window_is_a_noop() {
    let (mut player, _state) = player_with_window_id();

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowCloseRequested(iced::window::Id::unique()),
    );
}

#[test]
fn toggle_always_on_top_flips_the_flag_and_sets_the_window_level() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    assert!(!player.always_on_top);

    assert_eq!(
        window_levels(update(&mut player, Message::ToggleAlwaysOnTop)),
        vec![(main, iced::window::Level::AlwaysOnTop)]
    );
    assert!(player.always_on_top);

    assert_eq!(
        window_levels(update(&mut player, Message::ToggleAlwaysOnTop)),
        vec![(main, iced::window::Level::Normal)]
    );
    assert!(!player.always_on_top);
}

#[test]
fn one_toggle_sets_the_level_of_every_open_window() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    player.visualization_window = Some(visualization);

    let mut pinned = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    pinned.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::AlwaysOnTop),
        (playlist, iced::window::Level::AlwaysOnTop),
        (visualization, iced::window::Level::AlwaysOnTop),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(pinned, expected);
    assert!(player.always_on_top);

    let mut unpinned = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    unpinned.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::Normal),
        (playlist, iced::window::Level::Normal),
        (visualization, iced::window::Level::Normal),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(unpinned, expected);
    assert!(!player.always_on_top);
}

#[test]
fn one_toggle_skips_a_playlist_window_waiting_for_its_close_confirmation() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let closing = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(closing);
    player.playlist_window_visible = false;
    player.visualization_window = Some(visualization);

    let mut levels = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    levels.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::AlwaysOnTop),
        (visualization, iced::window::Level::AlwaysOnTop),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(levels, expected);
    assert!(player.always_on_top);
}

#[test]
fn window_opened_pins_a_playlist_window_only_while_always_on_top_holds() {
    let (mut player, _state) = player_with_window_id();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    assert_message_schedules_no_work(&mut player, Message::WindowOpened(playlist));

    player.always_on_top = true;
    assert_eq!(
        window_levels(update(&mut player, Message::WindowOpened(playlist))),
        vec![(playlist, iced::window::Level::AlwaysOnTop)]
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowOpened(iced::window::Id::unique()),
    );

    player.playlist_window_visible = false;
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(playlist));
}

#[test]
fn visualization_window_opened_pins_it_only_while_always_on_top_holds() {
    let (mut player, _state) = player_with_window_id();
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    assert_message_schedules_no_work(
        &mut player,
        Message::VisualizationWindowOpened(visualization),
    );

    player.always_on_top = true;
    assert_eq!(
        window_levels(update(
            &mut player,
            Message::VisualizationWindowOpened(visualization)
        )),
        vec![(visualization, iced::window::Level::AlwaysOnTop)]
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::VisualizationWindowOpened(iced::window::Id::unique()),
    );
}

#[test]
fn remote_always_on_top_command_flips_the_flag_and_sets_the_window_level() {
    let (mut player, _state) = player_with_window_id();
    assert!(!player.always_on_top);

    assert_message_schedules_work(&mut player, crate::ipc::Command::AlwaysOnTop.message());
    assert!(player.always_on_top);

    assert_message_schedules_work(&mut player, crate::ipc::Command::AlwaysOnTop.message());
    assert!(!player.always_on_top);
}

#[test]
fn toggle_always_on_top_without_a_window_id_still_flips_the_flag() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_no_work(&mut player, Message::ToggleAlwaysOnTop);
    assert!(player.always_on_top);
}

#[test]
fn toggle_about_shows_and_hides_the_panel_without_touching_playback() {
    let (mut player, state) = test_player();
    seed_browse_lists(&mut player);
    let before = playback_snapshot(&state);
    let browse_before = browse_snapshot(&player);
    assert!(!player.about_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleAbout);
    assert!(player.about_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleAbout);
    assert!(!player.about_visible);

    let after = playback_snapshot(&state);
    assert_eq!(
        after, before,
        "the About toggle must leave playback, volume, and equalizer state untouched"
    );
    assert_eq!(
        browse_snapshot(&player),
        browse_before,
        "the About toggle must leave the browse and search state untouched"
    );
    assert_eq!(player.current_view, CurrentView::Artists);
}

#[test]
fn toggle_options_while_shaded_restores_the_window_first() {
    let (mut player, _state) = player_with_window_id();
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleOptions);

    assert!(
        !player.shaded,
        "opening Options must restore the window first"
    );
    assert!(player.options_visible);
}

#[test]
fn toggle_about_while_shaded_restores_the_window_first() {
    let (mut player, _state) = player_with_window_id();
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleAbout);

    assert!(
        !player.shaded,
        "opening About must restore the window first"
    );
    assert!(player.about_visible);
}

/// Makes `song-1` the current track and records it in `known_tracks`.
pub(super) fn make_current_track_known(player: &mut WinampPlayer, state: &Arc<Mutex<AppState>>) {
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            album: "First Record".to_string(),
            ..known_track("Opening", "The Sample Band", "1. ")
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
}

#[test]
fn toggle_file_info_shows_and_hides_the_panel_without_touching_playback() {
    let (mut player, state) = test_player();
    seed_browse_lists(&mut player);
    make_current_track_known(&mut player, &state);
    let (playback_before, browse_before) = (playback_snapshot(&state), browse_snapshot(&player));
    assert!(!player.file_info_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(player.file_info_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(!player.file_info_visible);

    assert_eq!(playback_snapshot(&state), playback_before);
    assert_eq!(browse_snapshot(&player), browse_before);
    assert_eq!(player.current_view, CurrentView::Artists);
}

#[test]
fn toggle_file_info_needs_a_known_current_track() {
    let (mut player, state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(!player.file_info_visible, "no current track");

    state.blocking_lock().current_track = Some("missing".to_string());
    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(!player.file_info_visible, "current id not in known_tracks");
}

#[test]
fn options_file_info_row_opens_the_panel_or_just_closes() {
    let position = crate::ui::OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, crate::ui::OptionsRow::FileInfo))
        .expect("File info is listed in OptionsRow::ALL");
    for by_keyboard in [false, true] {
        for known in [true, false] {
            let (mut player, state) = test_player();
            if known {
                make_current_track_known(&mut player, &state);
            }
            player.options_visible = true;
            let _ = if by_keyboard {
                player.options_selected = position;
                update(&mut player, Message::OptionsActivate)
            } else {
                update(&mut player, crate::ui::OptionsRow::FileInfo.message())
            };
            let context = format!("keyboard: {by_keyboard}, known: {known}");
            assert!(!player.options_visible, "menu must close ({context})");
            assert_eq!(
                player.file_info_visible, known,
                "file info flag ({context})"
            );
        }
    }
}

#[test]
fn file_info_and_about_close_each_other() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);

    let _ = update(&mut player, Message::ToggleAbout);
    let _ = update(&mut player, Message::ToggleFileInfo);
    assert!(player.file_info_visible && !player.about_visible);

    let _ = update(&mut player, Message::ToggleAbout);
    assert!(player.about_visible && !player.file_info_visible);
}

#[test]
fn toggle_file_info_while_shaded_restores_the_window_first() {
    let (mut player, state) = player_with_window_id();
    make_current_track_known(&mut player, &state);
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleFileInfo);

    assert!(!player.shaded);
    assert!(player.file_info_visible);
}

#[test]
fn window_level_selects_always_on_top() {
    assert_eq!(
        handlers::window::window_level(true),
        iced::window::Level::AlwaysOnTop
    );
    assert_eq!(
        handlers::window::window_level(false),
        iced::window::Level::Normal
    );
}

#[test]
fn toggle_window_shade_flips_the_flag_and_measures_the_window() {
    let (mut player, _state) = player_with_window_id();
    assert!(!player.shaded);

    assert_message_schedules_work(&mut player, Message::ToggleWindowShade);
    assert!(player.shaded);

    // Once the pre-shade size is known, unshading resizes back to it.
    player.unshaded_size = Some(iced::Size::new(800.0, 600.0));
    assert_message_schedules_work(&mut player, Message::ToggleWindowShade);
    assert!(!player.shaded);
}

#[test]
fn set_window_shade_is_idempotent() {
    let (mut player, _state) = player_with_window_id();

    // The window is open, so an `unshade` command does nothing.
    assert_message_schedules_no_work(&mut player, Message::SetWindowShade(false));
    assert!(!player.shaded);

    assert_message_schedules_work(&mut player, Message::SetWindowShade(true));
    assert!(player.shaded);

    // A second `shade` must stay shaded rather than flipping the window open
    // the way the local ToggleWindowShade would.
    player.unshaded_size = Some(iced::Size::new(800.0, 600.0));
    assert_message_schedules_no_work(&mut player, Message::SetWindowShade(true));
    assert!(player.shaded);

    assert_message_schedules_work(&mut player, Message::SetWindowShade(false));
    assert!(!player.shaded);
}

#[test]
fn window_shade_measured_stores_the_size_and_resizes() {
    let (mut player, _state) = player_with_window_id();
    player.shaded = true;

    assert_message_schedules_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );

    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));
}

#[test]
fn window_shade_measurement_after_unshade_is_ignored() {
    let (mut player, _state) = player_with_window_id();

    // Shade, then unshade before the deferred measurement lands.
    let _ = update(&mut player, Message::ToggleWindowShade);
    assert!(player.shaded);
    let _ = update(&mut player, Message::ToggleWindowShade);
    assert!(!player.shaded);

    // The stale measurement must neither record the size nor clamp the
    // restored window back down to the strip.
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(player.unshaded_size, None);
}

#[test]
fn a_late_measurement_cannot_overwrite_the_captured_size() {
    let (mut player, _state) = player_with_window_id();

    // The first shade captures the real pre-shade size.
    let _ = update(&mut player, Message::ToggleWindowShade);
    let _ = update(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));

    // Roll down, then up again: the known size rolls straight up without a
    // fresh measurement that could read the strip a prior shade left.
    let _ = update(&mut player, Message::ToggleWindowShade);
    assert_message_schedules_work(&mut player, Message::ToggleWindowShade);

    // A measurement from the first shade arriving now must not overwrite the
    // captured size with the 24 px strip.
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 24.0)),
    );
    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));
}

#[test]
fn window_id_resolved_measures_a_restored_shade() {
    let (mut player, _state) = test_player();
    player.shaded = true;
    assert_eq!(player.unshaded_size, None);
    let id = iced::window::Id::unique();

    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));

    assert_message_schedules_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );
    assert!(player.shaded);
    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
}

// A launch that saved both always-on-top and shade must schedule both window
// actions: `assert_message_schedules_work` cannot tell them apart, since one
// task also reads as "some work", so this drives the batched task's stream and
// names each action. Dropping either half would leave a pinned, rolled-up
// launch unmeasured: it never resizes to the strip and its first unshade has
// no size to restore.
#[test]
fn window_id_resolved_batches_a_saved_level_with_a_restored_shade_measurement() {
    let (mut player, _state) = test_player();
    player.always_on_top = true;
    player.shaded = true;
    let id = iced::window::Id::unique();

    let task = update(&mut player, Message::WindowIdResolved(Some(id)));
    let (level, measurement) = futures::executor::block_on(two_window_actions(task, id));

    assert!(level, "the saved always-on-top level must still be applied");
    assert!(
        measurement,
        "the restored shade must still query the launch size"
    );
}

/// Whether the first two window actions a task emits for `id` are the
/// always-on-top level and the size query, each awaited under
/// [`TASK_TIMEOUT`]. The batched actions are both available immediately, while
/// the stream then waits on the size reply this bare test runtime never
/// services, so the two polls — not a drain — are the bounded read.
async fn two_window_actions(task: Task<Message>, id: iced::window::Id) -> (bool, bool) {
    use futures::StreamExt;

    let mut stream =
        iced_runtime::task::into_stream(task).expect("the boot handler must schedule work");
    let mut level = false;
    let mut measurement = false;
    for _ in 0..2 {
        let action = await_or_timeout("boot window actions", TASK_TIMEOUT, stream.next())
            .await
            .expect("the boot handler must schedule two window actions");
        match action {
            iced_runtime::Action::Window(iced_runtime::window::Action::SetLevel(
                action_id,
                iced::window::Level::AlwaysOnTop,
            )) if action_id == id => {
                level = true;
            }
            iced_runtime::Action::Window(iced_runtime::window::Action::GetSize(action_id, _))
                if action_id == id =>
            {
                measurement = true;
            }
            other => panic!("the boot handler scheduled an unexpected action: {other:?}"),
        }
    }
    (level, measurement)
}

/// The window moves a handler scheduled, drained to the stream's end under
/// [`TASK_TIMEOUT`]. `move_to` effects complete at once, so this reads every
/// one and panics on any other action.
fn window_moves(task: Task<Message>) -> Vec<(iced::window::Id, iced::Point)> {
    use futures::StreamExt;

    futures::executor::block_on(async {
        let mut stream =
            iced_runtime::task::into_stream(task).expect("the handler must schedule a move");
        let mut moves = Vec::new();
        while let Some(action) = await_or_timeout("window moves", TASK_TIMEOUT, stream.next()).await
        {
            match action {
                iced_runtime::Action::Window(iced_runtime::window::Action::Move(id, point)) => {
                    moves.push((id, point));
                }
                other => panic!("the handler scheduled an unexpected action: {other:?}"),
            }
        }
        moves
    })
}

#[test]
fn window_id_resolved_queries_the_main_window_position() {
    use futures::StreamExt;

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    let task = update(&mut player, Message::WindowIdResolved(Some(id)));

    futures::executor::block_on(async {
        let mut stream =
            iced_runtime::task::into_stream(task).expect("the id arm must query the position");
        let action = await_or_timeout("boot position query", TASK_TIMEOUT, stream.next())
            .await
            .expect("the id arm must schedule the position query");
        match action {
            iced_runtime::Action::Window(iced_runtime::window::Action::GetPosition(
                action_id,
                _,
            )) if action_id == id => {}
            other => panic!("the id arm scheduled an unexpected action: {other:?}"),
        }
    });
}

/// Collects every window-level action a task emits, waiting for the stream to
/// end under [`TASK_TIMEOUT`]. A batch of `set_level` effects completes at
/// once, so this drains rather than reading a fixed count.
fn window_levels(task: Task<Message>) -> Vec<(iced::window::Id, iced::window::Level)> {
    use futures::StreamExt;

    futures::executor::block_on(async {
        let mut stream =
            iced_runtime::task::into_stream(task).expect("the handler must schedule work");
        let mut levels = Vec::new();
        while let Some(action) =
            await_or_timeout("window levels", TASK_TIMEOUT, stream.next()).await
        {
            match action {
                iced_runtime::Action::Window(iced_runtime::window::Action::SetLevel(id, level)) => {
                    levels.push((id, level));
                }
                other => panic!("the handler scheduled an unexpected action: {other:?}"),
            }
        }
        levels
    })
}

#[test]
fn toggle_window_shade_without_a_window_id_still_flips_the_flag() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_no_work(&mut player, Message::ToggleWindowShade);
    assert!(player.shaded);
}

// The iced window's title follows the Now Playing bar's known track: the same
// `known_tracks` entry the LCD names, with the row number and artist included
// only when they exist. Nothing current, or an id the index does not know,
// falls back to the plain app name, and Stop keeps the interrupted track
// (marked `[Stopped]`).
#[test]
fn window_title_names_the_current_track() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            album: "First Record".to_string(),
            ..known_track("Opening", "The Sample Band", "1. ")
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().is_playing = true;
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia"
    );

    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .number = String::new();
    assert_eq!(
        player.window_title(),
        "The Sample Band - Opening - nostalgia"
    );

    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .artist = String::new();
    assert_eq!(player.window_title(), "Opening - nostalgia");

    state.blocking_lock().current_track = Some("no-such-song".to_string());
    assert_eq!(player.window_title(), "nostalgia");

    state.blocking_lock().current_track = None;
    assert_eq!(player.window_title(), "nostalgia");

    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .number = "1. ".to_string();
    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .artist = "The Sample Band".to_string();
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().stop();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia [Stopped]"
    );
}

// A known track's title gains ` [Paused]` or ` [Stopped]` off the playing
// state; the plain fallback never does.
#[test]
fn window_title_marks_a_paused_or_stopped_track() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);

    state.blocking_lock().play();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia"
    );
    state.blocking_lock().pause();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia [Paused]"
    );
    state.blocking_lock().stop();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia [Stopped]"
    );

    state.blocking_lock().current_track = None;
    assert_eq!(player.window_title(), "nostalgia");
    state.blocking_lock().pause();
    assert_eq!(player.window_title(), "nostalgia");
}

// A saved `title_format=` line rewrites the track naming the title shows:
// the tokens render the known track's fields, and the ` - nostalgia` app
// suffix and the paused/stopped suffixes stay chrome around it. A line that
// spells the built-in naming's tokens reproduces its track portion.
#[test]
fn window_title_follows_the_title_format_tokens() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();

    player.title_format = Some("%t [%l]".to_string());
    assert_eq!(player.window_title(), "Opening [3:30] - nostalgia");

    player.title_format = Some("%n%a - %t".to_string());
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia",
        "the built-in naming's tokens must reproduce its track portion"
    );

    let track = player
        .known_tracks
        .get_mut("song-1")
        .expect("the current track is recorded");
    track.year = Some(2024);
    track.genre = "Rock".to_string();
    track.composer = "Jane Doe".to_string();
    track.disc_number = Some(2);
    track.content_rating = Some(crate::library::ContentRating::Explicit);
    player.title_format = Some("%b (%y) [%g] - %t".to_string());
    assert_eq!(
        player.window_title(),
        "First Record (2024) [Rock] - Opening - nostalgia",
        "the album, year, and genre tokens must render the known track's fields"
    );

    player.title_format = Some("%c|%d|%r".to_string());
    assert_eq!(
        player.window_title(),
        "Jane Doe|2|Explicit - nostalgia",
        "the composer, disc, and rating tokens must render the known track's fields"
    );

    state.blocking_lock().stop();
    player.title_format = Some("%t [%l]".to_string());
    assert_eq!(
        player.window_title(),
        "Opening [3:30] - nostalgia [Stopped]"
    );
}

// An unknown token, and a trailing lone `%`, render verbatim rather than
// failing, and no current track still reads the plain app name whatever the
// format says.
#[test]
fn window_title_renders_unknown_tokens_and_percents_verbatim() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();

    player.title_format = Some("%x %q%% %t".to_string());
    assert_eq!(
        player.window_title(),
        "%x %q% Opening - nostalgia",
        "an unknown token and an escaped percent must render verbatim"
    );

    player.title_format = Some("%t%".to_string());
    assert_eq!(
        player.window_title(),
        "Opening% - nostalgia",
        "a trailing lone percent must render"
    );

    state.blocking_lock().current_track = None;
    assert_eq!(player.window_title(), "nostalgia");
}

// A track whose source supplied no album, year, or genre renders those three
// tokens as the empty string, with the literal text around them intact, while
// the older tokens keep their values and `%%` still renders one percent.
#[test]
fn window_title_renders_missing_album_year_and_genre_empty() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        known_track("Opening", "The Sample Band", "1. "),
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().play();

    player.title_format = Some("[%b][%y][%g]".to_string());
    assert_eq!(
        player.window_title(),
        "[][][] - nostalgia",
        "a missing album, year, or genre must render empty, not `None`"
    );

    player.title_format = Some("%a|%t|%n|%l|%%".to_string());
    assert_eq!(
        player.window_title(),
        "The Sample Band|Opening|1. |3:30|% - nostalgia",
        "the older tokens must keep rendering as before"
    );
}

// A track whose source supplied no composer, disc number, or rating renders
// those three tokens as the empty string, with the literal text around them
// intact, while the older tokens keep their values.
#[test]
fn window_title_renders_missing_composer_disc_and_rating_empty() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        known_track("Opening", "The Sample Band", "1. "),
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().play();

    player.title_format = Some("[%c][%d][%r]".to_string());
    assert_eq!(
        player.window_title(),
        "[][][] - nostalgia",
        "a missing composer, disc, or rating must render empty, not `None` or `0`"
    );

    player.title_format = Some("%a|%t|%n|%l|%%".to_string());
    assert_eq!(
        player.window_title(),
        "The Sample Band|Opening|1. |3:30|% - nostalgia",
        "the older tokens must keep rendering as before"
    );
}

#[test]
fn playlist_window_target_size_keeps_the_width_and_shades_to_14px() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, playlist_window_target_size};

    assert_eq!(PLAYLIST_WINDOW_SIZE, iced::Size::new(550.0, 320.0));
    assert_eq!(
        playlist_window_target_size(false, PLAYLIST_WINDOW_SIZE),
        iced::Size::new(550.0, 320.0)
    );
    assert_eq!(
        playlist_window_target_size(true, PLAYLIST_WINDOW_SIZE),
        iced::Size::new(550.0, views::SHADED_HEIGHT)
    );
    let resized = iced::Size::new(700.0, 500.0);
    assert_eq!(playlist_window_target_size(false, resized), resized);
    assert_eq!(
        playlist_window_target_size(true, resized),
        iced::Size::new(700.0, views::SHADED_HEIGHT)
    );
    let undersized = iced::Size::new(400.0, 200.0);
    assert_eq!(
        playlist_window_target_size(false, undersized),
        PLAYLIST_WINDOW_SIZE,
        "an unshaded target must be clamped to the minimum size"
    );
    assert_eq!(
        playlist_window_target_size(true, undersized),
        iced::Size::new(550.0, views::SHADED_HEIGHT),
        "the strip must keep the minimum width"
    );
}

// A resize report changes the stored size only for the unshaded playlist
// window and the windowed visualization window. The main window and the shade
// strip have no user resizing of their own, and the strip's size is just the
// rolled-up form of the stored unshaded size. A fullscreen visualization
// resize is ignored so leaving fullscreen returns to the windowed size.
#[test]
fn window_resized_stores_the_unshaded_playlist_and_windowed_visualization_sizes() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, VISUALIZATION_WINDOW_SIZE};

    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a main window id");
    let playlist = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.visualization_window = Some(visualization);
    assert_eq!(player.playlist_window_size, PLAYLIST_WINDOW_SIZE);
    assert_eq!(
        player.visualization_window_size, VISUALIZATION_WINDOW_SIZE,
        "the visualization window starts at its default size"
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(main, iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(player.playlist_window_size, PLAYLIST_WINDOW_SIZE);
    assert_eq!(player.visualization_window_size, VISUALIZATION_WINDOW_SIZE);

    let visualization_resized = iced::Size::new(640.0, 400.0);
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(visualization, visualization_resized),
    );
    assert_eq!(player.visualization_window_size, visualization_resized);
    assert_eq!(
        player.playlist_window_size, PLAYLIST_WINDOW_SIZE,
        "a visualization resize must not replace the playlist size"
    );

    player.visualization_fullscreen = true;
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(visualization, iced::Size::new(1600.0, 900.0)),
    );
    assert_eq!(
        player.visualization_window_size, visualization_resized,
        "a fullscreen resize must not replace the windowed size"
    );

    let resized = iced::Size::new(700.0, 500.0);
    assert_message_schedules_no_work(&mut player, Message::WindowResized(playlist, resized));
    assert_eq!(player.playlist_window_size, resized);
    assert_eq!(
        player.visualization_window_size, visualization_resized,
        "a playlist resize must not replace the visualization size"
    );

    player.playlist_window_shaded = true;
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(playlist, iced::Size::new(700.0, views::SHADED_HEIGHT)),
    );
    assert_eq!(
        player.playlist_window_size, resized,
        "the shade strip's resize must not replace the unshaded size"
    );
}

// A strip resize report can arrive after an unshade has already cleared the
// shaded flag. The strip is the only playlist size 14px tall, and the
// unshaded window's minimum is 320, so a report from it must never replace the
// unshaded size the next shade or reopen restores.
#[test]
fn a_late_strip_resize_after_unshade_keeps_the_unshaded_size() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    let resized = iced::Size::new(700.0, 500.0);
    player.playlist_window_size = resized;

    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    assert!(!player.playlist_window_shaded);

    let _ = update(
        &mut player,
        Message::WindowResized(playlist, iced::Size::new(700.0, views::SHADED_HEIGHT)),
    );
    assert_eq!(
        player.playlist_window_size, resized,
        "a shade-strip resize landing after an unshade must not replace the unshaded size"
    );
}

// Requesting a 14px strip at a fractional DPI scale converts it to physical
// pixels and back: iced asks for 17.5 physical pixels at 125%, the window
// system rounds that to 18, and the resize report comes back as 14.4 logical
// pixels. The report is still the strip, not a user resize, so it must not
// replace the unshaded size with a 14.4px height.
#[test]
fn a_strip_resize_rounded_up_by_fractional_scaling_keeps_the_unshaded_size() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    let resized = iced::Size::new(700.0, 500.0);
    player.playlist_window_size = resized;

    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    assert!(!player.playlist_window_shaded);

    let _ = update(
        &mut player,
        Message::WindowResized(playlist, iced::Size::new(700.0, 14.4)),
    );
    assert_eq!(
        player.playlist_window_size, resized,
        "a strip height rounded up by a fractional scale must not replace the unshaded size"
    );
}

#[test]
fn playlist_window_resize_dragged_schedules_work_only_for_an_open_unshaded_id() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::PlaylistWindowResizeDragged);

    player.playlist_window = Some(iced::window::Id::unique());
    assert_message_schedules_work(&mut player, Message::PlaylistWindowResizeDragged);

    player.playlist_window_shaded = true;
    assert_message_schedules_no_work(&mut player, Message::PlaylistWindowResizeDragged);
}

#[test]
fn visualization_window_resize_dragged_schedules_work_only_for_an_open_windowed_id() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowResizeDragged);

    player.visualization_window = Some(iced::window::Id::unique());
    assert_message_schedules_work(&mut player, Message::VisualizationWindowResizeDragged);

    player.visualization_fullscreen = true;
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowResizeDragged);
}

#[test]
fn toggle_playlist_window_shade_flips_the_flag_and_resizes_only_when_open() {
    let (mut player, _state) = test_player();
    assert!(!player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::TogglePlaylistWindowShade);
    assert!(player.playlist_window_shaded);

    player.playlist_window = Some(iced::window::Id::unique());
    player.playlist_window_visible = true;
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindowShade);
    assert!(!player.playlist_window_shaded);
}

#[test]
fn set_playlist_window_shade_is_idempotent() {
    let (mut player, _state) = test_player();
    player.playlist_window = Some(iced::window::Id::unique());
    player.playlist_window_visible = true;
    assert!(!player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(false));
    assert!(!player.playlist_window_shaded);

    assert_message_schedules_work(&mut player, Message::SetPlaylistWindowShade(true));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(true));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_work(&mut player, Message::SetPlaylistWindowShade(false));
    assert!(!player.playlist_window_shaded);
}

#[test]
fn set_playlist_window_shade_without_an_open_window_flips_only_the_flag() {
    let (mut player, _state) = test_player();
    assert!(player.playlist_window.is_none());

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(true));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(false));
    assert!(!player.playlist_window_shaded);
}

#[test]
fn closing_and_reopening_the_playlist_window_keeps_the_shade() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    player.playlist_window_shaded = true;

    let _ = update(&mut player, Message::WindowClosed(playlist));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(player.playlist_window_shaded);
    assert!(player.playlist_window_visible);
}

// A minimized window reports the position the window system parked it at (on
// Windows, far off-screen). That move is not a placement, so it must not
// become the next launch's position however the window was minimized.
#[test]
fn a_minimized_window_move_is_not_saved() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(-32000.0, -32000.0), Some(true)),
    );
    assert_eq!(player.window_position, None);
    assert_eq!(store.snapshots().len(), 0);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(store.snapshots().len(), 1);
    assert_eq!(store.snapshots()[0].window_position(), Some((300.0, 200.0)));
}

#[test]
fn a_resolved_window_id_checks_for_minimized_before_recording_a_move() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");

    assert_message_schedules_work(
        &mut player,
        Message::WindowMoved(main, iced::Point::new(300.0, 200.0)),
    );
    assert_eq!(player.window_position, None);
}
