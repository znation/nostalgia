use super::*;

// The slider specs are literals iced exposes no way to read back, so they
// are named constants the builders consume and these tests pin. The
// important one is the tie to the shared-state clamp: each slider's range
// must equal the range its state clamp stores. A slider bound the clamp
// moves means the thumb cannot reach the stored extreme; a bound the clamp
// accepts but the slider cannot reach leaves part of the scale unusable.

// The response curve's trace segments among the captured containers: the ones
// exactly `RESPONSE_CURVE_LINE_HEIGHT` tall.
fn curve_segments(captured: &CapturedContainers) -> Vec<Rectangle> {
    captured
        .0
        .iter()
        .filter(|bounds| bounds.height == RESPONSE_CURVE_LINE_HEIGHT)
        .copied()
        .collect()
}

// A left press on a dB scale label must publish the set-all message with that
// label's gain, and nothing else.
#[test]
fn pressing_a_db_scale_label_sets_every_band_to_its_gain() {
    for (label, gain) in [
        ("+12 DB", GAIN_MAX_DB),
        ("0 DB", 0.0),
        ("-12 DB", GAIN_MIN_DB),
    ] {
        let mut renderer = layout_capture::headless_renderer();
        let mut element = view_equalizer(true, false, 0.0, &[0.0; BAND_COUNT], None);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let text = capture.find(label);
        let messages = layout_capture::publish_at(
            element,
            &mut renderer,
            &[iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                iced::mouse::Button::Left,
            ))],
            iced::Point::new(text.center_x(), text.center_y()),
        );
        let sent: Vec<f32> = messages
            .iter()
            .filter_map(|message| match message {
                Message::EqBandsSetAll(g) => Some(*g),
                _ => None,
            })
            .collect();
        assert_eq!(sent, vec![gain], "a press on {label}: {messages:?}");
    }
}

// The equalizer's wheel messages carry the same vertical sign as the volume
// wheel and name the slider they came from: the preamp, or the exact band
// index, including a no-op zero roll.
#[test]
fn equalizer_wheel_messages_map_the_roll_direction_and_band() {
    use iced::mouse::ScrollDelta::{Lines, Pixels};

    for (delta, expected) in [
        (Lines { x: 0.0, y: 2.0 }, 1.0),
        (Pixels { x: 0.0, y: -90.0 }, -1.0),
        (Lines { x: 7.0, y: 0.0 }, 0.0),
        (
            Pixels {
                x: 0.0,
                y: f32::NAN,
            },
            0.0,
        ),
    ] {
        match eq_preamp_wheel_message(delta) {
            Message::EqPreampWheel(direction) => assert_eq!(direction, expected),
            other => panic!("expected a preamp wheel message, got {other:?}"),
        }
        match eq_band_wheel_message(3, delta) {
            Message::EqBandWheel(index, direction) => {
                assert_eq!(index, 3);
                assert_eq!(direction, expected);
            }
            other => panic!("expected a band wheel message, got {other:?}"),
        }
    }
}

