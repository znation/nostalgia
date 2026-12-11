//! The window message handlers: the app window's resolved id and the custom
//! title bar's actions — drag, minimize, close, shade, always-on-top, and the
//! About and Options panels — plus the equalizer and library panels' visibility
//! and the separate playlist editor and visualization windows' open, close,
//! title, and position routing.
//!
//! Native window actions use the resolved window id and are no-ops until it
//! exists; `with_window_id` holds that guard. Panel visibility toggles update
//! player layout flags without scheduling native window work.

use iced::Task;

use crate::ui::views;
use crate::ui::{Message, OptionsChoice, OptionsRow, WinampPlayer};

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
    } else if player.playlist_window == Some(id) {
        player.playlist_window_position = Some((point.x, point.y));
    } else if player.visualization_window == Some(id) && !player.visualization_fullscreen {
        player.visualization_window_position = Some((point.x, point.y));
    }
    Task::none()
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
    if player.visualization_window == Some(id) {
        player.visualization_window = Some(id);
        if player.always_on_top {
            return iced::window::set_level(id, window_level(true));
        }
    }
    Task::none()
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
    if player.playlist_window_visible && player.playlist_window == Some(id) {
        player.playlist_window = Some(id);
        if player.always_on_top {
            return iced::window::set_level(id, window_level(true));
        }
    }
    Task::none()
}

/// The window system closed a window. Closing the playlist editor clears its
/// id and the PL button's pressed state; closing the visualization window
/// clears its id. The main window's close request exits the daemon before this
/// arrives, so any other id is ignored.
pub(in crate::ui) fn window_closed(
    player: &mut WinampPlayer,
    id: iced::window::Id,
) -> Task<Message> {
    if player.playlist_window == Some(id) {
        player.playlist_window = None;
        player.playlist_window_visible = false;
    } else if player.visualization_window == Some(id) {
        player.visualization_window = None;
        player.visualization_fullscreen = false;
    }
    Task::none()
}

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

/// The app window's id, resolved once at boot by the main window's
/// `iced::window::open` task: store it, so the title bar's window actions can
/// act on the window. Until it lands (or if the open fails) those actions are
/// no-ops (see
/// `with_window_id`). A saved always-on-top choice waits for the same id, so
/// its level is applied once the window exists instead of before boot. A
/// restored shade mode also waits for the id: because no pre-shade size was
/// captured at boot, this schedules the launch size query that
/// [`window_shade_measured`] turns into the size the first unshade restores.
/// When both the saved level and the shade measurement apply, their tasks run
/// together as one batch.
pub(in crate::ui) fn window_id_resolved(
    player: &mut WinampPlayer,
    id: Option<iced::window::Id>,
) -> Task<Message> {
    player.window_id = id;
    let Some(id) = id else {
        return Task::none();
    };
    let level = player
        .always_on_top
        .then(|| iced::window::set_level(id, window_level(true)));
    let measurement = (player.shaded && player.unshaded_size.is_none())
        .then(|| iced::window::size(id).map(Message::WindowShadeMeasured));
    match (level, measurement) {
        (Some(level), Some(measurement)) => Task::batch([level, measurement]),
        (Some(task), None) | (None, Some(task)) => task,
        (None, None) => Task::none(),
    }
}

/// The title bar's drag region: drag the window with the pointer.
pub(in crate::ui) fn window_dragged(player: &mut WinampPlayer) -> Task<Message> {
    with_window_id(player, iced::window::drag)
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

/// The title bar's minimize button.
pub(in crate::ui) fn minimize_window(player: &mut WinampPlayer) -> Task<Message> {
    with_window_id(player, |id| iced::window::minimize(id, true))
}

/// The title bar's close button: exit the daemon. The close button ends the
/// process rather than closing a window, because a daemon with no windows
/// left would otherwise keep running; this part has only the main window.
pub(in crate::ui) fn close_window(_player: &mut WinampPlayer) -> Task<Message> {
    iced::exit()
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
        _ => iced::exit(),
    }
}

