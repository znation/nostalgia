//! The snap geometry that docks a dragged playlist or windowed visualization
//! window to the main window: each moved window's near edge within
//! [`WINDOW_SNAP_DISTANCE`] of the main window's opposite edge snaps flush to
//! it, and the flush move is scheduled only when the reported point differs.
//! `window_move_checked` in the parent calls this for both secondary windows.

use iced::Task;

use crate::ui::views;
use crate::ui::{Message, WinampPlayer};

use super::{MAIN_WINDOW_SIZE, WINDOW_SNAP_DISTANCE};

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
/// system just reported; a flush report schedules nothing further. `pub(super)`
/// because `window_move_checked` in the parent schedules both secondary
/// windows' flush moves through it.
pub(super) fn move_secondary_window(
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
