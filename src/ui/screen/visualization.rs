//! The visualization window's tree: the `NOSTALGIA VISUALIZATION` title band
//! over the shared analyzer and waveform field.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::widget::Column;
use iced::{Element, Length};

/// The visualization window: the `NOSTALGIA VISUALIZATION` title band over the
/// live analyzer or waveform field. The field follows the LCD's visualizer
/// mode and draws the same stored spectrum, so the window stays in step with
/// the main window while it is open.
pub(super) fn view_visualization(player: &WinampPlayer) -> Element<'_, Message> {
    Column::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(views::view_visualization_title_bar())
        .push(views::view_visualization_field(
            player.spectrum,
            player.spectrum_peaks,
            player.visualizer_mode(),
        ))
        .into()
}
