//! The main window's transient panels and OPTIONS menu: the About, Options,
//! and File info panels, the menu's navigation and choice dispatch, the Sort
//! panel's and the BROWSE context menu's row navigation, the shared
//! Escape close, and the equalizer and library section flags.

use iced::Task;

use crate::ui::message::BrowseContextRow;
use crate::ui::transport::{Direction, Edge};
use crate::ui::{Message, OptionsChoice, OptionsRow, WinampPlayer};

use super::super::restore_window_before;
use super::toggle_always_on_top;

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

/// Move the Sort panel highlight up, clamping at the first row; a closed
/// panel ignores it, like [`options_selection_up`].
pub(in crate::ui) fn sort_menu_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    if player.sort_menu_open {
        player.sort_menu_selected = player.sort_menu_selected.saturating_sub(1);
    }
    Task::none()
}

/// Move the Sort panel highlight down, clamping at the last row — the panel's
/// `Close` row, whose index is the field rows' count; a closed panel ignores
/// it.
pub(in crate::ui) fn sort_menu_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    if player.sort_menu_open {
        let last = crate::ui::views::sort_rows_for(&player.current_view).len();
        player.sort_menu_selected = player.sort_menu_selected.saturating_add(1).min(last);
    }
    Task::none()
}

/// Invoke the highlighted Sort panel row through its mouse message while the
/// panel is open: a field row re-dispatches [`Message::SortFieldSelected`]
/// and the `Close` row [`Message::ToggleSortMenu`], so the keyboard route is
/// exactly the click route. An index past the drawn rows — a stale one a
/// differently shaped menu left behind — runs nothing and leaves the panel
/// open.
pub(in crate::ui) fn sort_menu_selection_activate(player: &mut WinampPlayer) -> Task<Message> {
    if !player.sort_menu_open {
        return Task::none();
    }
    let rows = crate::ui::views::sort_rows_for(&player.current_view);
    if player.sort_menu_selected == rows.len() {
        crate::ui::update(player, Message::ToggleSortMenu)
    } else if let Some(row) = rows.get(player.sort_menu_selected) {
        crate::ui::update(player, Message::SortFieldSelected(row.field, row.order))
    } else {
        Task::none()
    }
}

/// The BROWSE context menu's drawn rows for the player's current state: the
/// same `context_rows_for` list the overlay draws, with the same arguments
/// `context_menu_args` computes for the overlay, so the keyboard route runs
/// the row the user sees highlighted.
fn browse_context_rows(player: &WinampPlayer) -> Vec<BrowseContextRow> {
    let (saved_list, saved_lists_exist, queued_here, row_move) =
        crate::ui::handlers::browse::context::context_menu_args(player);
    crate::ui::handlers::browse::context::context_rows_for(
        &player.current_view,
        saved_list,
        saved_lists_exist,
        queued_here,
        row_move,
    )
}

/// Move the BROWSE context menu highlight up, clamping at the first row; a
/// closed menu ignores it, like [`options_selection_up`].
pub(in crate::ui) fn browse_context_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    if player.browse_context_open {
        player.browse_context_selected = player.browse_context_selected.saturating_sub(1);
    }
    Task::none()
}

/// Move the BROWSE context menu highlight down, clamping at the last row —
/// the menu's `Close` row, whose index is the action rows' count; a closed
/// menu ignores it.
pub(in crate::ui) fn browse_context_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    if player.browse_context_open {
        let last = browse_context_rows(player).len();
        player.browse_context_selected = player.browse_context_selected.saturating_add(1).min(last);
    }
    Task::none()
}

/// Invoke the highlighted BROWSE context menu row through its mouse message
/// while the menu is open: an action row re-dispatches
/// [`Message::BrowseContextAction`] and the `Close` row
/// [`Message::CloseBrowseContext`], so the keyboard route is exactly the click
/// route. An index past the drawn rows — a stale one a differently shaped
/// menu left behind — runs nothing and leaves the menu open.
pub(in crate::ui) fn browse_context_selection_activate(player: &mut WinampPlayer) -> Task<Message> {
    if !player.browse_context_open {
        return Task::none();
    }
    let rows = browse_context_rows(player);
    if player.browse_context_selected == rows.len() {
        crate::ui::update(player, Message::CloseBrowseContext)
    } else if let Some(row) = rows.get(player.browse_context_selected) {
        crate::ui::update(player, Message::BrowseContextAction(row.action))
    } else {
        Task::none()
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
        close_file_info(player);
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

/// Closes the File info panel exactly as Alt+3's close does: flips
/// `file_info_visible` off and clears the Edit note box's flag, text, refusal
/// note, and recorded track id. A close from the shortcut while the Edit note
/// box is over the panel hides both (the overlay branch draws the box only
/// over an open File info), and clearing the box's state keeps a reopen from
/// inheriting a stale box. `toggle_file_info`'s close branch and the File info
/// panel's navigation handlers
/// (`super::super::file_info::file_info_artist` / `file_info_album`) call it,
/// so navigation closes the panel exactly as Alt+3's close does.
pub(in crate::ui) fn close_file_info(player: &mut WinampPlayer) {
    player.file_info_visible = false;
    player.note_edit_open = false;
    player.note_edit_text.clear();
    player.note_edit_note = None;
    player.note_edit_track_id = None;
}
