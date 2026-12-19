//! The mixer message handlers: the volume, the balance, the seek nudges, the
//! equalizer.
//!
//! The volume, balance, and equalizer handlers write a value into the shared
//! state and forward the result to the audio backend, so a slider drag
//! reaches the playing preview without restarting it; the level, balance, and
//! gain writes clamp, and the on/off toggle flips its flag. The seek nudge
//! forwards a relative seek without touching shared state. The Save preset
//! naming panel that opens from the equalizer's preset menu is a transient panel
//! rather than a mixer control, so it lives in [`super::save_preset`].

use iced::Task;

use crate::apple_music::{AppleMusicError, AppleMusicService};
use crate::equalizer::{BAND_COUNT, CustomPreset, PresetChoice, preset_by_name, preset_for_genre};
use crate::state::AppState;
use crate::ui::player::MIXER_FLASH_TICKS;
use crate::ui::views;
use crate::ui::{Message, WinampPlayer};

use super::playback::preview::seek_by_failure_report;
use super::restore_window_before;

/// The volume slider's drag: sets the playback level.
pub(in crate::ui) fn volume_change(player: &mut WinampPlayer, volume: f32) -> Task<Message> {
    player.mixer_drag = Some(views::MixerDrag::Volume);
    mutate_volume(player, |state| state.set_volume(volume))
}

/// The remote-control `volume` command: set the playback level and flash the
/// readout for the same second an arrow-key nudge does. Unlike
/// [`volume_change`] it sets no `mixer_drag`: a remote command has no mouse
/// release (or navigation key, or wheel roll) to end a drag, so a drag it
/// opened would keep the level in the LCD title's place, and the marquee
/// paused, until the user happened to touch the mixer.
pub(in crate::ui) fn set_volume(player: &mut WinampPlayer, volume: f32) -> Task<Message> {
    flash(player, views::MixerDrag::Volume);
    mutate_volume(player, |state| state.set_volume(volume))
}

/// Shows `slider`'s readout in the LCD title's place for [`MIXER_FLASH_TICKS`]
/// ticks, replacing any flash already showing.
fn flash(player: &mut WinampPlayer, slider: views::MixerDrag) {
    player.mixer_flash = slider;
    player.mixer_flash_ticks = MIXER_FLASH_TICKS;
}

/// The up arrow: nudges the slider's value by its own step, so the keyboard
/// and the drag share one granularity; `nudge_volume` clamps.
pub(in crate::ui) fn volume_up(player: &mut WinampPlayer) -> Task<Message> {
    flash(player, views::MixerDrag::Volume);
    mutate_volume(player, |state| state.nudge_volume(views::VOLUME_STEP))
}

/// The down arrow: nudges the slider's value down by its own step.
pub(in crate::ui) fn volume_down(player: &mut WinampPlayer) -> Task<Message> {
    flash(player, views::MixerDrag::Volume);
    mutate_volume(player, |state| state.nudge_volume(-views::VOLUME_STEP))
}

/// A wheel roll over the player panels: nudges the slider by one step in the
/// roll's vertical direction through the same up/down handlers as the arrow
/// keys. A zero or non-finite direction is a no-op, so a horizontal-only roll
/// leaves both the volume and the backend untouched; the `>`/`<` comparison
/// sends NaN down the no-op path.
pub(in crate::ui) fn volume_wheel(player: &mut WinampPlayer, direction: f32) -> Task<Message> {
    if direction > 0.0 {
        volume_up(player)
    } else if direction < 0.0 {
        volume_down(player)
    } else {
        Task::none()
    }
}

/// The balance slider's wheel roll: nudges the balance by one
/// [`views::BALANCE_STEP`] in the roll's vertical direction, through the same
/// clamped setter and backend forward as a drag. Unlike a drag it leaves
/// `mixer_drag` alone and flashes the balance readout instead. A zero or `NaN` direction
/// is a no-op.
pub(in crate::ui) fn balance_wheel(player: &mut WinampPlayer, direction: f32) -> Task<Message> {
    if direction == 0.0 || direction.is_nan() {
        return Task::none();
    }
    flash(player, views::MixerDrag::Balance);
    mutate_balance(player, |state| {
        state.set_balance(state.balance() + direction.signum() * views::BALANCE_STEP)
    })
}

