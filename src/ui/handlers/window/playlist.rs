//! The playlist editor window's lifecycle: its title and unshaded size, the
//! settings it opens with, open/close/toggle, shade, drag, and resize
//! handlers, and its saved launch position.

use iced::Task;

use crate::ui::views;
use crate::ui::{Message, WinampPlayer};

use super::launch_position::playlist_launch_position;
use super::{PLAYLIST_WINDOW_SIZE, secondary_window_settings, window_level};

/// The playlist editor window's settings: [`secondary_window_settings`] at
/// [`playlist_window_target_size`] for the stored `size`, at `position`. The
/// unshaded window is resizable with [`PLAYLIST_WINDOW_SIZE`] as its minimum,
/// so its bottom-right grip can only enlarge it; the shaded strip is fixed
/// size with no minimum. A window-manager close is forwarded to
/// `Message::WindowCloseRequested`, whose handler clears the pressed state
/// before asking the window system to close it; the resulting
/// `Message::WindowClosed` clears the stored id.
pub(in crate::ui) fn playlist_window_settings(
    position: iced::window::Position,
    shaded: bool,
    size: iced::Size,
) -> iced::window::Settings {
    iced::window::Settings {
        resizable: !shaded,
        min_size: (!shaded).then_some(PLAYLIST_WINDOW_SIZE),
        ..secondary_window_settings(playlist_window_target_size(shaded, size), position)
    }
}

/// Open the playlist editor window at its saved position, shade state, and
/// remembered size: store the id the open request returns at once and mark
/// the window open, mapping the open's task so `Message::WindowOpened`
/// confirms it. [`restore_playlist_window`] and [`toggle_playlist_window`]
/// share this sequence.
fn open_playlist_window(player: &mut WinampPlayer) -> Task<Message> {
    let (id, open) = iced::window::open(playlist_window_settings(
        playlist_launch_position(player.playlist_window_position),
        player.playlist_window_shaded,
        player.playlist_window_size,
    ));
    player.playlist_window = Some(id);
    player.playlist_window_opening = Some(id);
    player.playlist_window_visible = true;
    open.map(Message::WindowOpened)
}

/// Reopen the playlist editor window at boot when the saved flag says it was
/// open. With the flag clear it schedules nothing; otherwise it opens at the
/// saved position, or where the window system puts it when none is saved. The
/// stored id lets a later `Message::WindowClosed` clear the flag.
pub(in crate::ui) fn restore_playlist_window(player: &mut WinampPlayer) -> Task<Message> {
    if !player.playlist_window_visible {
        return Task::none();
    }
    open_playlist_window(player)
}

/// The player row's PL button and Alt+E: open the playlist editor window when
/// none is open, or close the open one. Opening stores the id
/// `iced::window::open` returns at once, so a second press can close it before
/// the open task lands. Closing clears the pressed state at once and asks the
/// window system to close the window; `Message::WindowClosed` then clears the
/// stored id. A press while that close is still confirming (the id is stored
/// but the pressed state is clear) opens a fresh window instead of closing the
/// already-closing id again, so the toggle works in both directions without
/// waiting for the window system.
pub(in crate::ui) fn toggle_playlist_window(player: &mut WinampPlayer) -> Task<Message> {
    if player.playlist_window_visible && player.playlist_window.is_some() {
        return close_playlist_window(player);
    }
    open_playlist_window(player)
}

/// A deferred quit follows the window-open confirmation that was in flight
/// when it arrived: once no secondary window is still opening, exit. The
/// confirmation's own window task (`level`) runs first.
pub(in crate::ui) fn quit_when_windows_opened(
    player: &mut WinampPlayer,
    task: Task<Message>,
) -> Task<Message> {
    if player.quit_pending
        && player.playlist_window_opening.is_none()
        && player.visualization_window_opening.is_none()
    {
        player.quit_pending = false;
        return task.chain(iced::exit());
    }
    task
}

/// The playlist editor window's open task resolved: confirm the stored id. A
/// confirmation for any other id is a late open from before a close and
/// reopen; it is left alone so it cannot replace the newer window's id, just
/// as an open already superseded by a close (`playlist_window_visible`
/// cleared) cannot reopen the pressed state.
pub(in crate::ui) fn window_opened(
    player: &mut WinampPlayer,
    id: iced::window::Id,
) -> Task<Message> {
    // `iced::window::open` returns the id it stores at once, and its task
    // resolves with that same id, so re-storing a matching id is idempotent.
    let mut task = Task::none();
    if player.playlist_window_opening == Some(id) {
        player.playlist_window_opening = None;
    }
    if player.playlist_window_visible && player.playlist_window == Some(id) {
        player.playlist_window = Some(id);
        if player.always_on_top {
            task = iced::window::set_level(id, window_level(true));
        }
    }
    quit_when_windows_opened(player, task)
}

