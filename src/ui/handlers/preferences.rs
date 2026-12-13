//! The OPTIONS menu's `Preferences...` row and its Preferences panel: the
//! saved fade-out length, title format, output-device pick, and skin pack each
//! have a surface of their own.
//!
//! The toggle mirrors the other panel openers (see [`super::play_url`]): it
//! closes every other transient panel, seeds the boxes from the saved values,
//! clears the notes, and focuses the fade box; while shaded it first restores
//! the window. A fade submit accepts a whole number of seconds in the saved
//! range and closes the panel; anything else keeps it open with an inline
//! note. A title submit always accepts the trimmed text (empty restores the
//! built-in naming) and closes the panel. A skin submit loads the pack to
//! check it: a readable path becomes the saved pick, an empty box clears it,
//! and a path that cannot be read keeps the previous pick; each leaves the
//! panel open with a note saying the choice applies at the next launch.
//! Nothing touches playback here, and a running fade keeps the step count it
//! started with.

use std::path::Path;
use std::time::Duration;

use iced::Task;

use crate::music_error::{AppleMusicError, AppleMusicErrorKind};
use crate::settings::keymap::{ACTIONS, KeyBindingProblem};
use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS};
use crate::ui::loading::query_into;
use crate::ui::views::{
    PREFERENCES_DEVICE_FAILURE_NOTE, PREFERENCES_DEVICE_LIST_PENDING_NOTE,
    PREFERENCES_DEVICE_PENDING_NOTE, PREFERENCES_FADE_INPUT_ID, PREFERENCES_INVALID_NOTE,
    PREFERENCES_KEY_CLAIMED_NOTE, PREFERENCES_KEY_EMPTY_NOTE, PREFERENCES_KEY_MALFORMED_NOTE,
    PREFERENCES_SIGNED_OUT_NOTE, PREFERENCES_SKIN_FAILURE_NOTE, PREFERENCES_SKIN_LINE_BREAK_NOTE,
    PREFERENCES_SKIN_PENDING_NOTE, PREFERENCES_SKIN_RESTART_NOTE, PREFERENCES_TITLE_CONTROL_NOTE,
    PREFERENCES_TITLE_LINE_BREAK_NOTE,
};
use crate::ui::{DeviceQueryCause, Message, WinampPlayer};

use super::{focus_input, restore_window_before};

/// The OPTIONS menu's `Preferences...` row: flip the Preferences panel.
/// Opening closes every other transient panel, seeds the fade-length and
/// title-format boxes from the saved values, and focuses the fade box; while
/// shaded it first restores the window. Closing only clears the flag. The
/// flag is layout-only and not persisted.
///
/// The device list arrives on a task, not here: the backend's answer is
/// bounded by `DEVICE_QUERY_TIMEOUT` and can sit behind a preview download for
/// that whole bound, so waiting for it in `update` would freeze the window
/// while the panel opens. The row shows
/// [`PREFERENCES_DEVICE_LIST_PENDING_NOTE`] until
/// [`preferences_devices_settled`] applies the answer. Each open bumps
/// [`WinampPlayer::preferences_devices_epoch`], so a list requested by an
/// earlier open cannot replace a newer one; closing also bumps it, so a reply
/// for a panel that is gone changes nothing.
pub(in crate::ui) fn toggle_preferences(player: &mut WinampPlayer) -> Task<Message> {
    if player.preferences_open {
        player.preferences_open = false;
        player.preferences_devices_epoch += 1;
        return Task::none();
    }
    player.close_transient_panels();
    player.preferences_open = true;
    player.preferences_fade_text = player.fade_out_secs.to_string();
    player.preferences_title_text = player.title_format.clone().unwrap_or_default();
    player.preferences_skin_text = player.skin_path.clone().unwrap_or_default();
    player.preferences_note = None;
    player.preferences_skin_note = None;
    player.preferences_key_action = ACTIONS[0].name;
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    player.preferences_devices.clear();
    player.preferences_device_note = Some(PREFERENCES_DEVICE_LIST_PENDING_NOTE.to_string());
    let devices = request_device_list(player, DeviceQueryCause::Open);
    Task::batch([
        restore_window_before(player, focus_input(PREFERENCES_FADE_INPUT_ID)),
        devices,
    ])
}

