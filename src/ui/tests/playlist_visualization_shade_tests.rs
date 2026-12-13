//! The playlist window's shade flag and what a resize report stores for the
//! unshaded playlist and windowed visualization windows, including the shade
//! strip's late and fractional-scale reports.

use super::*;

#[test]
fn playlist_window_target_size_keeps_the_width_and_shades_to_14px() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, playlist_window_target_size};

    assert_eq!(PLAYLIST_WINDOW_SIZE, iced::Size::new(550.0, 320.0));
    assert_eq!(
        playlist_window_target_size(false, PLAYLIST_WINDOW_SIZE),
        iced::Size::new(550.0, 320.0)
    );
    assert_eq!(
        playlist_window_target_size(true, PLAYLIST_WINDOW_SIZE),
        iced::Size::new(550.0, views::SHADED_HEIGHT)
    );
    let resized = iced::Size::new(700.0, 500.0);
    assert_eq!(playlist_window_target_size(false, resized), resized);
    assert_eq!(
        playlist_window_target_size(true, resized),
        iced::Size::new(700.0, views::SHADED_HEIGHT)
    );
    let undersized = iced::Size::new(400.0, 200.0);
    assert_eq!(
        playlist_window_target_size(false, undersized),
        PLAYLIST_WINDOW_SIZE,
        "an unshaded target must be clamped to the minimum size"
    );
    assert_eq!(
        playlist_window_target_size(true, undersized),
        iced::Size::new(550.0, views::SHADED_HEIGHT),
        "the strip must keep the minimum width"
    );
}

// A resize report changes the stored size only for the unshaded playlist
// window and the windowed visualization window. The main window and the shade
// strip have no user resizing of their own, and the strip's size is just the
// rolled-up form of the stored unshaded size. A fullscreen visualization
// resize is ignored so leaving fullscreen returns to the windowed size.
#[test]
fn window_resized_stores_the_unshaded_playlist_and_windowed_visualization_sizes() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, VISUALIZATION_WINDOW_SIZE};

    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a main window id");
    let playlist = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.visualization_window = Some(visualization);
    assert_eq!(player.playlist_window_size, PLAYLIST_WINDOW_SIZE);
    assert_eq!(
        player.visualization_window_size, VISUALIZATION_WINDOW_SIZE,
        "the visualization window starts at its default size"
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(main, iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(player.playlist_window_size, PLAYLIST_WINDOW_SIZE);
    assert_eq!(player.visualization_window_size, VISUALIZATION_WINDOW_SIZE);

    let visualization_resized = iced::Size::new(640.0, 400.0);
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(visualization, visualization_resized),
    );
    assert_eq!(player.visualization_window_size, visualization_resized);
    assert_eq!(
        player.playlist_window_size, PLAYLIST_WINDOW_SIZE,
        "a visualization resize must not replace the playlist size"
    );

    player.visualization_fullscreen = true;
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(visualization, iced::Size::new(1600.0, 900.0)),
    );
    assert_eq!(
        player.visualization_window_size, visualization_resized,
        "a fullscreen resize must not replace the windowed size"
    );

    let resized = iced::Size::new(700.0, 500.0);
    assert_message_schedules_no_work(&mut player, Message::WindowResized(playlist, resized));
    assert_eq!(player.playlist_window_size, resized);
    assert_eq!(
        player.visualization_window_size, visualization_resized,
        "a playlist resize must not replace the visualization size"
    );

    player.playlist_window_shaded = true;
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowResized(playlist, iced::Size::new(700.0, views::SHADED_HEIGHT)),
    );
    assert_eq!(
        player.playlist_window_size, resized,
        "the shade strip's resize must not replace the unshaded size"
    );
}

