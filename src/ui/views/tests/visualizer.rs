use super::*;

/// The visualizer's bar heights come straight from the reported levels: a
/// missing spectrum is all zero, each level scales the row height, and values
/// outside `0.0..=1.0` clamp to the strip's bounds.
#[test]
fn visualizer_bar_heights_scale_and_clamp_the_reported_bands() {
    let mut bands = [0.0; BAND_COUNT];
    bands[0] = 0.0;
    bands[1] = 0.5;
    bands[2] = 1.0;
    bands[3] = 2.0;
    let heights = visualizer_bar_heights(Some(bands));

    assert_eq!(heights.len(), BAND_COUNT);
    assert_eq!(heights[0], 0.0);
    assert_eq!(heights[1], 12.0);
    assert_eq!(heights[2], 24.0);
    assert_eq!(heights[3], 24.0);
    assert_eq!(&heights[4..], &[0.0; BAND_COUNT - 4]);
    assert_eq!(
        visualizer_bar_heights(None::<[f32; BAND_COUNT]>),
        [0.0; BAND_COUNT]
    );
}

// The clamp's lower edge: a spectrum carrying a negative band must not draw a
// bar below the strip. The test above pins the upper edge, so a regression to
// `min(1.0)` would keep every existing assertion green while a negative band
// produced a negative height.
#[test]
fn visualizer_bar_heights_floors_a_negative_band_at_zero() {
    let mut bands = [0.0; BAND_COUNT];
    bands[0] = -1.0;
    bands[1] = -0.5;
    bands[2] = 0.25;
    let heights = visualizer_bar_heights(Some(bands));

    assert_eq!(
        &heights[..3],
        &[0.0, 0.0, 6.0],
        "a negative band must clamp to the strip's bottom"
    );
}

// `f32::clamp` passes NaN through unchanged, and a NaN height would poison the
// visualizer row's layout. A stub backend can report one, so the documented
// `0.0..=1.0` clamp must map it to an empty bar like the shared NaN-safe clamp
// does for the sliders. Pin it beside a finite band so the rest of the row
// still scales normally.
#[test]
fn visualizer_bar_heights_maps_a_nan_band_to_empty() {
    let mut bands = [0.0; BAND_COUNT];
    bands[0] = f32::NAN;
    bands[1] = 0.5;
    let heights = visualizer_bar_heights(Some(bands));

    assert_eq!(heights[0], 0.0, "a NaN band must draw an empty bar");
    assert_eq!(heights[1], 12.0);
    assert!(
        heights.iter().all(|height| height.is_finite()),
        "every bar height must be finite: {heights:?}"
    );
}