// The mockup draws the preamp as a vertical slider in the band row with a dB
// scale beside it, not as a horizontal slider above the curve. Lay out the
// real panel and pin the scale's top-to-bottom order, the preamp label's
// baseline sharing the band labels' row, and the scale sitting left of the
// first band.
#[test]
fn equalizer_preamp_and_db_scale_sit_left_of_the_band_sliders() {
    let bands = [0.0; BAND_COUNT];
    let mut element = view_equalizer(false, false, 0.0, &bands, None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

    let plus_twelve = capture.find("+12 DB");
    let zero = capture.find("0 DB");
    let minus_twelve = capture.find("-12 DB");
    assert!(
        plus_twelve.y < zero.y && zero.y < minus_twelve.y,
        "the dB scale reads top to bottom: +12 {:?}, 0 {:?}, -12 {:?}",
        plus_twelve.y,
        zero.y,
        minus_twelve.y
    );
    assert!(
        minus_twelve.y - plus_twelve.y <= EQ_SLIDER_HEIGHT,
        "the dB scale fits one slider's height: +12 {:?}, -12 {:?}",
        plus_twelve.y,
        minus_twelve.y
    );

    let preamp = capture.find("Preamp");
    let first_frequency = capture.find(BAND_FREQUENCIES[0]);
    assert!(
        (preamp.y - first_frequency.y).abs() <= 0.5,
        "the preamp label sits in the band row: {preamp:?} vs {first_frequency:?}"
    );

    for scale in [plus_twelve, zero, minus_twelve] {
        assert!(
            scale.x + scale.width <= first_frequency.x,
            "the dB scale sits left of the first band: {scale:?} vs {first_frequency:?}"
        );
    }

    // The curve now shares the band row's left edge instead of starting over
    // the preamp and scale, so its first column must sit on the first band.
    let renderer = layout_capture::headless_renderer();
    let mut containers = CapturedContainers::default();
    layout_capture::operate(&mut element, &renderer, &mut containers);
    let first_segment = curve_segments(&containers)
        .into_iter()
        .min_by(|left, right| left.x.total_cmp(&right.x))
        .expect("the curve draws a segment");
    assert!(
        (first_segment.x - first_frequency.x).abs() <= 0.5,
        "the curve starts at the first band: {first_segment:?} vs {first_frequency:?}"
    );
}

// The ten band labels are the equalizer's only frequency readout: when a
// pair touches, two frequencies read as one number (`1703106001K`). This was
// confirmed only from a captured window, so lay the panel out with the
// headless tiny-skia renderer — which measures text for real — and require a
// visible gap between every pair of neighboring labels.
#[test]
fn equalizer_band_labels_leave_a_gap_between_frequencies() {
    let bands = [0.0; BAND_COUNT];
    let mut element = view_equalizer(false, false, 0.0, &bands, None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

    let bounds: Vec<(&str, Rectangle)> = BAND_FREQUENCIES
        .iter()
        .map(|frequency| (*frequency, capture.find(frequency)))
        .collect();
    for pair in bounds.windows(2) {
        let (left_label, left) = pair[0];
        let (right_label, right) = pair[1];
        assert!(
            left.x + left.width + 1.0 <= right.x,
            "{left_label} and {right_label} labels touch: {:?}",
            capture.fragments()
        );
    }
}

// The response curve is the panel's only readout of the whole stored shape,
// so its pure offset helper must trace the same gains the sliders show: flat
// in the middle, the extremes at the plot's edges, and eased between the ten
// bands. Pin the exact values, the endpoint correspondence, the eased span,
// and the two degenerate column counts.
#[test]
fn response_curve_offsets_follow_the_band_gains() {
    assert!(
        response_curve_offsets(&[0.0; BAND_COUNT], 0).is_empty(),
        "no columns means no segments"
    );
    assert_eq!(
        response_curve_offsets(&[0.0; BAND_COUNT], 1),
        vec![0.5],
        "one column sits on the first band instead of dividing by zero"
    );

    let flat = response_curve_offsets(&[0.0; BAND_COUNT], RESPONSE_CURVE_COLUMNS);
    assert_eq!(flat.len(), RESPONSE_CURVE_COLUMNS);
    assert!(
        flat.iter().all(|offset| *offset == 0.5),
        "a flat curve is centered: {flat:?}"
    );
    assert!(
        response_curve_offsets(&[GAIN_MIN_DB; BAND_COUNT], RESPONSE_CURVE_COLUMNS)
            .iter()
            .all(|offset| *offset == 0.0),
        "all-min gains sit on the plot's bottom edge"
    );
    assert!(
        response_curve_offsets(&[GAIN_MAX_DB; BAND_COUNT], RESPONSE_CURVE_COLUMNS)
            .iter()
            .all(|offset| *offset == 1.0),
        "all-max gains sit on the plot's top edge"
    );

    let mut ramp = [0.0; BAND_COUNT];
    ramp[0] = GAIN_MIN_DB;
    ramp[BAND_COUNT - 1] = GAIN_MAX_DB;
    let endpoints = response_curve_offsets(&ramp, RESPONSE_CURVE_COLUMNS);
    assert_eq!(
        endpoints.first().copied(),
        Some((clamp_gain(GAIN_MIN_DB) - GAIN_MIN_DB) / (GAIN_MAX_DB - GAIN_MIN_DB))
    );
    assert_eq!(
        endpoints.last().copied(),
        Some((clamp_gain(GAIN_MAX_DB) - GAIN_MIN_DB) / (GAIN_MAX_DB - GAIN_MIN_DB))
    );

    let three = response_curve_offsets(&ramp, 3);
    assert_eq!(
        three,
        vec![0.0, 0.5, 1.0],
        "columns interpolate between bands"
    );

    let mut ease_curve = [0.0; BAND_COUNT];
    ease_curve[4] = GAIN_MIN_DB;
    ease_curve[5] = GAIN_MAX_DB;
    let eased = response_curve_offsets(&ease_curve, (BAND_COUNT - 1) * 4 + 1);
    for (index, gain) in ease_curve.iter().enumerate() {
        assert_eq!(
            eased[index * 4],
            (clamp_gain(*gain) - GAIN_MIN_DB) / (GAIN_MAX_DB - GAIN_MIN_DB),
            "column {} still sits exactly on band {index}'s gain",
            index * 4
        );
    }
    assert_eq!(
        &eased[17..=19],
        &[0.15625, 0.5, 0.84375],
        "the span between bands 4 and 5 is eased, not linear"
    );
    assert!(
        eased.iter().all(|offset| (0.0..=1.0).contains(offset)),
        "a full-span rise stays inside the plot: {eased:?}"
    );
}

// Lay the curve row out under the null renderer: it must keep its fixed
// height for any curve and draw exactly one green segment per column, first
// column at the bottom and last at the top for a rising curve. The zero-offset
// first column is the one iced would silently drop if it were `Fixed(0.0)`.
#[test]
fn response_curve_row_keeps_its_height_and_draws_one_segment_per_column() {
    let mut bands = [0.0; BAND_COUNT];
    bands[0] = GAIN_MIN_DB;
    bands[BAND_COUNT - 1] = GAIN_MAX_DB;
    let mut element: iced::Element<'_, Message, iced::Theme, ()> = response_curve_row(&bands);
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &());
    assert_eq!(node.bounds().height, RESPONSE_CURVE_HEIGHT);

    let mut captured = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &(), &mut tree, &node, &mut captured);
    let segments = curve_segments(&captured);
    assert_eq!(
        segments.len(),
        RESPONSE_CURVE_COLUMNS,
        "one segment per column, including the zero-offset first column"
    );
    let first = segments[0];
    let last = segments[segments.len() - 1];
    assert_eq!(
        first.y + first.height,
        RESPONSE_CURVE_HEIGHT,
        "the first band's minimum gain draws on the bottom edge: {first:?}"
    );
    assert_eq!(
        last.y, 0.0,
        "the last band's maximum gain draws on the top edge: {last:?}"
    );

    // The mockup's flat preset: every segment stays on the plot's midline.
    let mut flat_element: iced::Element<'_, Message, iced::Theme, ()> =
        response_curve_row(&[0.0; BAND_COUNT]);
    let mut flat_captured = CapturedContainers::default();
    layout_capture::operate(&mut flat_element, &(), &mut flat_captured);
    let flat_segments = curve_segments(&flat_captured);
    assert_eq!(flat_segments.len(), RESPONSE_CURVE_COLUMNS);
    let midline = (RESPONSE_CURVE_HEIGHT - RESPONSE_CURVE_LINE_HEIGHT) / 2.0;
    assert!(
        flat_segments.iter().all(|segment| segment.y == midline),
        "a flat curve draws a centered line: {flat_segments:?}"
    );
}

