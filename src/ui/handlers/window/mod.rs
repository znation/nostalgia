//! The window message handlers. Shared routing — the main window's title,
//! move, resize, and close events, and always-on-top across every open window
//! — lives here; the `main_window` child holds the title bar's window actions,
//! `panels` holds the transient panels and OPTIONS menu, `playlist` and
//! `visualization` each hold their separate window's lifecycle, and
//! `launch_position` holds the saved-point clamping all three open through.
//!
//! Native window actions use the resolved window id and are no-ops until it
//! exists; `main_window::with_window_id` holds that guard. Panel visibility
//! toggles update player layout flags without scheduling native window work.

use iced::Task;

use crate::ui::views;
use crate::ui::{Message, WinampPlayer};

mod launch_position;
mod main_window;
mod panels;
mod playlist;
mod visualization;

pub(in crate::ui) use self::launch_position::*;
pub(in crate::ui) use self::main_window::*;
pub(in crate::ui) use self::panels::*;
pub(in crate::ui) use self::playlist::*;
pub(in crate::ui) use self::visualization::*;

/// The main window's size, the size it has always opened at. The docking snap
/// reads it as the main window's geometry, and `init_ui` sets it on the main
/// window's `Settings` explicitly so that geometry is the real window size
/// rather than iced's undocumented default.
pub(in crate::ui) const MAIN_WINDOW_SIZE: iced::Size = iced::Size::new(1024.0, 768.0);

/// How close, in logical pixels, a dragged secondary window's near edge must
/// come to the main window's opposite edge before it snaps flush to it.
pub(in crate::ui) const WINDOW_SNAP_DISTANCE: f32 = 12.0;

/// The playlist editor window's title and title-band label, shared by
/// [`window_title`] and `screen::playlist` so the two cannot drift.
pub(in crate::ui) const PLAYLIST_WINDOW_TITLE: &str = "NOSTALGIA PLAYLIST";

/// The playlist editor window's unshaded size. [`playlist_window_settings`]
/// opens it at this size, and [`playlist_window_target_size`] pins the shade
/// strip's width to it so the rolled-up window keeps the window it replaces.
pub(in crate::ui) const PLAYLIST_WINDOW_SIZE: iced::Size = iced::Size::new(550.0, 320.0);

/// The visualization window's title and title-band label, shared by
/// [`window_title`] and `screen::visualization` so the two cannot drift.
pub(in crate::ui) const VISUALIZATION_WINDOW_TITLE: &str = "NOSTALGIA VISUALIZATION";

/// The visualization window's default windowed size. [`visualization_window_settings`]
/// opens it at the stored size, which starts here; the saved
/// `visualization_window_size=` line restores a resized window at boot.
pub(in crate::ui) const VISUALIZATION_WINDOW_SIZE: iced::Size = iced::Size::new(480.0, 270.0);

/// The visualization window's minimum size: half the default on each axis, so
/// the bottom-right grip can shrink it but the field stays readable.
pub(in crate::ui) const VISUALIZATION_WINDOW_MIN_SIZE: iced::Size = iced::Size::new(240.0, 135.0);

/// The iced title for `window`: [`PLAYLIST_WINDOW_TITLE`] for the open
/// playlist editor window, [`VISUALIZATION_WINDOW_TITLE`] for the open
/// visualization window, and [`WinampPlayer::window_title`] for the main
/// window. The daemon's `.title` closure calls this for every window id.
pub(in crate::ui) fn window_title(player: &WinampPlayer, window: iced::window::Id) -> String {
    if player.playlist_window == Some(window) {
        PLAYLIST_WINDOW_TITLE.to_string()
    } else if player.visualization_window == Some(window) {
        VISUALIZATION_WINDOW_TITLE.to_string()
    } else {
        player.window_title()
    }
}