// A bar's color follows its height above the rail in absolute 2 px rows, so a
// short bar stays green while only a full-height bar reaches orange. The exact
// mockup colors are pinned here; other tests only prove the drawing uses them.
#[test]
fn visualizer_bar_segments_ramp_from_dark_green_to_orange() {
    let expected = [
        Color::from_rgb8(24, 132, 8),
        Color::from_rgb8(41, 148, 0),
        Color::from_rgb8(49, 156, 8),
        Color::from_rgb8(57, 181, 16),
        Color::from_rgb8(50, 190, 16),
        Color::from_rgb8(41, 206, 16),
        Color::from_rgb8(148, 222, 33),
        Color::from_rgb8(189, 222, 41),
        Color::from_rgb8(214, 181, 33),
        Color::from_rgb8(222, 165, 24),
        Color::from_rgb8(198, 123, 8),
        Color::from_rgb8(214, 115, 0),
    ];

    let full = visualizer_bar_segments(24.0);
    assert_eq!(full.len(), 12, "a full bar reaches every ramp step");
    for ((shown, color), expected) in full.iter().zip(expected) {
        assert_eq!(*shown, 2.0, "each step is one 2 px row");
        assert_eq!(*color, expected, "the ramp runs bottom to top");
    }
    assert_eq!(
        full.iter().map(|(shown, _)| shown).sum::<f32>(),
        24.0,
        "the steps must sum to the bar's full height"
    );

    assert_eq!(
        visualizer_bar_segments(3.0),
        vec![(2.0, expected[0]), (1.0, expected[1])],
        "a short bar stops at the steps its height reaches"
    );
    for height in [0.0, -1.0, f32::NAN] {
        assert!(
            visualizer_bar_segments(height).is_empty(),
            "a {height} height must draw no segments"
        );
    }

    // The fixed 12-step ramp tops out at the strip height: an over-tall
    // request draws exactly the same full bar and never overflows it. (The
    // upper clamp is not separately observable here, because each step is
    // already capped at 2 px; pin the drawn result instead.)
    let over = visualizer_bar_segments(30.0);
    assert_eq!(
        over, full,
        "an over-tall bar must draw exactly the full 12-step bar"
    );

    let fractional = visualizer_bar_segments(12.5);
    assert_eq!(
        fractional.len(),
        7,
        "12.5 px reaches six full steps and a bit"
    );
    assert!(
        (fractional.iter().map(|(shown, _)| shown).sum::<f32>() - 12.5).abs() < 0.001,
        "a fractional height keeps its measured size: {fractional:?}"
    );
    assert!(
        fractional.iter().all(|(shown, _)| *shown <= 2.0),
        "no step may exceed the ramp step height: {fractional:?}"
    );
    assert_eq!(
        fractional.last().copied(),
        Some((0.5, expected[6])),
        "the partial top step keeps its own color, not a stretched ramp"
    );
}

/// Lays out the LCD content for `spectrum` and returns the text fragments it
/// would draw, each fragment's bounds, the height the content occupies, and
/// the bounds of every container it draws.
fn captured_content_with_spectrum(
    spectrum: Option<Spectrum>,
) -> (Vec<String>, Vec<Rectangle>, f32, Vec<Rectangle>) {
    let mut element: iced::Element<'_, Message, iced::Theme, ()> = now_playing_content(
        Cow::Borrowed("00:53"),
        Cow::Borrowed("Opening"),
        Cow::Borrowed("Band"),
        Cow::Borrowed(""),
        Cow::Borrowed("3:30"),
        0,
        Some(PlaybackFormat {
            sample_rate_hz: 44_100,
            channels: 2,
            bitrate_kbps: Some(256),
        }),
        spectrum,
        None,
        VisualizerMode::Spectrum,
        TransportMode::Playing,
        true,
        None,
        IndicatorModes::default(),
    )
    .into();
    let capture = layout_capture::capture_text(&mut element, &());
    let height = capture.size().height;
    let texts = capture.texts().map(str::to_string).collect();
    let bounds = capture
        .fragments()
        .iter()
        .map(|(_, bounds)| *bounds)
        .collect();
    let mut containers = CapturedContainers::default();
    layout_capture::operate(&mut element, &(), &mut containers);
    (texts, bounds, height, containers.0)
}