/// The title bar's shade toggle: double-clicking the drag region rolls the
/// window up into shade mode, or restores it. Shading measures the window
/// only until the pre-shade size is known; after that it rolls straight up to
/// the base skin's single 14px shade bar. Unshading resizes back to
/// the captured size. `with_window_id`
/// keeps both no-ops before the window id resolves, exactly like the other
/// title-bar actions; the flag still flips so the view switches to the
/// shaded tree even where the resize is ignored.
pub(in crate::ui) fn toggle_window_shade(player: &mut WinampPlayer) -> Task<Message> {
    if player.shaded {
        player.shaded = false;
        match player.unshaded_size {
            Some(size) => with_window_id(player, |id| iced::window::resize(id, size)),
            None => Task::none(),
        }
    } else {
        player.shaded = true;
        match player.unshaded_size {
            // The size to restore is already known, so roll straight up;
            // re-measuring could read the strip a prior shade left.
            Some(size) => resize_to_shade(player, size.width),
            // First shade: measure so the size can be restored.
            None => with_window_id(player, |id| {
                iced::window::size(id).map(Message::WindowShadeMeasured)
            }),
        }
    }
}

/// A remote-control shade request: roll the window up when `shaded` is true,
/// restore it when false, and do nothing when it is already in that mode. The
/// `shade`/`unshade` commands are idempotent, unlike the local toggle, so a
/// second `shade` must not unshade the window.
pub(in crate::ui) fn set_window_shade(player: &mut WinampPlayer, shaded: bool) -> Task<Message> {
    if player.shaded == shaded {
        Task::none()
    } else {
        toggle_window_shade(player)
    }
}

/// The window's inner size, captured just before the first shade: store it
/// and roll the window up to the strip. A measurement only belongs to a shade
/// still waiting for its first capture: one that lands after an unshade would
/// clamp the restored window and record the strip as the size to restore.
pub(in crate::ui) fn window_shade_measured(
    player: &mut WinampPlayer,
    size: iced::Size,
) -> Task<Message> {
    if !player.shaded || player.unshaded_size.is_some() {
        return Task::none();
    }
    player.unshaded_size = Some(size);
    resize_to_shade(player, size.width)
}

/// The title bar's `M` button: flip the transient About panel. Opening it
/// while the window is shaded first calls [`toggle_window_shade`] and returns
/// that task, so the window restores before the panel draws; closing it never
/// touches the window. The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_about(player: &mut WinampPlayer) -> Task<Message> {
    if player.about_visible {
        player.about_visible = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.about_visible = true;
    if player.shaded {
        toggle_window_shade(player)
    } else {
        Task::none()
    }
}

/// The LCD strip's `O` or the transport row's options (`≡`) button: flip the
/// transient options menu. Opening it while the window is shaded first calls
/// [`toggle_window_shade`] and returns that task, so the window restores before
/// the menu draws; opening it also closes every other transient panel. Closing
/// it never touches the window, and the flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_options(player: &mut WinampPlayer) -> Task<Message> {
    if player.options_visible {
        player.options_visible = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.options_visible = true;
    player.options_selected = 0;
    if player.shaded {
        toggle_window_shade(player)
    } else {
        Task::none()
    }
}

/// The player row's EQ button and the E key: shows or hides the normal-mode
/// equalizer section. This is a layout-only toggle, distinct from
/// [`super::mixer::toggle_equalizer`], which flips the audio equalizer's on/off state; it
/// changes no shared EQ value and schedules no work. Shade mode builds no
/// equalizer panel, so there the toggle leaves the flag alone instead of
/// flipping a hidden setting.
pub(in crate::ui) fn toggle_equalizer_panel(player: &mut WinampPlayer) -> Task<Message> {
    if player.shaded {
        return Task::none();
    }
    player.eq_panel_visible = !player.eq_panel_visible;
    Task::none()
}

