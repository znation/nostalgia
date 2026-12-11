//! The `Save preset…` pick-list rows' naming panel handlers: opening and
//! closing the panel, its rename mode, the typed name, and the Save, Rename,
//! and Delete submissions.
//!
//! The panel is a transient naming panel over the equalizer, so these handlers
//! own the `WinampPlayer::save_preset_*` fields, the
//! `WinampPlayer::rename_preset_target` mode, and the saved
//! `WinampPlayer::custom_eq_presets` list; the curve itself is the equalizer's
//! and stays in `mixer`. Saving mirrors the saved song lists' naming panel
//! (see [`super::save_list`]): the same refusals, the same in-place replace by
//! name, and the shared persist sweep rather than a dedicated write. Renaming
//! reuses the same panel chrome and refusals but changes only the stored name,
//! keeping the saved curve and its position.

use iced::Task;

use crate::equalizer::CustomPreset;
use crate::ui::naming;
use crate::ui::views::{
    BUILT_IN_NAME_NOTE, NO_SUCH_PRESET_NOTE, PRESET_TAKEN_NAME_NOTE, SAVE_PRESET_INPUT_ID,
};
use crate::ui::{Message, WinampPlayer};

use super::window::toggle_window_shade;

/// Opens the Save preset naming panel (empty box) or closes it: the open path
/// is shared with [`open_rename_preset`], so it closes every other transient
/// panel through [`WinampPlayer::close_transient_panels`], focuses and selects
/// the name box, and while shaded first restores the window. Closing only
/// clears the flag. Either way the rename target is cleared, so the pick
/// list's `Save preset…` row always opens plain SAVE PRESET. The flag is
/// layout-only and not persisted.
pub(in crate::ui) fn toggle_save_preset(player: &mut WinampPlayer) -> Task<Message> {
    player.rename_preset_target = None;
    if player.save_preset_open {
        player.save_preset_open = false;
        return Task::none();
    }
    open_naming_panel(player, "")
}

/// The shared open path of both naming-panel modes: close every other
/// transient panel, open the panel with `name` in the box and no note, focus
/// and select the box, and while shaded first restore the window.
fn open_naming_panel(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    player.close_transient_panels();
    player.save_preset_open = true;
    player.save_preset_name.clear();
    player.save_preset_name.push_str(name);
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

/// The pick list's `Rename preset…` row: open the naming panel in rename mode
/// for the saved custom the pick list last applied. A no-op when no saved
/// custom is applied or when that name no longer exists in
/// [`WinampPlayer::custom_eq_presets`] — a stale name is cleared and nothing
/// opens. On success the panel is headed `RENAME PRESET`, the box holds the
/// stored name selected, and [`WinampPlayer::rename_preset_target`] names the
/// preset to rename; the window and other panels are handled exactly as
/// [`toggle_save_preset`]'s open path does.
pub(in crate::ui) fn open_rename_preset(player: &mut WinampPlayer) -> Task<Message> {
    let Some(target) = player.applied_custom_preset.clone() else {
        return Task::none();
    };
    if !player
        .custom_eq_presets
        .iter()
        .any(|saved| saved.name == target)
    {
        player.applied_custom_preset = None;
        return Task::none();
    }
    let task = open_naming_panel(player, &target);
    player.rename_preset_target = Some(target);
    task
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
    if !player.save_preset_open || player.rename_preset_target.is_some() {
        return Task::none();
    }
    let name = match naming::checked_name(&player.save_preset_name) {
        Ok(name) => name,
        Err(note) => {
            player.save_preset_note = Some(note);
            return Task::none();
        }
    };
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

/// The `RENAME PRESET` panel's Enter or `Save` button: rename the saved custom
/// named by [`WinampPlayer::rename_preset_target`] in place. A no-op while the
/// panel is closed or no rename target is set (so the Save panel's own submit
/// owns plain saves). A target that has disappeared closes the panel and
/// changes nothing. The typed name goes through the save flow's refusals —
/// empty, `:`, a line break, or a built-in's name (any case) — and a name that
/// case-insensitively matches a *different* saved custom shows
/// `A preset has that name`; each keeps the panel open and changes neither the
/// list nor the target. Otherwise the target entry's name changes in place,
/// keeping its preamp, bands, and stored position, and the applied name follows
/// the rename when it named the target. Typecasing the same name is accepted
/// and stores the new casing. No dedicated write: the shared persist sweep
/// stores the renamed `custom_eq_presets`, and no Apple Music request is
/// scheduled.
pub(in crate::ui) fn rename_preset_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_preset_open {
        return Task::none();
    }
    let Some(target) = player.rename_preset_target.clone() else {
        return Task::none();
    };
    if !player
        .custom_eq_presets
        .iter()
        .any(|saved| saved.name == target)
    {
        player.save_preset_open = false;
        player.rename_preset_target = None;
        player.save_preset_note = None;
        return Task::none();
    }
    let name = match naming::checked_name(&player.save_preset_name) {
        Ok(name) => name,
        Err(note) => {
            player.save_preset_note = Some(note);
            return Task::none();
        }
    };
    if crate::equalizer::PRESETS
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
    {
        player.save_preset_note = Some(BUILT_IN_NAME_NOTE);
        return Task::none();
    }
    if player
        .custom_eq_presets
        .iter()
        .any(|saved| saved.name != target && saved.name.eq_ignore_ascii_case(name))
    {
        player.save_preset_note = Some(PRESET_TAKEN_NAME_NOTE);
        return Task::none();
    }
    if let Some(saved) = player
        .custom_eq_presets
        .iter_mut()
        .find(|saved| saved.name == target)
    {
        saved.name = name.to_string();
    }
    if player.applied_custom_preset.as_deref() == Some(target.as_str()) {
        player.applied_custom_preset = Some(name.to_string());
    }
    player.save_preset_open = false;
    player.rename_preset_target = None;
    player.save_preset_note = None;
    Task::none()
}

/// The panel's `Delete` button: with the panel open and not in rename mode,
/// remove the saved custom preset matching the trimmed typed name and close
/// the panel. The notes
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
/// live sliders are untouched. Deleting the applied preset also clears
/// [`WinampPlayer::applied_custom_preset`], so the pick list's `Rename preset…`
/// row disappears; deleting any other saved custom leaves it alone. Deleting
/// is a no-op while `rename_preset_target` is set, because `Delete` is not
/// part of the rename panel.
pub(in crate::ui) fn delete_preset_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_preset_open || player.rename_preset_target.is_some() {
        return Task::none();
    }
    let name = match naming::checked_name(&player.save_preset_name) {
        Ok(name) => name,
        Err(note) => {
            player.save_preset_note = Some(note);
            return Task::none();
        }
    };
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
        let removed = player.custom_eq_presets.remove(index);
        if player.applied_custom_preset.as_deref() == Some(removed.name.as_str()) {
            player.applied_custom_preset = None;
        }
        player.save_preset_open = false;
        player.save_preset_note = None;
    } else {
        player.save_preset_note = Some(NO_SUCH_PRESET_NOTE);
    }
    Task::none()
}
