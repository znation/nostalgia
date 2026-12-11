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
