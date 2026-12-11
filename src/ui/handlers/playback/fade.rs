//! Shift+V "Fade out and stop": the output volume steps down to silence over
//! the saved fade length's LCD ticks and then the transport stops. The remote
//! `--fade-out` command stores a chosen length and then runs the same handler.
//!
//! The fade only lowers the backend's gain. The saved volume in shared state is
//! never written, so the slider, the settings file, and the next play keep the
//! user's level; the backend gets that level back after the stop (or at once
//! when another transport message interrupts the fade).

use iced::Task;

use crate::ui::loading::transport_into;
use crate::ui::{Message, WinampPlayer};

use super::{begin_position_transition, reset_position_readout, stop};

/// The report for a rejected fade step: names the stepped volume the backend
/// was asked to play and the cause of the rejection, so a lost step is
/// visible on stderr with the number that was being sent. Pure, like the
/// seek and transport report helpers.
pub(in crate::ui) fn fade_step_report(volume: f32, error: &impl std::fmt::Display) -> String {
    format!("fade-out: forwarding volume {volume} to the audio backend failed: {error}")
}

/// The report for a rejected fade restore: names the saved volume the backend
/// was asked to hand back and the cause of the rejection, so a lost restore
/// is visible on stderr with the level that was being re-sent.
pub(in crate::ui) fn fade_restore_report(volume: f32, error: &impl std::fmt::Display) -> String {
    format!("fade-out: restoring volume {volume} on the audio backend failed: {error}")
}

/// Shift+V: starts the fade while a preview plays. Paused or stopped there is
/// no sound to fade, so it acts as Stop; a press during a fade leaves the
/// countdown alone. The press itself makes no backend call.
pub(in crate::ui) fn fade_out_and_stop(player: &mut WinampPlayer) -> Task<Message> {
    if !player.state.blocking_lock().is_playing {
        return stop(player);
    }
    if player.fade_out_ticks == 0 {
        // A quarter-second LCD tick, so the saved whole seconds become ticks;
        // the total is kept apart from the countdown so a preference change
        // mid-fade cannot retune the running steps.
        player.fade_out_total = player.fade_out_secs.saturating_mul(4);
        player.fade_out_ticks = player.fade_out_total;
    }
    Task::none()
}

/// A remote `--fade-out <seconds>`: stores the length as the saved fade-out
/// length and then fades and stops exactly like Shift+V. A running fade keeps
/// its own total, and paused or stopped it acts as Stop, because
/// [`fade_out_and_stop`] makes both choices.
pub(in crate::ui) fn remote_fade_out(player: &mut WinampPlayer, seconds: u8) -> Task<Message> {
    player.fade_out_secs = seconds;
    fade_out_and_stop(player)
}

/// A click on the Stop button: fades out while Shift is held, otherwise stops at once.
pub(in crate::ui) fn stop_button(player: &mut WinampPlayer) -> Task<Message> {
    if player.shift_held {
        fade_out_and_stop(player)
    } else {
        stop(player)
    }
}

/// One LCD tick of a running fade: lowers the backend gain one step, and on the
/// last step stops and restores the saved level. Does nothing without a fade.
pub(in crate::ui) fn fade_out_tick(player: &mut WinampPlayer) -> Task<Message> {
    if player.fade_out_ticks == 0 {
        return Task::none();
    }
    player.fade_out_ticks -= 1;
    if player.fade_out_ticks == 0 {
        return stop_restoring_volume(player);
    }
    let remaining = f32::from(player.fade_out_ticks) / f32::from(player.fade_out_total.max(1));
    let volume = player.state.blocking_lock().volume() * remaining;
    if let Err(error) = player.apple_music_service.set_output_volume(volume) {
        eprintln!("{}", fade_step_report(volume, &error));
    }
    Task::none()
}

/// Stops like [`stop`], then hands the backend the saved volume. The restore
/// follows the stop, so the muted backend cannot carry into a later Play
/// after Stop, whose resume does not re-send the volume.
pub(in crate::ui) fn stop_restoring_volume(player: &mut WinampPlayer) -> Task<Message> {
    let volume = player.state.blocking_lock().volume();
    reset_position_readout(player);
    begin_position_transition(player);
    transport_into(
        &player.apple_music_service,
        "stop",
        move |service| async move {
            service.stop().await?;
            service.set_output_volume(volume)
        },
    )
}

/// Ends a running fade without stopping: zeroes the countdown and gives the
/// backend the saved volume back. Does nothing without a fade.
pub(in crate::ui) fn cancel_fade_out(player: &mut WinampPlayer) {
    if player.fade_out_ticks == 0 {
        return;
    }
    player.fade_out_ticks = 0;
    let volume = player.state.blocking_lock().volume();
    if let Err(error) = player.apple_music_service.set_output_volume(volume) {
        eprintln!("{}", fade_restore_report(volume, &error));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_step_report_names_the_volume_and_the_cause() {
        let report = fade_step_report(0.4375, &"volume refused");
        assert_eq!(
            report,
            "fade-out: forwarding volume 0.4375 to the audio backend failed: volume refused"
        );
    }

    #[test]
    fn fade_restore_report_names_the_volume_and_the_cause() {
        let report = fade_restore_report(0.5, &"volume refused");
        assert_eq!(
            report,
            "fade-out: restoring volume 0.5 on the audio backend failed: volume refused"
        );
    }
}
