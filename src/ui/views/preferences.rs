//! The transient Preferences panel: the saved settings with a surface of their
//! own — the fade-out length, the track-name format, the skin pack, and the
//! output-device pick.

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

/// The skin-file box's widget id, so a test can name the box the panel draws.
pub const PREFERENCES_SKIN_INPUT_ID: &str = "nostalgia-preferences-skin";

/// The skin row's label and the box's placeholder when no pack is saved.
pub const PREFERENCES_SKIN_LABEL: &str = "Skin file:";
/// The skin box's placeholder when no pack is saved.
pub const PREFERENCES_SKIN_PLACEHOLDER: &str = "Base skin";

/// The skin row's note while the submitted pack is being read and decoded on
/// a task, rather than inside `update`.
pub const PREFERENCES_SKIN_PENDING_NOTE: &str = "Checking the skin pack";

/// The skin row's note after an accepted or cleared path: the palette is
/// installed before the first view, so the pick cannot recolor this launch.
pub const PREFERENCES_SKIN_RESTART_NOTE: &str = "The skin applies at the next launch";

/// The prefix of the skin row's note when the path cannot be loaded; the
/// pack's own error text follows it.
pub const PREFERENCES_SKIN_FAILURE_NOTE: &str = "Could not load the skin file";

/// The panel's inline note for a value it cannot use: the box keeps the panel
/// open until a whole number of seconds in 1..=10 is entered.
pub const PREFERENCES_INVALID_NOTE: &str = "Enter a whole number of seconds (1-10)";

/// The title box's note for a format carrying a line break. The settings file
/// stores the format on one row, so the panel refuses to save a value the
/// writer would flatten to a space (and the next launch would read back
/// differently).
pub const PREFERENCES_TITLE_LINE_BREAK_NOTE: &str = "Use one line";

/// The tokens the track-name formatter reads, drawn beneath the title box:
/// `%a`, `%t`, `%n`, `%l`, `%b`, `%y`, `%g`, `%c`, `%d`, `%r`, and `%%`.
pub const PREFERENCES_TITLE_HINT: &str = "%a artist  %t title  %n number  %l length  %b album  %y year  %g genre  %c composer  %d disc  %r rating  %% percent";

/// The prefix of the line beneath [`PREFERENCES_TITLE_HINT`] that renders the
/// title box's current text against a track.
pub const PREFERENCES_TITLE_PREVIEW_LABEL: &str = "Preview:";

/// The device row's label and the button that selects the host default when
/// the host reports no enumerated names.
pub const PREFERENCES_DEVICE_LABEL: &str = "Output device:";
/// The button beside the device row's label that re-lists the host's output
/// devices in place, without closing the panel.
pub const PREFERENCES_DEVICE_REFRESH_LABEL: &str = "Refresh";
/// The device button's label when the host default is selected.
pub const PREFERENCES_DEFAULT_DEVICE: &str = "Default";

/// The prefix of the device row's note when the backend cannot enumerate its
/// names; the backend's own error text follows it.
pub const PREFERENCES_DEVICE_FAILURE_NOTE: &str = "Could not list output devices";

/// The device row's note while opening the panel's device enumeration is in
/// flight: the backend may still be busy with a preview download, so the list
/// arrives when the bounded query answers rather than inside the open.
pub const PREFERENCES_DEVICE_LIST_PENDING_NOTE: &str =
    "Looking up the output devices; the audio backend has not answered yet";

/// The device row's note when the backend missed its bounded wait for a switch
/// instead of refusing it: the command is still queued behind a preview
/// download, so the worker applies it once that download finishes.
pub const PREFERENCES_DEVICE_PENDING_NOTE: &str =
    "The output device change is pending; the audio backend has not answered yet";

/// The saved-sign-in row's label and the panel's note after the row clears the
/// session: the browse behind the panel has switched back to the sample
/// library and the next save writes no `music_kit_user_token=` line.
pub const PREFERENCES_SIGN_OUT_LABEL: &str = "Sign out";

/// The recovery row's label after a sign-out: it reopens the browser sign-in
/// with the developer token the cleared session left retained.
pub const PREFERENCES_SIGN_IN_LABEL: &str = "Sign in again";

/// The fresh sign-in row's label when a launch sign-in failed or could not
/// start: it reruns the browser flow with the developer token that attempt
/// retained, so the user does not have to relaunch.
pub const PREFERENCES_SIGN_IN_FRESH_LABEL: &str = "Sign in";
/// The panel's note after a sign-out: the session is cleared and browse uses
/// the sample library.
pub const PREFERENCES_SIGNED_OUT_NOTE: &str = "Signed out; using the sample library";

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

