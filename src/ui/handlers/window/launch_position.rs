//! Where each player window opens: the saved launch point stashed for a
//! `Position::SpecificWith` `fn` pointer and clamped into the monitor the
//! window opens on.
//!
//! The main window, the playlist editor, and the visualization window each
//! keep their own slot, so moving one window never rewrites another's saved
//! point.

/// The saved launch position, stashed once at boot so the plain `fn` pointer
/// handed to `Position::SpecificWith` can reach it (a `fn` cannot close over
/// it). `launch_position` performs the only write; an unset lock — only a
/// test's default path — clamps the origin.
static SAVED_LAUNCH_POSITION: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();

/// Clamp `point` so the window of `window` size opens fully inside the
/// monitor of `monitor` size it opens on, per axis and independently: a
/// point past an edge snaps to `monitor extent - window extent`, a negative
/// coordinate snaps to `0`, and a monitor smaller than the window pins the
/// axis at `0` (`.max(0.0)`).
pub(in crate::ui) fn clamp_into_monitor(
    point: iced::Point,
    window: iced::Size,
    monitor: iced::Size,
) -> iced::Point {
    iced::Point {
        x: point.x.clamp(0.0, (monitor.width - window.width).max(0.0)),
        y: point
            .y
            .clamp(0.0, (monitor.height - window.height).max(0.0)),
    }
}

/// A saved launch point stashed where a `Position::SpecificWith` `fn` pointer
/// can reach it. A window that can open again after a move replaces the slot
/// every time it opens; an unset (or poisoned) slot clamps the origin.
struct LaunchSlot(std::sync::Mutex<Option<(f32, f32)>>);

impl LaunchSlot {
    const fn new() -> Self {
        Self(std::sync::Mutex::new(None))
    }

    /// Replace the stored point with `saved`.
    fn store(&self, saved: (f32, f32)) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(saved);
        }
    }

    /// The stored point clamped into a `monitor`-sized monitor for a window of
    /// `window` size.
    fn clamped(&self, window: iced::Size, monitor: iced::Size) -> iced::Point {
        let (x, y) = self
            .0
            .lock()
            .ok()
            .and_then(|saved| *saved)
            .unwrap_or((0.0, 0.0));
        clamp_into_monitor(iced::Point::new(x, y), window, monitor)
    }
}

/// Where a window opens: the clamped saved point when one is saved, or the
/// window system's choice when none is. `clamp` reads the saved point out of
/// its own [`LaunchSlot`] (or [`SAVED_LAUNCH_POSITION`]).
fn launch_position_with(
    saved: Option<(f32, f32)>,
    clamp: fn(iced::Size, iced::Size) -> iced::Point,
) -> iced::window::Position {
    match saved {
        Some(_) => iced::window::Position::SpecificWith(clamp),
        None => iced::window::Position::Default,
    }
}

fn clamped_saved_position(window: iced::Size, monitor: iced::Size) -> iced::Point {
    let (x, y) = SAVED_LAUNCH_POSITION.get().copied().unwrap_or((0.0, 0.0));
    clamp_into_monitor(iced::Point::new(x, y), window, monitor)
}

/// The playlist editor window's saved launch point.
static PLAYLIST_LAUNCH_POSITION: LaunchSlot = LaunchSlot::new();

fn clamped_playlist_position(window: iced::Size, monitor: iced::Size) -> iced::Point {
    PLAYLIST_LAUNCH_POSITION.clamped(window, monitor)
}

/// Where the playlist editor window opens: its saved screen position, or the
/// window system's choice when none was saved. Like [`launch_position`], the
/// saved point is clamped inside the monitor the window opens on at creation
/// time, so a point saved for a monitor that is no longer there reopens on
/// screen.
pub(in crate::ui) fn playlist_launch_position(saved: Option<(f32, f32)>) -> iced::window::Position {
    if let Some(point) = saved {
        PLAYLIST_LAUNCH_POSITION.store(point);
    }
    launch_position_with(saved, clamped_playlist_position)
}

/// The visualization window's saved launch point.
static VISUALIZATION_LAUNCH_POSITION: LaunchSlot = LaunchSlot::new();

fn clamped_visualization_position(window: iced::Size, monitor: iced::Size) -> iced::Point {
    VISUALIZATION_LAUNCH_POSITION.clamped(window, monitor)
}

/// Where the visualization window opens: its saved screen position, or the
/// window system's choice when none was saved. The saved point is clamped
/// inside the monitor the window opens on at creation time — see
/// [`clamp_into_monitor`] — so a point saved for a monitor that is no longer
/// there reopens on screen.
pub(in crate::ui) fn visualization_launch_position(
    saved: Option<(f32, f32)>,
) -> iced::window::Position {
    if let Some(point) = saved {
        VISUALIZATION_LAUNCH_POSITION.store(point);
    }
    launch_position_with(saved, clamped_visualization_position)
}

/// Where the window opens: the saved screen position, or the window
/// system's choice when none was saved. The saved position is not handed to
/// the window system verbatim — `Position::SpecificWith` clamps it inside
/// the monitor the window opens on at creation time (see
/// `clamp_into_monitor`), so a point saved for a monitor that is no longer
/// there reopens on screen instead of hiding the window. The monitor's own
/// origin is not queried: the clamp is anchored to whatever monitor the
/// window system picks for the launch.
pub(in crate::ui) fn launch_position(saved: Option<(f32, f32)>) -> iced::window::Position {
    if let Some(point) = saved {
        let _ = SAVED_LAUNCH_POSITION.set(point);
    }
    launch_position_with(saved, clamped_saved_position)
}