// The plot carries a dim reference grid behind the bright trace: a dotted
// line on the 0 dB midline and one full-height marker per band. Lay out a
// shaped curve to pin the guide's geometry, then render it to check the dim
// guide and the trace's draw order in pixels.
#[test]
fn response_curve_guide_draws_the_zero_db_line_and_band_markers_behind_the_trace() {
    let mut bands = [0.0; BAND_COUNT];
    for gain in &mut bands[..BAND_COUNT / 2] {
        *gain = GAIN_MIN_DB;
    }
    for gain in &mut bands[BAND_COUNT / 2..] {
        *gain = GAIN_MAX_DB;
    }

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        response_curve_row(&bands);
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &renderer);
    assert_eq!(node.bounds().height, RESPONSE_CURVE_HEIGHT);

    let mut captured = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &renderer, &mut tree, &node, &mut captured);
    let dots: Vec<Rectangle> = captured
        .0
        .iter()
        .filter(|bounds| {
            bounds.width == RESPONSE_CURVE_GUIDE_THICKNESS
                && bounds.height == RESPONSE_CURVE_GUIDE_THICKNESS
        })
        .copied()
        .collect();
    assert_eq!(
        dots.len(),
        RESPONSE_CURVE_COLUMNS,
        "one guide dot per column"
    );
    let markers: Vec<Rectangle> = captured
        .0
        .iter()
        .filter(|bounds| {
            bounds.width == RESPONSE_CURVE_GUIDE_THICKNESS && bounds.height == RESPONSE_CURVE_HEIGHT
        })
        .copied()
        .collect();
    assert_eq!(markers.len(), BAND_COUNT, "one full-height marker per band");

    let plot = node.bounds();
    let midline = plot.y + RESPONSE_CURVE_HEIGHT / 2.0;
    assert!(
        dots.iter()
            .all(|dot| (dot.y + dot.height / 2.0 - midline).abs() <= 1.0),
        "every guide dot centers on the 0 dB midline: {dots:?}"
    );

    let first = markers[0];
    let last = markers[BAND_COUNT - 1];
    assert_eq!(first.x, plot.x, "the first marker sits on the left edge");
    // The marker gaps divide the plot's leftover width by nine, which the
    // pinned `BAND_ROW_WIDTH` leaves non-integer (444/9 = 49.33 px), so the
    // last marker's right edge lands within float rounding of the plot's right
    // edge rather than exactly on it — the same half-pixel pin the even-spacing
    // loop below uses.
    assert!(
        (last.x + last.width - (plot.x + plot.width)).abs() <= 0.5,
        "the last marker sits on the right edge: {:?} vs {plot:?}",
        last
    );
    let step = (last.x - first.x) / (BAND_COUNT - 1) as f32;
    for (index, marker) in markers.iter().enumerate() {
        let expected = first.x + step * index as f32;
        assert!(
            (marker.x - expected).abs() <= 0.5,
            "markers must be evenly spaced: marker {index} at {}, expected {expected}",
            marker.x
        );
    }

    let (_, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let marker_top = Rectangle {
        x: markers[0].x,
        y: plot.y,
        width: RESPONSE_CURVE_GUIDE_THICKNESS,
        height: 4.0,
    };
    let background_top = Rectangle {
        x: markers[0].x + 40.0,
        y: plot.y,
        width: RESPONSE_CURVE_GUIDE_THICKNESS,
        height: 4.0,
    };
    let marker_green = pixels.max_green_in(marker_top);
    let background_green = pixels.max_green_in(background_top);
    assert!(
        marker_green > background_green,
        "a band marker must stand out from the background: marker green {marker_green}, \
         background green {background_green}"
    );

    let trace = Rectangle {
        x: plot.x,
        y: plot.y + RESPONSE_CURVE_HEIGHT - RESPONSE_CURVE_LINE_HEIGHT,
        width: 8.0,
        height: RESPONSE_CURVE_LINE_HEIGHT,
    };
    let trace_green = pixels.max_green_in(trace);
    let dot_green = pixels.max_green_in(dots[0]);
    assert!(
        trace_green > dot_green,
        "the trace must be brighter than the dim guide: trace green {trace_green}, \
         guide green {dot_green}"
    );

    let mut flat_element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        response_curve_row(&[0.0; BAND_COUNT]);
    let (_, flat_pixels) = layout_capture::capture_text_and_pixels(
        &mut flat_element,
        &mut renderer,
        &iced::Theme::Dark,
    );
    // Sample the guide dot itself, not a strip around it: a guide drawn over
    // the trace would dim the dot's pixels, while a trace drawn last paints
    // them at the trace's full brightness.
    let flat_green = flat_pixels.max_green_in(dots[0]);
    assert!(
        flat_green >= trace_green,
        "a flat curve's trace must cover the guide: flat green {flat_green}, trace green \
         {trace_green}, guide green {dot_green}"
    );
}

