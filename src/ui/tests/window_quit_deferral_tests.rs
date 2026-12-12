//! Quitting while a separate window's open or close is still pending.

use super::*;

// Quitting while a secondary window is still being created must wait for that
// open to resolve: exiting then makes iced's runner poll its completed
// instance inside the window-creation handler, panicking on the way out.
#[test]
fn close_waits_for_a_pending_playlist_window_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");
    assert_eq!(player.playlist_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::WindowOpened(id));
    assert_eq!(player.playlist_window_opening, None);
    assert!(!player.quit_pending, "the confirmed open releases the quit");
}

#[test]
fn close_waits_for_a_pending_visualization_window_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    let id = player
        .visualization_window
        .expect("opening must store the visualization window id at once");
    assert_eq!(player.visualization_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::VisualizationWindowOpened(id));
    assert_eq!(player.visualization_window_opening, None);
    assert!(!player.quit_pending, "the confirmed open releases the quit");
}

// A window closed before its open lands still resolves that open: the late
// confirmation must clear the pending marker, so a later quit does not wait
// forever for a window nobody wants.
#[test]
fn a_late_open_confirmation_clears_a_closed_windows_pending_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);
    assert_eq!(player.playlist_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::WindowOpened(id));
    assert_eq!(player.playlist_window_opening, None);
    assert_message_schedules_work(&mut player, Message::CloseWindow);
}

// The window system can confirm a window closed before its open task has
// resolved. That confirmation resolves the open, so a quit deferred on it must
// exit rather than wait forever for a window that is already gone.
#[test]
fn a_playlist_close_confirmation_releases_a_quit_waiting_on_its_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");
    assert_eq!(player.playlist_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.playlist_window_opening, None);
    assert_eq!(player.playlist_window, None);
    assert!(
        !player.quit_pending,
        "the close confirmation releases the deferred quit"
    );
}

#[test]
fn a_visualization_close_confirmation_releases_a_quit_waiting_on_its_open() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    let id = player
        .visualization_window
        .expect("opening must store the visualization window id at once");
    assert_eq!(player.visualization_window_opening, Some(id));

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending, "the quit must wait for the open");

    assert_message_schedules_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.visualization_window_opening, None);
    assert_eq!(player.visualization_window, None);
    assert!(
        !player.quit_pending,
        "the close confirmation releases the deferred quit"
    );
}

// A confirmation for some other window must not resolve a pending open: the
// deferred quit would then exit inside iced's window-creation handler, the
// collision the deferral exists to avoid.
#[test]
fn a_foreign_close_confirmation_keeps_a_deferred_quit_waiting() {
    let (mut player, _state) = test_player();
    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let id = player
        .playlist_window
        .expect("opening must store the playlist window id at once");

    assert_message_schedules_no_work(&mut player, Message::CloseWindow);
    assert!(player.quit_pending);

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowClosed(iced::window::Id::unique()),
    );
    assert_eq!(player.playlist_window_opening, Some(id));
    assert!(
        player.quit_pending,
        "a foreign close must not release the quit"
    );
}