/// The player row's PL button: shows or hides the normal-mode library section.
/// This is a layout-only toggle that changes no playback, equalizer, browse,
/// search, or selection state and schedules no work. Shade mode draws no PL
/// button, so the Alt+E key does nothing there, like `toggle_equalizer_panel`.
pub(in crate::ui) fn toggle_library_panel(player: &mut WinampPlayer) -> Task<Message> {
    if player.shaded {
        return Task::none();
    }
    player.library_panel_visible = !player.library_panel_visible;
    Task::none()
}

/// Move the menu highlight up, clamping at the first row; closed menus ignore it.
pub(in crate::ui) fn options_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    if player.options_visible {
        player.options_selected = player.options_selected.saturating_sub(1);
    }
    Task::none()
}

/// Move the menu highlight down, clamping at the last row; closed menus ignore it.
pub(in crate::ui) fn options_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    if player.options_visible {
        player.options_selected = player
            .options_selected
            .saturating_add(1)
            .min(OptionsRow::ALL.len() - 1);
    }
    Task::none()
}

/// Invoke the highlighted row through its mouse handler while the menu is open.
pub(in crate::ui) fn options_activate(player: &mut WinampPlayer) -> Task<Message> {
    if !player.options_visible {
        return Task::none();
    }
    match OptionsRow::ALL
        .get(player.options_selected)
        .map(|row| row.message())
    {
        Some(Message::OptionsChoice(choice)) => options_choice(player, choice),
        // The remaining rows publish shared toggles rather than an
        // `OptionsChoice`. Re-dispatch them through `update`, so a row's
        // keyboard route is exactly its mouse route — including the Play URL
        // row's `Message::TogglePlayUrl`.
        Some(message) => crate::ui::update(player, message),
        None => Task::none(),
    }
}

/// Close the menu and apply the row's existing toggle.
pub(in crate::ui) fn options_choice(
    player: &mut WinampPlayer,
    choice: OptionsChoice,
) -> Task<Message> {
    player.options_visible = false;
    match choice {
        OptionsChoice::AlwaysOnTop => toggle_always_on_top(player),
        // The OPTIONS menu row is `Message::ToggleAutoscroll`'s only
        // publisher, so the choice re-dispatches through the shared toggle
        // message (like a browse reply does in `browse::fetch`) rather than
        // reaching past `update`'s dispatch to the handler.
        OptionsChoice::TimeDisplay => super::playback::toggle_time_display(player),
        OptionsChoice::Autoscroll => crate::ui::update(player, Message::ToggleAutoscroll),
        OptionsChoice::Visualizer => super::playback::toggle_visualizer(player),
        OptionsChoice::VisualizationWindow => {
            // The OPTIONS menu row is this toggle's only publisher, so the
            // choice re-dispatches through the shared message (like the
            // library row) rather than reaching past `update`'s dispatch.
            crate::ui::update(player, Message::ToggleVisualizationWindow)
        }
        OptionsChoice::PlaylistWindow => {
            // The OPTIONS menu row is another publisher of the shared toggle
            // the PL button and Alt+E use, so the choice re-dispatches through
            // the shared message rather than reaching past `update`'s dispatch.
            crate::ui::update(player, Message::TogglePlaylistWindow)
        }
        OptionsChoice::EqualizerPanel => toggle_equalizer_panel(player),
        OptionsChoice::LibraryPanel => {
            // The OPTIONS menu row is `Message::ToggleLibraryPanel`'s only
            // publisher, so the choice re-dispatches through the shared toggle
            // message rather than reaching past `update`'s dispatch to the
            // handler.
            crate::ui::update(player, Message::ToggleLibraryPanel)
        }
        OptionsChoice::FadeOutAndStop => super::playback::fade::fade_out_and_stop(player),
        OptionsChoice::StopAfterCurrent => super::playback::toggle_stop_after_current(player),
        OptionsChoice::Repeat => super::playback::toggle_repeat(player),
        OptionsChoice::Shuffle => super::playback::toggle_shuffle(player),
        OptionsChoice::ManualAdvance => super::playback::toggle_manual_advance(player),
        OptionsChoice::JumpTracksBack => super::playback::stepping::jump_ten_tracks(player, false),
        OptionsChoice::JumpTracksForward => {
            super::playback::stepping::jump_ten_tracks(player, true)
        }
        OptionsChoice::SeekBackward => super::mixer::seek_backward(player),
        OptionsChoice::SeekForward => super::mixer::seek_forward(player),
        OptionsChoice::StartOfList => super::playback::stepping::jump_to_edge_track(player, false),
        OptionsChoice::EndOfList => super::playback::stepping::jump_to_edge_track(player, true),
        OptionsChoice::JumpTime => super::jump::toggle_jump_time(player),
        OptionsChoice::JumpFile => super::jump::toggle_jump_file(player),
        OptionsChoice::FileInfo => toggle_file_info(player),
    }
}