/// The window system moved a window: remember the main window's, the
/// playlist editor window's, or the visualization window's screen position,
/// each in its own field, so the update loop's settings comparison saves it
/// without disturbing the other windows' saved points. A visualization move
/// reported while that window is fullscreen is ignored: some window systems
/// report the fullscreen placement as a move, and saving it would replace the
/// windowed spot with the screen origin, so closing the fullscreen window
/// would reopen it there instead of where it sat. A move is also held for the
/// minimized check in [`window_move_checked`]: some window systems park a
/// minimized window far off-screen, and saving that point would reopen the
/// next launch where nothing can be seen. The drag's burst of moves collapses
/// in the background writer.
pub(in crate::ui) fn window_moved(
    _player: &mut WinampPlayer,
    id: iced::window::Id,
    point: iced::Point,
) -> Task<Message> {
    iced::window::is_minimized(id)
        .map(move |minimized| Message::WindowMoveChecked(id, point, minimized))
}

/// The minimized check from [`window_moved`] answered: record the move unless
/// iced reports the window minimized, since a parked window's position is not
/// a placement the user chose. The moved window's id selects which saved
/// position it updates, and a fullscreen visualization move is ignored too.
pub(in crate::ui) fn window_move_checked(
    player: &mut WinampPlayer,
    id: iced::window::Id,
    point: iced::Point,
    minimized: Option<bool>,
) -> Task<Message> {
    if minimized == Some(true) {
        return Task::none();
    }
    if player.window_id == Some(id) {
        player.window_position = Some((point.x, point.y));
        // A newer main-window point supersedes any boot position query still
        // in flight, so its reply is dropped instead of overwriting this one.
        player.window_position_epoch = player.window_position_epoch.wrapping_add(1);
    } else if player.playlist_window == Some(id) {
        let size =
            playlist_window_target_size(player.playlist_window_shaded, player.playlist_window_size);
        let snapped = snap_secondary_window(player, point, size);
        player.playlist_window_position = Some((snapped.x, snapped.y));
        return move_secondary_window(id, point, snapped);
    } else if player.visualization_window == Some(id) && !player.visualization_fullscreen {
        let size = player.visualization_window_size;
        let snapped = snap_secondary_window(player, point, size);
        player.visualization_window_position = Some((snapped.x, snapped.y));
        return move_secondary_window(id, point, snapped);
    }
    Task::none()
}

/// Snap a dragged secondary window to the main window: a window whose near
/// edge on either axis is within [`WINDOW_SNAP_DISTANCE`] of the main window's
/// opposite edge moves flush to it, while a window further away keeps its
/// point. The main window never moves in response, and secondary windows never
/// snap to each other. A launch with no known main-window point (Wayland, or
/// before the boot query resolves) leaves the reported point alone.
pub(in crate::ui) fn snap_secondary_window(
    player: &WinampPlayer,
    point: iced::Point,
    size: iced::Size,
) -> iced::Point {
    let Some((main_x, main_y)) = player.window_position else {
        return point;
    };
    snap_to_main(
        point,
        size,
        iced::Point::new(main_x, main_y),
        main_window_visible_size(player),
        WINDOW_SNAP_DISTANCE,
    )
}

/// The main window's current visible size: its full size, or the width at the
/// 14px shade strip while it is rolled up.
fn main_window_visible_size(player: &WinampPlayer) -> iced::Size {
    if player.shaded {
        iced::Size::new(MAIN_WINDOW_SIZE.width, views::SHADED_HEIGHT)
    } else {
        MAIN_WINDOW_SIZE
    }
}

/// Move `id` to `snapped` only when that differs from the point the window
/// system just reported; a flush report schedules nothing further.
fn move_secondary_window(
    id: iced::window::Id,
    reported: iced::Point,
    snapped: iced::Point,
) -> Task<Message> {
    if snapped == reported {
        Task::none()
    } else {
        iced::window::move_to(id, snapped)
    }
}

