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