/// Shift+Left: nudges the balance one [`views::BALANCE_STEP`] toward the left
/// through the same clamped setter and backend forward as a drag, and flashes
/// the balance readout instead of setting `mixer_drag`.
pub(in crate::ui) fn balance_left(player: &mut WinampPlayer) -> Task<Message> {
    flash(player, views::MixerDrag::Balance);
    mutate_balance(player, |state| state.nudge_balance(-views::BALANCE_STEP))
}

/// Shift+Right: nudges the balance one [`views::BALANCE_STEP`] toward the right.
pub(in crate::ui) fn balance_right(player: &mut WinampPlayer) -> Task<Message> {
    flash(player, views::MixerDrag::Balance);
    mutate_balance(player, |state| state.nudge_balance(views::BALANCE_STEP))
}

/// The balance slider's drag: sets the stereo balance. A move toward center
/// that lands near it snaps to exactly center (see
/// [`crate::state::snap_balance_to_center`]); "toward" is judged against the
/// drag's previous requested value, so a drag continuing inward through the
/// zone stays snapped.
pub(in crate::ui) fn balance_change(player: &mut WinampPlayer, balance: f32) -> Task<Message> {
    player.mixer_drag = Some(views::MixerDrag::Balance);
    let previous = player.balance_drag_raw.replace(balance);
    mutate_balance(player, |state| {
        state.set_balance(crate::state::snap_balance_to_center(
            previous.unwrap_or_else(|| state.balance()),
            balance,
        ))
    })
}

/// The release of a mixer or equalizer slider drag: the LCD shows the title
/// again. Harmless when no drag is shown.
pub(in crate::ui) fn mixer_released(player: &mut WinampPlayer) -> Task<Message> {
    player.mixer_drag = None;
    player.balance_drag_raw = None;
    Task::none()
}

/// The left arrow: moves the playing preview back by Winamp's five-second
/// step; a seek while stopped is a no-op in the backend.
pub(in crate::ui) fn seek_backward(player: &mut WinampPlayer) -> Task<Message> {
    seek_preview(player, -views::SEEK_STEP_SECS)
}

/// The right arrow: moves the playing preview forward by Winamp's
/// five-second step.
pub(in crate::ui) fn seek_forward(player: &mut WinampPlayer) -> Task<Message> {
    seek_preview(player, views::SEEK_STEP_SECS)
}

/// The equalizer's on/off button.
pub(in crate::ui) fn toggle_equalizer(player: &mut WinampPlayer) -> Task<Message> {
    mutate_equalizer(player, AppState::toggle_equalizer)
}

/// The equalizer panel's AUTO button: flips the genre-matched preset flag.
/// The toggle changes no gain, so it writes shared state directly and
/// schedules nothing instead of forwarding a curve to the audio backend.
pub(in crate::ui) fn toggle_eq_auto(player: &mut WinampPlayer) -> Task<Message> {
    player.state.blocking_lock().toggle_eq_auto();
    Task::none()
}

/// Applies the preset named after `genre` when AUTO is on, through the same
/// mutate-and-forward path as a preset-menu pick so the stored curve, the
/// preset field, and a running preview's filters update together. A blank or
/// unmatched genre, or AUTO off, changes nothing.
pub(in crate::ui) fn apply_auto_preset(player: &mut WinampPlayer, genre: &str) -> Task<Message> {
    let Some(preset) = preset_for_genre(genre) else {
        return Task::none();
    };
    if !player.state.blocking_lock().eq_auto {
        return Task::none();
    }
    // An AUTO preset is a built-in, so the applied custom (and with it the
    // preset menu's `Rename preset…` row) no longer describes the live curve.
    player.applied_custom_preset = None;
    mutate_equalizer(player, |state| state.apply_eq_preset(preset))
}

/// The preamp slider's drag.
pub(in crate::ui) fn eq_preamp_change(player: &mut WinampPlayer, gain: f32) -> Task<Message> {
    player.mixer_drag = Some(views::MixerDrag::EqPreamp);
    mutate_equalizer(player, |state| state.set_eq_preamp(gain))
}