/// Snap `position` to the main window's sides. Per axis, a moved window whose
/// near edge is within `distance` of the main window's opposite edge moves
/// flush to it; an axis further away keeps its coordinate. Pure, so each side's
/// boundary is pinned by a test rather than only observing a scheduled move.
pub(in crate::ui) fn snap_to_main(
    position: iced::Point,
    moving_size: iced::Size,
    main_position: iced::Point,
    main_size: iced::Size,
    distance: f32,
) -> iced::Point {
    let mut snapped = position;
    let main_left = main_position.x;
    let main_right = main_position.x + main_size.width;
    let moving_right = position.x + moving_size.width;
    if (position.x - main_right).abs() <= distance {
        snapped.x = main_right;
    } else if (moving_right - main_left).abs() <= distance {
        snapped.x = main_left - moving_size.width;
    }

    let main_top = main_position.y;
    let main_bottom = main_position.y + main_size.height;
    let moving_bottom = position.y + moving_size.height;
    if (position.y - main_bottom).abs() <= distance {
        snapped.y = main_bottom;
    } else if (moving_bottom - main_top).abs() <= distance {
        snapped.y = main_top - moving_size.height;
    }
    snapped
}

/// The window system resized a window: remember the unshaded playlist editor
/// window's size so shading, closing, and reopening it in the same run keep
/// it, and the windowed visualization window's size so closing and reopening
/// that window in the same run keeps it. A resize of the main window or the
/// 14px shade strip changes nothing; the strip's size is only the rolled-up
/// form of the stored unshaded size. A visualization resize while that window
/// is fullscreen is ignored, like a fullscreen move, so leaving fullscreen
/// returns to the size it had before. The height check matters even when the
/// flag is
/// already clear: a strip resize still in flight when an unshade flips the
/// flag can report its 14px size afterwards. It compares against the unshaded
/// minimum rather than the strip's 14px because a fractional DPI scale makes
/// the strip report slightly more than 14: at 125% a 14px strip is 17.5
/// physical pixels, rounded to 18 and converted back to 14.4 logical pixels.
/// One pixel of slack absorbs that rounding; a real unshaded window cannot be
/// shorter than [`PLAYLIST_WINDOW_SIZE`]'s height.
pub(in crate::ui) fn window_resized(
    player: &mut WinampPlayer,
    id: iced::window::Id,
    size: iced::Size,
) -> Task<Message> {
    /// Sub-pixel slack for a size rounded through physical pixels at a
    /// fractional scale factor.
    const DPI_ROUNDING_SLACK: f32 = 1.0;

    if player.playlist_window == Some(id)
        && !player.playlist_window_shaded
        && size.height + DPI_ROUNDING_SLACK >= PLAYLIST_WINDOW_SIZE.height
    {
        player.playlist_window_size = size;
    } else if player.visualization_window == Some(id) && !player.visualization_fullscreen {
        player.visualization_window_size = size;
    }
    Task::none()
}

/// The shared base settings for a secondary window of `size` at `position`:
/// an undecorated, unresizable window titled by [`window_title`], whose
/// window-manager close is forwarded to `Message::WindowCloseRequested`
/// (`exit_on_close_request: false`) so the close request's save point cannot
/// persist the window as open. [`playlist_window_settings`] and
/// [`visualization_window_settings`] override the resizability and minimum
/// size for their windows.
fn secondary_window_settings(
    size: iced::Size,
    position: iced::window::Position,
) -> iced::window::Settings {
    iced::window::Settings {
        size,
        position,
        decorations: false,
        resizable: false,
        // The default would close the window without a message, so the close
        // request's save point could persist the window as open.
        exit_on_close_request: false,
        ..Default::default()
    }
}

