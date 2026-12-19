//! The transient Save list, Rename list, Export list, and Import list panels: modal
//! overlays over the normal-mode screen with a name or path box that saves the
//! showing song list, renames an existing saved list, writes the showing
//! song list's ids to a text file, or reads a text file's ids back as a saved
//! list.

use iced::Element;

use crate::ui::Message;

use super::modal::{NamingPanel, view_naming_panel};

/// The Save list box's widget id, so the panel can focus it on opening.
pub const SAVE_LIST_INPUT_ID: &str = "nostalgia-save-list";

/// The panel's note for a name no saved list matches: the `Delete` button
/// keeps the panel open with this note and deletes nothing, like the Save
/// preset panel's `No such preset` note.
pub const SAVE_LIST_NO_SUCH_NOTE: &str = "No such playlist";

/// The rename panel's note for a new name that case-insensitively matches a
/// different saved list: the rename keeps the panel open and changes nothing,
/// so two lists never share a name.
pub const SAVE_LIST_TAKEN_NAME_NOTE: &str = "A list has that name";

/// The panel's note while the signed-in save's Apple Music create request
/// runs: the local save has already committed, so this line only reports
/// the library write in flight.
pub const SAVE_LIST_SYNC_SAVING_NOTE: &str = "Saving to Apple Music…";

/// The panel's note when the Apple Music create request succeeded: the
/// playlist now exists in the user's library and appears the next time the
/// Playlists level is fetched (opening it with the `Playlists` button).
pub const SAVE_LIST_SYNC_SUCCESS_NOTE: &str = "Saved to Apple Music";

/// The panel's note when Apple Music rejected the create request as
/// unauthorized (the `Auth` kind — a 401/403, typically a developer token
/// without the write scope): the failure is reported, not retried, and its
/// verbatim report is logged on stderr while this note names the recovery
/// on the panel. The local save stands either way.
pub const SAVE_LIST_SYNC_AUTH_NOTE: &str = "Apple Music save failed — sign in again";

/// The panel's note for any other Apple Music create failure (a network
/// failure or a server error): the verbatim report is logged on stderr, and
/// the local save stands.
pub const SAVE_LIST_SYNC_FAILED_NOTE: &str = "Apple Music save failed";

/// The panel's note when Apple Music rate-limited the create request (the
/// `Throttled` kind — a 429): the failure is transient, so this note names
/// the recovery the panel already offers — pressing `Save` again — while the
/// verbatim report is logged on stderr and the local save stands.
pub const SAVE_LIST_SYNC_THROTTLED_NOTE: &str = "Apple Music save failed — rate-limited, try again";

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
    extra: None,
    close: Message::ToggleSaveList,
};

/// The rename mode's wording and messages over the same shared panel. It
/// draws one `Save` button and no `Delete`, and closes through the same
/// [`Message::ToggleSaveList`] that also drops rename mode.
const RENAME_NAMING: NamingPanel = NamingPanel {
    heading: "RENAME LIST",
    placeholder: "New name",
    input_id: SAVE_LIST_INPUT_ID,
    on_input: Message::SaveListNameChanged,
    submit: Message::RenameListSubmitted,
    delete: None,
    extra: None,
    close: Message::ToggleSaveList,
};

/// The Export list box's widget id, so the panel can focus it on opening.
pub const EXPORT_LIST_INPUT_ID: &str = "nostalgia-export-list-path";

/// The Export list panel's note for an empty or whitespace-only path: the
/// submit keeps the panel open and writes no file.
pub const EXPORT_LIST_TYPE_PATH_NOTE: &str = "Type a path";

/// The Export list panel's note for a path that cannot be written: the
/// submit keeps the panel open, and the write's verbatim `io::Error` is
/// logged on stderr.
pub const EXPORT_LIST_FAILED_NOTE: &str = "Export failed";

/// The Export list panel's wording and messages, as the shared naming panel
/// draws them. It draws one `Save` button and no `Delete`.
const EXPORT_NAMING: NamingPanel = NamingPanel {
    heading: "EXPORT LIST",
    placeholder: "File path",
    input_id: EXPORT_LIST_INPUT_ID,
    on_input: Message::ExportListChanged,
    submit: Message::ExportListSubmitted,
    delete: None,
    extra: None,
    close: Message::ToggleExportList,
};

/// The Import list box's widget id, so the panel can focus it on opening.
pub const IMPORT_LIST_INPUT_ID: &str = "nostalgia-import-list-path";

/// The Import list panel's note for an empty or whitespace-only path: the
/// submit keeps the panel open and reads no file.
pub const IMPORT_LIST_TYPE_PATH_NOTE: &str = "Type a path";

/// The Import list panel's note for a path that cannot be read: the submit
/// keeps the panel open, saves no list, and the read's verbatim `io::Error` is
/// logged on stderr.
pub const IMPORT_LIST_FAILED_NOTE: &str = "Import failed";

/// The Import list panel's note for a file whose lines hold no song ids: only
/// blank lines and `#`-leading comments. The submit keeps the panel open and
/// saves no list.
pub const IMPORT_LIST_NO_IDS_NOTE: &str = "The file holds no song ids";

/// The Import list panel's note for an id the settings line cannot carry: one
/// that differs from its trimmed form, is empty after trimming, contains `,`,
/// or contains any control character. The submit keeps the panel open and
/// saves no list.
pub const IMPORT_LIST_BAD_ID_NOTE: &str = "One of the song ids is not plain text";

/// The Import list panel's wording and messages, as the shared naming panel
/// draws them. It draws one `Save` button and no `Delete`.
const IMPORT_NAMING: NamingPanel = NamingPanel {
    heading: "IMPORT LIST",
    placeholder: "File path",
    input_id: IMPORT_LIST_INPUT_ID,
    on_input: Message::ImportListChanged,
    submit: Message::ImportListSubmitted,
    delete: None,
    extra: None,
    close: Message::ToggleImportList,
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

/// Stacks the transient Rename list panel over `base`, in the same chrome as
/// the Save list panel but headed `RENAME LIST`. `Save` and Enter in the box
/// publish [`Message::RenameListSubmitted`]; `Close` and the backdrop publish
/// [`Message::ToggleSaveList`], which drops rename mode. The box shows the
/// prefilled `name` and the inline `note` a refused rename stored.
pub fn view_rename_list_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
) -> Element<'a, Message> {
    view_naming_panel(RENAME_NAMING, base, name, note)
}

/// Stacks the transient Export list panel over `base`.
///
/// The panel is modal (see [`view_naming_panel`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::ToggleExportList`], while `Save` and Enter in the box
/// publish [`Message::ExportListSubmitted`]. The box shows the typed `path` and
/// `note`, an inline refusal the submit handler stored after an empty path or
/// a failed write; `None` draws no note, as on opening. No state or list is
/// touched here.
pub fn view_export_list_overlay<'a>(
    base: Element<'a, Message>,
    path: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    view_naming_panel(EXPORT_NAMING, base, path, note)
}

/// Stacks the transient Import list panel over `base`.
///
/// The panel is modal (see [`view_naming_panel`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::ToggleImportList`], while `Save` and Enter in the box
/// publish [`Message::ImportListSubmitted`]. The box shows the typed `path` and
/// `note`, an inline refusal the submit handler stored after an empty path, an
/// unreadable file, a file without song ids, an id the settings line cannot
/// carry, or a refused stem; `None` draws no note, as on opening. No state or
/// list is touched here.
pub fn view_import_list_overlay<'a>(
    base: Element<'a, Message>,
    path: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    view_naming_panel(IMPORT_NAMING, base, path, note)
}