// The visualizer row keeps its fixed height whether a preview reports a
// spectrum or not, so loading one leaves the title and status text in place.
// The status text sits at least one visualizer-row height below the title, so
// the row is really wired between them rather than merely adding height.
#[test]
fn now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum() {
    let mut bands = [0.0; BAND_COUNT];
    bands[0] = 1.0;
    let (reporting, reporting_bounds, reporting_height, reporting_containers) =
        captured_content_with_spectrum(Some(Spectrum {
            bands,
            bars: [1.0; ANALYZER_BINS],
            ..Spectrum::default()
        }));
    let (blank, _blank_bounds, blank_height, _blank_containers) =
        captured_content_with_spectrum(None);

    assert!(
        reporting.iter().any(|text| text == "Opening"),
        "the title must still draw: {reporting:?}"
    );
    assert!(
        reporting.iter().any(|text| text == "256 KBPS  44 KHZ"),
        "the status row must still draw its prefix: {reporting:?}"
    );
    assert!(
        CHANNEL_LABELS
            .iter()
            .all(|label| reporting.iter().any(|text| text == label)),
        "the status row must draw both channel labels: {reporting:?}"
    );
    assert!(
        blank.iter().any(|text| text == "Opening"),
        "the title must draw without a spectrum: {blank:?}"
    );

    let fragment_y = |text: &str| -> f32 {
        reporting
            .iter()
            .position(|drawn| drawn == text)
            .map(|index| reporting_bounds[index].y)
            .unwrap_or_else(|| panic!("missing {text}: {reporting:?}"))
    };
    let title_y = fragment_y("Opening");
    let status_y = fragment_y("256 KBPS  44 KHZ");
    assert!(
        status_y - title_y >= 24.0,
        "the 24px visualizer row must sit between the title and status rows: \
         title y {title_y}, status y {status_y}"
    );
    for label in CHANNEL_LABELS {
        let label_y = fragment_y(label);
        assert!(
            label_y - title_y >= 24.0,
            "the {label} label must also sit below the visualizer row: \
             title y {title_y}, label y {label_y}"
        );
    }

    // The bars themselves, not just the extra height, must sit between the
    // title and status text. Moving the visualizer row above the title or
    // below the status row leaves the spacing above intact, so check the bar
    // segments' own bounds as well. A non-empty bar draws several stacked
    // segment containers, so group them by x rather than counting them.
    let bars: Vec<Rectangle> = reporting_containers
        .iter()
        .copied()
        .filter(|bounds| bounds.width == 1.0 && bounds.height <= 2.01)
        .collect();
    let mut bar_xs: Vec<f32> = bars.iter().map(|bounds| bounds.x).collect();
    bar_xs.sort_by(f32::total_cmp);
    bar_xs.dedup();
    assert!(
        !bar_xs.is_empty(),
        "the visualizer row must draw its bar segments: {bars:?}"
    );
    assert!(
        bars.iter().all(|bar| bar.y >= title_y),
        "the visualizer bars must sit below the title: title y {title_y}, bars {bars:?}"
    );
    assert!(
        bars.iter().all(|bar| bar.y + bar.height <= status_y),
        "the visualizer bars must sit above the status row: status y {status_y}, bars {bars:?}"
    );
    assert_eq!(
        reporting_height, blank_height,
        "the visualizer row must keep its height whether or not a spectrum is reported"
    );
}

// The visualizer row keeps the fixed height even when every bar is empty; the
// silent bins still occupy a zero-height fixed-width slot inside the row.
#[test]
fn now_playing_visualizer_row_keeps_its_height_without_a_spectrum() {
    for spectrum in [
        None,
        Some(Spectrum {
            bands: [0.0; BAND_COUNT],
            bars: [0.0; ANALYZER_BINS],
            ..Spectrum::default()
        }),
    ] {
        let mut element: iced::Element<'_, Message, iced::Theme, ()> =
            now_playing_visualizer_row(spectrum, None, VisualizerMode::Spectrum).into();
        let (_, node) = layout_capture::layout_tree(&mut element, &());
        assert_eq!(node.bounds().height, 24.0);
    }
}

// A row drawn with peaks keeps the same fixed height, whatever the bars do.
#[test]
fn now_playing_visualizer_row_keeps_its_height_with_peaks() {
    for (spectrum, peaks) in [
        (
            None,
            Some(Spectrum {
                bars: [1.0; ANALYZER_BINS],
                ..Spectrum::default()
            }),
        ),
        (
            Some(Spectrum {
                bars: [1.0; ANALYZER_BINS],
                ..Spectrum::default()
            }),
            Some(Spectrum {
                bars: [1.0; ANALYZER_BINS],
                ..Spectrum::default()
            }),
        ),
        (
            Some(Spectrum {
                bars: [0.5; ANALYZER_BINS],
                ..Spectrum::default()
            }),
            Some(Spectrum {
                bars: [0.75; ANALYZER_BINS],
                ..Spectrum::default()
            }),
        ),
    ] {
        let mut element: iced::Element<'_, Message, iced::Theme, ()> =
            now_playing_visualizer_row(spectrum, peaks, VisualizerMode::Spectrum).into();
        let (_, node) = layout_capture::layout_tree(&mut element, &());
        assert_eq!(node.bounds().height, 24.0);
    }
}

