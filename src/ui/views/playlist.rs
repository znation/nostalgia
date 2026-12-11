//! The playlist editor window's title bar: the `NOSTALGIA PLAYLIST` label
//! between the base skin's gold tapes, draggable to move the window, with a
//! close button at the right.

use iced::Element;
use iced::Length;
use iced::widget::{Container, MouseArea, Row};

use crate::ui::handlers::window::PLAYLIST_WINDOW_TITLE;
use crate::ui::{Message, bevel, style, theme};

/// The playlist editor window's title bar: the app bar's tape/label/tape row
/// inside a raised 12px [`theme::title_bar_fill()`] band, with a `✕` close
/// button pinned at the right.
///
/// The band except the close button is a [`MouseArea`], so a press anywhere on
/// it emits [`Message::PlaylistWindowDragged`] and the update loop begins the
/// OS window drag; the close button emits [`Message::ClosePlaylistWindow`].
/// The bar paints [`style::title_bar_style`], so it carries the same raised
/// bevel and gold tape as the main window's title bar.
pub fn view_playlist_title_bar() -> Element<'static, Message> {
    let drag_region = MouseArea::new(
        Container::new(super::title_bar::title_band_content(PLAYLIST_WINDOW_TITLE))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::PlaylistWindowDragged);

    bevel::raised_panel(
        Container::new(Row::new().push(drag_region).push(
            super::title_bar::title_bar_glyph_button(
                "✕",
                super::title_bar::TITLE_BAR_BUTTON_WIDTH,
                theme::shape_font(),
                Message::ClosePlaylistWindow,
            ),
        ))
        .width(Length::Fill)
        .height(Length::Fixed(super::title_bar::TITLE_BAR_HEIGHT))
        .style(|_theme| style::title_bar_style()),
    )
}
