use super::*;

#[test]
fn window_id_resolved_applies_a_saved_always_on_top_level() {
    let (mut player, _state) = test_player();
    player.always_on_top = true;
    let id = iced::window::Id::unique();

    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));

    player.always_on_top = false;
    let id = iced::window::Id::unique();

    // The id arm now always queries the main window's position, so it schedules
    // work even without a saved level or a restored shade.
    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));
}

#[test]
fn window_moved_reaches_the_saved_snapshot() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].window_position(), Some((300.0, 200.0)));

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(store.snapshots().len(), 1);
}

// Each window's move lands in its own saved position: the playlist window's
// point never overwrites the main window's, and vice versa.
#[test]
fn window_moved_stores_the_playlist_and_main_positions_independently() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(player.playlist_window_position, None);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(10.0, 20.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(player.playlist_window_position, Some((10.0, 20.0)));

    let snapshots = store.snapshots();
    let last = snapshots.last().expect("both moves save a snapshot");
    assert_eq!(last.window_position(), Some((300.0, 200.0)));
    assert_eq!(last.playlist_window_position(), Some((10.0, 20.0)));
}

#[test]
fn saved_window_position_is_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut moved = Settings::default();
    moved.set_window_position(Some((10.0, -20.0)));

    player.adopt_saved_settings(moved);
    assert_eq!(player.window_position, Some((10.0, -20.0)));

    player.adopt_saved_settings(Settings::default());
    assert_eq!(player.window_position, None);
}

#[test]
fn saved_visualization_window_position_is_adopted_at_boot() {
    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_visualization_window_position(Some((-5.0, 12.0)));

    player.adopt_saved_settings(saved);
    assert_eq!(player.visualization_window_position, Some((-5.0, 12.0)));

    player.adopt_saved_settings(Settings::default());
    assert_eq!(player.visualization_window_position, None);
}

#[test]
fn saved_visualization_window_size_is_adopted_at_boot() {
    use crate::ui::handlers::window::{
        VISUALIZATION_WINDOW_MIN_SIZE, VISUALIZATION_WINDOW_SIZE, visualization_window_settings,
    };

    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_visualization_window_size(Some((700.0, 420.0)));

    player.adopt_saved_settings(saved);
    assert_eq!(
        player.visualization_window_size,
        iced::Size::new(700.0, 420.0)
    );
    assert_eq!(
        visualization_window_settings(
            iced::window::Position::Default,
            player.visualization_window_size
        )
        .size,
        iced::Size::new(700.0, 420.0),
        "the open uses the adopted size"
    );

    player.adopt_saved_settings(Settings::default());
    assert_eq!(
        player.visualization_window_size, VISUALIZATION_WINDOW_SIZE,
        "an absent saved size falls back to the default"
    );

    let mut undersized = Settings::default();
    undersized.set_visualization_window_size(Some((100.0, 50.0)));
    player.adopt_saved_settings(undersized);
    assert_eq!(
        visualization_window_settings(
            iced::window::Position::Default,
            player.visualization_window_size
        )
        .size,
        VISUALIZATION_WINDOW_MIN_SIZE,
        "a saved size below the minimum opens at 240×135"
    );
}

#[test]
fn window_moved_stores_the_visualization_position_independently() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    let _ = update(
        &mut player,
        Message::WindowMoveChecked(playlist, iced::Point::new(10.0, 20.0), Some(false)),
    );
    assert_eq!(player.visualization_window_position, None);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(40.0, 50.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(player.playlist_window_position, Some((10.0, 20.0)));
    assert_eq!(player.visualization_window_position, Some((40.0, 50.0)));

    let snapshots = store.snapshots();
    let last = snapshots.last().expect("the moves save a snapshot");
    assert_eq!(last.window_position(), Some((300.0, 200.0)));
    assert_eq!(last.playlist_window_position(), Some((10.0, 20.0)));
    assert_eq!(last.visualization_window_position(), Some((40.0, 50.0)));
}