/// The preamp slider's wheel roll: nudges the preamp by one
/// [`views::EQ_STEP`] in the roll's vertical direction, through the same
/// clamped setter and backend forward as a drag, but without setting
/// `mixer_drag`; it flashes the slider's readout instead. A zero or `NaN` direction is a no-op.
pub(in crate::ui) fn eq_preamp_wheel(player: &mut WinampPlayer, direction: f32) -> Task<Message> {
    if direction == 0.0 || direction.is_nan() {
        return Task::none();
    }
    flash(player, views::MixerDrag::EqPreamp);
    mutate_equalizer(player, |state| {
        state.set_eq_preamp(state.eq_preamp() + direction.signum() * views::EQ_STEP)
    })
}

/// A band slider's wheel roll: nudges only band `band` by one [`views::EQ_STEP`] in the roll's
/// vertical direction, through the same clamped setter and backend forward as a drag, but without
/// setting `mixer_drag`; it flashes the slider's readout instead. A zero or `NaN` direction, or an
/// out-of-range band, is a no-op before the state lock.
pub(in crate::ui) fn eq_band_wheel(
    player: &mut WinampPlayer,
    band: usize,
    direction: f32,
) -> Task<Message> {
    if band >= BAND_COUNT || direction == 0.0 || direction.is_nan() {
        return Task::none();
    }
    flash(player, views::MixerDrag::EqBand(band));
    mutate_equalizer(player, |state| {
        let gain = state.eq_bands()[band] + direction.signum() * views::EQ_STEP;
        state.set_eq_band(band, gain)
    })
}

/// A band slider's drag.
pub(in crate::ui) fn eq_band_change(
    player: &mut WinampPlayer,
    band: usize,
    gain: f32,
) -> Task<Message> {
    if band < BAND_COUNT {
        player.mixer_drag = Some(views::MixerDrag::EqBand(band));
    }
    mutate_equalizer(player, |state| state.set_eq_band(band, gain))
}

/// The remote `eq-preamp` command's write: sets the preamp through the same
/// clamped setter and backend forward as [`eq_preamp_change`], but sets no
/// `mixer_drag` and starts no LCD readout flash, so it behaves like neither a
/// drag nor a wheel roll. The wire parser has already checked the value; the
/// setter still clamps it.
pub(in crate::ui) fn eq_preamp_remote(player: &mut WinampPlayer, gain: f32) -> Task<Message> {
    mutate_equalizer(player, |state| state.set_eq_preamp(gain))
}

/// The remote `eq-band` command's write: sets band `band` through the same
/// clamped setter and backend forward as [`eq_band_change`], but sets no
/// `mixer_drag` and starts no LCD readout flash. `band` is the zero-based
/// slider index the command carries; an out-of-range index is ignored by the
/// setter.
pub(in crate::ui) fn eq_band_remote(
    player: &mut WinampPlayer,
    band: usize,
    gain: f32,
) -> Task<Message> {
    mutate_equalizer(player, |state| state.set_eq_band(band, gain))
}

/// A press on an equalizer dB scale label. It sets no `mixer_drag`: a click
/// has no release to clear an LCD readout. The remote `--eq-bands` flag also
/// calls this through `Message::EqBandsSetAll`, so the two routes share the
/// preset clearing and leave the preamp and flags alone.
pub(in crate::ui) fn eq_bands_set_all(player: &mut WinampPlayer, gain: f32) -> Task<Message> {
    mutate_equalizer(player, |state| state.set_all_eq_bands(gain))
}

