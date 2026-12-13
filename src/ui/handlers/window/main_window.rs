//! The main window's own actions: the resolved window id, title-bar drag,
//! minimize, close, shade, always-on-top, and the transient About, Options,
//! and File info panels, plus the equalizer and library panel visibility
//! toggles.

use iced::Task;

use crate::ui::transport::{Direction, Edge};
use crate::ui::views;
use crate::ui::{Message, OptionsChoice, OptionsRow, WinampPlayer};

use super::super::restore_window_before;
use super::{toggle_always_on_top, window_level};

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
/// together as one batch. The same batch queries the window's current position,
/// so a launch with no saved `window_position=` still knows where the main
/// window is when the user first drags a secondary window against it. The
/// query carries the position epoch current when it was issued: a main-window
/// move bumps that epoch, so a reply that lands after the user already moved
/// the window is dropped instead of replacing the newer point.
pub(in crate::ui) fn window_id_resolved(
    player: &mut WinampPlayer,
    id: Option<iced::window::Id>,
) -> Task<Message> {
    player.window_id = id;
    let Some(id) = id else {
        return Task::none();
    };
    player.window_position_epoch = player.window_position_epoch.wrapping_add(1);
    let epoch = player.window_position_epoch;
    let position = iced::window::position(id)
        .map(move |point| Message::MainWindowPositionResolved { epoch, point });
    let level = player
        .always_on_top
        .then(|| iced::window::set_level(id, window_level(true)));
    let measurement = (player.shaded && player.unshaded_size.is_none())
        .then(|| iced::window::size(id).map(Message::WindowShadeMeasured));
    let mut tasks = Vec::new();
    if let Some(level) = level {
        tasks.push(level);
    }
    if let Some(measurement) = measurement {
        tasks.push(measurement);
    }
    tasks.push(position);
    Task::batch(tasks)
}

/// The boot position query answered: adopt the main window's point while the
/// epoch still names the query's state. `None` leaves the remembered point
/// alone, and a reply from before a later main-window move is dropped.
pub(in crate::ui) fn main_window_position_resolved(
    player: &mut WinampPlayer,
    epoch: u64,
    point: Option<iced::Point>,
) -> Task<Message> {
    if epoch == player.window_position_epoch
        && let Some(point) = point
    {
        player.window_position = Some((point.x, point.y));
    }
    Task::none()
}

/// The title bar's drag region: drag the window with the pointer.
pub(in crate::ui) fn window_dragged(player: &mut WinampPlayer) -> Task<Message> {
    with_window_id(player, iced::window::drag)
}

/// The title bar's minimize button.
pub(in crate::ui) fn minimize_window(player: &mut WinampPlayer) -> Task<Message> {
    with_window_id(player, |id| iced::window::minimize(id, true))
}

