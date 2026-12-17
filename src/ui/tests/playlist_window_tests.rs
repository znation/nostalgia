//! The separate playlist window: its view from the shared browse state, its
//! open/close lifecycle and remote toggle, the stale and foreign id guards, the
//! close button's immediate save, its per-id title, and its view routing.

use super::*;

/// Lays out the per-window tree for `window` and returns the text it draws.
fn captured_view_for_texts(player: &WinampPlayer, window: iced::window::Id) -> Vec<String> {
    let renderer = crate::ui::layout_capture::headless_renderer();
    let mut element = crate::ui::screen::view_for(player, window);
    crate::ui::layout_capture::capture_text(&mut element, &renderer)
        .fragments()
        .iter()
        .map(|(text, _)| text.clone())
        .collect()
}

// Part 2 routed the playlist id to a placeholder. Part 3 fills that window
// with the same browse surface the docked library draws, from the same state.
#[test]
fn playlist_window_view_draws_the_shared_browse_list_and_footer() {
    let (mut player, _state) = test_player();
    seed_browse_lists(&mut player);
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    let texts = captured_view_for_texts(&player, playlist);
    for expected in [
        "NOSTALGIA PLAYLIST",
        "NOSTALGIA LIBRARY",
        "The Sample Band",
        "--:--",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "the playlist window must draw {expected:?} from the shared browse state: {texts:?}"
        );
    }
}

#[test]
fn main_window_view_keeps_the_main_title_bar() {
    let (mut player, _state) = test_player();
    seed_browse_lists(&mut player);
    let main = iced::window::Id::unique();
    player.window_id = Some(main);
    player.playlist_window = Some(iced::window::Id::unique());

    let texts = captured_view_for_texts(&player, main);
    assert!(
        texts.iter().any(|text| text == "NOSTALGIA"),
        "the main window must keep its own title bar: {texts:?}"
    );
    assert!(
        !texts.iter().any(|text| text == "NOSTALGIA PLAYLIST"),
        "the main window must not draw the playlist window's title bar: {texts:?}"
    );
}

#[test]
fn playlist_window_drag_schedules_work_only_with_an_open_playlist_id() {
    let (mut player, _state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::PlaylistWindowDragged);

    player.playlist_window = Some(iced::window::Id::unique());
    player.playlist_window_visible = true;
    assert_message_schedules_work(&mut player, Message::PlaylistWindowDragged);
}

#[test]
fn close_playlist_window_schedules_work_only_with_an_open_playlist_id() {
    let (mut player, _state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::ClosePlaylistWindow);

    player.playlist_window = Some(iced::window::Id::unique());
    player.playlist_window_visible = true;
    assert_message_schedules_work(&mut player, Message::ClosePlaylistWindow);
}

// Shade mode replaces the browse surface with the 14px strip alone, and the
// strip carries the shared current track's title and length.
#[test]
fn shaded_playlist_window_draws_the_strip_and_no_browse_rows() {
    let (mut player, state) = test_player();
    seed_browse_lists(&mut player);
    seed_current_title(&mut player, &state, "Sample Song");
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    player.playlist_window_shaded = true;

    let texts = captured_view_for_texts(&player, playlist);
    for expected in ["Sample Song", "3:30"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "the shaded playlist window must draw {expected:?}: {texts:?}"
        );
    }
    for absent in ["NOSTALGIA PLAYLIST", "NOSTALGIA LIBRARY"] {
        assert!(
            !texts.iter().any(|text| text == absent),
            "the shaded playlist window must drop {absent:?}: {texts:?}"
        );
    }
}

#[test]
fn playlist_window_restore_opens_only_when_the_saved_flag_holds() {
    let (mut player, _state) = test_player();
    player.playlist_window_visible = false;
    assert!(
        player.playlist_window.is_none(),
        "a fresh player has no playlist window"
    );

    let _ = crate::ui::handlers::window::restore_playlist_window(&mut player);
    assert!(
        player.playlist_window.is_none(),
        "a saved closed flag must leave the playlist window closed"
    );

    player.playlist_window_visible = true;
    player.playlist_window_shaded = true;
    let _ = crate::ui::handlers::window::restore_playlist_window(&mut player);
    assert!(
        player.playlist_window.is_some(),
        "a saved open flag must reopen the playlist window"
    );
    assert!(
        player.playlist_window_shaded,
        "a saved rolled-up window must reopen as the strip"
    );
}