// A fallen bar shows a gray marker at its held peak: the top pixel row of
// column 0 carries blue (the ramp colors have almost none), and the rest of
// the column below it does not.
#[test]
fn now_playing_visualizer_row_draws_a_gray_peak_marker_above_a_fallen_bar() {
    let mut peaks = [0.0; ANALYZER_BINS];
    peaks[0] = 1.0;
    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        now_playing_visualizer_row(
            None,
            Some(Spectrum {
                bars: peaks,
                ..Spectrum::default()
            }),
            VisualizerMode::Spectrum,
        )
        .into();
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);

    let marker = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(1.0, 1.0));
    let below = Rectangle::new(iced::Point::new(0.0, 1.0), Size::new(1.0, 23.0));
    assert!(pixels.max_blue_in(marker) > 100);
    assert!(pixels.max_blue_in(below) < 100);
}

// The row draws one one-pixel-wide column per analyzer bin, each shaded by the
// ramp step its height reaches — the reference capture's fine-grained field,
// not ten fat bars. A non-empty column is several stacked segment containers,
// so group them by x; a silent bin keeps its slot and only draws no segment.
// The levels here all give whole 2 px heights, so each segment is one ramp
// step and its rendered color can be checked exactly.
#[test]
fn now_playing_visualizer_row_draws_one_pixel_wide_column_per_bin() {
    let ramp: Vec<Color> = visualizer_bar_segments(24.0)
        .into_iter()
        .map(|(_, color)| color)
        .collect();
    // Whole 2 px heights cycling through the ramp, so every column reaches a
    // different number of steps and each segment is exactly one step.
    let mut levels = [0.0; ANALYZER_BINS];
    for (index, level) in levels.iter_mut().enumerate() {
        *level = ((index % ramp.len()) as f32 + 1.0) * 2.0 / 24.0;
    }
    let spectrum = Spectrum {
        bars: levels,
        ..Spectrum::default()
    };
    let (bounds, containers) = captured_visualizer_row(Some(spectrum));
    // Each column's fixed slot draws a full-height container, and its ramp
    // segments are the short containers stacked inside it.
    let slots: Vec<Rectangle> = containers
        .iter()
        .copied()
        .filter(|bounds| bounds.width == 1.0 && (bounds.height - 24.0).abs() < 0.01)
        .collect();
    let bars: Vec<Rectangle> = containers
        .iter()
        .copied()
        .filter(|bounds| bounds.width == 1.0 && bounds.height <= 2.01)
        .collect();
    let mut column_xs: Vec<f32> = slots.iter().map(|slot| slot.x).collect();
    column_xs.sort_by(f32::total_cmp);
    column_xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    assert_eq!(
        column_xs.len(),
        ANALYZER_BINS,
        "the row must draw one column slot per analyzer bin, including silent bins: {column_xs:?}"
    );
    // The reference field draws its bars at one-pixel pitch, so consecutive
    // columns sit one pixel apart with no gap between them.
    for (index, pair) in column_xs.windows(2).enumerate() {
        assert!(
            (pair[1] - pair[0] - 1.0).abs() < 0.01,
            "column {index} and {index}+1 must sit at one-pixel pitch: {column_xs:?}"
        );
    }

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        now_playing_visualizer_row(Some(spectrum), None, VisualizerMode::Spectrum).into();
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    for (index, x) in column_xs.iter().enumerate() {
        let mut segments: Vec<Rectangle> = bars
            .iter()
            .copied()
            .filter(|bar| (bar.x - x).abs() < 0.01)
            .collect();
        segments.sort_by(|a, b| a.y.total_cmp(&b.y));
        let shown: f32 = segments.iter().map(|bar| bar.height).sum();
        assert!(
            (shown - levels[index] * 24.0).abs() < 0.01,
            "column {index} must keep its measured height: segments {segments:?}"
        );
        assert!(
            segments.iter().all(|bar| bar.height <= 2.0 + 0.01),
            "no segment may exceed one 2 px ramp step: {segments:?}"
        );
        for (offset, segment) in segments.iter().enumerate() {
            let expected = ramp[segments.len() - 1 - offset];
            let expected_red = (expected.r * 255.0).round() as u8;
            assert_eq!(
                pixels.max_red_in(*segment),
                expected_red,
                "column {index}'s step {offset} from the top must use the ramp's color: \
                 {segment:?}"
            );
        }
    }

    // Silent bins still reserve a 1 px slot each, so the row keeps its fixed
    // width instead of collapsing around the drawn segments.
    let (silent_bounds, _silent_containers) = captured_visualizer_row(Some(Spectrum {
        bars: [0.0; ANALYZER_BINS],
        ..Spectrum::default()
    }));
    let expected_width = ANALYZER_BINS as f32 * 1.0;
    assert!(
        (silent_bounds.width - expected_width).abs() < 0.01,
        "the row must keep every bin's slot: bounds {silent_bounds:?}, expected width {expected_width}"
    );
    assert!(
        (bounds.width - expected_width).abs() < 0.01,
        "a live row keeps the same width: bounds {bounds:?}"
    );
}