// The curve row is cached by the band gains it plots: an unchanged curve
// reuses the built trace, guide, and markers and their resolved layout, while
// a gain change rebuilds them. The main window is rebuilt on every message —
// the position and marquee polls included — so an uncached row would rebuild
// the 64 trace columns and guide dots for messages that cannot move them.
#[test]
fn response_curve_row_reuses_its_layout_until_the_bands_change() {
    fn row(first_gain: f32) -> iced::Element<'static, Message, iced::Theme, ()> {
        let mut bands = [0.0; BAND_COUNT];
        bands[0] = first_gain;
        response_curve_row(&bands)
    }

    let before = layout_computation_count();
    let mut first = row(0.0);
    let mut tree = Tree::new(first.as_widget());
    let _ = first
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        1,
        "the first view lays the row out once"
    );

    let mut same = row(0.0);
    tree.diff(same.as_widget());
    let _ = same
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        1,
        "unchanged bands reuse the row's resolved layout"
    );

    let mut changed = row(GAIN_MAX_DB);
    tree.diff(changed.as_widget());
    let _ = changed
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        2,
        "a band change rebuilds the row"
    );
}

// The base skin's EQ sliders are dark sunken grooves with blocky chrome
// thumbs: the groove carries no gain tint, so a boosted band paints no
// colored rail. With the preamp and every band at full boost, the old
// tint drew the hot red-orange stop down each rail; the panel must now
// draw no red-ish pixel while the green trace still draws.
#[test]
fn equalizer_sliders_draw_neutral_grooves_not_gain_tints() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_equalizer(false, false, GAIN_MAX_DB, &[GAIN_MAX_DB; BAND_COUNT], None);
    let (capture, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let size = capture.size();
    let region = pixels.region(Rectangle::new(
        iced::Point::new(0.0, 0.0),
        Size::new(size.width, size.height),
    ));
    let mut tinted = 0;
    let mut traced = 0;
    for chunk in region.as_chunks::<4>().0 {
        let (r, g, b) = (chunk[0] as i32, chunk[1] as i32, chunk[2] as i32);
        if r > 200 && g < 100 && b < 100 {
            tinted += 1;
        }
        if g > 150 && r < 100 && b < 100 {
            traced += 1;
        }
    }
    assert_eq!(tinted, 0, "no gain-tinted rail pixel may draw");
    assert!(traced > 0, "the green response curve must still draw");
}

// The palette still carries the three gain-tint stops the removed band tint
// drew — green at full cut, yellow at flat, red-orange at full boost — and
// the level sliders still tint by volume, but no equalizer rail may read
// them. Flat and full boost pin the two stops no other element of the panel
// draws (the third, the cut green, is the response curve's own `lcd_green`,
// so the trace would mask it here): a revert to gain-tinted rails paints
// every band and the preamp with exactly its own stop, and this test fails
// on it in both states. The curve check keeps an empty capture from passing
// vacuously.
#[test]
fn eq_rails_draw_no_gain_tint_stop_at_flat_or_full_boost() {
    let mut renderer = layout_capture::headless_renderer();
    for (state, gain) in [("flat", 0.0), ("full boost", GAIN_MAX_DB)] {
        let mut element = view_equalizer(false, false, gain, &[gain; BAND_COUNT], None);
        let (capture, pixels) = layout_capture::capture_text_and_pixels(
            &mut element,
            &mut renderer,
            &iced::Theme::Dark,
        );
        let size = capture.size();
        let region = pixels.region(Rectangle::new(
            iced::Point::new(0.0, 0.0),
            Size::new(size.width, size.height),
        ));
        assert!(
            region_has_color(&region, theme::lcd_green()),
            "the {state} panel must still draw its response curve"
        );
        for stop in [theme::colors().eq_gain_mid, theme::eq_gain_high()] {
            assert!(
                !region_has_color(&region, stop),
                "the {state} panel drew the tint stop {stop:?}: the grooves must stay untinted"
            );
        }
    }
}