#[test]
fn playlist_window_settings_size_to_the_saved_window_while_the_visualization_takes_its_own_size() {
    use crate::ui::handlers::window::{
        PLAYLIST_WINDOW_SIZE, VISUALIZATION_WINDOW_MIN_SIZE, playlist_window_settings,
        visualization_window_settings,
    };

    let size = iced::Size::new(700.0, 500.0);
    let settings = playlist_window_settings(iced::window::Position::Default, false, size);
    assert_eq!(settings.size, size);
    assert!(!settings.decorations);
    assert!(
        settings.resizable,
        "the unshaded playlist window must resize from its corner grip"
    );
    assert_eq!(
        settings.min_size,
        Some(PLAYLIST_WINDOW_SIZE),
        "the unshaded playlist window must never shrink below its original size"
    );
    assert!(
        !settings.exit_on_close_request,
        "a window-manager close must reach the update loop to clear the saved open state"
    );

    let shaded = playlist_window_settings(iced::window::Position::Default, true, size);
    assert_eq!(
        shaded.size,
        iced::Size::new(700.0, views::SHADED_HEIGHT),
        "a rolled-up resized window must keep its width at the strip height"
    );
    assert!(!shaded.decorations);
    assert!(!shaded.resizable);
    assert_eq!(shaded.min_size, None, "the strip is a fixed-size window");

    let visualization = visualization_window_settings(iced::window::Position::Default, size);
    assert!(
        visualization.resizable,
        "the windowed visualization must resize from its corner grip"
    );
    assert_eq!(
        visualization.min_size,
        Some(VISUALIZATION_WINDOW_MIN_SIZE),
        "the visualization window must never shrink below its minimum"
    );
    assert_eq!(visualization.size, size);
}

#[test]
fn toggle_playlist_window_opens_then_closes() {
    let (mut player, _state) = test_player();

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(player.playlist_window_visible);
    let id = player
        .playlist_window
        .expect("opening must store the window id at once");

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);

    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.playlist_window, None);
    assert!(!player.playlist_window_visible);
}

// The remote-control commands deliver the same toggle messages the local
// controls do, so a second invocation opens and closes each separate window
// through the path the PL button, OPTIONS rows, and keyboard already use.
#[test]
fn remote_window_commands_toggle_the_separate_windows() {
    let (mut player, _state) = test_player();

    let _ = update(
        &mut player,
        crate::ipc::Command::PlaylistWindow
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.playlist_window_visible);
    let playlist = player
        .playlist_window
        .expect("opening must store the playlist window id at once");

    let _ = update(
        &mut player,
        crate::ipc::Command::PlaylistWindow
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.playlist_window_visible);
    let _ = update(&mut player, Message::WindowClosed(playlist));
    assert_eq!(player.playlist_window, None);

    let _ = update(
        &mut player,
        crate::ipc::Command::VisualizationWindow
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.visualization_window.is_some());
    player.visualization_fullscreen = true;

    let _ = update(
        &mut player,
        crate::ipc::Command::VisualizationWindow
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.visualization_window, None);
    assert!(!player.visualization_fullscreen);
}

// Closing asks the window system to close the stored id and keeps that id
// until `WindowClosed` confirms it. A press in that interval must reopen the
// editor rather than close the already-closing id again: the PL button, Alt+E
// and the OPTIONS row are toggles in both directions.
#[test]
fn toggle_playlist_window_reopens_before_the_close_confirmation() {
    let (mut player, _state) = test_player();

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    let first = player
        .playlist_window
        .expect("opening must store the window id at once");
    assert!(player.playlist_window_visible);

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);
    assert_eq!(
        player.playlist_window,
        Some(first),
        "the closed id stays stored until WindowClosed confirms the close"
    );

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(
        player.playlist_window_visible,
        "a press while the close is in flight must reopen the window"
    );
    let reopened = player
        .playlist_window
        .expect("reopening must store the new window id at once");
    assert_ne!(reopened, first);

    assert_message_schedules_no_work(&mut player, Message::WindowClosed(first));
    assert_eq!(
        player.playlist_window,
        Some(reopened),
        "the earlier close's confirmation must not clear the reopened id"
    );
    assert!(player.playlist_window_visible);
}