/// Lays out the visualizer row for `spectrum` and returns its bounds and every
/// container it draws.
fn captured_visualizer_row(spectrum: Option<Spectrum>) -> (Rectangle, Vec<Rectangle>) {
    let mut element: iced::Element<'_, Message, iced::Theme, ()> =
        now_playing_visualizer_row(spectrum, None, VisualizerMode::Spectrum).into();
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &());
    let bounds = node.bounds();
    let mut captured = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &(), &mut tree, &node, &mut captured);
    (bounds, captured.0)
}

// The drawing really walks the ramp: a full-height column is orange at its top
// and dark green at its bottom, rather than one flat green fill.
#[test]
fn now_playing_visualizer_row_paints_its_ramp_from_green_to_orange() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        now_playing_visualizer_row(
            Some(Spectrum {
                bars: [1.0; ANALYZER_BINS],
                ..Spectrum::default()
            }),
            None,
            VisualizerMode::Spectrum,
        )
        .into();
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);

    let top = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(1.0, 2.0));
    let bottom = Rectangle::new(iced::Point::new(0.0, 22.0), Size::new(1.0, 2.0));
    let top_red = pixels.max_red_in(top);
    let bottom_red = pixels.max_red_in(bottom);
    assert!(
        top_red > bottom_red + 100,
        "a full bar must be orange at its top and dark green at its bottom: \
         top red {top_red}, bottom red {bottom_red}"
    );
}

