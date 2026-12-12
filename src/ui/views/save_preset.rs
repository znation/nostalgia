//! The transient naming panels over the equalizer: the Save preset panel
//! that saves the applied curve, its rename mode that renames the saved
//! custom the pick list last applied, and its delete mode that removes it.

use iced::Element;
use iced::widget::{Row, Text};

use crate::ui::{Message, theme};

use super::modal::{
    NamingPanel, PANEL_ROW_SPACING, modal_overlay, panel_column, view_naming_panel,
};
use super::{chrome_text_input, labeled_button};

/// The Save preset box's widget id, so the panel can focus it on opening.
pub const SAVE_PRESET_INPUT_ID: &str = "nostalgia-save-preset";

/// The panel's note for a name that is already a built-in preset's: Enter
/// refuses the name (`Already a preset`) and saves nothing, because a saved
/// custom with the same name could never be told apart from the built-in.
pub const BUILT_IN_NAME_NOTE: &str = "Already a preset";

/// The panel's note for a name no saved custom matches: `Delete` with it
/// keeps the panel open with this note and deletes nothing.
pub const NO_SUCH_PRESET_NOTE: &str = "No such preset";

/// The rename panel's note for a name another saved custom already carries:
/// Enter refuses the name and changes nothing, so two rows cannot share one
/// name.
pub const PRESET_TAKEN_NAME_NOTE: &str = "A preset has that name";

/// The delete mode's heading, over the same panel chrome: the pick list's
/// `Delete preset…` row opens it with the applied custom's stored name.
pub const DELETE_PRESET_HEADING: &str = "DELETE PRESET";

/// The panel's wording and messages, as the shared naming panel draws them.
const NAMING: NamingPanel = NamingPanel {
    heading: "SAVE PRESET",
    placeholder: "Preset name",
    input_id: SAVE_PRESET_INPUT_ID,
    on_input: Message::SavePresetNameChanged,
    submit: Message::SavePresetSubmitted,
    delete: Some(Message::DeletePresetSubmitted),
    extra: None,
    close: Message::ToggleSavePreset,
};

/// The rename mode's wording and messages, drawn on the same naming-panel
/// chrome. It has no `Delete` button; `Close` and the backdrop publish the
/// same toggle as the Save preset panel.
const RENAME_NAMING: NamingPanel = NamingPanel {
    heading: "RENAME PRESET",
    placeholder: "New name",
    input_id: SAVE_PRESET_INPUT_ID,
    on_input: Message::SavePresetNameChanged,
    submit: Message::RenamePresetSubmitted,
    delete: None,
    extra: None,
    close: Message::ToggleSavePreset,
};

/// Stacks the transient Save preset panel over `base`.
///
/// The panel is modal (see [`view_naming_panel`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::ToggleSavePreset`], while `Save` and Enter in the box
/// publish [`Message::SavePresetSubmitted`] and `Delete` publishes
/// [`Message::DeletePresetSubmitted`]. The box shows the typed `name`
/// and `note`, an inline error the submit handler stored after a refused
/// save; `None` draws no note, as on opening. No state or curve is touched
/// here.
pub fn view_save_preset_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
) -> Element<'a, Message> {
    view_naming_panel(NAMING, base, name, note)
}

/// Stacks the transient `RENAME PRESET` panel over `base`.
///
/// The panel reuses the Save preset panel's chrome and box id but heads
/// itself `RENAME PRESET`, uses the `New name` placeholder, and draws only
/// `Save` and `Close`; `Save` and Enter publish
/// [`Message::RenamePresetSubmitted`], and `Close` and the backdrop publish
/// [`Message::ToggleSavePreset`]. No state or curve is touched here.
pub fn view_rename_preset_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
) -> Element<'a, Message> {
    view_naming_panel(RENAME_NAMING, base, name, note)
}

/// Stacks the transient `DELETE PRESET` panel over `base`.
///
/// The panel reuses the Save preset panel's heading chrome and box id but
/// heads itself `DELETE PRESET`, prefills the name, and draws only `Delete`
/// and `Close`. Enter in the box and `Delete` publish
/// [`Message::DeletePresetSubmitted`], so one press removes the named saved
/// custom exactly as the plain Save panel's `Delete` does; `Close` and the
/// backdrop publish [`Message::ToggleSavePreset`]. No state or curve is
/// touched here.
pub fn view_delete_preset_overlay<'a>(
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'static str>,
) -> Element<'a, Message> {
    let mut content = panel_column(DELETE_PRESET_HEADING).push(chrome_text_input(
        "Preset name",
        name,
        SAVE_PRESET_INPUT_ID,
        Message::SavePresetNameChanged,
        Message::DeletePresetSubmitted,
    ));
    if let Some(note) = note {
        content = content.push(Text::new(note).color(theme::text()));
    }
    let row = Row::new()
        .spacing(PANEL_ROW_SPACING)
        .push(labeled_button("Delete", Message::DeletePresetSubmitted))
        .push(labeled_button("Close", Message::ToggleSavePreset));
    modal_overlay(base, content.push(row), Message::ToggleSavePreset)
}
