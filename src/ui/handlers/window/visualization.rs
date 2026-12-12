//! The visualization window's lifecycle: its title, size, and minimum, the
//! settings it opens with, open/close/toggle, fullscreen, drag, and resize
//! handlers, and its saved launch position.

use iced::Task;

use crate::ui::{Message, WinampPlayer};

use super::launch_position::visualization_launch_position;
use super::{VISUALIZATION_WINDOW_MIN_SIZE, secondary_window_settings, window_level};

/// The visualization window's settings: the shared
/// [`secondary_window_settings`] at the stored `size`, at `position`, raised
/// to [`VISUALIZATION_WINDOW_MIN_SIZE`] on each axis so a saved size below the
/// minimum opens at the floor instead of relying on the window system. The
/// windowed window is resizable with [`VISUALIZATION_WINDOW_MIN_SIZE`] as its
/// minimum, so its bottom-right grip can shrink or enlarge the field. A
/// window-manager close is forwarded to `Message::WindowCloseRequested`,
/// whose handler clears the stored id before asking the window system to
/// close it; the resulting `Message::WindowClosed` then confirms it.
pub(in crate::ui) fn visualization_window_settings(
    position: iced::window::Position,
    size: iced::Size,
) -> iced::window::Settings {
    let size = iced::Size::new(
        size.width.max(VISUALIZATION_WINDOW_MIN_SIZE.width),
        size.height.max(VISUALIZATION_WINDOW_MIN_SIZE.height),
    );
    iced::window::Settings {
        resizable: true,
        min_size: Some(VISUALIZATION_WINDOW_MIN_SIZE),
        ..secondary_window_settings(size, position)
    }
}

/// Open the visualization window at its saved position: store the id the open
/// request returns at once and map the open's task so
/// `Message::VisualizationWindowOpened` confirms it.
/// [`restore_visualization_window`] and [`toggle_visualization_window`] share
/// this sequence.
fn open_visualization_window(player: &mut WinampPlayer) -> Task<Message> {
    let (id, open) = iced::window::open(visualization_window_settings(
        visualization_launch_position(player.visualization_window_position),
        player.visualization_window_size,
    ));
    player.visualization_window = Some(id);
    player.visualization_window_opening = Some(id);
    open.map(Message::VisualizationWindowOpened)
}

/// The options menu's Visualization window row: open the visualization window
/// when none is open, or close the open one. Opening stores the id the open
/// request returns at once, so a second choice can close it before the open
/// task lands. Closing clears the id at once and asks the window system to
/// close the window; `Message::WindowClosed` then confirms it.
pub(in crate::ui) fn toggle_visualization_window(player: &mut WinampPlayer) -> Task<Message> {
    if player.visualization_window.is_some() {
        return close_visualization_window(player);
    }
    player.visualization_fullscreen = false;
    open_visualization_window(player)
}

/// The visualization window's open task resolved: confirm the stored id. A
/// confirmation for any other id is a late open from before a close and
/// reopen; it is left alone so it cannot replace the newer window's id, just
/// as an open already superseded by a close (the id cleared) cannot reopen a
/// window the state says is closed.
pub(in crate::ui) fn visualization_window_opened(
    player: &mut WinampPlayer,
    id: iced::window::Id,
) -> Task<Message> {
    // `iced::window::open` returns the id it stores at once, and its task
    // resolves with that same id, so re-storing a matching id is idempotent.
    let mut task = Task::none();
    if player.visualization_window_opening == Some(id) {
        player.visualization_window_opening = None;
    }
    if player.visualization_window == Some(id) {
        player.visualization_window = Some(id);
        if player.always_on_top {
            task = iced::window::set_level(id, window_level(true));
        }
    }
    super::quit_when_windows_opened(player, task)
}

/// The visualization window's title band: drag that window with the pointer.
/// A no-op while no visualization window is open.
pub(in crate::ui) fn visualization_window_dragged(player: &mut WinampPlayer) -> Task<Message> {
    match player.visualization_window {
        Some(id) => iced::window::drag(id),
        None => Task::none(),
    }
}

