//! Keep Alt+O out of focused inputs before the subscription toggles Options.

use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer, widget};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use super::Message;

/// The root tree's outer widget: it forwards every event to the wrapped
/// container, except a keyboard event that the `shortcuts` mapper maps to
/// [`Message::ToggleOptions`]. That one stops here without a message, so the
/// subscription emits the single toggle and no focused input sees the key.
pub(super) struct OptionsShortcut<'a>(pub Element<'a, Message>);

impl Widget<Message, Theme, Renderer> for OptionsShortcut<'_> {
    fn size(&self) -> Size<Length> {
        self.0.as_widget().size()
    }
    fn size_hint(&self) -> Size<Length> {
        self.0.as_widget().size_hint()
    }
    fn children(&self) -> Vec<widget::Tree> {
        vec![widget::Tree::new(&self.0)]
    }
    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.0));
    }
    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.0
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.0.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.0
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Keyboard(key) = event
            && matches!(
                super::super::shortcuts::message_for(key.clone()),
                Some(Message::ToggleOptions)
            )
        {
            // Leave it ignored so the subscription emits exactly one toggle.
            return;
        }
        self.0.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }
    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.0
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut widget::Tree,
        layout: Layout<'a>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.0.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::{self, Modifiers, key};
    use std::{cell::RefCell, rc::Rc};

    /// The (physical key, press phase) pairs the wrapper handed the wrapped
    /// widget, in arrival order.
    type Forwarded = Rc<RefCell<Vec<(&'static str, &'static str)>>>;

    /// A leaf widget that records the key presses it is updated with, and
    /// nothing else: it has no focus, publishes no messages, and draws
    /// nothing, so an entry in the record can only mean the wrapper
    /// forwarded the event itself.
    struct Recording(Forwarded);

    impl Widget<Message, Theme, Renderer> for Recording {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fill, Length::Fill)
        }

        fn layout(
            &mut self,
            _tree: &mut widget::Tree,
            _renderer: &Renderer,
            _limits: &layout::Limits,
        ) -> layout::Node {
            layout::Node::new(Size::new(10.0, 10.0))
        }

        fn draw(
            &self,
            _tree: &widget::Tree,
            _renderer: &mut Renderer,
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
        }

        fn update(
            &mut self,
            _tree: &mut widget::Tree,
            event: &Event,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _renderer: &Renderer,
            _clipboard: &mut dyn Clipboard,
            _shell: &mut Shell<'_, Message>,
            _viewport: &Rectangle,
        ) {
            let (code, phase) = match event {
                Event::Keyboard(keyboard::Event::KeyPressed {
                    physical_key: key::Physical::Code(code),
                    ..
                }) => (Some(code), "pressed"),
                Event::Keyboard(keyboard::Event::KeyReleased {
                    physical_key: key::Physical::Code(code),
                    ..
                }) => (Some(code), "released"),
                _ => (None, ""),
            };
            let Some(code) = code else { return };
            let name = match code {
                key::Code::KeyO => "KeyO",
                key::Code::KeyA => "KeyA",
                _ => "other",
            };
            self.0.borrow_mut().push((name, phase));
        }
    }

    /// A `KeyPressed` at `physical` carrying `key` and `modifiers`. The
    /// wrapper decides on the physical key and modifiers alone, so the
    /// event's other fields stay neutral.
    fn pressed(physical: key::Physical, key: keyboard::Key, modifiers: Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    /// Dispatches `events` into `OptionsShortcut` around an unfocused
    /// [`Recording`] and returns the key events the wrapper let through.
    fn forwarded_through(events: &[Event]) -> Vec<(&'static str, &'static str)> {
        let seen: Forwarded = Rc::default();
        let element = Element::new(OptionsShortcut(Element::new(Recording(Rc::clone(&seen)))));
        let mut renderer = crate::ui::layout_capture::headless_renderer();
        let published = crate::ui::layout_capture::publish_at(
            element,
            &mut renderer,
            events,
            iced::Point::ORIGIN,
        );
        assert!(
            published.is_empty(),
            "the wrapper tree published: {published:?}"
        );
        seen.borrow().clone()
    }

    // The Alt+O press that opens Options must stop at the wrapper: the
    // subscription behind it publishes the single toggle, and no focused
    // input behind the tree may see the chord. Its release maps to nothing,
    // so it is forwarded like any other event.
    #[test]
    fn an_alt_o_press_stops_at_the_wrapper_and_its_release_is_forwarded() {
        let physical = key::Physical::Code(key::Code::KeyO);
        let named = keyboard::Key::Character("o".into());
        let forwarded = forwarded_through(&[
            pressed(physical, named.clone(), Modifiers::ALT),
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: named.clone(),
                modified_key: named,
                physical_key: physical,
                location: keyboard::Location::Standard,
                modifiers: Modifiers::ALT,
            }),
        ]);
        assert_eq!(
            forwarded,
            [("KeyO", "released")],
            "the release alone is forwarded"
        );
    }

    // A press the table maps to a message that is not ToggleOptions — here
    // the plain `A` that toggles always-on-top — is not the wrapper's to
    // stop: the wrapped tree must see it, or every letter shortcut dies
    // behind the root widget.
    #[test]
    fn a_press_mapping_to_a_non_options_message_is_forwarded() {
        let forwarded = forwarded_through(&[pressed(
            key::Physical::Code(key::Code::KeyA),
            keyboard::Key::Character("a".into()),
            Modifiers::empty(),
        )]);
        assert_eq!(forwarded, [("KeyA", "pressed")]);
    }
}