/// Applies the preset named `name`, or nothing when no built-in or saved
/// custom carries that name.
///
/// This is the remote `--eq-preset` flag's handler. It trims and compares the
/// name ignoring ASCII case, exactly as [`preset_by_name`] matches genres; a
/// built-in match goes through [`eq_preset_selected`] with
/// [`PresetChoice::BuiltIn`], and a saved custom match goes through it with
/// [`PresetChoice::Custom`], so the stored curve, the preset field's
/// label, the applied-custom record, and a running preview's filters all
/// follow the path the preset menu's rows do. Saved custom names cannot collide with
/// built-in names because the save and rename paths refuse those names, so a
/// built-in match is always the intended curve.
pub(in crate::ui) fn apply_named_preset(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    if let Some(preset) = preset_by_name(name) {
        return eq_preset_selected(player, PresetChoice::BuiltIn(preset));
    }
    let name = name.trim();
    let custom = player
        .custom_eq_presets
        .iter()
        .find(|preset| preset.name.eq_ignore_ascii_case(name))
        .cloned();
    match custom {
        Some(preset) => eq_preset_selected(player, PresetChoice::Custom(preset)),
        None => Task::none(),
    }
}

/// A preset pick from the equalizer's preset menu.
///
/// A built-in keeps today's whole-curve application verbatim and clears the
/// applied saved-custom name; a saved custom applies its whole curve through
/// the same `mutate_equalizer` path with the shared clamped setters, which
/// leave the applied built-in `None`, so the closed field's label keeps reading
/// `Custom` for it, and records its name as the applied custom; the save row
/// applies nothing — it opens the naming panel instead — the rename row
/// opens that same panel prefilled for a rename, and the delete row opens it
/// prefilled in delete mode.
pub(in crate::ui) fn eq_preset_selected(
    player: &mut WinampPlayer,
    choice: PresetChoice,
) -> Task<Message> {
    match choice {
        PresetChoice::BuiltIn(preset) => {
            player.applied_custom_preset = None;
            mutate_equalizer(player, |state| state.apply_eq_preset(preset))
        }
        PresetChoice::Custom(preset) => apply_custom_preset(player, &preset),
        PresetChoice::Save => super::save_preset::toggle_save_preset(player),
        PresetChoice::Rename => super::save_preset::open_rename_preset(player),
        PresetChoice::Delete => super::save_preset::open_delete_preset(player),
    }
}

/// Applies `preset`'s stored curve through the shared clamped setters and
/// records its name as the applied custom, so the closed pick-list label
/// keeps reading `Custom` for it.
fn apply_custom_preset(player: &mut WinampPlayer, preset: &CustomPreset) -> Task<Message> {
    player.applied_custom_preset = Some(preset.name.clone());
    mutate_equalizer(player, |state| {
        state.set_eq_preamp(preset.preamp);
        for (band, gain) in preset.bands.iter().enumerate() {
            state.set_eq_band(band, *gain);
        }
    })
}

/// The preset menu's drawn rows for the player's current state: the same
/// `views::preset_choices` list the overlay draws, with the same arguments
/// the view computes, so the keyboard route runs the row the user sees
/// highlighted. The rows rebuild every refresh — an AUTO song change can add
/// or remove the Rename/Delete rows — so navigation and activation always
/// read a fresh list.
fn eq_preset_menu_rows(player: &WinampPlayer) -> Vec<PresetChoice> {
    views::preset_choices(
        &player.custom_eq_presets,
        player.applied_custom_preset.is_some(),
    )
}

/// A press on the equalizer's preset field, or the Alt+P chord: flip the
/// transient preset menu. Opening it while the window is shaded first
/// restores the window through [`restore_window_before`], so the menu
/// draws unshaded; opening it also closes every other transient panel.
/// Closing it never touches the window, and the flag is layout-only and not
/// persisted. The highlight starts on the applied preset's row — or on the
/// `Save preset…` row when the curve reads `Custom` (see
/// [`eq_preset_menu_open_highlight`]).
pub(in crate::ui) fn toggle_eq_preset_menu(player: &mut WinampPlayer) -> Task<Message> {
    if player.eq_preset_menu_open {
        player.eq_preset_menu_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.eq_preset_menu_open = true;
    player.eq_preset_menu_selected = eq_preset_menu_open_highlight(player);
    restore_window_before(player, Task::none())
}

/// The preset menu's opening highlight: the applied built-in preset's row
/// within the menu's rows, or row 0 (`Save preset…`) when the curve reads
/// `Custom` — a hand-tuned curve, which names no built-in, or an applied
/// saved custom, which the menu offers as its own `Custom` row rather than a
/// built-in one.
fn eq_preset_menu_open_highlight(player: &WinampPlayer) -> usize {
    let applied = if player.applied_custom_preset.is_some() {
        None
    } else {
        player.state.blocking_lock().eq_preset()
    };
    match applied {
        Some(preset) => eq_preset_menu_rows(player)
            .iter()
            .position(|choice| *choice == PresetChoice::BuiltIn(preset))
            .unwrap_or(0),
        None => 0,
    }
}

/// Move the preset menu highlight up, clamping at the first row; a closed
/// menu ignores it, like [`super::window::options_selection_up`].
pub(in crate::ui) fn eq_preset_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    if player.eq_preset_menu_open {
        player.eq_preset_menu_selected = player.eq_preset_menu_selected.saturating_sub(1);
    }
    Task::none()
}

