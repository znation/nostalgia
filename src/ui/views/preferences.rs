//! The transient Preferences panel: the saved settings with a surface of their
//! own, the fade-out length and the track-name format. A later part adds the
//! output-device pick beside them.

use iced::Element;
use iced::widget::{Row, Text};

use crate::ui::{Message, theme};

use super::modal::{modal_overlay, panel_column};
use super::{chrome_text_input, labeled_button};

/// The fade-length box's widget id, so the panel can focus it on opening.
pub const PREFERENCES_FADE_INPUT_ID: &str = "nostalgia-preferences-fade";

/// The title-format box's widget id, so a test can name the box the panel
/// draws.
pub const PREFERENCES_TITLE_INPUT_ID: &str = "nostalgia-preferences-title";

/// The panel's inline note for a value it cannot use: the box keeps the panel
/// open until a whole number of seconds in 1..=10 is entered.
pub const PREFERENCES_INVALID_NOTE: &str = "Enter a whole number of seconds (1-10)";

/// The tokens the track-name formatter reads, drawn beneath the title box.
pub const PREFERENCES_TITLE_HINT: &str = "%a artist  %t title  %n number  %l length  %% percent";

/// Stacks the transient Preferences panel over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each
/// publish [`Message::TogglePreferences`], Enter in the fade-length box
/// publishes [`Message::PreferencesFadeSubmitted`], and Enter in the
/// title-format box publishes [`Message::PreferencesTitleSubmitted`]. The
/// boxes show `fade_text` and `title_text`; the `note` a refused fade submit
/// stored draws beneath them when present. No playback state is touched here;
/// the submit handlers save the new settings and close the panel.
pub fn view_preferences_overlay<'a>(
    base: Element<'a, Message>,
    fade_text: &'a str,
    title_text: &'a str,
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
        ))
        .push(Text::new("Title format:").color(theme::TEXT))
        .push(chrome_text_input(
            "Built-in naming",
            title_text,
            PREFERENCES_TITLE_INPUT_ID,
            Message::PreferencesTitleChanged,
            Message::PreferencesTitleSubmitted,
        ))
        .push(Text::new(PREFERENCES_TITLE_HINT).color(theme::TEXT));
    if let Some(note) = note {
        content = content.push(Text::new(note).color(theme::TEXT));
    }
    content = content.push(Row::new().push(labeled_button("Close", Message::TogglePreferences)));
    modal_overlay(base, content, Message::TogglePreferences)
}
