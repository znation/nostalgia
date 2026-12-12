//! The message handlers behind the app's `update` loop, one module per
//! concern.
//!
//! `crate::ui`'s dispatch table routes each `Message` variant to the handler
//! that owns it: the transport buttons and keys, the play request and its
//! completion, the elapsed/remaining toggle, the marquee tick in `playback`;
//! the track stepping and the edge and ten-song jumps in
//! `playback::stepping`; the seek drag and release and the backend polls in
//! `playback::preview`; the track-id-to-song resolutions through the service
//! seam in `playback::resolve`; the volume, balance, seek nudges, and equalizer audio
//! controls in `mixer`; the Save preset naming panel in `save_preset`; the
//! File info panel's Edit note box and its note write in `file_info`; the
//! OPTIONS menu's `Play URL...` row and its panel in `play_url`; the
//! `Bookmarks...` row and its panel in `bookmarks`; the
//! Preferences panel in `preferences`; the browse row presses in `browse::selection`, the
//! Artist-view lists and the Back/Reload navigation in `browse::lists`, and
//! the row-order edits in `browse::ordering`; the library search with its
//! Clear button in `browse::search`; the list's scroll
//! operations in `browse::scroll`; the initial load and the fetch results in
//! `browse::fetch`; and
//! the custom title bar's window actions and panel visibility in `window`.
//! Each handler owns its message's whole behavior, so a change to one concern
//! never reaches into another's code. The shade-first open path and text-box
//! focus that the transient panels share live here, next to the modules.

use iced::Task;

use crate::ui::{Message, WinampPlayer};

pub(super) mod bookmarks;
pub(super) mod browse;
pub(super) mod file_info;
pub(super) mod jump;
pub(super) mod mixer;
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