// The base skin's EQ and AUTO buttons carry the plain `EQ` and `AUTO`
// labels in either state; the on/off state lives in the sunken chrome,
// not in a `: On`/`: Off` suffix on the word.
#[test]
fn eq_and_auto_buttons_draw_plain_labels_in_both_states() {
    for (enabled, auto) in [(false, false), (true, true), (false, true), (true, false)] {
        let mut element = view_equalizer(enabled, auto, 0.0, &[0.0; BAND_COUNT], None);
        let capture =
            layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
        let texts: Vec<&str> = capture.texts().collect();
        assert!(
            texts.contains(&EQ_LABEL),
            "the panel must draw the plain EQ button: {texts:?}"
        );
        assert!(
            texts.contains(&AUTO_LABEL),
            "the panel must draw the plain AUTO button: {texts:?}"
        );
        for stale in ["EQ: On", "EQ: Off", "AUTO: On", "AUTO: Off"] {
            assert!(
                !texts.contains(&stale),
                "the {stale} state suffix must not draw: {texts:?}"
            );
        }

        // The AUTO label draws one unwrapped line inside the pinned face:
        // Silkscreen's `AUTO` advances 46.0 at 16, so the button's width pin
        // (46 + the 20 px horizontal padding = 66) must leave the label at its
        // natural width — a narrower box reports the clamped content width
        // instead, which is what this pin catches.
        let auto_rect = capture.find(AUTO_LABEL);
        assert!(
            (auto_rect.width - 46.0).abs() < 0.01,
            "the AUTO label must draw one unwrapped line in the fixed button: {auto_rect:?}"
        );

        if auto {
            // A press on the on state's button still publishes the toggle.
            let mut renderer = layout_capture::headless_renderer();
            let messages = layout_capture::click_at(
                element,
                &mut renderer,
                iced::Point::new(auto_rect.center_x(), auto_rect.center_y()),
            );
            assert_eq!(
                messages
                    .iter()
                    .filter(|message| matches!(message, Message::ToggleEqAuto))
                    .count(),
                1,
                "a press on AUTO must publish one toggle: {messages:?}"
            );
        }
    }
}

// Classic Winamp names a hand-tuned curve `Custom` rather than showing an
// empty pick list. Lay out the real panel for both states and compare its
// closed preset field pixel for pixel with the same header row rendered for the
// expected label: the helper alone cannot prove the panel uses it, and iced
// paints the closed label straight through the renderer rather than as a text
// operation.
#[test]
fn equalizer_pick_list_shows_custom_for_a_hand_tuned_curve() {
    assert_eq!(preset_pick_list_label(None), "Custom");
    assert_eq!(preset_pick_list_label(None), CUSTOM_PRESET_LABEL);
    assert_eq!(preset_pick_list_label(Some(PRESETS[0])), PRESETS[0].name);
    assert_ne!(
        preset_pick_list_label(Some(PRESETS[0])),
        CUSTOM_PRESET_LABEL
    );

    for preset in [None, Some(PRESETS[0])] {
        let mut renderer = layout_capture::headless_renderer();
        let mut element = view_equalizer(false, false, 0.0, &[0.0; BAND_COUNT], preset);
        let (capture, pixels) = layout_capture::capture_text_and_pixels(
            &mut element,
            &mut renderer,
            &iced::Theme::Dark,
        );
        let (expected, expected_pixels) = reference_header_row(preset_pick_list_label(preset));
        let button = capture.find(EQ_LABEL);
        let expected_button = expected.find(EQ_LABEL);
        // Skip the panel's top bevel row and the row's fractional bottom
        // edge, then compare the rest of the header row, including the closed
        // pick list, pixel for pixel.
        let region = iced::Rectangle {
            x: expected_button.x,
            y: 1.0,
            width: expected.size().width.floor() - expected_button.x,
            height: expected.size().height.floor() - 1.0,
        };
        let panel_region = iced::Rectangle {
            x: region.x + button.x - expected_button.x,
            y: region.y + button.y - expected_button.y,
            ..region
        };
        assert_eq!(
            pixels.region(panel_region),
            expected_pixels.region(region),
            "the panel must draw {preset:?}'s closed pick-list label"
        );

        if preset.is_none() {
            let (_, none_pixels) = reference_header_row("(none)");
            assert_ne!(
                pixels.region(panel_region),
                none_pixels.region(region),
                "the hand-tuned curve must not draw the old empty-list placeholder"
            );
        }
    }
}

