use super::*;

/// iced's own default button side padding (`iced_widget::button::DEFAULT_PADDING`),
/// the room a pinned-width button leaves around its content row.
const BUTTON_SIDE_PADDING: f32 = 10.0;

// The `view_*` builders are the code that runs on every frame, and no
// other test reaches them: the row tests stop at the (title, label,
// message) tuples and the `update` tests stop before the view layer, so
// a regression that made a builder panic — a bad slider range, an
// out-of-bounds index in the `scrollable_list` loop — would take the
// window down on every refresh with no test catching it. iced `Element`s
// expose no tree introspection, so the observable contract here is that
// each builder constructs its widget tree without panicking over the
// input space the app actually produces: every browse view over both the
// loaded library and the pre-load empty buffer, both play states, the
// volume endpoints the update arm can store, and both repeat states.

// The label-reflow test below pins only that every transport button is
// fixed-width and that its width is independent of the repeat and shuffle
// state; a zeroed, widened, or otherwise wrong width literal would clear it
// while the glyph clipped or the row moved. Pin the face widths in row order:
// Previous 48, Play 36, Pause 36, Stop 39, Next 48, Repeat 44, Shuffle 40.
// Each is the width of that button's widest face — for the five glyph buttons
// the glyph's advance at `GLYPH_SIZE` plus the 20px side padding plus slack,
// and for Repeat and Shuffle the glyph-only square faces the base skin's row
// carries — so a deliberate glyph or width change must update this pin.
#[test]
fn transport_buttons_keep_their_measured_face_widths() {
    let widths: Vec<Length> = transport_buttons(false, false)
        .iter()
        .map(|button| button.as_widget().size().width)
        .collect();
    assert_eq!(
        widths,
        [
            Length::Fixed(48.0),
            Length::Fixed(36.0),
            Length::Fixed(36.0),
            Length::Fixed(39.0),
            Length::Fixed(48.0),
            Length::Fixed(44.0),
            Length::Fixed(40.0),
        ]
    );
}

// The five glyph buttons' shared spec, in the mockup's order: Previous, Play,
// Pause, Stop, Next. Pin each glyph, tooltip word, width, and message so a
// swapped face or reordered pair fails here.
#[test]
fn transport_glyphs_match_the_mockup_order_and_widths() {
    let glyphs = transport_glyphs();
    let labels: Vec<&str> = glyphs.iter().map(|(glyph, _, _, _)| *glyph).collect();
    assert_eq!(labels, ["◀◀", "▶", "II", "■", "▶▶"]);
    let words: Vec<&str> = glyphs.iter().map(|(_, word, _, _)| *word).collect();
    assert_eq!(words, ["Previous", "Play", "Pause", "Stop", "Next"]);
    let widths: Vec<f32> = glyphs.iter().map(|(_, _, width, _)| *width).collect();
    assert_eq!(widths, [34.0, 30.0, 30.0, 30.0, 34.0]);
    assert!(matches!(glyphs[0].3, Message::PreviousButton));
    assert!(matches!(glyphs[1].3, Message::Play));
    assert!(matches!(glyphs[2].3, Message::Pause));
    assert!(matches!(glyphs[3].3, Message::StopButton));
    assert!(matches!(glyphs[4].3, Message::NextButton));
}

