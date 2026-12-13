//! The saved custom preset list's operations: reading it to refuse a
//! built-in's name, storing, renaming, and removing entries, and the remote
//! `--save-preset`, `--rename-preset`, and `--delete-preset` entry points that
//! share those mutations. The Save preset panel's own open/close, typed name,
//! and submissions stay in the parent module.

use iced::Task;

use crate::equalizer::CustomPreset;
use crate::ui::naming;
use crate::ui::{Message, WinampPlayer};

/// Whether `name` is a built-in curve's name in any ASCII case: the naming
/// panel refuses to save over, rename onto, or delete a built-in.
pub(super) fn is_built_in_name(name: &str) -> bool {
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
pub(super) fn store_custom_preset(player: &mut WinampPlayer, name: &str) -> bool {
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

/// A remote-only request to save the equalizer's live preamp and band gains
/// under `name` without the Save preset panel. It trims and validates the name
/// with the naming panel's rules, so a blank, colon-bearing, or line-break name
/// changes nothing, and shares [`store_custom_preset`] with
/// [`super::save_preset_submitted`]: an existing saved custom whose name matches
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

/// Why [`rename_saved_preset`] refused a name: a built-in's name (any case) or
/// another saved custom's name (any case).
pub(super) enum RenameRefusal {
    BuiltIn,
    Taken,
}

/// Renames the stored custom named exactly `target` to `new_name` in place,
/// keeping its preamp, bands, and stored position, and follows the rename with
/// [`WinampPlayer::applied_custom_preset`] when that named the target. Assumes
/// `target` names a stored custom and `new_name` has already passed
/// [`naming::checked_name`]; refuses a built-in's name and a name that
/// case-insensitively matches a different saved custom.
pub(super) fn rename_saved_preset(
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

/// Removes the first saved custom preset whose name matches `name` ignoring
/// ASCII case, keeping every other saved preset in stored order. Clears
/// [`WinampPlayer::applied_custom_preset`] when it named the removed entry,
/// so the pick list's `Rename preset…` row disappears, and reports whether a
/// preset was removed. The shared state's curve and every other field are
/// untouched.
pub(super) fn remove_custom_preset(player: &mut WinampPlayer, name: &str) -> bool {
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