/// The title bar's close button or the remote-control `quit` command: exit
/// the daemon. A daemon with no windows left would otherwise keep running, so
/// the main window's close ends the process. Quitting while a secondary
/// window's open is still in flight is deferred until that open resolves:
/// exiting then makes iced's runner poll its completed instance inside the
/// window-creation handler, which panics on the way out. With every open
/// settled it exits at once, as before.
pub(in crate::ui) fn close_window(player: &mut WinampPlayer) -> Task<Message> {
    if player.playlist_window_opening.is_some() || player.visualization_window_opening.is_some() {
        player.quit_pending = true;
        Task::none()
    } else {
        iced::exit()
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
/// while the window is shaded first restores the window through
/// [`restore_window_before`], so the panel draws unshaded; closing it never
/// touches the window. The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_about(player: &mut WinampPlayer) -> Task<Message> {
    if player.about_visible {
        player.about_visible = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.about_visible = true;
    restore_window_before(player, Task::none())
}

/// The LCD strip's `O` or the transport row's options (`≡`) button: flip the
/// transient options menu. Opening it while the window is shaded first restores
/// the window through [`restore_window_before`], so the menu draws unshaded;
/// opening it also closes every other transient panel. Closing
/// it never touches the window, and the flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_options(player: &mut WinampPlayer) -> Task<Message> {
    if player.options_visible {
        player.options_visible = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.options_visible = true;
    player.options_selected = 0;
    restore_window_before(player, Task::none())
}

/// The player row's EQ button, the E key, Alt+G, the OPTIONS row, and the
/// remote `--equalizer` command: shows or hides the normal-mode equalizer
/// section. This is a layout-only toggle, distinct from
/// [`super::super::mixer::toggle_equalizer`], which flips the audio equalizer's on/off state; it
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

/// The OPTIONS menu's `Library: Shown/Hidden` row and the remote `--library`
/// command: shows or hides the normal-mode library section. This is a
/// layout-only toggle that changes no playback, equalizer, browse, search, or
/// selection state and schedules no work. Shade mode draws no library
/// section, so there the toggle leaves the flag alone, like
/// `toggle_equalizer_panel`.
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
        OptionsChoice::TimeDisplay => super::super::playback::toggle_time_display(player),
        // The OPTIONS menu row is `Message::ToggleAutoscroll`'s only
        // publisher, so the choice re-dispatches through the shared toggle
        // message (like a browse reply does in `browse::fetch`) rather than
        // reaching past `update`'s dispatch to the handler.
        OptionsChoice::Autoscroll => crate::ui::update(player, Message::ToggleAutoscroll),
        OptionsChoice::Visualizer => super::super::playback::toggle_visualizer(player),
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
            // The OPTIONS menu row publishes the shared toggle the remote
            // `--library` command also sends, so the choice re-dispatches
            // through the shared message rather than reaching past `update`'s
            // dispatch to the handler.
            crate::ui::update(player, Message::ToggleLibraryPanel)
        }
        OptionsChoice::FadeOutAndStop => super::super::playback::fade::fade_out_and_stop(player),
        OptionsChoice::StopAfterCurrent => {
            super::super::playback::toggle_stop_after_current(player)
        }
        OptionsChoice::Repeat => super::super::playback::toggle_repeat(player),
        OptionsChoice::Shuffle => super::super::playback::toggle_shuffle(player),
        OptionsChoice::ManualAdvance => super::super::playback::toggle_manual_advance(player),
        OptionsChoice::JumpTracksBack => {
            super::super::playback::stepping::jump_ten_tracks(player, Direction::Backward)
        }
        OptionsChoice::JumpTracksForward => {
            super::super::playback::stepping::jump_ten_tracks(player, Direction::Forward)
        }
        OptionsChoice::SeekBackward => super::super::mixer::seek_backward(player),
        OptionsChoice::SeekForward => super::super::mixer::seek_forward(player),
        OptionsChoice::StartOfList => {
            super::super::playback::stepping::jump_to_edge_track(player, Edge::First)
        }
        OptionsChoice::EndOfList => {
            super::super::playback::stepping::jump_to_edge_track(player, Edge::Last)
        }
        OptionsChoice::JumpTime => super::super::jump::toggle_jump_time(player),
        OptionsChoice::JumpFile => super::super::jump::toggle_jump_file(player),
        OptionsChoice::FileInfo => toggle_file_info(player),
        OptionsChoice::AddToList => super::super::save_list::open_current_track_add_to_list(player),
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
/// [`toggle_about`] does. Opening also starts the resolved track's cover-art
/// fetch through [`super::super::file_info::request_artwork`], unless its URL
/// is already cached, in flight, or remembered as dead, or it supplies none.
/// The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_file_info(player: &mut WinampPlayer) -> Task<Message> {
    if player.file_info_visible {
        player.file_info_visible = false;
        // A close from the shortcut while the Edit note box is over the panel
        // hides both (the overlay branch draws the box only over an open File
        // info); clear the box's flag and text so a reopen starts clean.
        player.note_edit_open = false;
        player.note_edit_text.clear();
        player.note_edit_note = None;
        player.note_edit_track_id = None;
        return Task::none();
    }
    if player.file_info_track().is_none() {
        return Task::none();
    }
    player.close_transient_panels();
    player.file_info_visible = true;
    let artwork = super::super::file_info::request_artwork(player);
    restore_window_before(player, artwork.unwrap_or_else(Task::none))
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