/// The visualization window's resize grip: begin the OS resize from its
/// bottom-right corner. A no-op while no visualization window is open or
/// while it is fullscreen, so the fullscreen tree never resizes the windowed
/// size.
pub(in crate::ui) fn visualization_window_resize_dragged(
    player: &mut WinampPlayer,
) -> Task<Message> {
    match player.visualization_window {
        Some(id) if !player.visualization_fullscreen => {
            iced::window::drag_resize(id, iced::window::Direction::SouthEast)
        }
        _ => Task::none(),
    }
}

/// Close the visualization window: clear the stored id and fullscreen state
/// and ask the window system to close that window. The toggle and the window
/// manager's close request route here. The main window and its saved position
/// are untouched; `Message::WindowClosed` confirms the close.
pub(in crate::ui) fn close_visualization_window(player: &mut WinampPlayer) -> Task<Message> {
    player.visualization_fullscreen = false;
    match player.visualization_window.take() {
        Some(id) => iced::window::close(id),
        None => Task::none(),
    }
}

/// A double click on the visualization field: flip fullscreen and ask the
/// window system to set the matching mode. Without an open window only the
/// flag flips, the same guard shape as the other window actions before an id
/// resolves.
pub(in crate::ui) fn toggle_visualization_fullscreen(player: &mut WinampPlayer) -> Task<Message> {
    player.visualization_fullscreen = !player.visualization_fullscreen;
    let mode = if player.visualization_fullscreen {
        iced::window::Mode::Fullscreen
    } else {
        iced::window::Mode::Windowed
    };
    match player.visualization_window {
        Some(id) => iced::window::set_mode(id, mode),
        None => Task::none(),
    }
}

/// The remote-control `visualization-fullscreen`/`visualization-windowed`
/// commands: set the open visualization window's mode to `fullscreen` and ask
/// the window system to follow. Unlike [`toggle_visualization_fullscreen`], it
/// is idempotent: it returns `Task::none()` when the flag already equals
/// `fullscreen`, and with no open window it leaves the flag unchanged so the
/// next open still starts windowed. It touches neither
/// `visualization_window_position` nor `visualization_window_size`, so a
/// windowed window returns to its remembered size and place.
pub(in crate::ui) fn set_visualization_fullscreen(
    player: &mut WinampPlayer,
    fullscreen: bool,
) -> Task<Message> {
    let Some(id) = player.visualization_window else {
        return Task::none();
    };
    if player.visualization_fullscreen == fullscreen {
        return Task::none();
    }
    player.visualization_fullscreen = fullscreen;
    let mode = if fullscreen {
        iced::window::Mode::Fullscreen
    } else {
        iced::window::Mode::Windowed
    };
    iced::window::set_mode(id, mode)
}

/// Escape pressed in the fullscreen visualization window: clear the flag and
/// restore the windowed mode while the window is open. The Escape listener is
/// subscribed only while the flag holds, so this only arrives in fullscreen.
pub(in crate::ui) fn exit_visualization_fullscreen(player: &mut WinampPlayer) -> Task<Message> {
    player.visualization_fullscreen = false;
    match player.visualization_window {
        Some(id) => iced::window::set_mode(id, iced::window::Mode::Windowed),
        None => Task::none(),
    }
}

/// Restore the visualization window's saved open state at boot: when
/// `visible` is true, open it at the player's saved position and confirm it
/// through `Message::VisualizationWindowOpened`. A saved-closed window
/// schedules nothing. The boot closure calls this before the first update, so
/// the restored id is in place before the first settings snapshot is written.
pub(in crate::ui) fn restore_visualization_window(
    player: &mut WinampPlayer,
    visible: bool,
) -> Task<Message> {
    if !visible {
        return Task::none();
    }
    open_visualization_window(player)
}