/// Move the preset menu highlight down, clamping at the last drawn row — the
/// menu can gain or lose the Rename/Delete rows while it is open, so the
/// clamp reads the current [`eq_preset_menu_rows`] list; a closed menu
/// ignores it.
pub(in crate::ui) fn eq_preset_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    if player.eq_preset_menu_open {
        let last = eq_preset_menu_rows(player).len().saturating_sub(1);
        player.eq_preset_menu_selected = player.eq_preset_menu_selected.saturating_add(1).min(last);
    }
    Task::none()
}

/// Invoke the highlighted preset menu row through its mouse message while the
/// menu is open: [`Message::EqPresetSelected`] for the row's own choice, so
/// the keyboard route is exactly the click route — a built-in applies its
/// curve live and names it in the closed field, a saved custom applies in
/// place, and the Save, Rename, and Delete rows open their naming panels —
/// and the update arm's close of the menu applies to both routes alike. An
/// index past the drawn rows — a stale one a differently shaped menu left
/// behind — runs nothing and leaves the menu open.
pub(in crate::ui) fn eq_preset_selection_activate(player: &mut WinampPlayer) -> Task<Message> {
    if !player.eq_preset_menu_open {
        return Task::none();
    }
    match eq_preset_menu_rows(player).get(player.eq_preset_menu_selected) {
        Some(choice) => crate::ui::update(player, Message::EqPresetSelected(choice.clone())),
        None => Task::none(),
    }
}

/// The shared-state setting a mixer handler writes and then forwards to the
/// audio backend.
///
/// Naming the three as a closed enum makes [`mutate_and_forward`] own both the
/// forward call and its failure report, so a helper cannot pair one setting's
/// label with another setting's backend method, and a misspelled label cannot
/// compile. A failure names the setting and the clamped value it tried to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MixerSetting {
    Volume,
    Balance,
    Equalizer,
}

impl MixerSetting {
    /// Sends this setting's current clamped value from `state` to `service`.
    fn forward(self, service: &AppleMusicService, state: &AppState) -> Result<(), AppleMusicError> {
        match self {
            Self::Volume => service.set_output_volume(state.volume()),
            Self::Balance => service.set_output_balance(state.balance()),
            Self::Equalizer => service.set_output_equalizer(state.eq_snapshot()),
        }
    }

    /// The report phrase naming this setting and the value `state` holds, so a
    /// failed forward says what the preview was being set to, not only that the
    /// forward failed.
    fn description(self, state: &AppState) -> String {
        match self {
            Self::Volume => {
                format!("forwarding volume {} to the audio backend", state.volume())
            }
            Self::Balance => {
                format!(
                    "forwarding balance {} to the audio backend",
                    state.balance()
                )
            }
            Self::Equalizer => format!(
                "forwarding equalizer {:?} to the audio backend",
                state.eq_snapshot()
            ),
        }
    }
}

/// Formats the report for a rejected mixer forward: names the setting and the
/// clamped value that was sent, plus the backend's cause. Pure, like the seek
/// and transport report helpers, so the contract is testable without capturing
/// stderr.
fn forward_failure_report(
    setting: MixerSetting,
    state: &AppState,
    error: &impl std::fmt::Display,
) -> String {
    format!("{} failed: {error}", setting.description(state))
}

