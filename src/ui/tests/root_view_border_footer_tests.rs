//! The root window's outer border and the library footer strip's placement and time readout.

use super::*;

// The base skin draws every window's outer edge as a dark near-black ring
// *outside* a light bevel (the reference capture's left edge reads
// (0,0,8) then the blue-tinted highlight), and the repo's own mockups draw
// the same two-part border. The root view wraps the whole scene in those
// two rings, so the laid-out and painted window must start with the dark
// ring at its outermost pixel row and the light bevel one pixel inside —
// sampled from a real paint, not a constant-to-constant assertion, so a
// border that drops off the tree, inverts its edges, or insets the wrong
// way fails.
#[test]
fn root_view_keeps_the_dark_outline_outside_the_light_bevel() {
    use iced::{Point, Rectangle, Size};

    let (player, _state) = test_player();
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view(&player);
    let (_text, pixels) = layout_capture::capture_text_and_pixels(
        &mut element,
        &mut renderer,
        &theme::winamp_theme(),
    );
    let x = _text.size().width / 2.0;
    let pixel =
        |x: f32, y: f32| pixels.region(Rectangle::new(Point::new(x, y), Size::new(1.0, 1.0)));
    // The outermost pixel is the dark outline the mockup draws outside the
    // light bevel; the next pixel inside is the bevel's light edge. Both are
    // sampled from `docs/screenshots/player.png`'s window edge. The samples
    // sit at the top edge's midpoint because the rings' corner pixels blend
    // under antialiasing.
    assert_eq!(pixel(x, 0.0), [20, 20, 31, 255]);
    assert_eq!(pixel(x, 1.0), [98, 98, 118, 255]);
}

// In normal mode the library footer sits beneath the browse list, with the
// same five glyphs, time readout, and right-edge volume slider as the shade
// strip. A builder-only test cannot catch the root dropping the footer, so
// lay out the whole window and measure it.
#[test]
fn normal_root_view_draws_the_library_strip_beneath_the_browse_list() {
    let (player, _state) = test_player();
    let capture = captured_root_view_text_bounds(&player);

    let previous: Vec<iced::Rectangle> = capture
        .fragments()
        .iter()
        .filter(|(text, _)| text == "◀◀")
        .map(|(_, bounds)| *bounds)
        .collect();
    assert_eq!(
        previous.len(),
        2,
        "normal mode must draw the full transport row and the library footer: {:?}",
        capture.fragments()
    );
    let footer = previous[1];
    let top = capture.find("Top");
    assert!(
        footer.y > top.y,
        "the library footer must sit below the browse list's Top button: footer {footer:?}, Top {top:?}"
    );
    assert!(
        footer.y + footer.height <= capture.size().height,
        "the library footer must stay inside the window: footer {footer:?} in {:?}",
        capture.size()
    );

    let elapsed = player.now_playing_elapsed(None);
    assert!(
        capture
            .fragments()
            .iter()
            .any(|(text, bounds)| text == elapsed.as_ref() && (bounds.y - footer.y).abs() < 5.0),
        "missing the footer's {elapsed:?} time readout: {:?}",
        capture.fragments()
    );
    assert!(
        captured_root_view_volume_slider(&player).is_some(),
        "the library footer's volume slider must be laid out: {:?}",
        capture.fragments()
    );
}

// Both strips pin the two `view` call sites, not just the builders: after a
// song with a cached total is playing, the normal footer and the shade strip
// must draw the elapsed time over that total, and never the double placeholder.
#[test]
fn root_view_footer_shows_elapsed_over_total() {
    let (mut player, _state) = play_song_1_then_browse_to_album_2();

    for shaded in [false, true] {
        player.shaded = shaded;
        let capture = captured_root_view_text_bounds(&player);
        let expected = "00:00/3:30";
        assert!(
            capture.fragments().iter().any(|(text, _)| text == expected),
            "the shaded={shaded} strip must draw {expected}: {:?}",
            capture.fragments()
        );
        assert!(
            !capture
                .fragments()
                .iter()
                .any(|(text, _)| text == "--:--/--:--"),
            "the shaded={shaded} strip must not double the placeholder: {:?}",
            capture.fragments()
        );
    }
}

