//! The Preferences panel's output-device row: the device list an open or
//! `Refresh` asks the backend for, the pick forwarded to the backend, and the
//! panel-independent remote `set-output-device` command. Each reply is bound to
//! the epoch of the request that asked for it, so a superseded list or pick
//! changes nothing; both requests run on a task because the backend bound can
//! sit behind a preview download.
//!
//! The panel's open/close script lives in the parent [`super`], and the row is
//! drawn by [`crate::ui::views::view_preferences_overlay`].

use iced::Task;

use crate::music_error::{AppleMusicError, AppleMusicErrorKind};
use crate::ui::loading::query_into;
use crate::ui::views::{
    PREFERENCES_DEVICE_FAILURE_NOTE, PREFERENCES_DEVICE_LIST_PENDING_NOTE,
    PREFERENCES_DEVICE_PENDING_NOTE,
};
use crate::ui::{DeviceQueryCause, Message, WinampPlayer};

/// Asks the backend for the host's output-device names on a task, stamped with
/// the epoch this request supersedes. The query is bounded by
/// `DEVICE_QUERY_TIMEOUT` but can sit behind a preview download for that whole
/// bound, so neither opening the panel nor its `Refresh` button may wait for
/// it on iced's update thread. `cause` marks the reply so a refresh failure
/// still replaces a pending-switch or refused-pick note, exactly as the
/// synchronous refresh did.
pub(super) fn request_device_list(
    player: &mut WinampPlayer,
    cause: DeviceQueryCause,
) -> Task<Message> {
    player.preferences_devices_epoch += 1;
    let epoch = player.preferences_devices_epoch;
    query_into(
        &player.apple_music_service,
        |service| async move { service.output_devices() },
        move |result| Message::PreferencesDevicesSettled {
            epoch,
            result,
            cause,
        },
    )
}

/// One settled device enumeration: `epoch` is the request's
/// [`WinampPlayer::preferences_devices_epoch`], and `cause` says whether the
/// reply belongs to the `Refresh` button rather than an open. A reply for a
/// closed panel, or one a newer open or refresh superseded, changes nothing. A
/// success fills the row with the backend's names and clears a list-pending or
/// enumeration-failure note; a failure clears the row and shows
/// [`PREFERENCES_DEVICE_FAILURE_NOTE`] with the backend's error. A device pick
/// that started while an open's list was in flight has already put its own,
/// newer note on the row, so an arriving open enumeration leaves that note in
/// place; a refresh's reply still reports its own failure, as it always did.
pub(in crate::ui) fn preferences_devices_settled(
    player: &mut WinampPlayer,
    epoch: u64,
    result: Result<Vec<String>, AppleMusicError>,
    cause: DeviceQueryCause,
) -> Task<Message> {
    if !player.preferences_open || epoch != player.preferences_devices_epoch {
        return Task::none();
    }
    let list_is_pending =
        player.preferences_device_note.as_deref() == Some(PREFERENCES_DEVICE_LIST_PENDING_NOTE);
    let failure_is_showing = player
        .preferences_device_note
        .as_deref()
        .is_some_and(|note| note.starts_with(PREFERENCES_DEVICE_FAILURE_NOTE));
    match result {
        Ok(devices) => {
            player.preferences_devices = devices;
            if list_is_pending || failure_is_showing {
                player.preferences_device_note = None;
            }
        }
        Err(error) if list_is_pending || matches!(cause, DeviceQueryCause::Refresh) => {
            player.preferences_devices.clear();
            player.preferences_device_note =
                Some(format!("{PREFERENCES_DEVICE_FAILURE_NOTE}: {error}"));
        }
        // A pick that started while an open's list was in flight put its own,
        // newer note on the row; the arriving list must not replace it.
        Err(_) => {}
    }
    Task::none()
}

/// A press on the Preferences panel's `Refresh` button: ask the backend for
/// the host's output-device names again and redraw the device row in place, so
/// a device connected or removed since the panel opened appears or disappears
/// without closing it. The request runs on a task for the same reason opening
/// does: a query behind a preview download would otherwise freeze the window
/// for up to `DEVICE_QUERY_TIMEOUT`. The press touches only the row's names, an
/// enumeration-failure note, and a list-pending note: the saved pick, a pending
/// switch, a refused pick's note, playback, and every other row stay as they
/// are. It also supersedes a list an earlier open is still waiting for by
/// bumping the list epoch. A no-op while the panel is closed.
pub(in crate::ui) fn refresh_preferences_devices(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    request_device_list(player, DeviceQueryCause::Refresh)
}

