//! The playlist editor window's tree: its own draggable title bar over the same
//! browse surface — band, controls, search row, rows, and compact transport
//! footer — the main window's docked library draws.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::Element;
use iced::Length;
use iced::widget::Column;

/// The playlist editor window: the `NOSTALGIA PLAYLIST` title bar above the
/// shared browse level for [`WinampPlayer::current_view`], with the same
/// footer `player_panels` returns for the docked library. Both windows read
/// the same `WinampPlayer` state, so a selection or playback in either one
/// appears in the other on the next view.
pub(super) fn view_playlist(player: &WinampPlayer) -> Element<'_, Message> {
    let footer = super::player_panels::view_library_footer(player);
    Column::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(views::view_playlist_title_bar())
        .push(super::library::view_library(player, footer))
        .into()
}