// The base skin carries the playlist's count-and-status line in a dedicated
// sunken strip cut into the chrome, with the line in the display's green —
// not colorless text floating on the panel face. Sampled from a real paint of
// the whole window: before the fix the footer line carried no color (drawn
// black) and no strip painted behind it, so neither the green line nor the
// black fill was there.
#[test]
fn the_library_status_line_draws_in_a_sunken_black_strip() {
    use iced::{Point, Rectangle, Size};

    let (mut player, _state) = test_player();
    player.artists.items = sample_library().artists.clone();
    player.artists.loading = false;
    player.current_view = CurrentView::Artists;

    let mut renderer = layout_capture::headless_renderer();
    let mut element = view(&player);
    let (text, pixels) = layout_capture::capture_text_and_pixels(
        &mut element,
        &mut renderer,
        &theme::winamp_theme(),
    );

    let summary = text.find("3 artists - 3 albums");
    // The line draws in the LCD green the browse rows use: glyph interiors
    // carry the fill, so the strongest green over the line's bounds is it.
    let line = Rectangle::new(
        Point::new(summary.x, summary.y),
        Size::new(summary.width, summary.height),
    );
    // Count the green-dominant pixels: the line's glyphs must draw in the
    // LCD green the browse rows use. A bare green-channel maximum cannot tell
    // the fill apart — the transport panel's grey top bevel inside the bounds
    // carries G=161 — so a pixel counts only when red and blue stay low.
    let dump = pixels.region(line);
    let green_pixels = dump
        .chunks(4)
        .filter(|px| px[1] >= 150 && px[0] <= 60 && px[2] <= 60)
        .count();
    assert!(
        green_pixels > 0,
        "the status line must draw in the LCD green (0,198,0), but no green-dominant pixel was found in its bounds"
    );

    // The strip paints pure black around the line: a probe a few px past the
    // line's right edge sits inside the full-width strip, away from any glyph
    // and from the strip's 1px bevel edges. Probe on integer coordinates —
    // the harness clips a fractional start into two rows.
    let probe = Point::new(
        (summary.x + summary.width + 4.0).round(),
        (summary.y + summary.height / 2.0).round(),
    );
    let fill = pixels.region(Rectangle::new(probe, Size::new(1.0, 1.0)));
    assert_eq!(
        fill,
        vec![0, 0, 0, 255],
        "the status line must sit in a pure-black sunken strip; the pixel past its right edge reads {fill:?}"
    );
}

// The compact footer's time readout sits in a pure-black socket — the base
// skin's display-inset treatment for its time blocks — not text floating on
// the panel. Sampled from a real paint of the whole window with a track
// playing: the socket's padding paints pure black just past the readout's
// left edge, where the unfixed row leaves the spacer behind it bare.
#[test]
fn the_library_footer_time_readout_sits_in_a_black_socket() {
    use iced::{Point, Rectangle, Size};

    let (player, _state) = play_song_1_then_browse_to_album_2();

    let mut renderer = layout_capture::headless_renderer();
    let mut element = view(&player);
    let (text, pixels) = layout_capture::capture_text_and_pixels(
        &mut element,
        &mut renderer,
        &theme::winamp_theme(),
    );

    let readout = text.find("00:00/3:30");
    // The socket pads the readout 4px horizontally, so a probe 2px left of
    // the text lands inside the socket's black fill, away from the glyph.
    let probe = Point::new(
        (readout.x - 2.0).round(),
        (readout.y + readout.height / 2.0).round(),
    );
    let fill = pixels.region(Rectangle::new(probe, Size::new(1.0, 1.0)));
    assert_eq!(
        fill,
        vec![0, 0, 0, 255],
        "the footer's time readout must sit in a pure-black socket; the pixel 2px left of it reads {fill:?}"
    );
}