// A left press anywhere on the visualizer strip cycles its mode, whatever the
// current drawing or whether a spectrum is reported.
#[test]
fn visualizer_row_press_publishes_the_mode_cycle() {
    let mut renderer = layout_capture::headless_renderer();
    for mode in [
        VisualizerMode::Spectrum,
        VisualizerMode::Scope,
        VisualizerMode::Off,
    ] {
        for spectrum in [
            None,
            Some(Spectrum {
                bars: [0.5; ANALYZER_BINS],
                ..Spectrum::default()
            }),
        ] {
            let mut probe: iced::Element<'_, Message, iced::Theme, ()> =
                now_playing_visualizer_row(spectrum, None, mode).into();
            let (_, node) = layout_capture::layout_tree(&mut probe, &());
            let bounds = node.bounds();

            let element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
                now_playing_visualizer_row(spectrum, None, mode).into();
            let messages = layout_capture::publish_at(
                element,
                &mut renderer,
                &[iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                    iced::mouse::Button::Left,
                ))],
                iced::Point::new(bounds.center_x(), bounds.center_y()),
            );
            assert!(
                matches!(messages.as_slice(), [Message::CycleVisualizerMode]),
                "a press on the {mode:?} visualizer row must publish exactly CycleVisualizerMode: {messages:?}"
            );
        }
    }
}

// The scope maps a sample to a whole pixel row around the strip's midline:
// +1 reaches the top row, -1 the bottom, zero the midline, and out-of-range or
// NaN samples clamp like the bar heights do.
#[test]
fn scope_marker_top_maps_samples_around_the_midline() {
    assert_eq!(scope_marker_top(0.0), 12.0);
    assert_eq!(scope_marker_top(1.0), 0.0);
    assert_eq!(scope_marker_top(-1.0), 23.0);
    assert_eq!(scope_marker_top(0.5), 6.0);
    assert_eq!(scope_marker_top(-0.5), 17.0);
    assert_eq!(scope_marker_top(2.0), 0.0, "an over-loud sample clamps");
    assert_eq!(scope_marker_top(-2.0), 23.0, "an over-quiet sample clamps");
    assert_eq!(scope_marker_top(f32::NAN), 12.0, "NaN draws on the midline");
}

// The scope draws one green marker per waveform column at the row its sample
// resolves: column 0 at the top row for +1.0, column 1 at the bottom row for
// -1.0, and no marker at the other end of either column.
#[test]
fn now_playing_visualizer_row_scope_draws_the_waveform_columns() {
    let mut wave = [0.0; ANALYZER_BINS];
    wave[0] = 1.0;
    wave[1] = -1.0;
    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        now_playing_visualizer_row(
            Some(Spectrum {
                wave,
                ..Spectrum::default()
            }),
            None,
            VisualizerMode::Scope,
        )
        .into();
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);

    let top = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(1.0, 1.0));
    let column_0_bottom = Rectangle::new(iced::Point::new(0.0, 23.0), Size::new(1.0, 1.0));
    let column_1_bottom = Rectangle::new(iced::Point::new(1.0, 23.0), Size::new(1.0, 1.0));
    let column_1_top = Rectangle::new(iced::Point::new(1.0, 0.0), Size::new(1.0, 1.0));
    assert!(
        pixels.max_green_in(top) > 100,
        "the +1.0 sample must draw at the top row"
    );
    assert!(
        pixels.max_green_in(column_1_bottom) > 100,
        "the -1.0 sample must draw at the bottom row"
    );
    assert_eq!(
        pixels.max_green_in(column_0_bottom),
        0,
        "a top-row sample must not also draw at the bottom"
    );
    assert_eq!(
        pixels.max_green_in(column_1_top),
        0,
        "a bottom-row sample must not also draw at the top"
    );
}

// Off draws nothing, whatever the stored spectrum holds; the row keeps its
// fixed height through its empty columns.
#[test]
fn now_playing_visualizer_row_off_draws_nothing() {
    let spectrum = Spectrum {
        bars: [1.0; ANALYZER_BINS],
        wave: [1.0; ANALYZER_BINS],
        ..Spectrum::default()
    };
    let peaks = Spectrum {
        bars: [1.0; ANALYZER_BINS],
        ..Spectrum::default()
    };

    let mut probe: iced::Element<'_, Message, iced::Theme, ()> =
        now_playing_visualizer_row(Some(spectrum), Some(peaks), VisualizerMode::Off).into();
    let (_, node) = layout_capture::layout_tree(&mut probe, &());
    assert_eq!(
        node.bounds().height,
        24.0,
        "the hidden visualizer must keep the row's height"
    );

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        now_playing_visualizer_row(Some(spectrum), Some(peaks), VisualizerMode::Off).into();
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let field = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(78.0, 24.0));
    assert_eq!(
        pixels.max_green_in(field),
        0,
        "the hidden visualizer must draw no marker or bar"
    );
}