/// Renders the header row `view_equalizer` builds — the EQ button, its spacer,
/// the AUTO button, and the closed preset field — so its pixels can be compared
/// with the real panel's row for a given field label.
fn reference_header_row(
    field_label: &str,
) -> (layout_capture::TextCapture, layout_capture::PixelCapture) {
    // The reference row must build the same closed preset field the real panel
    // does: the same sunken-well button carrying the expected label as its
    // text, in the same 16-px pixel font.
    let mut element: iced::Element<'static, Message> = iced::widget::Row::new()
        .push(toggle_button(
            EQ_LABEL,
            theme::ui_font(),
            Message::ToggleEqualizer,
            false,
        ))
        .push(spacer(8.0))
        .push(fixed_width_button(
            AUTO_LABEL,
            AUTO_BUTTON_WIDTH,
            theme::ui_font(),
            Message::ToggleEqAuto,
        ))
        .push(spacer(8.0))
        .push(
            iced::widget::Button::new(
                iced::widget::Text::new(field_label.to_string())
                    .font(theme::ui_font())
                    .size(16.0),
            )
            .on_press(Message::ToggleEqPresetMenu)
            .style(|_theme, _status| style::eq_preset_field_button_style()),
        )
        .into();
    let mut renderer = layout_capture::headless_renderer();
    layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark)
}

// A press on the closed preset field opens the preset menu: the field's
// button publishes one ToggleEqPresetMenu and nothing else.
#[test]
fn pressing_the_preset_field_opens_the_preset_menu() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_equalizer(false, false, 0.0, &[0.0; BAND_COUNT], None);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let point = capture.find(CUSTOM_PRESET_LABEL);
    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(point.center_x(), point.center_y()),
    );
    assert_eq!(
        1,
        messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleEqPresetMenu))
            .count(),
        "a press on the field must open the preset menu: {messages:?}"
    );
}

// The preset menu overlay draws the tape heading and one row per choice —
// the save row, the rename and delete rows while a custom is applied, the
// built-ins, and the saved customs — and each row's press publishes that
// choice, the same message the keyboard activation dispatches. The backdrop
// press closes the menu with one toggle and no choice.
#[test]
fn eq_preset_menu_overlay_draws_every_choice_row_and_publishes_picks() {
    let custom = CustomPreset::from_curve(String::from("Very Fuzzed"), 0.0, [0.0; BAND_COUNT]);
    let choices = preset_choices(std::slice::from_ref(&custom), true);
    let mut renderer = layout_capture::headless_renderer();
    let mut element = super::super::view_eq_preset_menu_overlay(fill_base(), &choices, 0);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&"EQ PRESET"),
        "the menu must draw its heading: {texts:?}"
    );
    for choice in &choices {
        let label = choice.to_string();
        assert!(
            texts.iter().any(|text| *text == label),
            "the menu must draw {label:?}: {texts:?}"
        );
    }
    assert_eq!(
        choices.len() + 1,
        texts.len(),
        "the menu drew rows beyond its choice list"
    );

    let save_label = choices[0].to_string();
    let messages = click_text(
        super::super::view_eq_preset_menu_overlay(fill_base(), &choices, 0),
        &mut renderer,
        &save_label,
    );
    assert_eq!(
        1,
        messages
            .iter()
            .filter(|message| matches!(message, Message::EqPresetSelected(choice) if *choice == choices[0]))
            .count(),
        "a press on the save row must publish the save choice: {messages:?}"
    );

    let messages = click_text(
        super::super::view_eq_preset_menu_overlay(fill_base(), &choices, 0),
        &mut renderer,
        "BACKDROP",
    );
    assert_eq!(
        1,
        messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleEqPresetMenu))
            .count(),
        "the backdrop must close the menu with one toggle: {messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, Message::EqPresetSelected(..))),
        "the backdrop must not pick a choice: {messages:?}"
    );
}

// The pick list's items are rebuilt every refresh: the `Save preset…` row
// first, then the built-ins in [`PRESETS`] order, then the saved customs in
// stored order — so a moment-old name is offered the moment it is saved. No
// saved custom is applied here, so no `Rename preset…` row appears.
#[test]
fn preset_choices_list_save_then_the_builtins_then_the_saved_customs() {
    let custom = CustomPreset::from_curve(String::from("Very Fuzzed"), 0.0, [0.0; BAND_COUNT]);
    let choices = preset_choices(std::slice::from_ref(&custom), false);
    assert_eq!(choices.len(), PRESETS.len() + 2);
    assert_eq!(choices[0], PresetChoice::Save);
    for (choice, preset) in choices[1..].iter().zip(PRESETS.iter()) {
        assert_eq!(choice, &PresetChoice::BuiltIn(*preset));
    }
    assert_eq!(
        choices[PRESETS.len() + 1],
        PresetChoice::Custom(custom),
        "the saved customs must follow the built-ins in stored order"
    );
}

// The items stay within one refresh-built `Vec` even when no custom is
// saved, so a fresh launch offers the save row and built-ins only.
#[test]
fn preset_choices_without_customs_is_just_save_then_the_builtins() {
    let choices = preset_choices(&[], false);
    assert_eq!(choices.len(), PRESETS.len() + 1);
    assert_eq!(choices[0], PresetChoice::Save);
}