/// The playlist editor window's title-bar drag region: drag that window when
/// one is open. With no playlist id stored there is nothing to drag, so the
/// arm is a no-op.
pub(in crate::ui) fn playlist_window_dragged(player: &mut WinampPlayer) -> Task<Message> {
    match player.playlist_window {
        Some(id) => iced::window::drag(id),
        None => Task::none(),
    }
}

/// The playlist editor window's bottom-right resize grip: begin the OS resize
/// in [`iced::window::Direction::SouthEast`] when an unshaded playlist window
/// is open. A shaded window draws no grip, and with no playlist id stored
/// there is nothing to resize, so both are no-ops.
pub(in crate::ui) fn playlist_window_resize_dragged(player: &mut WinampPlayer) -> Task<Message> {
    match player.playlist_window {
        Some(id) if !player.playlist_window_shaded => {
            iced::window::drag_resize(id, iced::window::Direction::SouthEast)
        }
        _ => Task::none(),
    }
}

/// Close the playlist editor window: ask the window system to close the open
/// playlist window. The PL toggle and the window manager's close request route
/// here, so all three clear the PL button's pressed state at once and a save
/// point records the window closed even if the process exits before
/// `Message::WindowClosed` arrives; that confirmation then clears the stored
/// id. With no playlist id stored the arm is a no-op.
pub(in crate::ui) fn close_playlist_window(player: &mut WinampPlayer) -> Task<Message> {
    match player.playlist_window {
        Some(id) => {
            player.playlist_window_visible = false;
            iced::window::close(id)
        }
        None => Task::none(),
    }
}

/// The playlist editor window's shade toggle: the title bar's `□` button, its
/// band's double-click, and the shade strip's `□` and double-click all land
/// here. The flag flips first, so the next view draws the strip even when there
/// is no open window to resize; with an open playlist id it also resizes that
/// window to [`playlist_window_target_size`] and swaps its resizability, and
/// without one it only flips the flag, exactly like the main window's
/// title-bar shade before its id lands.
///
/// Shading clears the minimum before the resize and removes resizability after
/// it, so the old 320px minimum cannot clamp the 14px strip. Unshading resizes
/// first, then restores the minimum and resizability, so a restored shaded
/// window becomes resizable and its new minimum cannot clamp the strip.
pub(in crate::ui) fn toggle_playlist_window_shade(player: &mut WinampPlayer) -> Task<Message> {
    player.playlist_window_shaded = !player.playlist_window_shaded;
    let Some(id) = player.playlist_window else {
        return Task::none();
    };
    let shaded = player.playlist_window_shaded;
    let target = playlist_window_target_size(shaded, player.playlist_window_size);
    if shaded {
        Task::batch([
            iced::window::set_min_size(id, None),
            iced::window::resize(id, target),
            iced::window::set_resizable(id, false),
        ])
    } else {
        Task::batch([
            iced::window::resize(id, target),
            iced::window::set_min_size(id, Some(PLAYLIST_WINDOW_SIZE)),
            iced::window::set_resizable(id, true),
        ])
    }
}

/// A remote-control playlist shade request: roll the window up when `shaded`
/// is true, restore it when false, and do nothing when it is already in that
/// mode. The `playlist-window-shade`/`playlist-window-unshade` commands are
/// idempotent, unlike the local toggle, so a second shade must not restore the
/// window.
pub(in crate::ui) fn set_playlist_window_shade(
    player: &mut WinampPlayer,
    shaded: bool,
) -> Task<Message> {
    if player.playlist_window_shaded == shaded {
        Task::none()
    } else {
        toggle_playlist_window_shade(player)
    }
}

/// The playlist editor window's size while shaded or unshaded: `size` clamped
/// to at least [`PLAYLIST_WINDOW_SIZE`], or that width at
/// [`views::SHADED_HEIGHT`] when shaded. Pure, so the resize target is pinned
/// by a test rather than only observing that a toggle schedules some work.
pub(in crate::ui) fn playlist_window_target_size(shaded: bool, size: iced::Size) -> iced::Size {
    let width = size.width.max(PLAYLIST_WINDOW_SIZE.width);
    if shaded {
        iced::Size::new(width, views::SHADED_HEIGHT)
    } else {
        iced::Size::new(width, size.height.max(PLAYLIST_WINDOW_SIZE.height))
    }
}