// A window system can report a move when a window enters fullscreen (its
// fullscreen placement). That is not where the window sat windowed, so it must
// not overwrite the remembered spot: closing the fullscreen window later
// reopens it at the windowed position. A move reported after fullscreen ends
// is still the window's real windowed point and is saved.
#[test]
fn a_fullscreen_visualization_move_keeps_the_windowed_saved_position() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(40.0, 50.0), Some(false)),
    );
    assert_eq!(player.visualization_window_position, Some((40.0, 50.0)));
    let windowed_snapshots = store.snapshots().len();

    player.visualization_fullscreen = true;
    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(0.0, 0.0), Some(false)),
    );
    assert_eq!(
        player.visualization_window_position,
        Some((40.0, 50.0)),
        "the fullscreen placement must not replace the windowed spot"
    );
    assert_eq!(
        store.snapshots().len(),
        windowed_snapshots,
        "an ignored fullscreen move must not record a new settings snapshot"
    );

    player.visualization_fullscreen = false;
    let _ = update(
        &mut player,
        Message::WindowMoveChecked(visualization, iced::Point::new(12.0, 34.0), Some(false)),
    );
    assert_eq!(player.visualization_window_position, Some((12.0, 34.0)));
}

#[test]
fn main_window_position_resolved_adopts_only_the_current_epoch() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    player.window_position_epoch = 7;

    let _ = update(
        &mut player,
        Message::MainWindowPositionResolved {
            epoch: 7,
            point: Some(iced::Point::new(10.0, 20.0)),
        },
    );
    assert_eq!(player.window_position, Some((10.0, 20.0)));

    let _ = update(
        &mut player,
        Message::MainWindowPositionResolved {
            epoch: 7,
            point: None,
        },
    );
    assert_eq!(player.window_position, Some((10.0, 20.0)));

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(30.0, 40.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((30.0, 40.0)));
    assert_eq!(player.window_position_epoch, 8);

    let _ = update(
        &mut player,
        Message::MainWindowPositionResolved {
            epoch: 7,
            point: Some(iced::Point::new(90.0, 90.0)),
        },
    );
    assert_eq!(
        player.window_position,
        Some((30.0, 40.0)),
        "a boot reply from before the main-window move is dropped"
    );
}

#[test]
fn saved_playlist_window_state_is_adopted_at_boot() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, playlist_window_settings};

    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_playlist_window_visible(true);
    saved.set_playlist_window_shaded(true);
    saved.set_playlist_window_position(Some((10.0, -20.0)));
    saved.set_playlist_window_size(Some((700.0, 420.0)));

    player.adopt_saved_settings(saved);
    assert!(player.playlist_window_visible);
    assert!(player.playlist_window_shaded);
    assert_eq!(player.playlist_window_position, Some((10.0, -20.0)));
    assert_eq!(player.playlist_window_size, iced::Size::new(700.0, 420.0));
    assert_eq!(
        playlist_window_settings(
            iced::window::Position::Default,
            false,
            player.playlist_window_size
        )
        .size,
        iced::Size::new(700.0, 420.0),
        "an unshaded open uses the adopted size"
    );

    player.adopt_saved_settings(Settings::default());
    assert!(!player.playlist_window_visible);
    assert!(!player.playlist_window_shaded);
    assert_eq!(player.playlist_window_position, None);
    assert_eq!(
        player.playlist_window_size, PLAYLIST_WINDOW_SIZE,
        "an absent saved size falls back to the default"
    );
}

#[test]
fn visualization_launch_position_clamps_the_saved_point_or_uses_the_default() {
    use crate::ui::handlers::window::visualization_launch_position;

    let iced::window::Position::SpecificWith(clamp) =
        visualization_launch_position(Some((2000.0, 900.0)))
    else {
        panic!("a saved visualization point must use the clamping position");
    };
    assert_eq!(
        clamp(
            iced::Size::new(480.0, 270.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(800.0, 450.0)
    );
    assert!(matches!(
        visualization_launch_position(None),
        iced::window::Position::Default
    ));
}

#[test]
fn playlist_launch_position_clamps_the_saved_point_or_uses_the_default() {
    use crate::ui::handlers::window::playlist_launch_position;

    let iced::window::Position::SpecificWith(clamp) =
        playlist_launch_position(Some((2000.0, 60.0)))
    else {
        panic!("a saved playlist point must use the clamping position");
    };
    assert_eq!(
        clamp(
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(1080.0, 60.0)
    );
    assert!(matches!(
        playlist_launch_position(None),
        iced::window::Position::Default
    ));
}

#[test]
fn launch_position_clamps_the_saved_point_or_uses_the_default() {
    use crate::ui::handlers::window::launch_position;
    // Exercise the callback iced actually calls, not just the variant, so a
    // saved point that never reaches the clamp fails here.
    match launch_position(Some((5000.0, 5000.0))) {
        iced::window::Position::SpecificWith(clamped) => assert_eq!(
            clamped(
                iced::Size::new(200.0, 100.0),
                iced::Size::new(1280.0, 720.0)
            ),
            iced::Point::new(1080.0, 620.0),
            "the saved point must be clamped into the monitor the window opens on"
        ),
        other => panic!("a saved point must open through SpecificWith, got {other:?}"),
    }
    assert!(matches!(
        launch_position(None),
        iced::window::Position::Default
    ));
}

#[test]
fn clamp_into_monitor_passes_an_in_bounds_point_through() {
    use crate::ui::handlers::window::clamp_into_monitor;
    let point = iced::Point::new(40.0, 60.0);
    assert_eq!(
        clamp_into_monitor(
            point,
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        point
    );
}

#[test]
fn clamp_into_monitor_snaps_points_beyond_each_edge_independently() {
    use crate::ui::handlers::window::clamp_into_monitor;
    // x is past the right edge, y is fine: only x clamps.
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(2000.0, 60.0),
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(1080.0, 60.0)
    );
    // y is past the bottom edge, x is fine: only y clamps.
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(40.0, 2000.0),
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::new(40.0, 620.0)
    );
}

#[test]
fn clamp_into_monitor_snaps_a_negative_coordinate_to_zero() {
    use crate::ui::handlers::window::clamp_into_monitor;
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(-50.0, -1.0),
            iced::Size::new(200.0, 100.0),
            iced::Size::new(1280.0, 720.0)
        ),
        iced::Point::ORIGIN
    );
}