/// A press on the Preferences device row: a named device is forwarded to the
/// audio backend and becomes the saved pick; an empty name selects the host
/// default. Picking the current device changes nothing. The forward runs as a
/// task rather than here, because the backend's reply is bounded by
/// `DEVICE_OPEN_TIMEOUT` and the command can sit behind a preview download for
/// that whole bound; waiting for it in `update` would freeze the window for up
/// to five seconds. The row shows [`PREFERENCES_DEVICE_PENDING_NOTE`] while
/// the answer is in flight, and [`preferences_device_settled`] applies it. A
/// refused pick keeps the old device and draws the backend's error as the
/// row's note. A pick the backend could not answer within its bound is not a
/// refusal — the command is still queued behind a preview download — so it
/// saves the pick and notes that the switch is pending until that download
/// finishes. Each pick bumps [`WinampPlayer::preferences_device_epoch`] and
/// its reply carries that count, so a reply from an earlier pick cannot
/// overwrite a newer pick's result.
pub(in crate::ui) fn preferences_device_picked(
    player: &mut WinampPlayer,
    name: String,
) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    request_device_switch(player, name)
}

/// The remote `set-output-device` command: forward the trimmed name to the
/// audio backend and save it once the reply lands, exactly as a press on the
/// Preferences device row does, but usable while the panel is closed. A blank
/// name selects the host default, a name naming the current device changes
/// nothing, and the reply is bound to its own epoch so an older switch cannot
/// overwrite a newer one. It never opens, closes, or edits the Preferences
/// panel or its device row and note.
pub(in crate::ui) fn set_output_device_remote(
    player: &mut WinampPlayer,
    name: &str,
) -> Task<Message> {
    request_device_switch(player, name.trim().to_string())
}

/// The panel-independent part of a device pick: the same-device no-op, the
/// epoch bump, the pending note, and the backend forward. Both the row's press
/// and the remote command share it; the row keeps its own panel gate.
fn request_device_switch(player: &mut WinampPlayer, name: String) -> Task<Message> {
    let target = (!name.is_empty()).then_some(name.clone());
    if player.audio_device == target {
        return Task::none();
    }
    player.preferences_device_epoch += 1;
    let epoch = player.preferences_device_epoch;
    // The row says the switch is in flight while the worker answers; without
    // this the panel would look unchanged for up to the switch's bound.
    player.preferences_device_note = Some(PREFERENCES_DEVICE_PENDING_NOTE.to_string());
    query_into(
        &player.apple_music_service,
        move |service| async move { service.set_output_device(&name) },
        move |result| Message::PreferencesDeviceSettled {
            epoch,
            device: target,
            result,
        },
    )
}

/// One settled device pick: `epoch` is the pick's [`WinampPlayer::preferences_device_epoch`]
/// and `device` the pick it was issued for (`None` for the host default). A
/// reply from an earlier pick, or one a newer pick superseded, changes
/// nothing: the worker applies commands in order, so the newest pick's reply
/// names the backend's final device. A success saves the pick and clears the
/// row's note; a timeout saves it with the pending note, because the command
/// may still be queued behind a preview download; a refusal leaves the saved
/// device alone and draws the backend's error.
pub(in crate::ui) fn preferences_device_settled(
    player: &mut WinampPlayer,
    epoch: u64,
    device: Option<String>,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    if epoch != player.preferences_device_epoch {
        return Task::none();
    }
    match result {
        Ok(()) => {
            player.audio_device = device;
            player.preferences_device_note = None;
        }
        Err(error) if error.kind() == AppleMusicErrorKind::Timeout => {
            player.audio_device = device;
            player.preferences_device_note = Some(PREFERENCES_DEVICE_PENDING_NOTE.to_string());
        }
        Err(error) => player.preferences_device_note = Some(error.to_string()),
    }
    Task::none()
}
