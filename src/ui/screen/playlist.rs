//! The playlist editor window's tree. This part opens the window and gives it
//! its own title band; the browse surface that fills it is part 3.

use crate::ui::handlers::window::PLAYLIST_WINDOW_TITLE;
use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::Element;
use iced::Length;
use iced::widget::{Column, Space};

/// The playlist editor window: the `NOSTALGIA PLAYLIST` title band over an
/// empty panel. The window is sized by its settings (550×320), so the empty
/// panel fills the remaining height. Part 3 replaces the empty panel with the
/// shared browse surface and the transport footer.
pub(super) fn view_playlist(_player: &WinampPlayer) -> Element<'_, Message> {
    Column::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(views::view_title_band(PLAYLIST_WINDOW_TITLE))
        .push(Space::new().width(Length::Fill).height(Length::Fill))
        .into()
}