#[test]
fn clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero() {
    use crate::ui::handlers::window::clamp_into_monitor;
    assert_eq!(
        clamp_into_monitor(
            iced::Point::new(960.0, 540.0),
            iced::Size::new(1280.0, 720.0),
            iced::Size::new(800.0, 600.0)
        ),
        iced::Point::ORIGIN
    );
}

#[test]
fn window_id_resolved_stores_the_window_id() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    let id = iced::window::Id::unique();
    let _ = update(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));

    let _ = update(&mut player, Message::WindowIdResolved(None));
    assert_eq!(player.window_id, None);
}

#[test]
fn title_bar_window_actions_are_noops_without_a_window_id() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    for message in TITLE_BAR_WINDOW_ACTIONS {
        assert_message_schedules_no_work(&mut player, message);
    }
}

#[test]
fn title_bar_window_actions_schedule_work_with_a_window_id() {
    let (mut player, _state) = player_with_window_id();

    for message in TITLE_BAR_WINDOW_ACTIONS {
        assert_message_schedules_work(&mut player, message);
    }
}

// The close button exits the daemon rather than closing a window, so unlike
// the other title-bar actions it needs no resolved id: a daemon whose only
// window closed would keep running.
#[test]
fn close_button_exits_with_or_without_a_window_id() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);
    assert_message_schedules_work(&mut player, Message::CloseWindow);

    let (mut player, _state) = player_with_window_id();
    assert_message_schedules_work(&mut player, Message::CloseWindow);
}

// A window manager close request is forwarded (the main window's settings turn
// off iced's own close) and exits the daemon. Before the main id resolves there
// is nothing else to keep the process alive for, so that request exits too.
#[test]
fn a_close_request_exits_before_the_main_id_resolves() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_work(
        &mut player,
        Message::WindowCloseRequested(iced::window::Id::unique()),
    );
}

#[test]
fn a_close_request_for_the_main_window_exits() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");

    assert_message_schedules_work(&mut player, Message::WindowCloseRequested(main));
}

// Part 2 routes a playlist window's close request to that window; a foreign id
// still cannot end the process.
#[test]
fn a_close_request_for_another_window_is_a_noop() {
    let (mut player, _state) = player_with_window_id();

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowCloseRequested(iced::window::Id::unique()),
    );
}

#[test]
fn toggle_always_on_top_flips_the_flag_and_sets_the_window_level() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    assert!(!player.always_on_top);

    assert_eq!(
        window_levels(update(&mut player, Message::ToggleAlwaysOnTop)),
        vec![(main, iced::window::Level::AlwaysOnTop)]
    );
    assert!(player.always_on_top);

    assert_eq!(
        window_levels(update(&mut player, Message::ToggleAlwaysOnTop)),
        vec![(main, iced::window::Level::Normal)]
    );
    assert!(!player.always_on_top);
}

#[test]
fn one_toggle_sets_the_level_of_every_open_window() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    player.visualization_window = Some(visualization);

    let mut pinned = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    pinned.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::AlwaysOnTop),
        (playlist, iced::window::Level::AlwaysOnTop),
        (visualization, iced::window::Level::AlwaysOnTop),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(pinned, expected);
    assert!(player.always_on_top);

    let mut unpinned = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    unpinned.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::Normal),
        (playlist, iced::window::Level::Normal),
        (visualization, iced::window::Level::Normal),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(unpinned, expected);
    assert!(!player.always_on_top);
}

