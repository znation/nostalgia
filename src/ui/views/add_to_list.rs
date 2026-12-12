//! The transient `ADD TO LIST` naming panel: an overlay over the normal-mode
//! screen whose name box appends the right-clicked song, or every song the
//! showing list draws, to a saved list. The captured payload is one or more
//! song ids in showing order; the drawn panel is the same either way.

use iced::Element;

use crate::ui::Message;

use super::modal::{NamingPanel, view_naming_panel};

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
/// The panel is modal (see [`view_naming_panel`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::CloseAddToList`], while `Save` and Enter in the box
/// publish [`Message::AddToListSubmitted`]. The box shows the typed `name` and
/// `note`, an inline error the submit handler stored after a refused append;
/// `None` draws no note, as on opening. No state or list is touched here.
pub fn view_add_to_list_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
) -> Element<'a, Message> {
    view_naming_panel(NAMING, base, name, note)
}