// The rename row sits immediately after the save row, and only while a saved
// custom is applied: a built-in or hand-tuned curve leaves it out.
#[test]
fn preset_choices_offer_rename_only_with_an_applied_custom() {
    let custom = CustomPreset::from_curve(String::from("Very Fuzzed"), 0.0, [0.0; BAND_COUNT]);
    let customs = std::slice::from_ref(&custom);

    let without = preset_choices(customs, false);
    assert_eq!(without[0], PresetChoice::Save);
    assert!(!without.contains(&PresetChoice::Rename));
    assert_eq!(without[1], PresetChoice::BuiltIn(PRESETS[0]));

    let with = preset_choices(customs, true);
    assert_eq!(with[0], PresetChoice::Save);
    assert_eq!(with[1], PresetChoice::Rename);
    assert_eq!(with[2], PresetChoice::Delete);
    assert_eq!(with[3], PresetChoice::BuiltIn(PRESETS[0]));
    assert_eq!(with[with.len() - 1], PresetChoice::Custom(custom));
}

// The delete row follows the rename row, and only while a saved custom is
// applied: a built-in or hand-tuned curve leaves it out.
#[test]
fn preset_choices_offer_delete_only_with_an_applied_custom() {
    let custom = CustomPreset::from_curve(String::from("Very Fuzzed"), 0.0, [0.0; BAND_COUNT]);
    let customs = std::slice::from_ref(&custom);

    let without = preset_choices(customs, false);
    assert!(!without.contains(&PresetChoice::Delete));
    assert_eq!(without.len(), PRESETS.len() + 2);

    let with = preset_choices(customs, true);
    assert_eq!(with.len(), PRESETS.len() + 4);
    assert_eq!(with[1], PresetChoice::Rename);
    assert_eq!(with[2], PresetChoice::Delete);
    assert_eq!(with[3], PresetChoice::BuiltIn(PRESETS[0]));
}

#[test]
fn equalizer_panel_constructs_for_both_states_and_gain_endpoints() {
    // `view()` passes the shared EQ flag, preamp, and band array straight
    // through, so build the panel for both on/off states and every gain
    // the update arms can store: the range endpoints and flat. iced
    // `Element`s expose no tree introspection, so the observable contract
    // is that the builder constructs its ten-slider tree without
    // panicking over the input space the app produces.
    for enabled in [false, true] {
        for gain in [GAIN_MIN_DB, 0.0, GAIN_MAX_DB] {
            for preset in [None, Some(PRESETS[0])] {
                let bands = [gain; BAND_COUNT];
                let _panel = view_equalizer(enabled, false, gain, &bands, preset);
            }
        }
    }
}

// The equalizer twin: every preamp and band slider spans
// `GAIN_MIN_DB..=GAIN_MAX_DB` and must equal the range `clamp_gain`
// stores, so a drag to either end lands exactly on the stored extreme.
#[test]
fn equalizer_slider_spec_matches_the_gain_clamp_and_steps_whole_decibels() {
    assert_slider_range_matches_clamp(clamp_gain, GAIN_MIN_DB, GAIN_MAX_DB, EQ_STEP);

    assert_eq!(EQ_STEP, 1.0);
}

// The EQ and AUTO buttons sink while on, like Repeat and Shuffle: the on button draws the pressed
// face at rest and the off button the raised face.
#[test]
fn eq_and_auto_toggles_sink_while_on() {
    let mut renderer = layout_capture::headless_renderer();
    let mut faces = |mut element: Element<'_, Message, iced::Theme, iced::Renderer>| {
        let (text, pixels) = layout_capture::capture_text_and_pixels(
            &mut element,
            &mut renderer,
            &iced::Theme::Dark,
        );
        // Sample the left padding strip, clear of the border and the glyphs.
        let size = text.size();
        let region = pixels.region(Rectangle::new(
            iced::Point::new(2.0, 2.0),
            Size::new(4.0, size.height - 4.0),
        ));
        (
            region_has_color(&region, theme::button_face_pressed()),
            region_has_color(&region, theme::button_face()),
        )
    };
    for (name, on, off) in [
        ("EQ", eq_toggle(true), eq_toggle(false)),
        ("AUTO", auto_toggle(true), auto_toggle(false)),
    ] {
        assert_eq!(faces(on.into()), (true, false), "{name} on must sink");
        assert_eq!(
            faces(off.into()),
            (false, true),
            "{name} off must stay raised"
        );
    }
}

// The classic EQ names the applied curve in a small sunken well that opens a
// menu when pressed — not a raised combo box. The closed field must therefore
// carry the dark `theme::lcd_background()` well inside the header band, the
// strip strictly above the response curve (whose own dark plot sits lower);
// the old flat-chrome field drew no dark pixel up there.
#[test]
fn preset_field_is_a_sunken_dark_well_in_the_header_band() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_equalizer(false, false, 0.0, &[0.0; BAND_COUNT], None);
    let (capture, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);

    // The header band ends where the response curve begins: the dB scale's
    // top label sits at the slider row's top, which is the curve's bottom.
    let curve_top = capture.find("+12 DB").y - RESPONSE_CURVE_HEIGHT;
    let size = capture.size();
    let band = pixels.region(Rectangle::new(
        iced::Point::new(0.0, 0.0),
        Size::new(size.width, curve_top),
    ));
    assert!(
        region_has_color(&band, theme::lcd_background()),
        "the closed preset field must be a dark sunken well in the header band"
    );
}