/// Asks the backend for the host's output-device names on a task, stamped with
/// the epoch this request supersedes. The query is bounded by
/// `DEVICE_QUERY_TIMEOUT` but can sit behind a preview download for that whole
/// bound, so neither opening the panel nor its `Refresh` button may wait for
/// it on iced's update thread. `cause` marks the reply so a refresh failure
/// still replaces a pending-switch or refused-pick note, exactly as the
/// synchronous refresh did.
fn request_device_list(player: &mut WinampPlayer, cause: DeviceQueryCause) -> Task<Message> {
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

/// A press on the Preferences panel's `Sign out` row: clear the stored session
/// and latch the sign-out for the save path, then reload the sample library.
/// A no-op unless the panel is open and no `Sign in again` flow is pending —
/// signing out mid-flow would race the fresh session the flow is about to
/// store. The press touches no transport, volume, equalizer, or current-track
/// state; switching the browse to Artists and refetching it replaces the
/// signed-in rows with the sample library's. The recorded remote playlist ids
/// go too: they name playlists in the account just signed out of, and a later
/// sign-in may reach a different account. The offline browse cache is cleared
/// for the same reason: a signed-out fetch that fails (the catalog search,
/// which needs a session) must report the sign-in need rather than serve the
/// previous account's rows out of the cache.
pub(in crate::ui) fn sign_out(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open || player.sign_in_pending {
        return Task::none();
    }
    player.apple_music_service.sign_out();
    player.saved_playlist_remotes.clear();
    player.browse_cache.clear();
    player.signed_out = true;
    player.sign_out_saved = false;
    player.preferences_note = Some(PREFERENCES_SIGNED_OUT_NOTE.to_string());
    super::browse::lists::reload_library(player)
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

/// A keystroke in the Preferences fade-length box: store the typed text and
/// clear the panel's inline note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_fade_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.preferences_fade_text = text;
    player.preferences_note = None;
    Task::none()
}

/// Enter in the Preferences fade-length box: trim the text and accept a whole
/// number of seconds in [`MIN_FADE_OUT_SECS`]..=[`MAX_FADE_OUT_SECS`], saving
/// it as the player's fade length and closing the panel; anything else keeps
/// the panel open with the inline note. The running fade, if any, keeps the
/// total it started with, so the new value only changes the next fade.
pub(in crate::ui) fn preferences_fade_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    match player.preferences_fade_text.trim().parse::<u8>() {
        Ok(seconds) if (MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&seconds) => {
            player.fade_out_secs = seconds;
            player.preferences_open = false;
            player.preferences_fade_text.clear();
            player.preferences_note = None;
        }
        _ => player.preferences_note = Some(PREFERENCES_INVALID_NOTE.to_string()),
    }
    Task::none()
}

/// A keystroke in the Preferences title-format box: store the typed text and
/// clear the panel's inline note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_title_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.preferences_title_text = text;
    player.preferences_note = None;
    Task::none()
}

/// A keystroke in the Preferences skin-file box: store the typed text and
/// clear the row's inline note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_skin_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.preferences_skin_text = text;
    player.preferences_skin_note = None;
    Task::none()
}

/// Enter in the Preferences skin-file box: trim the text, then check the pack.
/// An empty box clears the saved path at once. A trimmed path carrying a `\n`
/// or `\r` keeps the panel open with [`PREFERENCES_SKIN_LINE_BREAK_NOTE`] and
/// starts no check: the settings file stores the path on one `skin=` row, so
/// the writer would flatten the break and the next launch would read back a
/// different path. The refusal still bumps the check epoch, so a check an
/// earlier submit started cannot overwrite its note. A non-empty path is
/// checked on a task, not here: the read can involve up to 64 MiB and the
/// unzip and BMP decode run over every recognized entry, so a large pack — or
/// a filesystem read that hangs — would otherwise stall the window with no
/// deadline. [`preferences_skin_settled`] applies the answer; a
/// [`PREFERENCES_SKIN_PENDING_NOTE`] shows while it is in flight. A readable
/// `.wsz` pack saves its canonical absolute path, so a relative path typed here
/// still names the pack at the next launch from another directory; a path that
/// cannot be read keeps the previous pick. Every outcome leaves the panel open,
/// and an accepted or cleared path shows [`PREFERENCES_SKIN_RESTART_NOTE`]
/// because the palette was installed before the first view. A failure names the
/// reason after [`PREFERENCES_SKIN_FAILURE_NOTE`], like the device row's note. Each submit
/// bumps [`WinampPlayer::preferences_skin_epoch`] so a check superseded by a
/// newer one changes nothing.
pub(in crate::ui) fn preferences_skin_submitted(player: &mut WinampPlayer) -> Task<Message> {
    preferences_skin_submitted_with(player, crate::skin::LOAD_TIMEOUT, |path| {
        crate::skin::load_file(path).map(|_skin| ())
    })
}

