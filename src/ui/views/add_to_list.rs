//! The transient `ADD TO LIST` naming panel: an overlay over the normal-mode
//! screen whose name box appends the right-clicked song, or every song the
//! showing list draws, to a saved list. The captured payload is one or more
//! song ids in showing order; the drawn panel is the same either way.

use iced::{
    Element, Length,
    widget::{Button, Column, Scrollable, Text},
};

use crate::settings::SavedPlaylist;
use crate::ui::{Message, style, theme};

use super::PANEL_TEXT_SIZE;
use super::modal::{NamingPanel, view_naming_panel_with};

/// The tallest the saved-list pick list draws before it scrolls, so a long
/// saved-list set cannot push the `Save` and `Close` row off the panel.
const ADD_TO_LIST_PICK_HEIGHT: f32 = 180.0;

/// The label a saved list draws in the pick list: its full stored name, clipped
/// to 28 characters with a trailing `…` when it is longer, so a long name cannot
/// widen the panel while the click still carries the full name.
pub(crate) fn saved_list_pick_label(name: &str) -> String {
    if name.chars().count() <= 28 {
        name.to_string()
    } else {
        let mut label: String = name.chars().take(27).collect();
        label.push('…');
        label
    }
}

/// The saved-list pick list drawn beneath the box: a `Saved lists` label over
/// one chrome button per saved list in stored order, each publishing
/// [`Message::AddToListNameChanged`] with the list's full stored name. `None`
/// when no list is stored, so the panel draws nothing extra.
fn saved_lists_pick_list<'a>(saved_lists: &'a [SavedPlaylist]) -> Option<Element<'a, Message>> {
    if saved_lists.is_empty() {
        return None;
    }
    let mut rows = Column::new().spacing(4).padding(4);
    for list in saved_lists {
        rows = rows.push(
            Button::new(Text::new(saved_list_pick_label(&list.name)).size(PANEL_TEXT_SIZE))
                .width(Length::Fill)
                .on_press(Message::AddToListNameChanged(list.name.clone()))
                .style(|_theme, status| style::chrome_button_style(status)),
        );
    }
    Some(
        Column::new()
            .spacing(4)
            .align_x(iced::alignment::Horizontal::Center)
            .push(
                Text::new("Saved lists")
                    .size(PANEL_TEXT_SIZE)
                    .color(theme::text()),
            )
            .push(
                Scrollable::new(rows)
                    .width(Length::Fill)
                    .height(Length::Fixed(ADD_TO_LIST_PICK_HEIGHT))
                    .style(|_theme, _status| style::playlist_scrollable_style()),
            )
            .into(),
    )
}

/// The `ADD TO LIST` box's widget id, so the panel can focus it on opening.
pub const ADD_TO_LIST_INPUT_ID: &str = "nostalgia-add-to-list";

/// The panel's wording and messages, as the shared naming panel draws them.
/// It draws one `Save` button and no `Delete`, and closes through
/// [`Message::CloseAddToList`], which clears its captured song ids, name, and
/// note.
const NAMING: NamingPanel = NamingPanel {
    heading: "ADD TO LIST",
    placeholder: "Playlist name",
    input_id: ADD_TO_LIST_INPUT_ID,
    on_input: Message::AddToListNameChanged,
    submit: Message::AddToListSubmitted,
    delete: None,
    extra: None,
    close: Message::CloseAddToList,
};

/// Stacks the transient `ADD TO LIST` panel over `base`.
///
/// The panel is modal (see [`view_naming_panel_with`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::CloseAddToList`], while `Save` and Enter in the box
/// publish [`Message::AddToListSubmitted`]. The box shows the typed `name` and
/// `note`, an inline error the submit handler stored after a refused append;
/// `None` draws no note, as on opening. Beneath the box the panel lists
/// `saved_lists` as a pick list (see [`saved_lists_pick_list`]) whose rows
/// publish [`Message::AddToListNameChanged`] with the full stored name, as
/// typing does. No state or list is touched here.
pub fn view_add_to_list_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
    saved_lists: &'a [SavedPlaylist],
) -> Element<'a, Message> {
    view_naming_panel_with(NAMING, base, name, note, saved_lists_pick_list(saved_lists))
}