#[test]
fn one_toggle_skips_a_playlist_window_waiting_for_its_close_confirmation() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let closing = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(closing);
    player.playlist_window_visible = false;
    player.visualization_window = Some(visualization);

    let mut levels = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    levels.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::AlwaysOnTop),
        (visualization, iced::window::Level::AlwaysOnTop),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(levels, expected);
    assert!(player.always_on_top);
}

#[test]
fn window_opened_pins_a_playlist_window_only_while_always_on_top_holds() {
    let (mut player, _state) = player_with_window_id();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    assert_message_schedules_no_work(&mut player, Message::WindowOpened(playlist));

    player.always_on_top = true;
    assert_eq!(
        window_levels(update(&mut player, Message::WindowOpened(playlist))),
        vec![(playlist, iced::window::Level::AlwaysOnTop)]
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowOpened(iced::window::Id::unique()),
    );

    player.playlist_window_visible = false;
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(playlist));
}

#[test]
fn visualization_window_opened_pins_it_only_while_always_on_top_holds() {
    let (mut player, _state) = player_with_window_id();
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    assert_message_schedules_no_work(
        &mut player,
        Message::VisualizationWindowOpened(visualization),
    );

    player.always_on_top = true;
    assert_eq!(
        window_levels(update(
            &mut player,
            Message::VisualizationWindowOpened(visualization)
        )),
        vec![(visualization, iced::window::Level::AlwaysOnTop)]
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::VisualizationWindowOpened(iced::window::Id::unique()),
    );
}

#[test]
fn remote_always_on_top_command_flips_the_flag_and_sets_the_window_level() {
    let (mut player, _state) = player_with_window_id();
    assert!(!player.always_on_top);

    assert_message_schedules_work(&mut player, crate::ipc::Command::AlwaysOnTop.message());
    assert!(player.always_on_top);

    assert_message_schedules_work(&mut player, crate::ipc::Command::AlwaysOnTop.message());
    assert!(!player.always_on_top);
}

#[test]
fn toggle_always_on_top_without_a_window_id_still_flips_the_flag() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_no_work(&mut player, Message::ToggleAlwaysOnTop);
    assert!(player.always_on_top);
}

#[test]
fn toggle_about_shows_and_hides_the_panel_without_touching_playback() {
    let (mut player, state) = test_player();
    seed_browse_lists(&mut player);
    let before = playback_snapshot(&state);
    let browse_before = browse_snapshot(&player);
    assert!(!player.about_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleAbout);
    assert!(player.about_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleAbout);
    assert!(!player.about_visible);

    let after = playback_snapshot(&state);
    assert_eq!(
        after, before,
        "the About toggle must leave playback, volume, and equalizer state untouched"
    );
    assert_eq!(
        browse_snapshot(&player),
        browse_before,
        "the About toggle must leave the browse and search state untouched"
    );
    assert_eq!(player.current_view, CurrentView::Artists);
}

#[test]
fn toggle_options_while_shaded_restores_the_window_first() {
    let (mut player, _state) = player_with_window_id();
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleOptions);

    assert!(
        !player.shaded,
        "opening Options must restore the window first"
    );
    assert!(player.options_visible);
}

#[test]
fn toggle_about_while_shaded_restores_the_window_first() {
    let (mut player, _state) = player_with_window_id();
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleAbout);

    assert!(
        !player.shaded,
        "opening About must restore the window first"
    );
    assert!(player.about_visible);
}

/// Makes `song-1` the current track and records it in `known_tracks`.
pub(super) fn make_current_track_known(player: &mut WinampPlayer, state: &Arc<Mutex<AppState>>) {
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            album: "First Record".to_string(),
            ..known_track("Opening", "The Sample Band", "1. ")
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
}

