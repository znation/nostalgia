//! The resize grip shared by the separate playlist editor and visualization
//! windows: the base skin's three diagonal light/dark strokes on the raised
//! window face.

use iced::Color;
use iced::Element;
use iced::Length;
use iced::alignment::Vertical;
use iced::widget::{Column, Container, MouseArea, Row, Space, container};

use crate::ui::{Message, theme};

use super::MINI_TRANSPORT_HEIGHT;

/// The resize grip's width in px: narrow enough to sit beside a window's
/// bottom-right edge without moving nearby controls far from it.
pub const RESIZE_GRIP_WIDTH: f32 = 12.0;

/// One 1px square of the resize grip's diagonal stroke.
fn grip_pixel(color: Color) -> Element<'static, Message> {
    Container::new(Space::new())
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(1.0))
        .style(move |_theme| container::Style {
            background: Some(color.into()),
            ..container::Style::default()
        })
        .into()
}

/// One short diagonal stroke of the base skin's grip, built from four 1px
/// steps so the 12px corner carries three parallel light/dark ridges.
fn grip_stroke(color: Color) -> Element<'static, Message> {
    let mut stroke = Column::new()
        .width(Length::Fixed(4.0))
        .height(Length::Fixed(4.0));
    for row in 0..4 {
        stroke = stroke.push(
            Row::new()
                .height(Length::Fixed(1.0))
                .push(Space::new().width(Length::Fixed(row as f32)))
                .push(grip_pixel(color)),
        );
    }
    stroke.into()
}

/// A window's bottom-right resize grip: a 12px-wide,
/// [`MINI_TRANSPORT_HEIGHT`]-tall [`MouseArea`] on the raised window face whose
/// press publishes `on_press`. The three short diagonal light/dark strokes in
/// its corner match the base skin's grip in
/// `winamp-screenshots/winamp-2.95-stack.png`.
pub fn view_resize_grip(on_press: Message) -> Element<'static, Message> {
    let strokes = Column::new()
        .spacing(1)
        .push(grip_stroke(theme::panel_edge_light()))
        .push(grip_stroke(theme::panel_edge_dark()))
        .push(grip_stroke(theme::panel_edge_light()));
    let face = Container::new(
        Container::new(strokes)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .align_y(Vertical::Bottom)
            .padding(iced::Padding {
                top: 0.0,
                right: 1.0,
                bottom: 1.0,
                left: 0.0,
            }),
    )
    .width(Length::Fixed(RESIZE_GRIP_WIDTH))
    .height(Length::Fixed(MINI_TRANSPORT_HEIGHT))
    .style(|_theme| container::Style {
        background: Some(theme::window_background().into()),
        ..container::Style::default()
    });
    MouseArea::new(face).on_press(on_press).into()
}
