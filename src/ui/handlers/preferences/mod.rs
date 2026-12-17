//! The OPTIONS menu's `Preferences...` row and its Preferences panel: the
//! saved fade-out length, title format, output-device pick, skin pack, and key
//! bindings each have a surface of their own.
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
//!
//! Each row's handlers live in a child module: [`devices`] for the output
//! device, [`mod@sign_out`] for the account row and the remote sign-out
//! command, [`fade`], [`title`], [`skin`],
//! and [`keys`] for the remaining rows. This module keeps the panel's
//! open/close script and re-exports every handler, so a caller's
//! `preferences::<handler>` path is unchanged.

use iced::Task;

use crate::settings::keymap::ACTIONS;
use crate::ui::views::{PREFERENCES_DEVICE_LIST_PENDING_NOTE, PREFERENCES_FADE_INPUT_ID};
use crate::ui::{DeviceQueryCause, Message, WinampPlayer};

use super::{focus_input, restore_window_before};

mod devices;
mod fade;
mod keys;
mod sign_out;
mod skin;
mod title;

pub(in crate::ui) use self::devices::*;
pub(in crate::ui) use self::fade::*;
pub(in crate::ui) use self::keys::*;
pub(in crate::ui) use self::sign_out::*;
pub(in crate::ui) use self::skin::*;
pub(in crate::ui) use self::title::*;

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