/// Locks the shared playback state, applies `mutation`, forwards the resulting
/// clamped value to the audio backend, and returns no task.
///
/// The volume, balance, and equalizer helpers below all repeat the same
/// sequence — `blocking_lock`, one mutation, read the clamped value back
/// under the lock, then one non-blocking channel send to the audio backend —
/// so the shape lives here once and each helper names only its setting. The
/// state write and the forward happen under the one lock, so a slider drag
/// stays responsive and its messages stay ordered. A backend error is logged;
/// the state write has already committed.
fn mutate_and_forward(
    player: &WinampPlayer,
    setting: MixerSetting,
    mutation: impl FnOnce(&mut AppState),
) -> Task<Message> {
    let mut state = player.state.blocking_lock();
    mutation(&mut state);
    if let Err(error) = setting.forward(&player.apple_music_service, &state) {
        eprintln!("{}", forward_failure_report(setting, &state, &error));
    }
    Task::none()
}

/// Forwards the mutated state's clamped volume to the audio backend. The
/// volume handlers — the slider's drag and the two arrow keys — all use this
/// so a slider drag reaches the playing preview without restarting it; the
/// lock-mutate-forward shape is [`mutate_and_forward`]'s.
fn mutate_volume(player: &WinampPlayer, mutation: impl FnOnce(&mut AppState)) -> Task<Message> {
    mutate_and_forward(player, MixerSetting::Volume, mutation)
}

/// Forwards the mutated state's clamped balance to the audio backend. The
/// balance handlers — the slider's drag, the wheel roll, and the two balance
/// keys — all use this so a change reaches the playing preview without
/// restarting it; the lock-mutate-forward shape is [`mutate_and_forward`]'s.
fn mutate_balance(player: &WinampPlayer, mutation: impl FnOnce(&mut AppState)) -> Task<Message> {
    mutate_and_forward(player, MixerSetting::Balance, mutation)
}

/// Forwards a relative seek to the audio backend and returns no task. The
/// left and right arrow handlers use this so a key press moves the playing
/// preview without touching shared state: the backend owns the position, and
/// `AppleMusicService::seek_output` is a non-blocking channel send. A
/// backend error is logged.
fn seek_preview(player: &WinampPlayer, offset_secs: i64) -> Task<Message> {
    if let Err(error) = player.apple_music_service.seek_output(offset_secs) {
        eprintln!("{}", seek_by_failure_report(offset_secs, &error));
    }
    Task::none()
}

/// Forwards the mutated state's clamped curve to the audio backend. The
/// equalizer handlers — the on/off button, the preamp and band sliders, and
/// the preset pick — use this so a toggle, slider drag, or preset pick
/// reaches the playing preview without restarting it; the running `EqSource`
/// re-reads its shared curve between samples. The lock-mutate-forward shape is
/// [`mutate_and_forward`]'s.
fn mutate_equalizer(player: &WinampPlayer, mutation: impl FnOnce(&mut AppState)) -> Task<Message> {
    mutate_and_forward(player, MixerSetting::Equalizer, mutation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_failure_report_names_the_setting_and_the_value_it_sent() {
        let mut state = AppState::default();
        state.set_volume(0.25);
        assert_eq!(
            forward_failure_report(MixerSetting::Volume, &state, &"the audio device is gone"),
            "forwarding volume 0.25 to the audio backend failed: the audio device is gone"
        );

        state.set_balance(-0.5);
        assert_eq!(
            forward_failure_report(MixerSetting::Balance, &state, &"the audio device is gone"),
            "forwarding balance -0.5 to the audio backend failed: the audio device is gone"
        );

        state.set_eq_preamp(3.0);
        let equalizer =
            forward_failure_report(MixerSetting::Equalizer, &state, &"the audio device is gone");
        assert!(
            equalizer.contains("forwarding equalizer EqSnapshot {"),
            "{equalizer}"
        );
        assert!(equalizer.contains("preamp_db: 3.0"), "{equalizer}");
        assert!(
            equalizer.ends_with(" failed: the audio device is gone"),
            "{equalizer}"
        );
    }
}
