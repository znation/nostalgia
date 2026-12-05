//! The `Save preset…` pick-list row's naming panel handlers: opening and
//! closing the panel, the typed name, and the Save and Delete submissions.
//!
//! The panel is a transient naming panel over the equalizer, so these handlers
//! own the `WinampPlayer::save_preset_*` fields and the saved
//! `WinampPlayer::custom_eq_presets` list; the curve itself is the equalizer's
//! and stays in `mixer`. Saving mirrors the saved song lists' naming panel
//! (see [`super::save_list`]): the same refusals, the same in-place replace by
//! name, and the shared persist sweep rather than a dedicated write.

use iced::Task;

use crate::equalizer::CustomPreset;
use crate::ui::views::{
    BUILT_IN_NAME_NOTE, COLON_NAME_NOTE, EMPTY_NAME_NOTE, LINE_BREAK_NAME_NOTE,
    NO_SUCH_PRESET_NOTE, SAVE_PRESET_INPUT_ID,
};
use crate::ui::{Message, WinampPlayer};

use super::window::toggle_window_shade;

/// The pick list's `Save preset…` row or the panel's `Close` button: flip
/// the transient Save preset panel. Opening it opens with an empty box and
/// closes every other transient panel (About, Options, File info, Jump to
/// time, Save list, and Jump to File) through
/// [`WinampPlayer::close_transient_panels`], focuses and selects the name
/// box, and while shaded first restores the window as [`toggle_save_preset`]'s
/// panel openers do. Closing only clears the flag. The flag is layout-only
/// and not persisted.
pub(in crate::ui) fn toggle_save_preset(player: &mut WinampPlayer) -> Task<Message> {
    if player.save_preset_open {
        player.save_preset_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.save_preset_open = true;
    player.save_preset_name.clear();
    player.save_preset_note = None;
    let focus = Task::batch([
        iced::widget::operation::focus(SAVE_PRESET_INPUT_ID),
        iced::widget::operation::select_all(SAVE_PRESET_INPUT_ID),
    ]);
    if player.shaded {
        Task::batch([toggle_window_shade(player), focus])
    } else {
        focus
    }
}

/// A keystroke in the Save preset box: store the typed name and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn save_preset_name_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.save_preset_name = text;
    player.save_preset_note = None;
    Task::none()
}

/// Enter or the panel's `Save` button: with the panel open, save the equalizer's
/// applied curve — its stored preamp and band gains — under the trimmed
/// typed name and close the panel; an empty name keeps the panel open with
/// the `Type a name` note, a name that is a built-in's (any case) shows
/// `Already a preset` and saves nothing, a name containing `:` shows
/// `Use it without a colon`, and a name carrying a line break (a multi-line
/// paste can put one in the box; typing cannot) shows `Use one line`. On
/// success an existing save of the same name
/// (case-insensitive) is replaced in place — its stored name as first saved
/// stays, only the curve updates — otherwise the curve pushes onto the end
/// of the saved list. The persist runs through the shared
/// [`WinampPlayer::persist_settings_if_changed`] sweep after the message, so
/// the saved file carries the new `eq_custom_preset=` line with no dedicated
/// write here. The saved curve is not applied by saving: the shared state
/// holds the identical curve already, and the closed pick-list label keeps
/// reading `Custom` while it is live, exactly as a hand-tuned curve does.
pub(in crate::ui) fn save_preset_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_preset_open {
        return Task::none();
    }
    let name = player.save_preset_name.trim();
    if name.is_empty() {
        player.save_preset_note = Some(EMPTY_NAME_NOTE);
        return Task::none();
    }
    if name.contains(':') {
        player.save_preset_note = Some(COLON_NAME_NOTE);
        return Task::none();
    }
    // A `\n` or `\r` in the name would split the row's
    // `eq_custom_preset=<name>:<curve>` line in two in the saved file and
    // let the name's tail be read as settings lines of its own, so the
    // save refuses it like a colon name (the file writer's flatten guard
    // in `to_text` stays as defense in depth over this seam).
    if name.contains(['\n', '\r']) {
        player.save_preset_note = Some(LINE_BREAK_NAME_NOTE);
        return Task::none();
    }
    if crate::equalizer::PRESETS
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
    {
        player.save_preset_note = Some(BUILT_IN_NAME_NOTE);
        return Task::none();
    }
    let (preamp, bands) = {
        let state = player.state.blocking_lock();
        (state.eq_preamp(), state.eq_bands())
    };
    let saved = CustomPreset::from_curve(name.to_string(), preamp, bands);
    if let Some(existing) = player
        .custom_eq_presets
        .iter_mut()
        .find(|existing| existing.name.eq_ignore_ascii_case(name))
    {
        existing.preamp = saved.preamp;
        existing.bands = saved.bands;
    } else {
        player.custom_eq_presets.push(saved);
    }
    player.save_preset_open = false;
    player.save_preset_note = None;
    Task::none()
}

/// The panel's `Delete` button: with the panel open, remove the saved custom
/// preset matching the trimmed typed name and close the panel. The notes
/// mirror [`save_preset_submitted`]'s refusals: an empty trimmed name keeps
/// the panel open with `Type a name`, a name containing `:` shows `Use it
/// without a colon`, a name carrying a line break shows `Use one line`, a
/// name case-insensitively equal to a [`crate::equalizer::PRESETS`] built-in shows `Already a
/// preset` and refuses the name (built-ins refuse deletion), and a name
/// matching no saved custom shows `No such preset` while keeping the panel
/// open. A matching custom is removed exactly, in stored order, from
/// [`WinampPlayer::custom_eq_presets`], keeping every other preset's
/// position. No dedicated write: the shared persist sweep stores the
/// shortened list. Deleting a preset whose curve is applied touches only
/// the saved list — the shared state keeps the applied curve, the closed
/// pick-list label keeps reading `Custom`, and AUTO, `eq_preset=`, and the
/// live sliders are untouched.
pub(in crate::ui) fn delete_preset_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_preset_open {
        return Task::none();
    }
    let name = player.save_preset_name.trim();
    if name.is_empty() {
        player.save_preset_note = Some(EMPTY_NAME_NOTE);
        return Task::none();
    }
    if name.contains(':') {
        player.save_preset_note = Some(COLON_NAME_NOTE);
        return Task::none();
    }
    if name.contains(['\n', '\r']) {
        player.save_preset_note = Some(LINE_BREAK_NAME_NOTE);
        return Task::none();
    }
    if crate::equalizer::PRESETS
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
    {
        player.save_preset_note = Some(BUILT_IN_NAME_NOTE);
        return Task::none();
    }
    if let Some(index) = player
        .custom_eq_presets
        .iter()
        .position(|saved| saved.name.eq_ignore_ascii_case(name))
    {
        player.custom_eq_presets.remove(index);
        player.save_preset_open = false;
        player.save_preset_note = None;
    } else {
        player.save_preset_note = Some(NO_SUCH_PRESET_NOTE);
    }
    Task::none()
}
