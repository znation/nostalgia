//! The visualization window's tree: the `NOSTALGIA VISUALIZATION` title band
//! over the shared analyzer and waveform field.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{Column, Container, MouseArea, Stack};
use iced::{Element, Length};

/// The visualization window: the `NOSTALGIA VISUALIZATION` title band over the
/// live analyzer or waveform field. The field follows the LCD's visualizer
/// mode and draws the same stored spectrum, so the window stays in step with
/// the main window while it is open; it fills whatever space the window gives
/// it, so fullscreen scales beyond the 480×270 windowed size. A double click
/// on the field publishes [`Message::ToggleVisualizationFullscreen`].
///
/// While the window is windowed, a [`views::view_visualization_resize_grip`]
/// overlays the bottom-right corner inside a transparent `Fill` container, so
/// a press begins the OS resize without covering the field's double-click
/// anywhere else. Fullscreen draws no grip.
pub(super) fn view_visualization(player: &WinampPlayer) -> Element<'_, Message> {
    let content = Column::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(views::view_visualization_title_bar())
        .push(
            MouseArea::new(views::view_visualization_field_filling(
                player.spectrum,
                player.spectrum_peaks,
                player.visualizer_mode(),
            ))
            .on_double_click(Message::ToggleVisualizationFullscreen),
        );
    if player.visualization_fullscreen {
        return content.into();
    }
    Stack::new()
        .push(content)
        .push(
            Container::new(views::view_visualization_resize_grip())
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Right)
                .align_y(Vertical::Bottom),
        )
        .into()
}