// The same height rule scales to any field: the visualization window's 258 px
// body uses it instead of the LCD's 24 px row. A level of 0.5 is half the
// field, and the upper and lower clamps still hold.
#[test]
fn bar_heights_for_scales_levels_to_any_field_height() {
    let mut levels = [0.0; ANALYZER_BINS];
    levels[0] = 0.5;
    levels[1] = 1.0;
    levels[2] = 2.0;
    levels[3] = -1.0;
    let heights = bar_heights_for(Some(levels), VISUALIZATION_FIELD_HEIGHT);

    assert_eq!(heights[0], 129.0);
    assert_eq!(heights[1], VISUALIZATION_FIELD_HEIGHT);
    assert_eq!(heights[2], VISUALIZATION_FIELD_HEIGHT);
    assert_eq!(heights[3], 0.0);
    assert_eq!(&heights[4..], &[0.0; ANALYZER_BINS - 4]);
    assert_eq!(
        bar_heights_for(None::<[f32; ANALYZER_BINS]>, VISUALIZATION_FIELD_HEIGHT),
        [0.0; ANALYZER_BINS]
    );
}

// The twelve ramp colors divide the field's height into equal absolute steps,
// so a full-height visualization bar reaches all twelve and their heights sum
// to the field. At the LCD's 24 px height the same rule gives back the old
// two-pixel steps.
#[test]
fn bar_segments_for_divides_any_field_height_into_twelve_ramp_steps() {
    let full = bar_segments_for(VISUALIZATION_FIELD_HEIGHT, VISUALIZATION_FIELD_HEIGHT);
    assert_eq!(full.len(), 12, "a full field reaches every ramp step");
    for (index, (shown, color)) in full.iter().enumerate() {
        assert_eq!(*shown, 21.5, "each step is one field/12 row");
        assert_eq!(*color, theme::analyzer_ramp()[index]);
    }
    assert_eq!(
        full.iter().map(|(shown, _)| shown).sum::<f32>(),
        VISUALIZATION_FIELD_HEIGHT,
        "the steps must sum to the field height"
    );

    assert_eq!(
        bar_segments_for(10.0, VISUALIZATION_FIELD_HEIGHT),
        vec![(10.0, theme::analyzer_ramp()[0])],
        "a short bar stops at the first step"
    );
    for height in [0.0, -1.0, f32::NAN] {
        assert!(
            bar_segments_for(height, VISUALIZATION_FIELD_HEIGHT).is_empty(),
            "a {height} height must draw no segments"
        );
    }

    assert_eq!(
        bar_segments_for(24.0, 24.0),
        visualizer_bar_segments(24.0),
        "the LCD wrapper must keep the old geometry"
    );
}