/// A plain or Shift-held Escape press: close every transient panel, leaving
/// only the visibility flags changed. `ui::subscriptions` delivers this message
/// only while [`WinampPlayer::transient_panel_open`] holds, but with no panel
/// open it is still a no-op. It is not a toggle, so it never opens a panel.
pub(in crate::ui) fn escape_pressed(player: &mut WinampPlayer) -> Task<Message> {
    player.close_transient_panels();
    Task::none()
}

/// Alt+3 or the LCD strip's `I`: flip the transient File info panel. Opening
/// needs either a current track resolved in `known_tracks` or a selected song row
/// in the showing song list (as `WinampPlayer::file_info_track` resolves them);
/// with neither the flag stays as it was. Opening closes every other transient
/// panel, and opening while shaded first restores the window exactly as
/// [`toggle_about`] does. The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_file_info(player: &mut WinampPlayer) -> Task<Message> {
    if player.file_info_visible {
        player.file_info_visible = false;
        // A close from the shortcut while the Edit note box is over the panel
        // hides both (the overlay branch draws the box only over an open File
        // info); clear the box's flag and text so a reopen starts clean.
        player.note_edit_open = false;
        player.note_edit_text.clear();
        return Task::none();
    }
    if player.file_info_track().is_none() {
        return Task::none();
    }
    player.close_transient_panels();
    player.file_info_visible = true;
    let artwork = super::file_info::request_artwork(player);
    if player.shaded {
        Task::batch([toggle_window_shade(player), artwork])
    } else {
        artwork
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

/// Runs `action` with the resolved window id, or returns no task when it has
/// not resolved yet. The title bar's window actions — drag, minimize, the
/// shade size query and resize, and the always-on-top level — all guard on
/// [`WinampPlayer::window_id`] the same way: a `None` (before boot's
/// `iced::window::open` task resolves, or if it fails) makes the action a
/// no-op. The guard lives here once, so each handler names only the
/// `iced::window` call it schedules. Close is not guarded: it exits the
/// process rather than acting on the window (see `close_window`).
fn with_window_id(
    player: &WinampPlayer,
    action: impl FnOnce(iced::window::Id) -> Task<Message>,
) -> Task<Message> {
    match player.window_id {
        Some(id) => action(id),
        None => Task::none(),
    }
}

/// Rolls the window up to the single shade bar at `width`, keeping the
/// window's current width so the
/// rolled-up window matches the one it replaces. Both shade paths — rolling
/// straight up with a known size, and the first shade once its measurement
/// lands — resize this way, so the expression lives here once. A no-op before
/// the window id resolves, via [`with_window_id`], like the other title-bar
/// actions.
fn resize_to_shade(player: &WinampPlayer, width: f32) -> Task<Message> {
    with_window_id(player, |id| {
        iced::window::resize(id, shade_target_size(width))
    })
}

/// The size of the rolled-up window at `width`: keep the width and shrink the
/// height to [`views::SHADED_HEIGHT`], the base skin's single 14px shade bar.
/// Pure, so the resize target can be pinned by a test rather than only
/// observing that [`resize_to_shade`] schedules some work.
pub(in crate::ui) fn shade_target_size(width: f32) -> iced::Size {
    iced::Size::new(width, views::SHADED_HEIGHT)
}
