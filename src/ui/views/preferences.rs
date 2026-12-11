//! The transient Preferences panel: the saved settings with a surface of their
//! own — the fade-out length, the track-name format, and the output-device
//! pick.

use iced::Element;
use iced::widget::{Button, Column, Row, Text};

use crate::ui::{Message, theme};

use super::modal::{modal_overlay, panel_column};
use super::options::options_row_style;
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

/// The device row's label and the button that selects the host default when
/// the host reports no enumerated names.
pub const PREFERENCES_DEVICE_LABEL: &str = "Output device:";
pub const PREFERENCES_DEFAULT_DEVICE: &str = "Default";

/// The prefix of the device row's note when the backend cannot enumerate its
/// names; the backend's own error text follows it.
pub const PREFERENCES_DEVICE_FAILURE_NOTE: &str = "Could not list output devices";

/// The device row's note when the backend missed its bounded wait for a switch
/// instead of refusing it: the command is still queued behind a preview
/// download, so the worker applies it once that download finishes.
pub const PREFERENCES_DEVICE_PENDING_NOTE: &str =
    "The output device change is pending; the audio backend has not answered yet";

/// A device button: the current name draws with the OPTIONS menu's row
/// highlight, and a press publishes the name (empty for the host default).
fn device_button<'a>(name: &'a str, selected: bool) -> Button<'a, Message> {
    Button::new(Text::new(if name.is_empty() {
        PREFERENCES_DEFAULT_DEVICE
    } else {
        name
    }))
    .on_press(Message::PreferencesDevicePicked(name.to_string()))
    .style(move |_, status| options_row_style(selected, status))
}

/// Stacks the transient Preferences panel over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each
/// publish [`Message::TogglePreferences`], Enter in the fade-length box
/// publishes [`Message::PreferencesFadeSubmitted`], Enter in the
/// title-format box publishes [`Message::PreferencesTitleSubmitted`], and a
/// device button publishes [`Message::PreferencesDevicePicked`]. The boxes
/// show `fade_text` and `title_text`, the device row lists `devices` (a
/// `Default` button when the list is empty) with `audio_device` highlighted,
/// and the `note` a refused fade submit, failed enumeration, refused pick, or
/// pending device switch stored draws beneath the rows when present. No
/// playback state is touched here; the handlers save the new settings, forward
/// the pick, and close the panel.
pub fn view_preferences_overlay<'a>(
    base: Element<'a, Message>,
    fade_text: &'a str,
    title_text: &'a str,
    devices: &'a [String],
    audio_device: Option<&'a str>,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    let mut content = panel_column("PREFERENCES")
        .push(Text::new("Fade out (seconds):").color(theme::text()))
        .push(chrome_text_input(
            "Seconds",
            fade_text,
            PREFERENCES_FADE_INPUT_ID,
            Message::PreferencesFadeChanged,
            Message::PreferencesFadeSubmitted,
        ))
        .push(Text::new("Title format:").color(theme::text()))
        .push(chrome_text_input(
            "Built-in naming",
            title_text,
            PREFERENCES_TITLE_INPUT_ID,
            Message::PreferencesTitleChanged,
            Message::PreferencesTitleSubmitted,
        ))
        .push(Text::new(PREFERENCES_TITLE_HINT).color(theme::text()))
        .push(Text::new(PREFERENCES_DEVICE_LABEL).color(theme::text()));
    let mut device_rows = Column::new().spacing(4);
    if devices.is_empty() {
        device_rows = device_rows.push(device_button("", audio_device.is_none()));
    } else {
        for name in devices {
            device_rows = device_rows.push(device_button(
                name.as_str(),
                audio_device == Some(name.as_str()),
            ));
        }
    }
    content = content.push(device_rows);
    if let Some(note) = note {
        content = content.push(Text::new(note).color(theme::text()));
    }
    content = content.push(Row::new().push(labeled_button("Close", Message::TogglePreferences)));
    modal_overlay(base, content, Message::TogglePreferences)
}