// The same scope rule takes an arbitrary field height: in the visualization
// window's 258 px field, +1 reaches the top row, -1 the bottom, zero the
// midline, and out-of-range or NaN samples clamp like the bar heights do.
#[test]
fn scope_marker_top_for_maps_samples_inside_any_field() {
    assert_eq!(scope_marker_top_for(0.0, VISUALIZATION_FIELD_HEIGHT), 129.0);
    assert_eq!(scope_marker_top_for(1.0, VISUALIZATION_FIELD_HEIGHT), 0.0);
    assert_eq!(
        scope_marker_top_for(-1.0, VISUALIZATION_FIELD_HEIGHT),
        257.0
    );
    assert_eq!(scope_marker_top_for(0.5, VISUALIZATION_FIELD_HEIGHT), 64.0);
    assert_eq!(
        scope_marker_top_for(-0.5, VISUALIZATION_FIELD_HEIGHT),
        193.0
    );
    assert_eq!(
        scope_marker_top_for(2.0, VISUALIZATION_FIELD_HEIGHT),
        0.0,
        "an over-loud sample clamps"
    );
    assert_eq!(
        scope_marker_top_for(-2.0, VISUALIZATION_FIELD_HEIGHT),
        257.0,
        "an over-quiet sample clamps"
    );
    assert_eq!(
        scope_marker_top_for(f32::NAN, VISUALIZATION_FIELD_HEIGHT),
        129.0,
        "NaN draws on the midline"
    );
    assert_eq!(
        scope_marker_top_for(1.0, 24.0),
        scope_marker_top(1.0),
        "the LCD wrapper must keep the old geometry"
    );
}

// A peak marker stays above its bar and inside any field height, with the
// field and marker heights choosing its top edge.
#[test]
fn visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field() {
    assert_eq!(
        visualizer_peak_marker_bottom_for(129.0, 258.0, VISUALIZATION_FIELD_HEIGHT, 1.0),
        Some(257.0),
        "a full peak clamps to the field's top marker row"
    );
    assert_eq!(
        visualizer_peak_marker_bottom_for(129.0, 100.0, VISUALIZATION_FIELD_HEIGHT, 1.0),
        Some(129.0),
        "the marker never sits inside its bar"
    );
    assert_eq!(
        visualizer_peak_marker_bottom_for(0.0, 100.0, 100.0, 2.0),
        Some(98.0),
        "a taller marker leaves its height below the field top"
    );
    for peak in [0.0, -1.0, f32::NAN] {
        assert_eq!(
            visualizer_peak_marker_bottom_for(10.0, peak, VISUALIZATION_FIELD_HEIGHT, 1.0),
            None,
            "a {peak} peak must draw no marker"
        );
    }
    assert_eq!(
        visualizer_peak_marker_bottom(10.0, 20.0),
        visualizer_peak_marker_bottom_for(10.0, 20.0, 24.0, 1.0),
        "the LCD wrapper must keep the old geometry"
    );
}

// The LCD row is cached by its levels and mode: an unchanged spectrum reuses
// the built analyzer columns and their resolved layout, while a new spectrum
// rebuilds them. The row sits in the main window, which iced rebuilds on every
// message — the position and marquee polls included — so an uncached row would
// lay out all 78 columns for messages that cannot change them.
#[test]
fn now_playing_visualizer_row_reuses_its_layout_until_the_spectrum_changes() {
    fn row(bars: f32) -> iced::Element<'static, Message, iced::Theme, ()> {
        now_playing_visualizer_row(
            Some(Spectrum {
                bars: [bars; ANALYZER_BINS],
                ..Spectrum::default()
            }),
            None,
            VisualizerMode::Spectrum,
        )
        .into()
    }

    let before = layout_computation_count();
    let mut first = row(0.5);
    let mut tree = Tree::new(first.as_widget());
    let _ = first
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        1,
        "the first view lays the row out once"
    );

    let mut same = row(0.5);
    tree.diff(same.as_widget());
    let _ = same
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        1,
        "an unchanged spectrum reuses the row's resolved layout"
    );

    let mut changed = row(0.9);
    tree.diff(changed.as_widget());
    let _ = changed
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        2,
        "a spectrum reply rebuilds the row"
    );

    let mut scoped: iced::Element<'_, Message, iced::Theme, ()> = now_playing_visualizer_row(
        Some(Spectrum {
            bars: [0.5; ANALYZER_BINS],
            ..Spectrum::default()
        }),
        None,
        VisualizerMode::Scope,
    )
    .into();
    tree.diff(scoped.as_widget());
    let _ = scoped
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        3,
        "a mode change rebuilds the row"
    );
}
