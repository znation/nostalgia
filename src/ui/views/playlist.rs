//! The playlist editor window's chrome: its title bar — the `NOSTALGIA
//! PLAYLIST` label between the base skin's gold tapes, draggable to move the
//! window, with shade and close buttons at the right — and its rolled-up 14px
//! shade strip carrying the current track.

use std::borrow::Cow;

use iced::Color;
use iced::Element;
use iced::Length;
use iced::alignment::Vertical;
use iced::widget::{Column, Container, MouseArea, Row, Space, Text, container};

use crate::ui::handlers::window::PLAYLIST_WINDOW_TITLE;
use crate::ui::{Message, bevel, style, theme};

use super::title_bar::{TITLE_BAR_BUTTON_WIDTH, TITLE_BAR_HEIGHT, title_bar_glyph_button};
use super::{MINI_TRANSPORT_HEIGHT, SHADED_HEIGHT};

/// The shade strip's text size in pixels: the title bar's own 8px grid, so the
/// embedded faces draw crisp in the 14px strip.
const PLAYLIST_SHADE_TEXT_SIZE: f32 = 8.0;

/// The resize grip's width in px: narrow enough to sit beside the footer's
/// volume slider without moving it far from the window edge.
const PLAYLIST_RESIZE_GRIP_WIDTH: f32 = 12.0;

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

/// The playlist editor window's bottom-right resize grip: a 12px-wide,
/// [`MINI_TRANSPORT_HEIGHT`]-tall [`MouseArea`] on the raised window face whose
/// press publishes [`Message::PlaylistWindowResizeDragged`]. The three short
/// diagonal light/dark strokes in its corner match the base skin's grip in
/// `winamp-screenshots/winamp-2.95-stack.png`.
pub fn view_playlist_resize_grip() -> Element<'static, Message> {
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
    .width(Length::Fixed(PLAYLIST_RESIZE_GRIP_WIDTH))
    .height(Length::Fixed(MINI_TRANSPORT_HEIGHT))
    .style(|_theme| container::Style {
        background: Some(theme::window_background().into()),
        ..container::Style::default()
    });
    MouseArea::new(face)
        .on_press(Message::PlaylistWindowResizeDragged)
        .into()
}

/// The playlist editor window's title bar: the app bar's tape/label/tape row
/// inside a raised 12px [`theme::title_bar_fill()`] band, with `□` and `✕`
/// buttons pinned at the right.
///
/// The band except the buttons is a [`MouseArea`], so a press anywhere on it
/// emits [`Message::PlaylistWindowDragged`] and the update loop begins the OS
/// window drag, while a double-click emits
/// [`Message::TogglePlaylistWindowShade`] and rolls the window up. The shade
/// button (`□`) emits the same toggle and the close button (`✕`) emits
/// [`Message::ClosePlaylistWindow`]. The bar paints
/// [`style::title_bar_style`], so it carries the same raised bevel and gold
/// tape as the main window's title bar.
pub fn view_playlist_title_bar() -> Element<'static, Message> {
    let drag_region = MouseArea::new(
        Container::new(super::title_bar::title_band_content(PLAYLIST_WINDOW_TITLE))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::PlaylistWindowDragged)
    .on_double_click(Message::TogglePlaylistWindowShade);

    bevel::raised_panel(
        Container::new(
            Row::new()
                .push(drag_region)
                .push(title_bar_glyph_button(
                    "□",
                    TITLE_BAR_BUTTON_WIDTH,
                    theme::shape_font(),
                    Message::TogglePlaylistWindowShade,
                ))
                .push(title_bar_glyph_button(
                    "✕",
                    TITLE_BAR_BUTTON_WIDTH,
                    theme::shape_font(),
                    Message::ClosePlaylistWindow,
                )),
        )
        .width(Length::Fill)
        .height(Length::Fixed(TITLE_BAR_HEIGHT))
        .style(|_theme| style::title_bar_style()),
    )
}

/// The rolled-up playlist editor window: the base skin's single 14px strip,
/// carrying the current track's `number`, `artist`, and `label` beside its
/// total `time` in LCD green, with `□` (restore) and `✕` (close) buttons.
///
/// The text and the time sit in a [`MouseArea`] drag region that moves the
/// playlist window on press and publishes
/// [`Message::TogglePlaylistWindowShade`] on a double-click, so the strip
/// restores exactly as the title bar's double-click does. A press on `□`
/// publishes the same restore and a press on `✕` publishes
/// [`Message::ClosePlaylistWindow`]. Empty parts (an unselected track's number
/// and artist) are dropped so they leave no blank gap.
pub fn view_playlist_shade_strip<'a>(
    number: Cow<'a, str>,
    artist: Cow<'a, str>,
    label: Cow<'a, str>,
    time: Cow<'a, str>,
) -> Element<'a, Message> {
    let mut track = Row::new().align_y(Vertical::Center).spacing(4);
    for part in [number, artist, label] {
        if !part.is_empty() {
            track = track.push(
                Text::new(part)
                    .size(PLAYLIST_SHADE_TEXT_SIZE)
                    .font(theme::ui_font())
                    .color(theme::title_text()),
            );
        }
    }
    let time = Text::new(time)
        .size(PLAYLIST_SHADE_TEXT_SIZE)
        .font(theme::ui_font())
        .color(theme::lcd_green());
    let drag_region = MouseArea::new(
        Container::new(
            Row::new()
                .width(Length::Fill)
                .align_y(Vertical::Center)
                .push(track)
                .push(Space::new().width(Length::Fill))
                .push(time),
        )
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .on_press(Message::PlaylistWindowDragged)
    .on_double_click(Message::TogglePlaylistWindowShade);

    // The buttons are `'static`; shortening each to the borrowed text's
    // lifetime lets the track strings share the row.
    let restore: Element<'static, Message> = title_bar_glyph_button(
        "□",
        TITLE_BAR_BUTTON_WIDTH,
        theme::shape_font(),
        Message::TogglePlaylistWindowShade,
    )
    .into();
    let restore: Element<'a, Message> = restore;
    let close: Element<'static, Message> = title_bar_glyph_button(
        "✕",
        TITLE_BAR_BUTTON_WIDTH,
        theme::shape_font(),
        Message::ClosePlaylistWindow,
    )
    .into();
    let close: Element<'a, Message> = close;

    bevel::raised_panel(
        Container::new(Row::new().push(drag_region).push(restore).push(close))
            .width(Length::Fill)
            .height(Length::Fixed(SHADED_HEIGHT))
            .padding([0, 6])
            .style(|_theme| style::title_bar_style()),
    )
}
