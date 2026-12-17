//! Dispatching mouse events at a point in a built user interface: the batch
//! helper the headless mouse tests share and the one-click convenience over
//! it.

use iced::{Element, Event, Point};

use super::limits;

/// Builds a user interface for `element` under [`limits`] and dispatches
/// `events` with the cursor at `point`, returning the messages the tree
/// publishes.
///
/// The headless mouse-driven tests build the same `UserInterface`, wire the
/// same null clipboard, and collect the same message vector around each
/// event batch; this helper keeps that boilerplate in one place so a test
/// only names the events and where they land.
pub(crate) fn publish_at<'a, Message, Theme, Renderer>(
    element: Element<'a, Message, Theme, Renderer>,
    renderer: &mut Renderer,
    events: &[Event],
    point: Point,
) -> Vec<Message>
where
    Renderer: iced::advanced::Renderer,
{
    let mut user_interface = iced_runtime::user_interface::UserInterface::build(
        element,
        limits().max(),
        iced_runtime::user_interface::Cache::new(),
        renderer,
    );
    let mut messages = Vec::new();
    let mut clipboard = iced::advanced::clipboard::Null;
    let _ = user_interface.update(
        events,
        iced::mouse::Cursor::Available(point),
        renderer,
        &mut clipboard,
        &mut messages,
    );
    messages
}

/// Dispatches one left-button press and release at `point`, returning the
/// messages the tree publishes.
///
/// A control that acts on release needs both events, so this is the batch the
/// title bar, overlay, and shade-strip click tests dispatch at a control's
/// center. Tests that need a different batch — a press alone, a wheel, or two
/// clicks in one batch — call [`publish_at`] directly.
pub(crate) fn click_at<'a, Message, Theme, Renderer>(
    element: Element<'a, Message, Theme, Renderer>,
    renderer: &mut Renderer,
    point: Point,
) -> Vec<Message>
where
    Renderer: iced::advanced::Renderer,
{
    publish_at(
        element,
        renderer,
        &[
            Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Left,
            )),
        ],
        point,
    )
}

#[cfg(test)]
mod tests {
    use iced::{Element, Event, Point};

    use super::super::headless_renderer;
    use super::{click_at, publish_at};

    fn button() -> Element<'static, &'static str, iced::Theme, iced::Renderer> {
        iced::widget::button(iced::widget::Text::new("go"))
            .on_press("pressed")
            .width(iced::Length::Fixed(100.0))
            .height(iced::Length::Fixed(40.0))
            .into()
    }

    // The click helper's own contract: a press and release over a button
    // publish its message once, and the same batch outside the button's
    // bounds publishes nothing, so the mouse tests that rely on it fail for
    // the control and not for the harness.
    #[test]
    fn click_at_publishes_inside_the_control_and_not_outside() {
        let mut renderer = headless_renderer();
        let inside = click_at(button(), &mut renderer, Point::new(50.0, 20.0));
        assert_eq!(inside, vec!["pressed"]);

        let outside = click_at(button(), &mut renderer, Point::new(150.0, 20.0));
        assert!(outside.is_empty(), "outside click published {outside:?}");
    }

    // `publish_at` dispatches exactly the events it is given: a button acts
    // on release, so a press alone publishes nothing.
    #[test]
    fn publish_at_dispatches_only_the_given_events() {
        let mut renderer = headless_renderer();
        let press = Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left));
        let messages = publish_at(button(), &mut renderer, &[press], Point::new(50.0, 20.0));
        assert!(messages.is_empty(), "a press alone published {messages:?}");
    }
}
