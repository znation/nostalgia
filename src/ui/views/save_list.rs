//! The transient Save list panel: a modal overlay over the normal-mode
//! screen with a name box that saves the showing song list's ids.

use iced::Element;

use crate::ui::Message;

use super::modal::{NamingPanel, view_naming_panel};

/// The Save list box's widget id, so the panel can focus it on opening.
pub const SAVE_LIST_INPUT_ID: &str = "nostalgia-save-list";

/// The panel's empty-name note — the same word the Save preset panel shows
/// for a blank box — named `SAVE_LIST_EMPTY_NAME_NOTE` beside the preset
/// panel's so the two panels' exports cannot collide.
pub const SAVE_LIST_EMPTY_NAME_NOTE: &str = "Type a name";

/// The panel's note for a name containing `:`: Enter refuses it
/// (`Use it without a colon`) for the same reason the Save preset panel
/// does — the settings file's `user_playlist=<name>:<ids>` line uses the
/// colon as its separator.
pub const SAVE_LIST_COLON_NAME_NOTE: &str = "Use it without a colon";

/// The panel's note for a name carrying a line break: Enter refuses it
/// (`Use one line`), because the settings file is line-based and a name
/// a multi-line paste put in the box would split the saved list's
/// `user_playlist=` row in two — the same refusal, and the same note word,
/// the Save preset panel shows (its constant is named without the
/// `SAVE_LIST_` prefix so the exports cannot collide).
pub const SAVE_LIST_LINE_BREAK_NAME_NOTE: &str = "Use one line";

/// The panel's note for a name no saved list matches: the `Delete` button
/// keeps the panel open with this note and deletes nothing, like the Save
/// preset panel's `No such preset` note.
pub const SAVE_LIST_NO_SUCH_NOTE: &str = "No such playlist";

/// The panel's note while the signed-in save's Apple Music create request
/// runs: the local save has already committed, so this line only reports
/// the library write in flight.
pub const SAVE_LIST_SYNC_SAVING_NOTE: &str = "Saving to Apple Music…";

/// The panel's note when the Apple Music create request succeeded: the
/// playlist now exists in the user's library and appears in the Playlists
/// level on the next `Reload`.
pub const SAVE_LIST_SYNC_SUCCESS_NOTE: &str = "Saved to Apple Music";

/// The panel's note when Apple Music rejected the create request as
/// unauthorized (the `Auth` kind — a 401/403, typically a developer token
/// without the write scope): the failure is reported, not retried, and its
/// verbatim report is logged on stderr while this note names the recovery
/// on the panel. The local save stands either way.
pub const SAVE_LIST_SYNC_AUTH_NOTE: &str = "Apple Music save failed — sign in again";

/// The panel's note for any other Apple Music create failure (a network
/// failure, a server error, a 429): the verbatim report is logged on
/// stderr, and the local save stands.
pub const SAVE_LIST_SYNC_FAILED_NOTE: &str = "Apple Music save failed";

/// The panel's wording and messages, as the shared naming panel draws them.
/// The note line also reports the signed-in save's Apple Music sync (see
/// the `SAVE_LIST_SYNC_*` constants), which the same field carries.
const NAMING: NamingPanel = NamingPanel {
    heading: "SAVE LIST",
    placeholder: "Playlist name",
    input_id: SAVE_LIST_INPUT_ID,
    on_input: Message::SaveListNameChanged,
    submit: Message::SaveListSubmitted,
    delete: Some(Message::DeleteListSubmitted),
    close: Message::ToggleSaveList,
};

/// Stacks the transient Save list panel over `base`.
///
/// The panel is modal (see [`view_naming_panel`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::ToggleSaveList`], while `Save` and Enter in the box
/// publish [`Message::SaveListSubmitted`] and `Delete` publishes
/// [`Message::DeleteListSubmitted`]. The box shows the typed `name` and
/// `note`, an inline error the submit handler stored after a refused save;
/// `None` draws no note, as on opening. No state or list is touched here.
pub fn view_save_list_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
) -> Element<'a, Message> {
    view_naming_panel(NAMING, base, name, note)
}