// A strip resize report can arrive after an unshade has already cleared the
// shaded flag. The strip is the only playlist size 14px tall, and the
// unshaded window's minimum is 320, so a report from it must never replace the
// unshaded size the next shade or reopen restores.
#[test]
fn a_late_strip_resize_after_unshade_keeps_the_unshaded_size() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    let resized = iced::Size::new(700.0, 500.0);
    player.playlist_window_size = resized;

    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    assert!(!player.playlist_window_shaded);

    let _ = update(
        &mut player,
        Message::WindowResized(playlist, iced::Size::new(700.0, views::SHADED_HEIGHT)),
    );
    assert_eq!(
        player.playlist_window_size, resized,
        "a shade-strip resize landing after an unshade must not replace the unshaded size"
    );
}

// Requesting a 14px strip at a fractional DPI scale converts it to physical
// pixels and back: iced asks for 17.5 physical pixels at 125%, the window
// system rounds that to 18, and the resize report comes back as 14.4 logical
// pixels. The report is still the strip, not a user resize, so it must not
// replace the unshaded size with a 14.4px height.
#[test]
fn a_strip_resize_rounded_up_by_fractional_scaling_keeps_the_unshaded_size() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    let resized = iced::Size::new(700.0, 500.0);
    player.playlist_window_size = resized;

    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    let _ = update(&mut player, Message::TogglePlaylistWindowShade);
    assert!(!player.playlist_window_shaded);

    let _ = update(
        &mut player,
        Message::WindowResized(playlist, iced::Size::new(700.0, 14.4)),
    );
    assert_eq!(
        player.playlist_window_size, resized,
        "a strip height rounded up by a fractional scale must not replace the unshaded size"
    );
}

#[test]
fn playlist_window_resize_dragged_schedules_work_only_for_an_open_unshaded_id() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::PlaylistWindowResizeDragged);

    player.playlist_window = Some(iced::window::Id::unique());
    assert_message_schedules_work(&mut player, Message::PlaylistWindowResizeDragged);

    player.playlist_window_shaded = true;
    assert_message_schedules_no_work(&mut player, Message::PlaylistWindowResizeDragged);
}

#[test]
fn visualization_window_resize_dragged_schedules_work_only_for_an_open_windowed_id() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowResizeDragged);

    player.visualization_window = Some(iced::window::Id::unique());
    assert_message_schedules_work(&mut player, Message::VisualizationWindowResizeDragged);

    player.visualization_fullscreen = true;
    assert_message_schedules_no_work(&mut player, Message::VisualizationWindowResizeDragged);
}

#[test]
fn toggle_playlist_window_shade_flips_the_flag_and_resizes_only_when_open() {
    let (mut player, _state) = test_player();
    assert!(!player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::TogglePlaylistWindowShade);
    assert!(player.playlist_window_shaded);

    player.playlist_window = Some(iced::window::Id::unique());
    player.playlist_window_visible = true;
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindowShade);
    assert!(!player.playlist_window_shaded);
}

#[test]
fn set_playlist_window_shade_is_idempotent() {
    let (mut player, _state) = test_player();
    player.playlist_window = Some(iced::window::Id::unique());
    player.playlist_window_visible = true;
    assert!(!player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(false));
    assert!(!player.playlist_window_shaded);

    assert_message_schedules_work(&mut player, Message::SetPlaylistWindowShade(true));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(true));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_work(&mut player, Message::SetPlaylistWindowShade(false));
    assert!(!player.playlist_window_shaded);
}

#[test]
fn set_playlist_window_shade_without_an_open_window_flips_only_the_flag() {
    let (mut player, _state) = test_player();
    assert!(player.playlist_window.is_none());

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(true));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_no_work(&mut player, Message::SetPlaylistWindowShade(false));
    assert!(!player.playlist_window_shaded);
}

#[test]
fn closing_and_reopening_the_playlist_window_keeps_the_shade() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    player.playlist_window_shaded = true;

    let _ = update(&mut player, Message::WindowClosed(playlist));
    assert!(player.playlist_window_shaded);

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(player.playlist_window_shaded);
    assert!(player.playlist_window_visible);
}
