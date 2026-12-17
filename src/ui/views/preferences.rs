//! The transient Preferences panel: the saved settings with a surface of their
//! own — the fade-out length, the track-name format, the skin pack, and the
//! output-device pick.

use iced::Element;
use iced::widget::{Button, Column, PickList, Row, Text};

use crate::settings::keymap::ACTIONS;
use crate::ui::{Message, style, theme};

use super::modal::{modal_overlay, panel_column};
use super::options::options_row_style;
use super::{PANEL_TEXT_SIZE, chrome_text_input, labeled_button};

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

/// The key row's action pick list label; the list holds the settings keymap's
/// [`ACTIONS`] names.
pub const PREFERENCES_KEY_ACTION_LABEL: &str = "Key action:";

/// The label before the selected action's saved or classic binding.
pub const PREFERENCES_KEY_CURRENT_LABEL: &str = "Current:";

/// The label before the box that takes the new keysym.
pub const PREFERENCES_KEY_NEW_LABEL: &str = "New binding:";

/// The keysym box's widget id, so a test can name the box the panel draws.
pub const PREFERENCES_KEY_INPUT_ID: &str = "nostalgia-preferences-key";

/// The keysym box's placeholder, naming a plain chord and a modified one.
pub const PREFERENCES_KEY_PLACEHOLDER: &str = "j or ctrl+j";

/// The `Set` button's label: it binds the typed keysym.
pub const PREFERENCES_KEY_SET_LABEL: &str = "Set";

/// The `Clear` button's label: it unbinds the selected action.
pub const PREFERENCES_KEY_CLEAR_LABEL: &str = "Clear";

/// The `Default` button's label: it restores the selected action's classic
/// binding.
pub const PREFERENCES_KEY_DEFAULT_LABEL: &str = "Default";

/// The `Reset all` button's label: it drops every saved keymap override.
pub const PREFERENCES_KEY_RESET_LABEL: &str = "Reset all";

/// The key row's note for an empty `Set`: the `Clear` button is how an action
/// is unbound, so a blank box binds nothing.
pub const PREFERENCES_KEY_EMPTY_NOTE: &str = "Type a key";

/// The key row's note for a keysym the settings parser rejects.
pub const PREFERENCES_KEY_MALFORMED_NOTE: &str =
    "Enter a keysym (one key with optional ctrl+, shift+, alt+, or logo+)";

/// The start of the key row's note when another saved override already claims
/// the typed chord; the claiming action's name follows.
pub const PREFERENCES_KEY_CLAIMED_NOTE: &str = "Already set to";

/// The prefix of the skin row's note when the path cannot be loaded; the
/// pack's own error text follows it.
pub const PREFERENCES_SKIN_FAILURE_NOTE: &str = "Could not load the skin file";

/// The skin row's note for a path carrying a line break. The settings file
/// stores the path on one `skin=` row, so the panel refuses to save a value
/// the writer would flatten to a space (and the next launch would read back
/// differently).
pub const PREFERENCES_SKIN_LINE_BREAK_NOTE: &str = "Use one line";

/// The panel's inline note for a value it cannot use: the box keeps the panel
/// open until a whole number of seconds in 1..=10 is entered.
pub const PREFERENCES_INVALID_NOTE: &str = "Enter a whole number of seconds (1-10)";

/// The title box's note for a format carrying a line break. The settings file
/// stores the format on one row, so the panel refuses to save a value the
/// writer would flatten to a space (and the next launch would read back
/// differently).
pub const PREFERENCES_TITLE_LINE_BREAK_NOTE: &str = "Use one line";

/// The title box's note for a format carrying another control character. The
/// settings codec and the remote commands refuse such a format too, so the
/// box does not mint a value neither route can load or send.
pub const PREFERENCES_TITLE_CONTROL_NOTE: &str = "Use plain text";

/// The title box's note for a format over
/// [`crate::settings::MAX_TITLE_FORMAT_BYTES`]. The settings store refuses a
/// save that would carry the file over the loader's read cap, so a format
/// that long could make every later save refuse.
pub const PREFERENCES_TITLE_TOO_LONG_NOTE: &str = "Format is too long";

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
    /// The key row's selected action, one name from the settings keymap's
    /// `ACTIONS` table. `'static` because it always comes from that table.
    pub key_action: &'static str,
    /// The selected action's current binding, drawn after `Current:`: a saved
    /// keysym, `Unbound`, or the classic `<chord> (default)` label.
    pub key_binding: String,
    /// The key row's new-binding box text.
    pub key_text: &'a str,
    /// The key row's note after a refused submit, drawn under its buttons.
    pub key_note: Option<&'a str>,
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
/// [`Message::RefreshPreferencesDevices`]. The key row's pick list publishes
/// [`Message::PreferencesKeyActionPicked`], its box publishes
/// [`Message::PreferencesKeyBindingChanged`] and
/// [`Message::PreferencesKeyBindingSubmitted`], and its `Set`, `Clear`,
/// `Default`, and `Reset all` buttons publish the matching key-binding
/// messages. The boxes
/// show [`PreferencesState::fade_text`], [`PreferencesState::title_text`], and
/// [`PreferencesState::skin_text`]; `skin_note` draws under the skin box when
/// present; a non-empty [`PreferencesState::title_preview`] draws a `Preview:`
/// line under the token hint; the key row lists every `ACTIONS` name, draws
/// [`PreferencesState::key_binding`] after `Current:`, shows
/// [`PreferencesState::key_text`] in its box, and draws
/// [`PreferencesState::key_note`] under its buttons; the device row lists
/// `devices` (a `Default`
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
    content = content
        .push(Text::new(PREFERENCES_KEY_ACTION_LABEL).color(theme::text()))
        .push(
            PickList::new(
                ACTIONS
                    .iter()
                    .map(|definition| definition.name)
                    .collect::<Vec<_>>(),
                Some(state.key_action),
                Message::PreferencesKeyActionPicked,
            )
            .text_size(PANEL_TEXT_SIZE)
            .font(theme::ui_font())
            .style(|_theme, status| style::chrome_pick_list_style(status)),
        )
        .push(
            Text::new(format!(
                "{} {}",
                PREFERENCES_KEY_CURRENT_LABEL, state.key_binding
            ))
            .color(theme::text()),
        )
        .push(Text::new(PREFERENCES_KEY_NEW_LABEL).color(theme::text()))
        .push(chrome_text_input(
            PREFERENCES_KEY_PLACEHOLDER,
            state.key_text,
            PREFERENCES_KEY_INPUT_ID,
            Message::PreferencesKeyBindingChanged,
            Message::PreferencesKeyBindingSubmitted,
        ))
        .push(
            Row::new()
                .push(labeled_button(
                    PREFERENCES_KEY_SET_LABEL,
                    Message::PreferencesKeyBindingSubmitted,
                ))
                .push(labeled_button(
                    PREFERENCES_KEY_CLEAR_LABEL,
                    Message::PreferencesKeyBindingCleared,
                ))
                .push(labeled_button(
                    PREFERENCES_KEY_DEFAULT_LABEL,
                    Message::PreferencesKeyBindingDefaulted,
                ))
                .push(labeled_button(
                    PREFERENCES_KEY_RESET_LABEL,
                    Message::PreferencesKeymapReset,
                )),
        );
    if let Some(key_note) = state.key_note {
        content = content.push(Text::new(key_note).color(theme::text()));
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
