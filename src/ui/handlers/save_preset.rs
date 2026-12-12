//! The `Save preset…` pick-list rows' naming panel handlers: opening and
//! closing the panel, its rename and delete modes, the typed name, and the
//! Save, Rename, and Delete submissions.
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

use super::{focus_input, restore_window_before};

/// Whether `name` is a built-in curve's name in any ASCII case: the naming
/// panel refuses to save over, rename onto, or delete a built-in.
fn is_built_in_name(name: &str) -> bool {
    crate::equalizer::PRESETS
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
}

/// Saves the equalizer's live preamp and band gains under the checked `name`:
/// an existing saved custom whose name matches ignoring ASCII case has only its
/// curve replaced in place, keeping its stored name and position, and any other
/// name appends a new saved custom. Returns `false` for a built-in's name (any
/// ASCII case), which is refused, and `true` when a save happened. The shared
/// persist sweep stores the changed [`WinampPlayer::custom_eq_presets`]; this
/// helper schedules no work and touches no panel field or live curve.
fn store_custom_preset(player: &mut WinampPlayer, name: &str) -> bool {
    if is_built_in_name(name) {
        return false;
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
    true
}

/// Opens the Save preset naming panel (empty box) or closes it: the open path
/// is shared with [`open_rename_preset`], so it closes every other transient
/// panel through [`WinampPlayer::close_transient_panels`], focuses and selects
/// the name box, and while shaded first restores the window. Closing only
/// clears the flag. Either way the rename target is cleared, so the pick
/// list's `Save preset…` row always opens plain SAVE PRESET. The flag is
/// layout-only and not persisted.
pub(in crate::ui) fn toggle_save_preset(player: &mut WinampPlayer) -> Task<Message> {
    player.rename_preset_target = None;
    player.delete_preset_open = false;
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
    player.delete_preset_open = false;
    player.save_preset_name.clear();
    player.save_preset_name.push_str(name);
    player.save_preset_note = None;
    restore_window_before(player, focus_input(SAVE_PRESET_INPUT_ID))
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

/// The pick list's `Delete preset…` row: like [`open_rename_preset`], guard
/// [`WinampPlayer::applied_custom_preset`] against a stale name and reuse the
/// same open path, but set [`WinampPlayer::delete_preset_open`] instead of the
/// rename target and prefill the box for [`delete_preset_submitted`].
pub(in crate::ui) fn open_delete_preset(player: &mut WinampPlayer) -> Task<Message> {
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
    player.delete_preset_open = true;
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
    let Some(name) =
        naming::checked_name_or_note(&player.save_preset_name, &mut player.save_preset_note)
    else {
        return Task::none();
    };
    // Own the checked name before the helper borrows the whole player, so the
    // borrow of `save_preset_name` ends here.
    let name = name.to_string();
    if !store_custom_preset(player, &name) {
        player.save_preset_note = Some(BUILT_IN_NAME_NOTE);
        return Task::none();
    }
    player.save_preset_open = false;
    player.save_preset_note = None;
    Task::none()
}

/// A remote-only request to save the equalizer's live preamp and band gains
/// under `name` without the Save preset panel. It trims and validates the name
/// with the naming panel's rules, so a blank, colon-bearing, or line-break name
/// changes nothing, and shares [`store_custom_preset`] with
/// [`save_preset_submitted`]: an existing saved custom whose name matches
/// ignoring ASCII case has only its curve replaced in place, keeping its stored
/// name and position, while any other name appends a new saved custom. A
/// built-in's name (any ASCII case) changes nothing. It never reads or writes
/// `save_preset_open`, `save_preset_name`, `save_preset_note`,
/// `delete_preset_open`, or `rename_preset_target`, schedules no backend call,
/// and never applies the saved curve or changes the live curve, ON/AUTO, the
/// applied custom, or `eq_preset`; the shared persist sweep stores the changed
/// `custom_eq_presets`.
pub(in crate::ui) fn save_preset_by_name(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Ok(name) = naming::checked_name(name) else {
        return Task::none();
    };
    store_custom_preset(player, name);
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
    let Some(name) =
        naming::checked_name_or_note(&player.save_preset_name, &mut player.save_preset_note)
    else {
        return Task::none();
    };
    let name = name.to_string();
    match rename_saved_preset(player, &target, &name) {
        Ok(()) => {
            player.save_preset_open = false;
            player.rename_preset_target = None;
            player.save_preset_note = None;
        }
        Err(RenameRefusal::BuiltIn) => player.save_preset_note = Some(BUILT_IN_NAME_NOTE),
        Err(RenameRefusal::Taken) => player.save_preset_note = Some(PRESET_TAKEN_NAME_NOTE),
    }
    Task::none()
}

/// Why [`rename_saved_preset`] refused a name: a built-in's name (any case) or
/// another saved custom's name (any case).
enum RenameRefusal {
    BuiltIn,
    Taken,
}

/// Renames the stored custom named exactly `target` to `new_name` in place,
/// keeping its preamp, bands, and stored position, and follows the rename with
/// [`WinampPlayer::applied_custom_preset`] when that named the target. Assumes
/// `target` names a stored custom and `new_name` has already passed
/// [`naming::checked_name`]; refuses a built-in's name and a name that
/// case-insensitively matches a different saved custom.
fn rename_saved_preset(
    player: &mut WinampPlayer,
    target: &str,
    new_name: &str,
) -> Result<(), RenameRefusal> {
    if is_built_in_name(new_name) {
        return Err(RenameRefusal::BuiltIn);
    }
    if player
        .custom_eq_presets
        .iter()
        .any(|saved| saved.name != target && saved.name.eq_ignore_ascii_case(new_name))
    {
        return Err(RenameRefusal::Taken);
    }
    if let Some(saved) = player
        .custom_eq_presets
        .iter_mut()
        .find(|saved| saved.name == target)
    {
        saved.name = new_name.to_string();
    }
    if player.applied_custom_preset.as_deref() == Some(target) {
        player.applied_custom_preset = Some(new_name.to_string());
    }
    Ok(())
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
    let Some(name) =
        naming::checked_name_or_note(&player.save_preset_name, &mut player.save_preset_note)
    else {
        return Task::none();
    };
    if is_built_in_name(name) {
        player.save_preset_note = Some(BUILT_IN_NAME_NOTE);
        return Task::none();
    }
    // Own the name before the whole-player helper call ends the borrow of
    // `save_preset_name` that `checked_name_or_note` returned.
    let name = name.to_string();
    if remove_custom_preset(player, &name) {
        player.save_preset_open = false;
        player.delete_preset_open = false;
        player.save_preset_note = None;
    } else {
        player.save_preset_note = Some(NO_SUCH_PRESET_NOTE);
    }
    Task::none()
}

/// Removes the first saved custom preset whose name matches `name` ignoring
/// ASCII case, keeping every other saved preset in stored order. Clears
/// [`WinampPlayer::applied_custom_preset`] when it named the removed entry,
/// so the pick list's `Rename preset…` row disappears, and reports whether a
/// preset was removed. The shared state's curve and every other field are
/// untouched.
fn remove_custom_preset(player: &mut WinampPlayer, name: &str) -> bool {
    let Some(index) = player
        .custom_eq_presets
        .iter()
        .position(|saved| saved.name.eq_ignore_ascii_case(name))
    else {
        return false;
    };
    let removed = player.custom_eq_presets.remove(index);
    if player.applied_custom_preset.as_deref() == Some(removed.name.as_str()) {
        player.applied_custom_preset = None;
    }
    true
}

/// A remote-only request to rename the currently applied saved custom to
/// `name` without the Save preset panel. It validates the name with the naming
/// panel's rules, changes nothing unless [`WinampPlayer::applied_custom_preset`]
/// still names a stored custom exactly, and then shares
/// [`rename_saved_preset`] with the `RENAME PRESET` panel's `Save`: the target
/// keeps its preamp, bands, and stored position, the applied name follows, and
/// a built-in or taken name is ignored. It never reads or writes the panel's
/// open flag, typed name, note, or rename target, and the shared persist sweep
/// stores the renamed list.
pub(in crate::ui) fn rename_applied_preset(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let Ok(name) = naming::checked_name(name) else {
        return Task::none();
    };
    let Some(target) = player.applied_custom_preset.clone() else {
        return Task::none();
    };
    if !player
        .custom_eq_presets
        .iter()
        .any(|saved| saved.name == target)
    {
        return Task::none();
    }
    let _ = rename_saved_preset(player, &target, name);
    Task::none()
}

/// A remote-only request to delete a saved custom preset by name without the
/// Save preset panel: trims `name`; an empty remainder changes nothing, and so
/// does a name no saved custom matches (a built-in or a colon-bearing name
/// included). Otherwise it removes the matching saved custom in stored order
/// exactly as the panel's `Delete` button does, including clearing
/// [`WinampPlayer::applied_custom_preset`] when it named the removed entry.
/// It never reads or writes the panel's open flag, typed name, note, or rename
/// target, and the shared persist sweep stores the shortened list.
pub(in crate::ui) fn delete_preset_by_name(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    let name = name.trim();
    if name.is_empty() {
        return Task::none();
    }
    remove_custom_preset(player, name);
    Task::none()
}
