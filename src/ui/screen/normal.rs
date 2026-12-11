//! The unshaded root screen: the player panels column wrapped in the shared
//! mouse handling, with the browse level and its footer beneath it while the
//! library section is visible.

use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::Element;
use iced::widget::{Column, MouseArea};

/// Builds the normal (unshaded) tree: `player_panels`' column wrapped in the
/// [`MouseArea`] that shares the volume wheel and the options right-press,
/// followed by the `library` column only when a footer was returned (i.e. while
/// [`WinampPlayer::library_panel_visible`] holds).
pub(super) fn view_normal(player: &WinampPlayer) -> Element<'_, Message> {
    // The PL button on the transport row is layout-only too: it shows or
    // hides the whole library column below, while the shared browse, search,
    // selection, playback, and player state keep their values. The player
    // panels above stay drawn, and nothing resizes the window. Hiding the
    // library skips building its column at all: the browse rows are the
    // heaviest part of the tree (one per row, up to a whole-library list),
    // and an element that is never pushed into the tree is discarded anyway.
    let (player_panels, footer) = super::player_panels::view_player_panels(player);
    // Player panels share the volume wheel and the options right-press area;
    // the library stays outside so its Scrollable can consume the wheel and a
    // right-press over it opens nothing. The right-press is attached only
    // while no transient panel is open: the modal backdrops swallow left
    // presses and wheel rolls but not right-presses, so an always-on handler
    // would open the options menu behind the open panel's back.
    let mut panels_area = MouseArea::new(player_panels).on_scroll(views::volume_wheel_message);
    if !player.transient_panel_open() {
        panels_area = panels_area.on_right_press(Message::ToggleOptions);
    }
    let mut column = Column::new().push(panels_area);
    if let Some(footer) = footer {
        column = column.push(super::library::view_library(player, footer));
    }
    column.into()
}
