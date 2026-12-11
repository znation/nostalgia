//! The playlist editor window's tree: its own draggable title bar over the same
//! browse surface — band, controls, search row, rows, and compact transport
//! footer — the main window's docked library draws; while shaded it is only the
//! 14px strip carrying the current track.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::Element;
use iced::Length;
use iced::widget::{Column, Row};

/// The playlist editor window: the `NOSTALGIA PLAYLIST` title bar above the
/// shared browse level for [`WinampPlayer::current_view`], with the same
/// footer `player_panels` returns for the docked library. Both windows read
/// the same `WinampPlayer` state, so a selection or playback in either one
/// appears in the other on the next view.
///
/// While [`WinampPlayer::playlist_window_shaded`] holds, the tree is only
/// [`views::view_playlist_shade_strip`] — the current track's number, artist,
/// title, and total length — and the browse surface is dropped, exactly as the
/// main window's shade mode drops everything below its bar.
pub(super) fn view_playlist(player: &WinampPlayer) -> Element<'_, Message> {
    if player.playlist_window_shaded {
        let (number, artist, label, time) = {
            let state = player.state.blocking_lock();
            let current = state.current_track.as_deref();
            (
                player.now_playing_number(current),
                player.now_playing_artist(current),
                player.now_playing_label(current),
                player.now_playing_time(current),
            )
        };
        return views::view_playlist_shade_strip(number, artist, label, time);
    }
    // The resize grip rides beside the footer's right edge, so the footer's
    // volume slider ends just left of the window's bottom-right corner.
    let footer = Row::new()
        .width(Length::Fill)
        .push(super::player_panels::view_library_footer(player))
        .push(views::view_playlist_resize_grip())
        .into();
    Column::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(views::view_playlist_title_bar())
        .push(super::library::view_library(player, footer))
        .into()
}