/// The values the Preferences panel draws: the saved settings' box texts, the
/// device list, and the row notes.
pub struct PreferencesState<'a> {
    /// The fade-length box's current text.
    pub fade_text: &'a str,
    /// The title-format box's current text (empty for the built-in naming).
    pub title_text: &'a str,
    /// The title-format box's text rendered against a track; empty draws no
    /// `Preview:` line.
    pub title_preview: String,
    /// The skin-file box's current text (empty for the base skin).
    pub skin_text: &'a str,
    /// The output-device names the device row draws; empty draws `Default`.
    pub devices: &'a [String],
    /// The saved output device the row highlights, or `None` for the default.
    pub audio_device: Option<&'a str>,
    /// Whether a session is stored, so the panel offers its `Sign out` row.
    pub signed_in: bool,
    /// Whether this run's `Sign out` cleared the session, so the panel offers
    /// its `Sign in again` row — the latch after a sign-out, not merely "no
    /// session". The caller passes `false` while a sign-in is pending.
    pub signed_out: bool,
    /// Whether a failed launch sign-in retained its developer token, so the
    /// panel offers its `Sign in` row when no session and no sign-out latch
    /// holds a row of their own. The caller passes `false` while a sign-in is
    /// pending.
    pub sign_in_available: bool,
    /// A refused fade submit, failed enumeration, refused pick, or pending
    /// device switch, drawn beneath the device rows.
    pub note: Option<&'a str>,
    /// The skin row's restart or load-failure note, drawn under its box.
    pub skin_note: Option<&'a str>,
}

/// Stacks the transient Preferences panel over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each
/// publish [`Message::TogglePreferences`], Enter in the fade-length box
/// publishes [`Message::PreferencesFadeSubmitted`], Enter in the
/// title-format box publishes [`Message::PreferencesTitleSubmitted`], Enter
/// in the skin-file box publishes [`Message::PreferencesSkinSubmitted`], a
/// device button publishes [`Message::PreferencesDevicePicked`], and the
/// `Refresh` button beside the device label publishes
/// [`Message::RefreshPreferencesDevices`]. The boxes
/// show [`PreferencesState::fade_text`], [`PreferencesState::title_text`], and
/// [`PreferencesState::skin_text`]; `skin_note` draws under the skin box when
/// present; a non-empty [`PreferencesState::title_preview`] draws a `Preview:`
/// line under the token hint; the device row lists `devices` (a `Default`
/// button when the list is empty) with `audio_device` highlighted; and the `note` a refused fade
/// submit, failed enumeration, refused pick, or pending device switch stored
/// draws beneath the rows when present. When `signed_in` holds and `signed_out`
/// does not, a `Sign out` button draws after the device rows and publishes
/// [`Message::SignOut`]; when `signed_out` holds instead, a `Sign in again`
/// button draws there and publishes [`Message::SignInAgain`]; and when neither
/// holds but `sign_in_available` does, a `Sign in` button draws there and
/// publishes the same message, so at most one account row ever draws. No
/// playback state is touched here; the handlers save the new settings and
/// forward the pick.
pub fn view_preferences_overlay<'a>(
    base: Element<'a, Message>,
    state: PreferencesState<'a>,
) -> Element<'a, Message> {
    let mut content = panel_column("PREFERENCES")
        .push(Text::new("Fade out (seconds):").color(theme::text()))
        .push(chrome_text_input(
            "Seconds",
            state.fade_text,
            PREFERENCES_FADE_INPUT_ID,
            Message::PreferencesFadeChanged,
            Message::PreferencesFadeSubmitted,
        ))
        .push(Text::new("Title format:").color(theme::text()))
        .push(chrome_text_input(
            "Built-in naming",
            state.title_text,
            PREFERENCES_TITLE_INPUT_ID,
            Message::PreferencesTitleChanged,
            Message::PreferencesTitleSubmitted,
        ))
        .push(Text::new(PREFERENCES_TITLE_HINT).color(theme::text()));
    if !state.title_preview.is_empty() {
        content = content.push(
            Text::new(format!(
                "{PREFERENCES_TITLE_PREVIEW_LABEL} {}",
                state.title_preview
            ))
            .color(theme::text()),
        );
    }
    content = content
        .push(Text::new(PREFERENCES_SKIN_LABEL).color(theme::text()))
        .push(chrome_text_input(
            PREFERENCES_SKIN_PLACEHOLDER,
            state.skin_text,
            PREFERENCES_SKIN_INPUT_ID,
            Message::PreferencesSkinChanged,
            Message::PreferencesSkinSubmitted,
        ));
    if let Some(skin_note) = state.skin_note {
        content = content.push(Text::new(skin_note).color(theme::text()));
    }
    content = content.push(
        Row::new()
            .push(Text::new(PREFERENCES_DEVICE_LABEL).color(theme::text()))
            .push(labeled_button(
                PREFERENCES_DEVICE_REFRESH_LABEL,
                Message::RefreshPreferencesDevices,
            )),
    );
    let mut device_rows = Column::new().spacing(4);
    if state.devices.is_empty() {
        device_rows = device_rows.push(device_button("", state.audio_device.is_none()));
    } else {
        for name in state.devices {
            device_rows = device_rows.push(device_button(
                name.as_str(),
                state.audio_device == Some(name.as_str()),
            ));
        }
    }
    content = content.push(device_rows);
    if state.signed_in && !state.signed_out {
        content = content
            .push(Row::new().push(labeled_button(PREFERENCES_SIGN_OUT_LABEL, Message::SignOut)));
    } else if state.signed_out {
        content = content.push(Row::new().push(labeled_button(
            PREFERENCES_SIGN_IN_LABEL,
            Message::SignInAgain,
        )));
    } else if state.sign_in_available {
        content = content.push(Row::new().push(labeled_button(
            PREFERENCES_SIGN_IN_FRESH_LABEL,
            Message::SignInAgain,
        )));
    }
    if let Some(note) = state.note {
        content = content.push(Text::new(note).color(theme::text()));
    }
    content = content.push(Row::new().push(labeled_button("Close", Message::TogglePreferences)));
    modal_overlay(base, content, Message::TogglePreferences)
}
