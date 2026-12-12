//! The saved point a window opens at: the main, playlist, and visualization launch
//! positions and the shared monitor clamp.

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