/// [`preferences_skin_submitted`] with its load and bound injected, so a test
/// can prove a load that never returns is reported as a failed check instead
/// of leaving the row pending forever.
pub(in crate::ui) fn preferences_skin_submitted_with(
    player: &mut WinampPlayer,
    timeout: Duration,
    load: impl FnOnce(&Path) -> Result<(), crate::skin::SkinError> + Send + 'static,
) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let trimmed = player.preferences_skin_text.trim();
    player.preferences_skin_epoch += 1;
    if trimmed.contains(['\n', '\r']) {
        player.preferences_skin_note = Some(PREFERENCES_SKIN_LINE_BREAK_NOTE.to_string());
        return Task::none();
    }
    if trimmed.is_empty() {
        player.skin_path = None;
        player.preferences_skin_note = Some(PREFERENCES_SKIN_RESTART_NOTE.to_string());
        return Task::none();
    }
    let epoch = player.preferences_skin_epoch;
    let path = trimmed.to_string();
    player.preferences_skin_note = Some(PREFERENCES_SKIN_PENDING_NOTE.to_string());
    let request = path.clone();
    Task::perform(
        async move { crate::skin::canonical_pack_path_within(Path::new(&request), timeout, load) },
        move |result| {
            let saved_path = match &result {
                Ok(canonical) => canonical.to_string_lossy().into_owned(),
                Err(_) => path,
            };
            Message::PreferencesSkinSettled {
                epoch,
                path: saved_path,
                result: result.map(|_| ()),
            }
        },
    )
}

/// A skin check's reply: `epoch` is the check's
/// [`WinampPlayer::preferences_skin_epoch`] and `path` the pick it was issued
/// for and, on success, the canonical path the check read. A reply a newer check
/// superseded changes nothing. A success saves the path with the restart note; a
/// failure keeps the previous pick and draws the pack's error. The panel stays
/// open whether it was still open or not: a note set while the panel is closed is
/// cleared by the next open.
pub(in crate::ui) fn preferences_skin_settled(
    player: &mut WinampPlayer,
    epoch: u64,
    path: String,
    result: Result<(), crate::skin::SkinError>,
) -> Task<Message> {
    if epoch != player.preferences_skin_epoch {
        return Task::none();
    }
    match result {
        Ok(()) => {
            player.skin_path = Some(path);
            player.preferences_skin_note = Some(PREFERENCES_SKIN_RESTART_NOTE.to_string());
        }
        Err(error) => {
            player.preferences_skin_note =
                Some(format!("{PREFERENCES_SKIN_FAILURE_NOTE}: {error}"));
        }
    }
    Task::none()
}

/// A press on the Preferences key row's action pick list: select a
/// configurable action. A name outside [`ACTIONS`] changes nothing. A known
/// pick clears the new-binding box and note, like the other rows' changes.
pub(in crate::ui) fn preferences_key_action_picked(
    player: &mut WinampPlayer,
    action: &'static str,
) -> Task<Message> {
    if !player.preferences_open || !ACTIONS.iter().any(|definition| definition.name == action) {
        return Task::none();
    }
    player.preferences_key_action = action;
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// A keystroke in the Preferences key row's new-binding box: store the typed
/// text and clear the row's note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_key_binding_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    player.preferences_key_text = text;
    player.preferences_key_note = None;
    Task::none()
}

/// Enter in the key row's new-binding box or a press on `Set`: bind the
/// selected action through [`crate::settings::keymap::Keymap::set`], the same
/// parser and refusal rules the `key-<action>=` rows use. The change applies
/// to the running window at once because the shortcut mapper reads
/// [`WinampPlayer::keymap`]. An empty box binds nothing and shows
/// [`PREFERENCES_KEY_EMPTY_NOTE`]; a malformed keysym or one another saved
/// override claims shows the matching note and leaves the map alone. An
/// accepted binding clears the box and note.
pub(in crate::ui) fn preferences_key_binding_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let trimmed = player.preferences_key_text.trim();
    if trimmed.is_empty() {
        player.preferences_key_note = Some(PREFERENCES_KEY_EMPTY_NOTE.to_string());
        return Task::none();
    }
    match player.keymap.set(player.preferences_key_action, trimmed) {
        Ok(()) => {
            player.preferences_key_text.clear();
            player.preferences_key_note = None;
        }
        Err(KeyBindingProblem::AlreadyClaimed { action }) => {
            player.preferences_key_note = Some(format!("{PREFERENCES_KEY_CLAIMED_NOTE} {action}"));
        }
        Err(KeyBindingProblem::MalformedKeysym | KeyBindingProblem::UnknownAction) => {
            player.preferences_key_note = Some(PREFERENCES_KEY_MALFORMED_NOTE.to_string());
        }
    }
    Task::none()
}

