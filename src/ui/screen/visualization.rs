//! The visualization window's tree. This part opens the window and gives it
//! its own title band; the analyzer and waveform field is part 2.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::widget::{Column, Container, Space};
use iced::{Color, Element, Length};

/// The visualization window: the `NOSTALGIA VISUALIZATION` title band over a
/// black field. The window is sized by its settings (480×270), so the field
/// fills the remaining height. Part 2/4 replaces the empty field with the
/// shared analyzer and waveform drawing.
pub(super) fn view_visualization(_player: &WinampPlayer) -> Element<'_, Message> {
    Column::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(views::view_visualization_title_bar())
        .push(
            Container::new(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_theme| iced::widget::container::Style {
                    background: Some(Color::BLACK.into()),
                    ..iced::widget::container::Style::default()
                }),
        )
        .into()
}