#[test]
fn transport_controls_construct_for_volume_endpoints_and_repeat_states() {
    // `view()` passes the shared state's clamped `volume`, `balance`,
    // `repeat`, and `shuffle`, plus the player's EQ-panel and library-panel
    // visibility, straight through, so build the transport row for every
    // value the update arms can store, in every repeat, shuffle, and
    // panel-visibility state.
    for volume in [0.0, 0.5, 1.0] {
        for balance in [-1.0, 0.0, 1.0] {
            for repeat in [false, true] {
                for shuffle in [false, true] {
                    for eq_panel_visible in [false, true] {
                        for playlist_window_visible in [false, true] {
                            let _controls = view_transport_controls(
                                volume,
                                balance,
                                repeat,
                                shuffle,
                                eq_panel_visible,
                                playlist_window_visible,
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn eq_panel_toggle_targets_the_visibility_flag() {
    let (label, width, message) = eq_panel_toggle();

    assert_eq!(label, "EQ");
    assert_eq!(width, EQ_PANEL_BUTTON_WIDTH);
    assert_eq!(width, 44.0);
    assert!(
        matches!(message, Message::ToggleEqualizerPanel),
        "the EQ button must toggle the equalizer panel, not the equalizer's on/off state"
    );
}

#[test]
fn playlist_window_toggle_targets_the_playlist_window() {
    let (label, width, message) = playlist_window_toggle();

    assert_eq!(label, "PL");
    assert_eq!(width, PLAYLIST_WINDOW_BUTTON_WIDTH);
    assert_eq!(width, 44.0);
    assert!(
        matches!(message, Message::TogglePlaylistWindow),
        "the PL button must open or close the playlist window, not toggle the docked library section"
    );
}

// The EQ and PL panel toggles were pinned at 30 px before the chrome's text
// moved onto the vendored face: the words' Silkscreen advances (22 px each,
// probed below) left a 10 px content box (30 − 2×10 side padding), and iced
// draws a label at its own advance even when the leftover box is narrower, so
// each final glyph column painted over the face's shadow column and the panel
// behind it — the same defect class as the 92 px SHUFFLE pin (BUGS-FIXED.md),
// fixed by widening the pin rather than clipping the label. No test pinned a
// word label's fit inside a pin: probe each label's advance through the same
// `Text` the toggle builders hand iced and assert it fits the pin's budget.
// (The laid-out bounds would not show this: the harness reports them clamped
// to the button's content box, so the intrinsic advance is the overflow signal.)
#[test]
fn eq_and_pl_labels_fit_their_pinned_faces() {
    let renderer = layout_capture::headless_renderer();
    for (label, width, _) in [eq_panel_toggle(), playlist_window_toggle()] {
        let mut element: Element<'_, (), iced::Theme, iced::Renderer> =
            iced::widget::Text::new(label).font(theme::ui_font()).into();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(label);
        let budget = width - (2.0 * BUTTON_SIDE_PADDING);
        assert!(
            bounds.width <= budget,
            "the {label} label must fit the {width}px pinned face, got advance {} over a {budget}px budget",
            bounds.width
        );
    }
}

#[test]
fn volume_slider_spec_matches_the_state_clamp_and_pins_its_granularity() {
    assert_slider_range_matches_clamp(clamp_volume, VOLUME_MIN, VOLUME_MAX, VOLUME_STEP);

    // One-percent drag granularity, pinned so the step cannot silently
    // coarsen while the endpoints stay put.
    assert_eq!(VOLUME_STEP, 0.01);
}

/// Asserts the vertical direction a wheel mapping produces, without needing
/// `Message` to implement equality.
fn assert_wheel_direction(message: Message, expected: f32) {
    match message {
        Message::VolumeWheel(direction) => assert_eq!(direction, expected),
        other => panic!("expected a volume wheel message, got {other:?}"),
    }
}

// Both wheel delta kinds carry their vertical direction through as a sign:
// positive scrolls up (raise), negative scrolls down (lower), and the
// magnitude is not a step count. Line and pixel deltas map alike.
#[test]
fn volume_wheel_message_maps_a_vertical_roll_to_a_direction() {
    assert_wheel_direction(
        volume_wheel_message(iced::mouse::ScrollDelta::Lines { x: 0.0, y: 3.0 }),
        1.0,
    );
    assert_wheel_direction(
        volume_wheel_message(iced::mouse::ScrollDelta::Lines { x: 0.0, y: -2.0 }),
        -1.0,
    );
    assert_wheel_direction(
        volume_wheel_message(iced::mouse::ScrollDelta::Pixels { x: 0.0, y: 120.0 }),
        1.0,
    );
    assert_wheel_direction(
        volume_wheel_message(iced::mouse::ScrollDelta::Pixels { x: 0.0, y: -45.0 }),
        -1.0,
    );
}

// A horizontal-only roll has no vertical delta, so it maps to the no-op
// direction rather than borrowing the horizontal sign.
#[test]
fn volume_wheel_message_zeroes_a_horizontal_only_roll() {
    assert_wheel_direction(
        volume_wheel_message(iced::mouse::ScrollDelta::Lines { x: 4.0, y: 0.0 }),
        0.0,
    );
    assert_wheel_direction(
        volume_wheel_message(iced::mouse::ScrollDelta::Pixels { x: 30.0, y: 0.0 }),
        0.0,
    );
}

// A diagonal roll follows its vertical sign alone, whatever the horizontal
// component says; infinite deltas keep their sign; and NaN, which compares
// false both ways, is the no-op rather than a raise or lower.
#[test]
fn volume_wheel_message_follows_only_the_vertical_sign() {
    use iced::mouse::ScrollDelta::{Lines, Pixels};
    assert_wheel_direction(volume_wheel_message(Lines { x: -9.0, y: 1.0 }), 1.0);
    assert_wheel_direction(volume_wheel_message(Pixels { x: 9.0, y: -1.0 }), -1.0);
    assert_wheel_direction(
        volume_wheel_message(Lines {
            x: 0.0,
            y: f32::INFINITY,
        }),
        1.0,
    );
    assert_wheel_direction(
        volume_wheel_message(Pixels {
            x: 0.0,
            y: f32::NEG_INFINITY,
        }),
        -1.0,
    );
    assert_wheel_direction(
        volume_wheel_message(Lines {
            x: 5.0,
            y: f32::NAN,
        }),
        0.0,
    );
}

// The balance wheel shares the volume wheel's sign mapping: both delta kinds,
// both signs, and a horizontal-only, zero, or NaN roll as the no-op.
#[test]
fn balance_wheel_message_maps_a_vertical_roll_to_a_direction() {
    use iced::mouse::ScrollDelta::{Lines, Pixels};

    fn direction(message: Message) -> f32 {
        match message {
            Message::BalanceWheel(direction) => direction,
            other => panic!("expected a balance wheel message, got {other:?}"),
        }
    }

    for (delta, expected) in [
        (Lines { x: 0.0, y: 3.0 }, 1.0),
        (Lines { x: 0.0, y: -2.0 }, -1.0),
        (Pixels { x: 0.0, y: 120.0 }, 1.0),
        (Pixels { x: 0.0, y: -45.0 }, -1.0),
        (Lines { x: 4.0, y: 0.0 }, 0.0),
        (Pixels { x: 30.0, y: 0.0 }, 0.0),
        (
            Lines {
                x: 5.0,
                y: f32::NAN,
            },
            0.0,
        ),
    ] {
        assert_eq!(direction(balance_wheel_message(delta)), expected);
    }
}

// The balance twin of the volume spec: the balance slider's range must
// equal the range `set_balance`/`clamp_balance` store, so a drag to either
// end lands exactly on the stored extreme, and its step is pinned so it
// cannot silently coarsen.
#[test]
fn balance_slider_spec_matches_the_state_clamp_and_pins_its_granularity() {
    assert_slider_range_matches_clamp(clamp_balance, BALANCE_MIN, BALANCE_MAX, BALANCE_STEP);

    assert_eq!(BALANCE_STEP, 0.01);
}

// The transport row is rebuilt every frame, and the Repeat and Shuffle labels
// change with state. A button that sizes to its text resizes when its label
// changes, reflowing every widget after it in the row. Pin that every
// transport button requests a fixed width and that the widths do not depend
// on the repeat or shuffle state, so a label swap cannot move the row.
#[test]
fn transport_buttons_keep_a_fixed_width_across_label_changes() {
    let stopped = transport_buttons(false, false);
    let repeat_on = transport_buttons(true, false);
    let shuffle_on = transport_buttons(false, true);

    for (index, button) in stopped.iter().enumerate() {
        assert!(
            matches!(button.as_widget().size().width, Length::Fixed(_)),
            "transport button {index} is not fixed-width"
        );
    }
    for (a, b) in stopped.iter().zip(repeat_on.iter()) {
        assert_eq!(a.as_widget().size().width, b.as_widget().size().width);
    }
    for (a, b) in stopped.iter().zip(shuffle_on.iter()) {
        assert_eq!(a.as_widget().size().width, b.as_widget().size().width);
    }
}

// The Repeat and Shuffle toggles do not sink at rest in either state: the
// base skin marks their on/off state on the square LED each face carries,
// and its chrome stays raised whether the flag is on or off — the groove
// sinks only while the mouse holds the button down. Sample each whole face
// through the pixel harness: at rest the face must read the raised metal in
// both states, never the pressed face.
#[test]
fn repeat_and_shuffle_toggles_stay_raised_in_either_state() {
    let raised_face = |mut element: Element<'_, Message, iced::Theme, iced::Renderer>| {
        let mut renderer = layout_capture::headless_renderer();
        let (text, pixels) = layout_capture::capture_text_and_pixels(
            &mut element,
            &mut renderer,
            &iced::Theme::Dark,
        );
        let size = text.size();
        let region = pixels.region(Rectangle::new(iced::Point::new(0.0, 0.0), size));
        (
            region_has_color(&region, theme::button_face()),
            region_has_color(&region, theme::button_face_pressed()),
        )
    };
    assert_eq!(
        raised_face(repeat_toggle(true).into()),
        (true, false),
        "Repeat on must stay raised"
    );
    assert_eq!(
        raised_face(repeat_toggle(false).into()),
        (true, false),
        "Repeat off must stay raised"
    );
    assert_eq!(
        raised_face(shuffle_toggle(true).into()),
        (true, false),
        "Shuffle on must stay raised"
    );
    assert_eq!(
        raised_face(shuffle_toggle(false).into()),
        (true, false),
        "Shuffle off must stay raised"
    );
}

// The base skin marks Repeat and Shuffle with their glyph lit while the flag
// is on: `docs/screenshots/transport.png` reads (0,232,0) inside the lit repeat
// marker in its Repeat-on panel, and the engraved glyph of the resting buttons
// reads the row's engraved color. Sample both toggles through the pixel
// harness: the on button must paint the lit glyph and the off button the
// engraved one, and neither may show the other's ink. The two colors are
// written inline so this test exercises the pixels themselves rather than
// constants that could drift with the style code. The glyph carries its color
// on the text widget, so both inks draw at their exact colors.
#[test]
fn repeat_and_shuffle_paint_their_glyph_with_their_state() {
    let lit = iced::Color::from_rgb8(0, 232, 0);
    let engraved = iced::Color::from_rgb8(57, 57, 90);
    let glyphs = |mut element: Element<'_, Message, iced::Theme, iced::Renderer>| {
        let mut renderer = layout_capture::headless_renderer();
        let (text, pixels) = layout_capture::capture_text_and_pixels(
            &mut element,
            &mut renderer,
            &iced::Theme::Dark,
        );
        let size = text.size();
        pixels.region(Rectangle::new(iced::Point::new(0.0, 0.0), size))
    };
    for (name, toggle) in [
        (
            "Repeat",
            repeat_toggle as fn(bool) -> iced::widget::Button<'static, Message>,
        ),
        (
            "Shuffle",
            shuffle_toggle as fn(bool) -> iced::widget::Button<'static, Message>,
        ),
    ] {
        assert!(
            region_has_color(&glyphs(toggle(true).into()), lit),
            "the {name} toggle must paint its glyph lit while the flag is on"
        );
        assert!(
            !region_has_color(&glyphs(toggle(true).into()), engraved),
            "the {name} toggle's glyph must not read engraved while the flag is on"
        );
        assert!(
            region_has_color(&glyphs(toggle(false).into()), engraved),
            "the {name} toggle must paint its glyph engraved while the flag is off"
        );
        assert!(
            !region_has_color(&glyphs(toggle(false).into()), lit),
            "the {name} toggle's glyph must not read lit while the flag is off"
        );
    }
}

// The base skin's transport buttons are light metal with the glyph engraved dark:
// `winamp-2.x-stack.png` reads (189,198,198)/(173,181,181) faces against near-black
// glyphs, and the mockups agree — `docs/screenshots/player.png` reads (185,196,209)
// against (57,57,90). Sample the resting face through the pixel harness: it must read
// that light metal blue-gray, not the dark gray tile the old palette produced.
#[test]
fn transport_button_face_renders_light_metal() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element: Element<'_, Message, iced::Theme, iced::Renderer> =
        repeat_toggle(false).into();
    let (text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    // The left padding strip, clear of the 1px border and the glyphs: antialiased
    // text blends the label color into the face and can land on the other face's
    // color (see the sink test above).
    let size = text.size();
    let face = Rectangle::new(
        iced::Point::new(2.0, 2.0),
        Size::new(4.0, size.height - 4.0),
    );
    assert!(
        pixels.max_red_in(face) >= 150,
        "the transport button's resting face must read the light metal blue-gray, not a dark gray tile"
    );
}

// The Repeat face is icon-only, so the pulse of the value is the loop glyph:
// a font missing from the headless set measures no advance (`⟳` measured 0.0
// and painted nothing) and would render an empty face between the LED square
// and the pressed chrome. Measure the laid-out label: it must have a real
// advance and actually paint inside its bounds.
#[test]
fn repeat_face_glyph_measures_and_paints_the_loop_icon() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element: Element<'_, Message, iced::Theme, iced::Renderer> =
        repeat_toggle(false).into();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("↻");
    assert!(
        bounds.width >= 6.0,
        "the repeat loop glyph must lay out with a real advance, got width {}",
        bounds.width
    );
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    // Sample only the glyph's own laid-out bounds, clear of the bevels and
    // the button's shadow: everything there that is not the metal face is
    // glyph ink (including antialiased blends). A face that laid out with an
    // advance but painted nothing would leave the region all face.
    let region = pixels.region(bounds);
    assert!(
        region.len() >= 4,
        "the repeat face must lay out to a measurable area"
    );
    let face = [
        theme::button_face().r as u8,
        theme::button_face().g as u8,
        theme::button_face().b as u8,
        255,
    ];
    // The glyph bounds sit at the face's center, clear of the bevels, so
    // pixels that are neither the metal face nor the bevel colors are glyph
    // ink (including antialiased blends).
    let bevel = [
        theme::button_edge_light().r as u8,
        theme::button_edge_light().g as u8,
        theme::button_edge_light().b as u8,
        255,
    ];
    let press = [
        theme::button_face_pressed().r as u8,
        theme::button_face_pressed().g as u8,
        theme::button_face_pressed().b as u8,
        255,
    ];
    let count = region
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| **p != face && **p != bevel && **p != press)
        .count();
    assert!(
        count >= 4,
        "the repeat loop glyph must paint inside its bounds, {count} ink pixels of {}",
        region.len() / 4
    );
}

// The pinned face width is only honest if the label beside the LED square
// actually fits inside it: a label wider than the pin minus the padding, the
// LED square, and the gap overflows its budget and crowds the right bevel,
// and the whole point of the pin is that the face cannot reflow the row. A
// The Repeat and Shuffle faces are glyph-only square buttons, so the glyph's
// own advance at `GLYPH_SIZE` must fit the pin's content box (the pin minus
// iced's 20px side padding) and the laid-out glyph must end inside the right
// padding, not merely inside its advance budget: iced draws a label at its own
// advance even when the leftover box is narrower (the 92px Shuffle pin's `SHUFFLE`
// word, `BUGS-FIXED.md`).
#[test]
fn repeat_and_shuffle_glyphs_fit_their_pinned_faces() {
    let renderer = layout_capture::headless_renderer();
    for (glyph, width) in [("↻", REPEAT_WIDTH), ("⇄", SHUFFLE_WIDTH)] {
        let mut element: Element<'_, Message, iced::Theme, iced::Renderer> =
            iced::widget::Text::new(glyph)
                .font(theme::shape_font())
                .size(GLYPH_SIZE)
                .into();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(glyph);
        let budget = width - (2.0 * BUTTON_SIDE_PADDING);
        assert!(
            bounds.width <= budget,
            "the {glyph} glyph must fit the {width}px pinned face, got width {} over a {budget}px budget",
            bounds.width
        );
        assert!(
            bounds.height < 32.0,
            "the {glyph} glyph must stay on one line at {GLYPH_SIZE}, got height {}",
            bounds.height
        );
    }
    // The laid-out toggle face must also put the whole glyph inside its own
    // right padding, not just its intrinsic advance inside the budget.
    for (toggle, pin, glyph) in [
        (repeat_toggle(false), REPEAT_WIDTH, "↻"),
        (shuffle_toggle(false), SHUFFLE_WIDTH, "⇄"),
    ] {
        let mut element: Element<'_, Message, iced::Theme, iced::Renderer> = toggle.into();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(glyph);
        assert!(
            bounds.x + bounds.width <= pin - BUTTON_SIDE_PADDING + 0.01,
            "the {glyph} glyph must end inside the button's {BUTTON_SIDE_PADDING}px right padding: pin {pin}, run ends {}",
            bounds.x + bounds.width
        );
    }
}

// Part 2/4 of the pixel-font split gave the row's five glyph buttons the
// vendored Tiny5 shape face and their hover tooltips' words the Silkscreen
// letterform face at the on-grid 16px word size (12 left the system sans).
// A fixed-width button reports its content box rather than the text's own
// advance, so the faces are pinned through the same widgets shrunk to them:
// each probe carries exactly the `Text` the row's builders hand iced. The
// widths are the probed Tiny5 advances at `GLYPH_SIZE` (▶ 12.0 and ■ 15.0 at
// 24; the glyph button colors were pinned by the part 1/4 seam test), so a
// lost registration or a swapped family moves them.
#[test]
fn transport_glyph_buttons_draw_the_vendored_shape_face() {
    let renderer = layout_capture::headless_renderer();
    let spec = transport_glyphs().map(|(glyph, _, _, message)| (glyph, message));
    let widths = spec
        .into_iter()
        .map(|(glyph, message)| {
            let mut button: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
                iced::widget::Button::new(
                    iced::widget::Text::new(glyph)
                        .font(theme::shape_font())
                        .size(GLYPH_SIZE),
                )
                .on_press(message)
                .into();
            let capture = layout_capture::capture_text(&mut button, &renderer);
            let fragment = capture.find(glyph);
            fragment.width
        })
        .collect::<Vec<_>>();
    assert_eq!(widths, [24.0, 12.0, 12.0, 15.0, 24.0]);
}

#[test]
fn transport_tooltip_words_draw_the_silkscreen_face() {
    let renderer = layout_capture::headless_renderer();
    let words = transport_glyphs().map(|(_, word, _, _)| word.to_string());
    let labels: Vec<&str> = words.iter().map(String::as_str).collect();
    let widths: Vec<f32> = labels
        .iter()
        .map(|word| {
            let mut element: iced::Element<'_, (), iced::Theme, iced::Renderer> =
                iced::widget::Text::new(*word)
                    .size(16.0)
                    .font(theme::ui_font())
                    .into();
            let capture = layout_capture::capture_text(&mut element, &renderer);
            let fragment = capture.find(word);
            fragment.width
        })
        .collect::<Vec<_>>();
    // The bounds surface f32 rounding on the way out of the layout replay, so
    // the pins compare each width within a hundredth of a pixel.
    let expected = [90.0, 48.0, 58.0, 46.0, 48.0];
    for ((word, measured), face) in labels.iter().zip(widths.iter()).zip(expected) {
        assert!(
            (*measured - face).abs() < 0.01,
            "the tooltip words must draw in the vendored \
             Silkscreen face: {word} measured {measured}, Silkscreen pins {face}"
        );
    }
}

// The base skin's transport row carries volume and balance as grooved sliders:
// the sunken near-black groove and the chrome thumb, with no level tint on the
// rail (the tinted rails were this app's own invention, and the level tints now
// live only on the shade-mode volume slider). Sample the whole row through the
// pixel harness at the values whose old tints were exactly the palette's end
// stops — volume 0.5 painted `volume_slider_fill()` across both rail halves and
// balance 1.0 painted `eq_gain_high()` — and pin that the row paints neither,
// while the groove's near-black is present.
#[test]
fn transport_row_sliders_draw_the_neutral_groove_not_a_level_tint() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element: Element<'_, Message, iced::Theme, iced::Renderer> =
        view_transport_controls(0.5, 1.0, false, false, false, false);
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let size = pixels.size();
    let region = pixels.region(Rectangle::new(
        iced::Point::new(0.0, 0.0),
        Size::new(size.width as f32, size.height as f32),
    ));
    assert!(
        !region_has_color(&region, theme::volume_slider_fill()),
        "the transport row's volume slider must not paint the level tint's orange"
    );
    assert!(
        !region_has_color(&region, theme::eq_gain_high()),
        "the transport row's balance slider must not paint the level tint's red"
    );
    assert!(
        region_has_color(&region, theme::lcd_background()),
        "the transport row's sliders must paint the sunken groove's near-black rail"
    );
}