#[test]
fn toggle_file_info_shows_and_hides_the_panel_without_touching_playback() {
    let (mut player, state) = test_player();
    seed_browse_lists(&mut player);
    make_current_track_known(&mut player, &state);
    let (playback_before, browse_before) = (playback_snapshot(&state), browse_snapshot(&player));
    assert!(!player.file_info_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(player.file_info_visible);

    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(!player.file_info_visible);

    assert_eq!(playback_snapshot(&state), playback_before);
    assert_eq!(browse_snapshot(&player), browse_before);
    assert_eq!(player.current_view, CurrentView::Artists);
}

#[test]
fn toggle_file_info_needs_a_known_current_track() {
    let (mut player, state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(!player.file_info_visible, "no current track");

    state.blocking_lock().current_track = Some("missing".to_string());
    assert_message_schedules_no_work(&mut player, Message::ToggleFileInfo);
    assert!(!player.file_info_visible, "current id not in known_tracks");
}

#[test]
fn options_file_info_row_opens_the_panel_or_just_closes() {
    let position = crate::ui::OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, crate::ui::OptionsRow::FileInfo))
        .expect("File info is listed in OptionsRow::ALL");
    for by_keyboard in [false, true] {
        for known in [true, false] {
            let (mut player, state) = test_player();
            if known {
                make_current_track_known(&mut player, &state);
            }
            player.options_visible = true;
            let _ = if by_keyboard {
                player.options_selected = position;
                update(&mut player, Message::OptionsActivate)
            } else {
                update(&mut player, crate::ui::OptionsRow::FileInfo.message())
            };
            let context = format!("keyboard: {by_keyboard}, known: {known}");
            assert!(!player.options_visible, "menu must close ({context})");
            assert_eq!(
                player.file_info_visible, known,
                "file info flag ({context})"
            );
        }
    }
}

#[test]
fn file_info_and_about_close_each_other() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);

    let _ = update(&mut player, Message::ToggleAbout);
    let _ = update(&mut player, Message::ToggleFileInfo);
    assert!(player.file_info_visible && !player.about_visible);

    let _ = update(&mut player, Message::ToggleAbout);
    assert!(player.about_visible && !player.file_info_visible);
}

#[test]
fn toggle_file_info_while_shaded_restores_the_window_first() {
    let (mut player, state) = player_with_window_id();
    make_current_track_known(&mut player, &state);
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleFileInfo);

    assert!(!player.shaded);
    assert!(player.file_info_visible);
}

#[test]
fn window_level_selects_always_on_top() {
    assert_eq!(
        handlers::window::window_level(true),
        iced::window::Level::AlwaysOnTop
    );
    assert_eq!(
        handlers::window::window_level(false),
        iced::window::Level::Normal
    );
}

#[test]
fn window_id_resolved_queries_the_main_window_position() {
    use futures::StreamExt;

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    let task = update(&mut player, Message::WindowIdResolved(Some(id)));

    futures::executor::block_on(async {
        let mut stream =
            iced_runtime::task::into_stream(task).expect("the id arm must query the position");
        let action = await_or_timeout("boot position query", TASK_TIMEOUT, stream.next())
            .await
            .expect("the id arm must schedule the position query");
        match action {
            iced_runtime::Action::Window(iced_runtime::window::Action::GetPosition(
                action_id,
                _,
            )) if action_id == id => {}
            other => panic!("the id arm scheduled an unexpected action: {other:?}"),
        }
    });
}

/// Collects every window-level action a task emits, waiting for the stream to
/// end under [`TASK_TIMEOUT`]. A batch of `set_level` effects completes at
/// once, so this drains rather than reading a fixed count.
fn window_levels(task: Task<Message>) -> Vec<(iced::window::Id, iced::window::Level)> {
    use futures::StreamExt;

    futures::executor::block_on(async {
        let mut stream =
            iced_runtime::task::into_stream(task).expect("the handler must schedule work");
        let mut levels = Vec::new();
        while let Some(action) =
            await_or_timeout("window levels", TASK_TIMEOUT, stream.next()).await
        {
            match action {
                iced_runtime::Action::Window(iced_runtime::window::Action::SetLevel(id, level)) => {
                    levels.push((id, level));
                }
                other => panic!("the handler scheduled an unexpected action: {other:?}"),
            }
        }
        levels
    })
}

#[test]
fn toggle_window_shade_without_a_window_id_still_flips_the_flag() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_no_work(&mut player, Message::ToggleWindowShade);
    assert!(player.shaded);
}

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

// A minimized window reports the position the window system parked it at (on
// Windows, far off-screen). That move is not a placement, so it must not
// become the next launch's position however the window was minimized.
#[test]
fn a_minimized_window_move_is_not_saved() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(-32000.0, -32000.0), Some(true)),
    );
    assert_eq!(player.window_position, None);
    assert_eq!(store.snapshots().len(), 0);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(store.snapshots().len(), 1);
    assert_eq!(store.snapshots()[0].window_position(), Some((300.0, 200.0)));
}

#[test]
fn a_resolved_window_id_checks_for_minimized_before_recording_a_move() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");

    assert_message_schedules_work(
        &mut player,
        Message::WindowMoved(main, iced::Point::new(300.0, 200.0)),
    );
    assert_eq!(player.window_position, None);
}
