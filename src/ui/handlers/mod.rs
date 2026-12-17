//! The message handlers behind the app's `update` loop, one module per
//! concern.
//!
//! `crate::ui`'s dispatch table routes each `Message` variant to the handler
//! that owns it: playback, transport, and mixer controls; the browse hierarchy
//! with its order edits, search, and scroll; the transient bookmarks, URL,
//! preferences, file-info, jump, saved-list, and preset panels; the remote
//! `now-playing` query's read-only answer; and the custom title bar's window
//! actions and panel visibility. Each child module's own
//! overview names the messages it owns, and each handler owns its message's
//! whole behavior, so a change to one concern never reaches into another's
//! code. The shade-first open path and text-box focus that the transient panels
//! share live here, next to the modules.

use iced::Task;

use crate::ui::{Message, WinampPlayer};

pub(super) mod bookmarks;
pub(super) mod browse;
pub(super) mod file_info;
pub(super) mod jump;
pub(super) mod mixer;
pub(super) mod now_playing;
pub(super) mod play_url;
pub(super) mod playback;
pub(super) mod preferences;
pub(super) mod save_list;
pub(super) mod save_preset;
pub(super) mod window;

/// Restores a shaded main window before running `task`: every transient panel
/// opened from shade mode must draw in the restored window, so the panel's
/// open path batches its own task after [`window::toggle_window_shade`].
pub(in crate::ui) fn restore_window_before(
    player: &mut WinampPlayer,
    task: Task<Message>,
) -> Task<Message> {
    if player.shaded {
        Task::batch([window::toggle_window_shade(player), task])
    } else {
        task
    }
}

/// The task that focuses and selects the text box `id`, shared by the
/// transient panels whose open path starts with the box's contents selected.
pub(in crate::ui) fn focus_input(id: &'static str) -> Task<Message> {
    Task::batch([
        iced::widget::operation::focus(id),
        iced::widget::operation::select_all(id),
    ])
}
