//! The transient `BOOKMARKS` panel: the saved stream URLs, each playable
//! through the Play URL panel's route and removable from the list, with a
//! `Clear all` button that empties the whole list.

use iced::{
    Element, Length,
    widget::{Button, Column, Row, Scrollable, Text},
};

use crate::ui::{Message, style, theme};

use super::modal::{modal_overlay, panel_column};
use super::options::options_row_style;
use super::{PANEL_TEXT_SIZE, labeled_button};

/// The tallest the saved-URL list draws before it scrolls, enough for several
/// rows without letting a long list push the panel past the window.
const BOOKMARKS_LIST_HEIGHT: f32 = 180.0;

/// The label a saved URL draws in the panel: its `https://` scheme dropped,
/// then clipped to 28 characters with a trailing `…` when it is longer, so a
/// long stream URL cannot widen the panel.
pub(crate) fn bookmark_label(url: &str) -> String {
    let shown = url.strip_prefix("https://").unwrap_or(url);
    if shown.chars().count() <= 28 {
        shown.to_string()
    } else {
        let mut label: String = shown.chars().take(27).collect();
        label.push('…');
        label
    }
}

/// A chrome button whose label is owned, since a saved URL is not a
/// `&'static str` like the labels [`labeled_button`] takes. `selected` lays
/// the OPTIONS menu's row highlight over the button's chrome styling, like
/// [`options_row_style`]; the unselected look is the chrome button's own.
fn bookmark_button(label: String, message: Message, selected: bool) -> Button<'static, Message> {
    Button::new(Text::new(label).size(PANEL_TEXT_SIZE))
        .width(Length::Fill)
        .on_press(message)
        .style(move |_theme, status| options_row_style(selected, status))
}

/// Stacks the transient BOOKMARKS panel over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each
/// publish [`Message::ToggleBookmarks`]. Each saved URL draws one row with a
/// chrome play button labelled [`bookmark_label`] publishing
/// [`Message::PlayUrlRemote`] and a `Delete` button publishing
/// [`Message::DeleteBookmark`]; an empty list reads `No bookmarks`. The
/// `Clear all` button publishes [`Message::ClearBookmarks`] and stays drawn
/// on an empty list, while `Close` publishes [`Message::ToggleBookmarks`]. No
/// state or playback is touched here. `selected` highlights the keyboard row —
/// the OPTIONS menu's row-highlight style on the row's play button — without
/// changing the labels, the mouse messages, or the other controls; an index
/// past the drawn rows highlights nothing.
pub fn view_bookmarks_overlay<'a>(
    base: Element<'a, Message>,
    bookmarks: &[String],
    selected: usize,
) -> Element<'a, Message> {
    let mut rows = Column::new().spacing(4).padding(4);
    if bookmarks.is_empty() {
        rows = rows.push(
            Text::new("No bookmarks")
                .size(PANEL_TEXT_SIZE)
                .color(theme::text()),
        );
    } else {
        for (index, url) in bookmarks.iter().enumerate() {
            rows = rows.push(
                Row::new()
                    .spacing(8)
                    .push(bookmark_button(
                        bookmark_label(url),
                        Message::PlayUrlRemote(url.clone()),
                        index == selected,
                    ))
                    .push(labeled_button(
                        "Delete",
                        Message::DeleteBookmark(url.clone()),
                    )),
            );
        }
    }
    let content = panel_column("BOOKMARKS")
        .push(
            Scrollable::new(rows)
                .width(Length::Fill)
                .height(Length::Fixed(BOOKMARKS_LIST_HEIGHT))
                .style(|_theme, _status| style::playlist_scrollable_style()),
        )
        .push(
            Row::new()
                .spacing(8)
                .push(labeled_button("Clear all", Message::ClearBookmarks))
                .push(labeled_button("Close", Message::ToggleBookmarks)),
        );
    modal_overlay(base, content, Message::ToggleBookmarks)
}
