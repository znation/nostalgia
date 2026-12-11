//! The visualization window's title bar: the `NOSTALGIA VISUALIZATION` band,
//! draggable to move that window, with its close button.

use iced::widget::{Container, MouseArea, Row};
use iced::{Element, Length};

use crate::ui::handlers::window::VISUALIZATION_WINDOW_TITLE;
use crate::ui::{Message, bevel, style, theme};

use super::title_bar::{
    TITLE_BAR_BUTTON_WIDTH, TITLE_BAR_HEIGHT, title_band_content, title_bar_glyph_button,
};

/// The visualization window's title bar: the app's tape-and-label band on a
/// raised [`theme::title_bar_fill()`] panel at [`TITLE_BAR_HEIGHT`]. The band
/// except the button is a [`MouseArea`], so a press anywhere on it emits
/// [`Message::VisualizationWindowDragged`] and the update loop begins dragging
/// that window; the `✕` button emits
/// [`Message::CloseVisualizationWindow`], which closes only this window.
pub fn view_visualization_title_bar() -> Element<'static, Message> {
    let drag_region = MouseArea::new(
        Container::new(title_band_content(VISUALIZATION_WINDOW_TITLE))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::VisualizationWindowDragged);

    bevel::raised_panel(
        Container::new(Row::new().push(drag_region).push(title_bar_glyph_button(
            "✕",
            TITLE_BAR_BUTTON_WIDTH,
            theme::shape_font(),
            Message::CloseVisualizationWindow,
        )))
        .width(Length::Fill)
        .height(Length::Fixed(TITLE_BAR_HEIGHT))
        .style(|_theme| style::title_bar_style()),
    )
}