#[test]
fn window_opened_ignores_a_stale_playlist_id() {
    let (mut player, _state) = test_player();
    let newer = iced::window::Id::unique();
    let stale = iced::window::Id::unique();
    player.playlist_window = Some(newer);
    player.playlist_window_visible = true;

    // A close and reopen can leave an earlier open's confirmation in flight;
    // it must not replace the newer window's id.
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(stale));
    assert_eq!(player.playlist_window, Some(newer));

    // The matching confirmation leaves the stored id in place.
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(newer));
    assert_eq!(player.playlist_window, Some(newer));

    // A close before the open task lands leaves the state alone.
    player.playlist_window_visible = false;
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(newer));
    assert_eq!(player.playlist_window, Some(newer));
    assert!(!player.playlist_window_visible);
}

#[test]
fn window_closed_ignores_a_foreign_id() {
    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    player.playlist_window = Some(id);
    player.playlist_window_visible = true;

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowClosed(iced::window::Id::unique()),
    );
    assert_eq!(player.playlist_window, Some(id));
    assert!(player.playlist_window_visible);
}

#[test]
fn a_close_request_for_the_playlist_window_closes_only_it() {
    let (mut player, _state) = player_with_window_id();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    assert_message_schedules_work(&mut player, Message::WindowCloseRequested(playlist));
    assert!(!player.playlist_window_visible);
}

// The title-bar close button is a close request like the toggle and the window
// manager's: it must clear the open flag in the same message, because the save
// point follows that message. Waiting for `WindowClosed` would save the window
// as open, and an exit before the confirmation would reopen it at the next
// launch.
#[test]
fn the_playlist_close_button_saves_the_window_closed_at_once() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    // The last save recorded the window open, as every prior save point does.
    player.saved_settings.set_playlist_window_visible(true);

    assert_message_schedules_work(&mut player, Message::ClosePlaylistWindow);
    assert!(
        !player.playlist_window_visible,
        "the close button must clear the open flag before WindowClosed arrives"
    );
    let snapshots = store.snapshots();
    let last = snapshots
        .last()
        .expect("the close message saves a snapshot");
    assert!(
        !last.playlist_window_visible(),
        "the close message's snapshot must not record the window as open"
    );
}

#[test]
fn the_playlist_window_is_titled_for_its_id_only() {
    use crate::ui::handlers::window::{PLAYLIST_WINDOW_TITLE, window_title};

    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    let main = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.window_id = Some(main);

    assert_eq!(window_title(&player, playlist), PLAYLIST_WINDOW_TITLE);
    assert_eq!(window_title(&player, main), player.window_title());
}

#[test]
fn view_for_routes_the_playlist_window_to_its_own_tree() {
    let (mut player, _state) = test_player();
    let playlist = iced::window::Id::unique();
    let main = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.window_id = Some(main);
    let renderer = layout_capture::headless_renderer();

    let mut playlist_view = screen::view_for(&player, playlist);
    let captured = layout_capture::capture_text(&mut playlist_view, &renderer);
    let playlist_text: Vec<&str> = captured.texts().collect();
    assert!(
        playlist_text.contains(&"NOSTALGIA PLAYLIST"),
        "the playlist window must draw its own title band: {playlist_text:?}"
    );
    assert!(
        !playlist_text.contains(&"NOSTALGIA"),
        "the playlist window must not draw the main tree's title bar: {playlist_text:?}"
    );

    let mut main_view = screen::view_for(&player, main);
    let captured = layout_capture::capture_text(&mut main_view, &renderer);
    let main_text: Vec<&str> = captured.texts().collect();
    assert!(
        main_text.contains(&"NOSTALGIA LIBRARY"),
        "the main window must keep drawing the main tree: {main_text:?}"
    );
    assert!(
        !main_text.contains(&"NOSTALGIA PLAYLIST"),
        "the main window must not draw the playlist tree: {main_text:?}"
    );
}
