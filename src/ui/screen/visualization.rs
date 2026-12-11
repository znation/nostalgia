//! The visualization window's tree: the `NOSTALGIA VISUALIZATION` title band
//! over the shared analyzer and waveform field.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::widget::{Column, MouseArea};
use iced::{Element, Length};

/// The visualization window: the `NOSTALGIA VISUALIZATION` title band over the
/// live analyzer or waveform field. The field follows the LCD's visualizer
/// mode and draws the same stored spectrum, so the window stays in step with
/// the main window while it is open; it fills whatever space the window gives
/// it, so fullscreen scales beyond the 480×270 windowed size. A double click
/// on the field publishes [`Message::ToggleVisualizationFullscreen`].
pub(super) fn view_visualization(player: &WinampPlayer) -> Element<'_, Message> {
    Column::new()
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
        )
        .into()
}