/// The window system closed a window. Closing the playlist editor clears its
/// id and the PL button's pressed state; closing the visualization window
/// clears its id. The main window's close request exits the daemon before this
/// arrives, so any other id is ignored.
pub(in crate::ui) fn window_closed(
    player: &mut WinampPlayer,
    id: iced::window::Id,
) -> Task<Message> {
    if player.playlist_window_opening == Some(id) {
        player.playlist_window_opening = None;
    } else if player.visualization_window_opening == Some(id) {
        player.visualization_window_opening = None;
    }
    if player.playlist_window == Some(id) {
        player.playlist_window = None;
        player.playlist_window_visible = false;
    } else if player.visualization_window == Some(id) {
        player.visualization_window = None;
        player.visualization_fullscreen = false;
    }
    quit_when_windows_opened(player, Task::none())
}

/// A window manager close request. With `exit_on_close_request` off, iced
/// forwards the request here instead of closing on its own; the playlist
/// editor's and visualization window's requests close just that window, while
/// the main window's request exits the daemon. An unresolved id exits too,
/// since no other window could keep the process running. Any other window's
/// request is ignored.
pub(in crate::ui) fn window_close_requested(
    player: &mut WinampPlayer,
    id: iced::window::Id,
) -> Task<Message> {
    if player.playlist_window == Some(id) {
        return close_playlist_window(player);
    }
    if player.visualization_window == Some(id) {
        return close_visualization_window(player);
    }
    match player.window_id {
        Some(main) if main != id => Task::none(),
        _ => close_window(player),
    }
}

/// The LCD strip's always-on-top toggle: flip the flag and schedule the
/// window-level change. `with_window_id` makes the level call a no-op before the window id
/// resolves, exactly like the other title-bar actions, while the flag still
/// flips so the view redraws the toggle.
pub(in crate::ui) fn toggle_always_on_top(player: &mut WinampPlayer) -> Task<Message> {
    player.always_on_top = !player.always_on_top;
    set_always_on_top_levels(player, window_level(player.always_on_top))
}

/// Pin or unpin every open player window at `level`: the main window while its
/// id is resolved, the playlist editor while it is open and not just waiting
/// for its close confirmation, and the visualization window while its id is
/// stored. Each window gets its own `iced::window::set_level` in one batch; with
/// no open window it schedules nothing.
pub(in crate::ui) fn set_always_on_top_levels(
    player: &WinampPlayer,
    level: iced::window::Level,
) -> Task<Message> {
    let mut levels = Vec::new();
    if let Some(id) = player.window_id {
        levels.push(iced::window::set_level(id, level));
    }
    if player.playlist_window_visible
        && let Some(id) = player.playlist_window
    {
        levels.push(iced::window::set_level(id, level));
    }
    if let Some(id) = player.visualization_window {
        levels.push(iced::window::set_level(id, level));
    }
    if levels.is_empty() {
        Task::none()
    } else {
        Task::batch(levels)
    }
}

/// The window level for `always_on_top`: pinned above other windows when set,
/// otherwise the normal level. Both the title bar's toggle and boot's saved
/// choice schedule `iced::window::set_level` with it, so the mapping lives here
/// once.
pub(in crate::ui) fn window_level(always_on_top: bool) -> iced::window::Level {
    if always_on_top {
        iced::window::Level::AlwaysOnTop
    } else {
        iced::window::Level::Normal
    }
}

/// Confirm a secondary window's open request for `id`: clear `opening` when it
/// names this request, and while `window` still holds `id` (and `current`
/// allows it) keep it and raise it to the always-on-top level. A confirmation
/// for any other id is a late open from before a close and reopen; it is left
/// alone so it cannot replace the newer window's id, just as an open already
/// superseded by a close (the id cleared) cannot reopen a window the state
/// says is closed. [`window_opened`] and [`visualization_window_opened`]
/// share this guard.
fn confirm_window_opened(
    id: iced::window::Id,
    opening: &mut Option<iced::window::Id>,
    window: &mut Option<iced::window::Id>,
    current: bool,
    always_on_top: bool,
) -> Task<Message> {
    let mut task = Task::none();
    if *opening == Some(id) {
        *opening = None;
    }
    if current && *window == Some(id) {
        *window = Some(id);
        if always_on_top {
            task = iced::window::set_level(id, window_level(true));
        }
    }
    task
}
