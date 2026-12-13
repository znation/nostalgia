use super::*;

// The marquee window is a pure character window: a line that fits is left
// alone so the common case renders borrowed and still, and an overlong line
// starts at the requested offset, wraps through the separator, and counts
// characters rather than bytes.
#[test]
fn marquee_text_keeps_a_line_that_fits() {
    assert_eq!(marquee_text("Opening", 9, 28), "Opening");
}

#[test]
fn marquee_text_windows_from_the_offset() {
    let text = "The Sample Band - Opening";
    assert_eq!(marquee_text(text, 0, 10), "The Sample");
    assert_eq!(marquee_text(text, 2, 10), "e Sample B");
}

#[test]
fn marquee_text_wraps_through_the_separator_to_the_start() {
    let text = "The Sample Band - Opening";
    assert_eq!(marquee_text(text, 25, 10), "  ***  The");
    assert_eq!(marquee_text(text, 27, 10), "***  The S");
    assert_eq!(marquee_text(text, 57, 10), "  ***  The");
    assert_eq!(marquee_text("Opening", 9, 28), "Opening");
}

#[test]
fn marquee_text_counts_characters_not_bytes() {
    assert_eq!(marquee_text("Café — Ok", 0, 5), "Café ");
}

// The bar's own measure of the line: the playlist number prefix's characters
// plus the label's, the artist's, and the `" - "` separator between them. The
// view windows the line when the measure exceeds the LCD's budget, and the
// marquee timer scrolls only while it does — so a measure that disagreed with the
// view's would leave the timer scrolling a line the bar shows whole, or idle
// while the bar windows one. The prefix counts, since the view draws it on the
// same line.
#[test]
fn display_len_counts_the_number_the_label_the_artist_and_the_separator() {
    assert_eq!(display_len("Opening", "", ""), 7);
    assert_eq!(display_len("Opening", "The Sample Band", ""), 25);
    // The prefix adds its own characters (`"12. "` is four).
    assert_eq!(display_len("Opening", "The Sample Band", "1. "), 28);
    assert_eq!(display_len("Opening", "", "12. "), 11);
    // The separator is three characters, and a non-ASCII artist counts
    // characters rather than bytes.
    assert_eq!(display_len("Café", "Ångström", ""), 4 + 8 + 3);
}

// The line needs the marquee only when it does not fit the LCD's character
// budget: a fitting line is shown whole, so the timer would have nothing to
// scroll.
#[test]
fn needs_marquee_only_for_a_line_too_long_for_the_lcd() {
    // A label alone fills the budget exactly and still fits.
    assert!(!needs_marquee(&"x".repeat(MARQUEE_WIDTH), "", ""));
    assert!(needs_marquee(&"x".repeat(MARQUEE_WIDTH + 1), "", ""));
    // With an artist, the artist and the `" - "` separator count toward the
    // budget: "The Sample Band" is 15 characters, so a 4-character label fits
    // the 22-character budget and a 5-character one does not.
    let artist = "The Sample Band";
    assert!(!needs_marquee(&"x".repeat(4), artist, ""));
    assert!(needs_marquee(&"x".repeat(5), artist, ""));
    // The prefix counts too: a 4-character label that just fits with this
    // artist needs the marquee once a `"1. "` prefix joins it.
    assert!(!needs_marquee(&"x".repeat(4), artist, ""));
    assert!(needs_marquee(&"x".repeat(4), artist, "1. "));
}

// The row the Now Playing bar renders must use that window: an overlong line
// shows a different LCD text as the offset advances, while a fitting line
// still renders the separate borrowed artist and title at every offset.
#[test]
fn overlong_now_playing_line_renders_a_new_window_as_the_offset_advances() {
    let label = "A Title Much Longer Than The Display";
    let artist = "The Sample Band";
    let display = format!("{artist} - {label}");
    let first_window = marquee_text(&display, 0, MARQUEE_WIDTH);
    let second_window = marquee_text(&display, 1, MARQUEE_WIDTH);
    assert_ne!(first_window, second_window);

    let first = captured_now_playing_texts("00:53", label, artist, "", 0, TransportMode::Playing);
    let second = captured_now_playing_texts("00:53", label, artist, "", 1, TransportMode::Playing);
    assert!(first.iter().any(|text| text == &first_window), "{first:?}");
    assert!(
        second.iter().any(|text| text == &second_window),
        "{second:?}"
    );

    // A line that fits still renders the separate artist and title at every
    // offset: "Band" (4) plus the 3-character separator plus "Opening" (7)
    // is 14 characters, within the 22-character budget.
    let still_artist = "Band";
    let still_a = captured_now_playing_texts(
        "00:00",
        "Opening",
        still_artist,
        "",
        0,
        TransportMode::Playing,
    );
    let still_b = captured_now_playing_texts(
        "00:00",
        "Opening",
        still_artist,
        "",
        5,
        TransportMode::Playing,
    );
    assert_eq!(still_a, still_b);
    assert!(still_a.iter().any(|text| text == still_artist));
    assert!(still_a.iter().any(|text| text == "Opening"));
}

#[test]
fn dragged_marquee_offset_follows_the_pointer_and_wraps() {
    use crate::ui::views::dragged_marquee_offset;
    assert_eq!(dragged_marquee_offset(0, -25.0, 30), 2);
    assert_eq!(dragged_marquee_offset(0, 10.0, 30), 29);
    assert_eq!(dragged_marquee_offset(5, 9.0, 30), 5);
    assert_eq!(dragged_marquee_offset(5, -9.0, 30), 5);
    assert_eq!(dragged_marquee_offset(35, 0.0, 30), 5);
}

#[test]
fn marquee_cycle_len_is_the_line_plus_its_gap() {
    use crate::ui::views::marquee_cycle_len;
    // "3. " + "Title" + " - " + "Band" = 3 + 5 + 3 + 4 = 15, plus the 7-character separator.
    assert_eq!(marquee_cycle_len("Title", "Band", "3. "), 22);
    assert_eq!(marquee_cycle_len("Title", "", ""), 12);
}

#[test]
fn the_overlong_title_publishes_a_drag_press_and_a_fitting_one_does_not() {
    let mut renderer = layout_capture::headless_renderer();
    for (label, expected) in [
        ("A Title Much Longer Than The Display", true),
        ("Short", false),
    ] {
        let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> = now_playing_row(
            Cow::Borrowed("00:53"),
            Cow::Borrowed(label),
            Cow::Borrowed(""),
            Cow::Borrowed(""),
            Cow::Borrowed("3:30"),
            0,
            TransportMode::Playing,
            true,
            None,
        )
        .into();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let title = capture.find(if expected {
            "A Title Much Longer Th"
        } else {
            "Short"
        });
        let messages = layout_capture::publish_at(
            element,
            &mut renderer,
            &[iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                iced::mouse::Button::Left,
            ))],
            iced::Point::new(title.center_x(), title.center_y()),
        );
        let presses = messages
            .iter()
            .filter(|message| matches!(message, Message::TitleDragPressed))
            .count();
        assert_eq!(presses, usize::from(expected), "{label}: {messages:?}");
        if !expected {
            assert!(messages.is_empty(), "{label}: {messages:?}");
        }
    }
}
