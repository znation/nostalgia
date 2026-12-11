//! The transient Save preset panel: a modal overlay over the normal-mode
//! screen with a name box that saves the equalizer's applied curve.

use iced::Element;

use crate::ui::Message;

use super::modal::{NamingPanel, view_naming_panel};

/// The Save preset box's widget id, so the panel can focus it on opening.
pub const SAVE_PRESET_INPUT_ID: &str = "nostalgia-save-preset";

/// The panel's note for a name that is already a built-in preset's: Enter
/// refuses the name (`Already a preset`) and saves nothing, because a saved
/// custom with the same name could never be told apart from the built-in.
pub const BUILT_IN_NAME_NOTE: &str = "Already a preset";

/// The panel's note for a name no saved custom matches: `Delete` with it
/// keeps the panel open with this note and deletes nothing.
pub const NO_SUCH_PRESET_NOTE: &str = "No such preset";

/// The panel's wording and messages, as the shared naming panel draws them.
const NAMING: NamingPanel = NamingPanel {
    heading: "SAVE PRESET",
    placeholder: "Preset name",
    input_id: SAVE_PRESET_INPUT_ID,
    on_input: Message::SavePresetNameChanged,
    submit: Message::SavePresetSubmitted,
    delete: Some(Message::DeletePresetSubmitted),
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
