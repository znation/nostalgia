//! Window docking coverage: the pure `snap_to_main` boundary on each side,
//! playlist and windowed-visualization docking with the scheduled flush move,
//! shaded strip heights, a fullscreen visualization move staying unsnapped
//! and unsaved, and a secondary move before the main-window point is known
//! staying unsnapped.

use super::*;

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
fn a_playlist_move_before_the_main_window_point_is_known_stays_unsnapped() {
    let (mut player, _state) = player_with_window_id();
    // No saved point and the boot position query has not resolved (on Wayland
    // it never does): the main-window point stays unknown.
    assert_eq!(player.window_position, None);
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let task = update(
        &mut player,
        // 6px past a main window assumed at (0,0) — within the snap distance
        // of that phantom window's right edge, so a bogus default point would
        // snap it while the unknown point must leave it alone.
        Message::WindowMoveChecked(playlist, iced::Point::new(1030.0, 50.0), Some(false)),
    );

    assert_eq!(
        player.playlist_window_position,
        Some((1030.0, 50.0)),
        "with no known main-window point the reported point is stored alone"
    );
    assert!(
        iced_runtime::task::into_stream(task).is_none(),
        "an unsnapped move schedules no follow-up move"
    );
}

#[test]
fn a_visualization_move_before_the_main_window_point_is_known_stays_unsnapped() {
    let (mut player, _state) = player_with_window_id();
    assert_eq!(player.window_position, None);
    player.visualization_window_size = iced::Size::new(480.0, 270.0);
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let task = update(
        &mut player,
        // Within the snap distance of a phantom main window at (0,0)'s right
        // edge (1024), like the playlist case above.
        Message::WindowMoveChecked(visualization, iced::Point::new(1030.0, 50.0), Some(false)),
    );

    assert_eq!(
        player.visualization_window_position,
        Some((1030.0, 50.0)),
        "with no known main-window point the reported point is stored alone"
    );
    assert!(iced_runtime::task::into_stream(task).is_none());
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