// Records every container's bounds under its widget id, so a test can read a
// laid-out column's bounds through the test-only ids the band sliders carry
// (`eq_band_slider_id`) without walking the widget tree.
#[derive(Default)]
struct IdBounds(Vec<(String, Rectangle)>);

impl Operation for IdBounds {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if let Some(id) = id {
            self.0.push((format!("{id:?}"), bounds));
        }
    }
}

// The response curve and the band row under it must share one x-range: every
// band guide lands on its slider, and the curve ends where the band row ends.
// The curve used to report a `Length::Fill` width — iced's `Column::push`
// turns that hint into a Fill column that stretched to the panel's width —
// while the band row hugged the left, so the guides fell off the sliders and
// the curve's right side hung over empty panel. Lay the real panel out and pin
// the two ranges together, then every band guide over its own band column.
#[test]
fn response_curve_spans_exactly_the_band_row_underneath_it() {
    let mut element = view_equalizer(false, false, 0.0, &[0.0; BAND_COUNT], None);
    let renderer = layout_capture::headless_renderer();
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &renderer);

    let mut columns = IdBounds::default();
    layout_capture::apply_operation(&mut element, &renderer, &mut tree, &node, &mut columns);
    let mut containers = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &renderer, &mut tree, &node, &mut containers);

    let band_column = |index: usize| -> Rectangle {
        let id = eq_band_slider_id(index);
        columns
            .0
            .iter()
            .find(|(found, _)| found.contains(&id))
            .map(|(_, bounds)| *bounds)
            .unwrap_or_else(|| panic!("the laid-out band {index} column carries its test id"))
    };
    let first = band_column(0);
    let last = band_column(BAND_COUNT - 1);

    let segments = curve_segments(&containers);
    let curve_left = segments
        .iter()
        .map(|segment| segment.x)
        .fold(f32::MAX, f32::min);
    let curve_right = segments
        .iter()
        .map(|segment| segment.x + segment.width)
        .fold(f32::MIN, f32::max);

    assert!(
        (curve_left - first.x).abs() <= 0.5,
        "the curve starts on the first band column: {curve_left} vs {first:?}"
    );
    assert!(
        (curve_right - (last.x + last.width)).abs() <= 0.5,
        "the curve ends on the last band column, not past the row: {curve_right} vs {:?}",
        last.x + last.width
    );
    assert!(
        (curve_right - curve_left - BAND_ROW_WIDTH).abs() <= 0.5,
        "the curve's plot is the band row's pinned width: {} vs {BAND_ROW_WIDTH}",
        curve_right - curve_left
    );

    // Every band guide sits over its own band's slider column: the guides are
    // the 1-px-wide, full-height marker containers, evenly spaced across the
    // plot. A guide past its column would read as a control with no slider.
    let markers: Vec<Rectangle> = containers
        .0
        .iter()
        .filter(|bounds| {
            bounds.width == RESPONSE_CURVE_GUIDE_THICKNESS && bounds.height == RESPONSE_CURVE_HEIGHT
        })
        .copied()
        .collect();
    assert_eq!(markers.len(), BAND_COUNT, "one full-height marker per band");
    for (index, marker) in markers.iter().enumerate() {
        let band = band_column(index);
        assert!(
            marker.x >= band.x - 0.5 && marker.x + marker.width <= band.x + band.width + 0.5,
            "band {index}'s guide misses its slider: {marker:?} vs {band:?}"
        );
    }
}

// The band columns are pinned to `EQ_BAND_COLUMN_WIDTH` so the band row's
// width is the constant the response curve can match. The laid-out bounds
// would not show an overflow: the harness reports a label clamped to its
// column's box, so the intrinsic advance is the overflow signal (the transport
// row's pinned faces carry the same trap). Probe each frequency's advance
// through the same `Text` the band builder hands iced — size 16, the value
// `equalizer_text_sizes_stay_on_the_pixel_grid` pins — and assert it fits
// the pin's width.
#[test]
fn every_band_label_fits_its_pinned_column() {
    let renderer = layout_capture::headless_renderer();
    for frequency in BAND_FREQUENCIES {
        let mut element: Element<'_, (), iced::Theme, iced::Renderer> =
            iced::widget::Text::new(frequency)
                .size(16.0)
                .font(theme::ui_font())
                .into();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let advance = capture.find(frequency).width;
        assert!(
            advance <= EQ_BAND_COLUMN_WIDTH,
            "the {frequency} label's advance {advance} must fit the {EQ_BAND_COLUMN_WIDTH}px \
             pinned band column"
        );
    }
}
