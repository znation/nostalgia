//! Headless-render capture helpers for the root `view`: lay it out with the
//! tiny-skia renderer, publish mouse input into it, and read what it drew or
//! published.

use super::*;

/// A blank full-size base for an overlay-only layout capture.
pub(in crate::ui::tests) fn blank_overlay_base<'a>() -> iced::Element<'a, Message> {
    iced::widget::Space::new()
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
}

/// Lays the root `view` out with the headless tiny-skia renderer and returns
/// every text fragment's absolute bounds plus the resolved root size.
pub(in crate::ui::tests) fn captured_root_view_text_bounds(
    player: &WinampPlayer,
) -> layout_capture::TextCapture {
    let renderer = layout_capture::headless_renderer();
    let mut element = view(player);
    layout_capture::capture_text(&mut element, &renderer)
}

/// Lays the root `view` out at the main window's default 1024×768 bounds, so a
/// test can prove the content the docs promise lands inside the real window
/// rather than in the tree's generous layout square.
pub(in crate::ui::tests) fn captured_root_view_text_bounds_in_window(
    player: &WinampPlayer,
) -> layout_capture::TextCapture {
    let renderer = layout_capture::headless_renderer();
    let mut element = view(player);
    layout_capture::capture_text_in_window(&mut element, &renderer)
}

/// Lays the root `view` out and returns the bounds of the container tagged
/// `id`, so a test can find a compact strip's slider in the real laid-out
/// tree.
pub(in crate::ui::tests) fn captured_root_view_container(
    player: &WinampPlayer,
    target_id: &str,
) -> Option<iced::Rectangle> {
    use iced::advanced::widget::{Id, operation::Operation};

    struct CapturedContainer {
        target_id: Id,
        bounds: Option<iced::Rectangle>,
    }
    impl Operation for CapturedContainer {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: iced::Rectangle) {
            if id == Some(&self.target_id) {
                self.bounds = Some(bounds);
            }
        }
    }

    let renderer = layout_capture::headless_renderer();
    let mut element = view(player);
    let mut captured = CapturedContainer {
        target_id: Id::from(target_id.to_string()),
        bounds: None,
    };
    layout_capture::operate(&mut element, &renderer, &mut captured);
    captured.bounds
}

/// Lays the root `view` out and returns the bounds of the container tagged
/// `views::MINI_VOLUME_ID`, so a test can find the library footer's volume
/// slider in the real laid-out tree.
pub(in crate::ui::tests) fn captured_root_view_volume_slider(
    player: &WinampPlayer,
) -> Option<iced::Rectangle> {
    captured_root_view_container(player, views::MINI_VOLUME_ID)
}

/// Rolls the wheel at the center of `bounds` in the root view of `player` and
/// returns what the view published.
pub(in crate::ui::tests) fn root_wheel_messages(
    player: &WinampPlayer,
    bounds: iced::Rectangle,
    y: f32,
) -> Vec<Message> {
    let mut renderer = layout_capture::headless_renderer();
    layout_capture::publish_at(
        view(player),
        &mut renderer,
        &[iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
            delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y },
        })],
        iced::Point::new(bounds.center_x(), bounds.center_y()),
    )
}

/// Right-presses and releases at the center of `bounds` in the root view of
/// `player` and returns what the view published.
pub(in crate::ui::tests) fn root_right_press_messages(
    player: &WinampPlayer,
    bounds: iced::Rectangle,
) -> Vec<Message> {
    let mut renderer = layout_capture::headless_renderer();
    layout_capture::publish_at(
        view(player),
        &mut renderer,
        &[
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                iced::mouse::Button::Right,
            )),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Right,
            )),
        ],
        iced::Point::new(bounds.center_x(), bounds.center_y()),
    )
}

/// Whether the laid-out root view renders `fragment` anywhere in its text.
pub(in crate::ui::tests) fn root_view_draws(player: &WinampPlayer, fragment: &str) -> bool {
    captured_root_view_text_bounds(player)
        .texts()
        .any(|text| text.contains(fragment))
}