/// A press on the key row's `Clear`: unbind the selected action with an empty
/// override, leaving every other action's override untouched, and clear the
/// box and note.
pub(in crate::ui) fn preferences_key_binding_cleared(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let _ = player.keymap.set(player.preferences_key_action, "");
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// A press on the key row's `Default`: drop the selected action's saved
/// override, restoring its classic binding and leaving the other overrides
/// alone, and clear the box and note.
pub(in crate::ui) fn preferences_key_binding_defaulted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    player.keymap.clear_override(player.preferences_key_action);
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// A press on the key row's `Reset all`: drop every saved override, restoring
/// the whole classic table, and clear the box and note.
pub(in crate::ui) fn preferences_keymap_reset(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    player.keymap.clear_overrides();
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// Enter in the Preferences title-format box: the trimmed text becomes the
/// player's track-name format and the panel closes; an empty box clears the
/// format, restoring the built-in `<number><artist> - <title>` naming. A
/// trimmed format carrying a `\n` or `\r` keeps the panel open with
/// [`PREFERENCES_TITLE_LINE_BREAK_NOTE`] instead: the settings file stores the
/// format on one row, and letting the writer flatten the break would make the
/// saved format differ from the one this box accepted. Any other control
/// character keeps the panel open with [`PREFERENCES_TITLE_CONTROL_NOTE`],
/// since the settings codec and the remote commands refuse one too. No token
/// is validated, since `presentation::format_track_text` renders an unknown
/// token verbatim.
pub(in crate::ui) fn preferences_title_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let trimmed = player.preferences_title_text.trim();
    if trimmed.contains(['\n', '\r']) {
        player.preferences_note = Some(PREFERENCES_TITLE_LINE_BREAK_NOTE.to_string());
        return Task::none();
    }
    if trimmed.chars().any(char::is_control) {
        player.preferences_note = Some(PREFERENCES_TITLE_CONTROL_NOTE.to_string());
        return Task::none();
    }
    player.title_format = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    };
    player.preferences_open = false;
    player.preferences_title_text.clear();
    player.preferences_note = None;
    Task::none()
}

/// The remote `set-title-format` command: store the trimmed text as the
/// player's track-name format, or clear it when the trimmed text is empty,
/// exactly as the Preferences title box's Enter does. A trimmed format
/// carrying a control character changes nothing, matching the box's refusal
/// rather than letting the writer flatten a line break or save a character the
/// settings codec refuses. It never opens, closes, or edits the Preferences
/// panel or any other panel, leaves the panel's box text and note as they are,
/// and lets the shared persist sweep write the changed `title_format=` line.
pub(in crate::ui) fn set_title_format_remote(
    player: &mut WinampPlayer,
    text: &str,
) -> Task<Message> {
    let trimmed = text.trim();
    if trimmed.chars().any(char::is_control) {
        return Task::none();
    }
    player.title_format = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    };
    Task::none()
}

/// The remote `clear-title-format` command: drop the saved format, restoring
/// the built-in `<number><artist> - <title>` naming exactly as an empty
/// Preferences title box does. It never opens, closes, or edits the panel, and
/// the shared persist sweep drops the file's `title_format=` line.
pub(in crate::ui) fn clear_title_format_remote(player: &mut WinampPlayer) -> Task<Message> {
    player.title_format = None;
    Task::none()
}

/// The remote `set-skin` command: store the canonical absolute path the client
/// read and decoded as the saved pack, and bump
/// [`WinampPlayer::preferences_skin_epoch`] so a Preferences skin check already
/// in flight cannot later overwrite it. The palette is installed at the next
/// launch; the running window keeps the one it has. It never opens, closes, or
/// edits the Preferences panel or its skin box and note, and the shared persist
/// sweep writes the changed `skin=` line.
pub(in crate::ui) fn set_skin_remote(player: &mut WinampPlayer, path: &str) -> Task<Message> {
    player.skin_path = Some(path.to_string());
    player.preferences_skin_epoch += 1;
    Task::none()
}

/// The remote `clear-skin` command: drop the saved pack, returning to the base
/// palette at the next launch exactly as an empty Preferences skin box does.
/// It bumps [`WinampPlayer::preferences_skin_epoch`], so a check in flight
/// cannot restore a path after the clear, and never opens, closes, or edits the
/// panel or its skin box and note. The shared persist sweep drops the file's
/// `skin=` line.
pub(in crate::ui) fn clear_skin_remote(player: &mut WinampPlayer) -> Task<Message> {
    player.skin_path = None;
    player.preferences_skin_epoch += 1;
    Task::none()
}
