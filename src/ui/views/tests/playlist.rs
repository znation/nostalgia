use super::*;

// The playlist editor window's title bar is its own chrome, so it must name
// the window it belongs to and publish the two window actions the main title
// bar splits between its drag region and close button.
#[test]
fn playlist_title_bar_names_the_playlist_window() {
    let renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_title_bar();
    let capture = layout_capture::capture_text(&mut element, &renderer);

    assert!(
        capture.texts().any(|text| text == "NOSTALGIA PLAYLIST"),
        "the playlist title bar must draw its window's name: {:?}",
        capture.texts().collect::<Vec<_>>()
    );
}

#[test]
fn playlist_title_bar_close_button_publishes_close_message() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_title_bar();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let close = capture.find("✕");

    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(close.center_x(), close.center_y()),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::ClosePlaylistWindow))
            .count(),
        1,
        "a press on the playlist title bar's close button must publish exactly one \
         ClosePlaylistWindow: {messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, Message::PlaylistWindowDragged)),
        "the close button must not also start a window drag: {messages:?}"
    );
}

#[test]
fn playlist_title_bar_drag_publishes_drag_message() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_title_bar();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let title = capture.find("NOSTALGIA PLAYLIST");

    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(title.center_x(), title.center_y()),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::PlaylistWindowDragged))
            .count(),
        1,
        "a press on the playlist title bar must publish exactly one \
         PlaylistWindowDragged: {messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, Message::ClosePlaylistWindow)),
        "a press on the title bar must not close the window: {messages:?}"
    );
}

// The title bar's shade button sits left of close and publishes the window's
// shade toggle, not the close or a drag.
#[test]
fn playlist_title_bar_shade_button_publishes_shade_toggle() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_title_bar();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let shade = capture.find("□");

    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(shade.center_x(), shade.center_y()),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::TogglePlaylistWindowShade))
            .count(),
        1,
        "a press on the playlist title bar's shade button must publish exactly one \
         TogglePlaylistWindowShade: {messages:?}"
    );
    assert!(
        !messages.iter().any(|message| matches!(
            message,
            Message::ClosePlaylistWindow | Message::PlaylistWindowDragged
        )),
        "the shade button must not also close or drag the window: {messages:?}"
    );
}

// The title band rolls the window up on a double-click, like the main window's
// band, while a single press stays a drag.
#[test]
fn playlist_title_bar_double_click_toggles_shade() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_title_bar();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let title = capture.find("NOSTALGIA PLAYLIST");
    let point = iced::Point::new(title.center_x(), title.center_y());

    let single = layout_capture::click_at(element, &mut renderer, point);
    assert!(
        !single
            .iter()
            .any(|message| matches!(message, Message::TogglePlaylistWindowShade)),
        "a single press on the title band must only start a drag: {single:?}"
    );

    let double_click = [
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )),
    ];
    let messages = layout_capture::publish_at(
        view_playlist_title_bar(),
        &mut renderer,
        &double_click,
        point,
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::TogglePlaylistWindowShade))
            .count(),
        1,
        "a double-click on the title band must publish exactly one \
         TogglePlaylistWindowShade: {messages:?}"
    );
}

// The strip is 14px tall and carries the current track's number, artist,
// title, and total length exactly once each.
#[test]
fn playlist_shade_strip_draws_the_track_and_its_length() {
    let renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_shade_strip(
        std::borrow::Cow::Borrowed("3. "),
        std::borrow::Cow::Borrowed("The Sample Band"),
        std::borrow::Cow::Borrowed("Sample Song"),
        std::borrow::Cow::Borrowed("3:30"),
    );
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();

    for expected in ["3. ", "The Sample Band", "Sample Song", "3:30"] {
        assert!(
            texts.contains(&expected),
            "the playlist shade strip must draw {expected:?}: {texts:?}"
        );
    }
    assert_eq!(
        capture.size().height,
        SHADED_HEIGHT,
        "the strip must fill the base skin's 14px shade height"
    );
}

// The strip's drag region moves the window on a press and restores it on a
// double-click; its own buttons restore and close without dragging.
#[test]
fn playlist_shade_strip_publishes_drag_restore_and_close() {
    use std::borrow::Cow;

    fn strip<'a>() -> Element<'a, Message> {
        view_playlist_shade_strip(
            Cow::Borrowed("3. "),
            Cow::Borrowed("The Sample Band"),
            Cow::Borrowed("Sample Song"),
            Cow::Borrowed("3:30"),
        )
    }

    let mut renderer = layout_capture::headless_renderer();
    let mut element = strip();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let title = capture.find("Sample Song");
    let point = iced::Point::new(title.center_x(), title.center_y());

    let press = layout_capture::click_at(strip(), &mut renderer, point);
    assert_eq!(
        press
            .iter()
            .filter(|message| matches!(message, Message::PlaylistWindowDragged))
            .count(),
        1,
        "a press on the strip's track text must publish exactly one \
         PlaylistWindowDragged: {press:?}"
    );
    assert!(
        !press
            .iter()
            .any(|message| matches!(message, Message::TogglePlaylistWindowShade)),
        "a single press must not restore the window: {press:?}"
    );

    let double_click = [
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
            iced::mouse::Button::Left,
        )),
    ];
    let messages = layout_capture::publish_at(strip(), &mut renderer, &double_click, point);
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::TogglePlaylistWindowShade))
            .count(),
        1,
        "a double-click on the strip's track text must publish exactly one \
         TogglePlaylistWindowShade: {messages:?}"
    );

    let mut element = strip();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let restore = capture.find("□");
    let messages = layout_capture::click_at(
        strip(),
        &mut renderer,
        iced::Point::new(restore.center_x(), restore.center_y()),
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Message::TogglePlaylistWindowShade)),
        "a press on the strip's restore button must publish \
         TogglePlaylistWindowShade: {messages:?}"
    );

    let mut element = strip();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let close = capture.find("✕");
    let messages = layout_capture::click_at(
        strip(),
        &mut renderer,
        iced::Point::new(close.center_x(), close.center_y()),
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Message::ClosePlaylistWindow)),
        "a press on the strip's close button must publish ClosePlaylistWindow: \
         {messages:?}"
    );
}

// The resize grip sits at the playlist window's bottom-right and is the only
// control that starts the OS resize, so its press must publish that message
// and nothing else.
#[test]
fn playlist_resize_grip_press_publishes_the_resize_drag() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_playlist_resize_grip();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    assert_eq!(capture.size(), iced::Size::new(12.0, MINI_TRANSPORT_HEIGHT));

    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(6.0, MINI_TRANSPORT_HEIGHT / 2.0),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::PlaylistWindowResizeDragged))
            .count(),
        1,
        "a press on the resize grip must publish exactly one \
         PlaylistWindowResizeDragged: {messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, Message::PlaylistWindowDragged)),
        "the resize grip must not start a window move: {messages:?}"
    );
}
