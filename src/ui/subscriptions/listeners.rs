//! Event filters for the always-on and panel-scoped iced listeners: they turn
//! Escape, mixer-navigation keys, and wheel rolls into the messages that
//! dismiss a panel or end a mixer readout.
//!
//! [`super::subscriptions`] installs each one through `iced::event::listen_with`
//! only while it applies.

use iced::keyboard;

use crate::ui::Message;

/// Subscribed only while a transient panel is open. A plain or Shift-held
/// Escape press maps to [`Message::EscapePressed`]; Escape with Control, Alt,
/// or Logo held, an Escape release, and every other event map to nothing. The
/// status is ignored deliberately: the press must be seen even when a focused
/// `TextInput` captures Escape and clears its own focus.
pub(in crate::ui) fn escape_key_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use keyboard::key::Named;
    match event {
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::Escape),
            modifiers,
            ..
        }) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            Some(Message::EscapePressed)
        }
        _ => None,
    }
}

/// Subscribed only while the visualization window is fullscreen. A plain or
/// Shift-held Escape press maps to [`Message::ExitVisualizationFullscreen`];
/// Escape with Control, Alt, or Logo held, an Escape release, and every other
/// event map to nothing. The status is ignored for the same reason as
/// [`escape_key_message`]: the focused widget must not swallow the press.
pub(in crate::ui) fn visualization_escape_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use keyboard::key::Named;
    match event {
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::Escape),
            modifiers,
            ..
        }) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => {
            Some(Message::ExitVisualizationFullscreen)
        }
        _ => None,
    }
}

/// Always subscribed, since a slider's own change message sets the readout
/// during the same event this must then see. Ends the readout on an arrow,
/// Home/End, or Page key press, which a focused slider turns into a change
/// message with no drag and so no release. Other keys and every wheel roll
/// send nothing, so typing and list scrolling rebuild no screen.
pub(in crate::ui) fn mixer_key_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use keyboard::key::Named;
    match event {
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key:
                keyboard::Key::Named(
                    Named::ArrowUp
                    | Named::ArrowDown
                    | Named::ArrowLeft
                    | Named::ArrowRight
                    | Named::Home
                    | Named::End
                    | Named::PageUp
                    | Named::PageDown,
                ),
            ..
        }) => Some(Message::MixerReleased),
        _ => None,
    }
}

/// Always subscribed: tracks whether Control and Shift are held, so a click on Previous or Next can
/// jump to the list's edge and a click on Stop can fade out. Losing window focus reports both
/// released, since their release may happen outside the window. Every other event sends nothing.
pub(in crate::ui) fn modifiers_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
            Some(Message::ModifiersHeld {
                control: modifiers.control(),
                shift: modifiers.shift(),
            })
        }
        iced::Event::Window(iced::window::Event::Unfocused) => Some(Message::ModifiersHeld {
            control: false,
            shift: false,
        }),
        _ => None,
    }
}

/// Always subscribed: reports which window the window system moved and where,
/// or resized and to what, so the main window's screen position can be saved
/// and the playlist editor window's resized size remembered. Every other event
/// sends nothing.
pub(in crate::ui) fn window_event_message(
    event: iced::Event,
    _status: iced::event::Status,
    window: iced::window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Window(iced::window::Event::Moved(point)) => {
            Some(Message::WindowMoved(window, point))
        }
        iced::Event::Window(iced::window::Event::Resized(size)) => {
            Some(Message::WindowResized(window, size))
        }
        _ => None,
    }
}

/// Subscribed only while a mixer-slider drag readout is showing, so wheel rolls rebuild the
/// screen only then. A timed flash readout expires on its own, so it does not subscribe this
/// listener. The Ctrl+wheel change that sets a drag readout arrives while this is absent; the next
/// wheel roll or navigation key clears it.
pub(in crate::ui) fn mixer_wheel_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Mouse(iced::mouse::Event::WheelScrolled { .. }) => {
            Some(Message::MixerReleased)
        }
        _ => None,
    }
}

/// Subscribed only while the LCD title is being dragged. A cursor move maps to
/// [`Message::TitleDragMoved`]; a left-button release or the cursor leaving the window maps to
/// [`Message::TitleDragReleased`]; every other event maps to nothing. The status is ignored so the
/// drag follows the pointer off the title.
pub(in crate::ui) fn title_drag_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use iced::mouse;
    match event {
        iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Some(Message::TitleDragMoved(position.x))
        }
        iced::Event::Mouse(
            mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
        ) => Some(Message::TitleDragReleased),
        _ => None,
    }
}

/// Subscribed only while a song-list row drag is active. A left-button release
/// maps to [`Message::RowDragDrop`] — the drop commits at the last hovered row,
/// wherever in the window the release lands — and the cursor leaving the window
/// maps to [`Message::RowDragCancel`]; every other event maps to nothing, the
/// hover that follows the cursor coming from the dragged-over rows' own
/// `MouseArea` rather than from this listener. The status is ignored so the
/// release is seen even over a widget that captures it, exactly as the title
/// drag's status is ignored so the drag follows the pointer off the title.
pub(in crate::ui) fn row_drag_message(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use iced::mouse;
    match event {
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(Message::RowDragDrop)
        }
        iced::Event::Mouse(mouse::Event::CursorLeft) => Some(Message::RowDragCancel),
        _ => None,
    }
}
