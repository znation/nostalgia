//! The transient Preferences panel: the first settings row with a surface of
//! its own, the saved fade-out length. Later parts add the title-format row
//! and the output-device pick beside it.

use iced::Element;
use iced::widget::{Row, Text};

use crate::ui::{Message, theme};

use super::modal::{modal_overlay, panel_column};
use super::{chrome_text_input, labeled_button};

/// The fade-length box's widget id, so the panel can focus it on opening.
pub const PREFERENCES_FADE_INPUT_ID: &str = "nostalgia-preferences-fade";

/// The panel's inline note for a value it cannot use: the box keeps the panel
/// open until a whole number of seconds in 1..=10 is entered.
pub const PREFERENCES_INVALID_NOTE: &str = "Enter a whole number of seconds (1-10)";

/// Stacks the transient Preferences panel over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each
/// publish [`Message::TogglePreferences`], while Enter in the fade-length box
/// publishes [`Message::PreferencesFadeSubmitted`]. The box shows `fade_text`
/// and the `note` a refused submit stored draws beneath it when present. No
/// playback state is touched here; the submit handler saves the new length.
pub fn view_preferences_overlay<'a>(
    base: Element<'a, Message>,
    fade_text: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    let mut content = panel_column("PREFERENCES")
        .push(Text::new("Fade out (seconds):").color(theme::TEXT))
        .push(chrome_text_input(
            "Seconds",
            fade_text,
            PREFERENCES_FADE_INPUT_ID,
            Message::PreferencesFadeChanged,
            Message::PreferencesFadeSubmitted,
        ));
    if let Some(note) = note {
        content = content.push(Text::new(note).color(theme::TEXT));
    }
    content = content.push(Row::new().push(labeled_button("Close", Message::TogglePreferences)));
    modal_overlay(base, content, Message::TogglePreferences)
}
