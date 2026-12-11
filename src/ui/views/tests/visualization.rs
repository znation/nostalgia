use super::*;

/// Lays out the visualization field for `spectrum`, `peaks`, and `mode`, and
/// returns its bounds and every container it draws.
fn captured_field(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
) -> (Rectangle, Vec<Rectangle>) {
    let mut element: iced::Element<'_, Message, iced::Theme, ()> =
        view_visualization_field(spectrum, peaks, mode);
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &());
    let bounds = node.bounds();
    let mut captured = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &(), &mut tree, &node, &mut captured);
    (bounds, captured.0)
}

/// Lays out a visualization field at an explicit size, returning its bounds
/// and every container it draws.
fn captured_sized_field(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
    width: f32,
    height: f32,
) -> (Rectangle, Vec<Rectangle>) {
    let mut element: iced::Element<'_, Message, iced::Theme, ()> =
        view_visualization_field_sized(spectrum, peaks, mode, width, height);
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &());
    let bounds = node.bounds();
    let mut captured = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &(), &mut tree, &node, &mut captured);
    (bounds, captured.0)
}

/// The containers that are one bin's full-height column slot.
fn column_slots(containers: &[Rectangle]) -> Vec<Rectangle> {
    containers
        .iter()
        .copied()
        .filter(|bounds| {
            (bounds.width - VISUALIZATION_COLUMN_WIDTH).abs() < 0.01
                && (bounds.height - VISUALIZATION_FIELD_HEIGHT).abs() < 0.01
        })
        .collect()
}

// The usage reference says the field is scaled to the window, so a
// fullscreen-sized field must divide its own width into one slot per bin and
// scale every bar to its own height instead of keeping the windowed 480×258.
#[test]
fn view_visualization_field_scales_its_columns_and_bars_to_a_larger_window() {
    let width = 960.0;
    let height = 540.0;
    let column_width = width / ANALYZER_BINS as f32;
    let mut bars = [0.0; ANALYZER_BINS];
    bars[0] = 1.0;
    let spectrum = Spectrum {
        bars,
        ..Spectrum::default()
    };

    let (bounds, containers) = captured_sized_field(
        Some(spectrum),
        None,
        VisualizerMode::Spectrum,
        width,
        height,
    );
    assert_eq!(bounds.width, width);
    assert_eq!(bounds.height, height);

    let slots: Vec<Rectangle> = containers
        .iter()
        .copied()
        .filter(|slot| {
            (slot.width - column_width).abs() < 0.01 && (slot.height - height).abs() < 0.01
        })
        .collect();
    let mut xs: Vec<f32> = slots.iter().map(|slot| slot.x).collect();
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    assert_eq!(
        xs.len(),
        ANALYZER_BINS,
        "the larger field must draw one column per analyzer bin: {xs:?}"
    );
    for (index, pair) in xs.windows(2).enumerate() {
        assert!(
            (pair[1] - pair[0] - column_width).abs() < 0.01,
            "column {index} and {index}+1 must divide the larger width evenly: {xs:?}"
        );
    }

    let step = height / 12.0;
    let first_column: Vec<Rectangle> = containers
        .iter()
        .copied()
        .filter(|segment| {
            (segment.width - column_width).abs() < 0.01
                && segment.height <= step + 0.01
                && segment.x < column_width - 0.01
        })
        .collect();
    assert_eq!(
        first_column.len(),
        12,
        "a full bar must still draw every ramp step: {first_column:?}"
    );
    assert!(
        (first_column
            .iter()
            .map(|segment| segment.height)
            .sum::<f32>()
            - height)
            .abs()
            < 0.01,
        "the steps must fill the larger field: {first_column:?}"
    );
}

// The field the screen draws fills the space its window offers, which is what
// lets the fullscreen window scale instead of leaving a small field in a
// corner.
#[test]
fn filling_visualization_field_fills_the_available_space() {
    let mut element: iced::Element<'_, Message, iced::Theme, ()> =
        view_visualization_field_filling(None, None, VisualizerMode::Spectrum);
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &());
    let mut captured = CapturedContainers::default();
    layout_capture::apply_operation(&mut element, &(), &mut tree, &node, &mut captured);
    let available = layout_capture::limits().max();
    assert!(
        captured.0.iter().any(|bounds| {
            (bounds.width - available.width).abs() < 0.01
                && (bounds.height - available.height).abs() < 0.01
        }),
        "the field container must fill the available space: {:?}",
        captured.0
    );
}

// The field fills the 480 px window body at the fixed height below its title
// band, with one column slot per analyzer bin at an even pitch. The slots keep
// the field's width even when every bin is silent.
#[test]
fn view_visualization_field_spans_the_window_with_one_column_per_bin() {
    let (bounds, containers) = captured_field(None, None, VisualizerMode::Spectrum);
    assert_eq!(bounds.width, 480.0);
    assert_eq!(bounds.height, VISUALIZATION_FIELD_HEIGHT);

    let slots = column_slots(&containers);
    let mut xs: Vec<f32> = slots.iter().map(|slot| slot.x).collect();
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    assert_eq!(
        xs.len(),
        ANALYZER_BINS,
        "the field must draw one column per analyzer bin: {xs:?}"
    );
    for (index, pair) in xs.windows(2).enumerate() {
        assert!(
            (pair[1] - pair[0] - VISUALIZATION_COLUMN_WIDTH).abs() < 0.01,
            "column {index} and {index}+1 must divide the width evenly: {xs:?}"
        );
    }
}

// A live spectrum draws a bar per bin: the first bin's full-height bar reaches
// all twelve ramp steps, their heights sum to the field, and its top is the
// orange peak while its bottom is dark green.
#[test]
fn view_visualization_field_spectrum_draws_a_ramp_bar_per_column() {
    let mut bars = [0.0; ANALYZER_BINS];
    bars[0] = 1.0;
    let spectrum = Spectrum {
        bars,
        ..Spectrum::default()
    };
    let (_, containers) = captured_field(Some(spectrum), None, VisualizerMode::Spectrum);

    let step = VISUALIZATION_FIELD_HEIGHT / 12.0;
    let segments: Vec<Rectangle> = containers
        .iter()
        .copied()
        .filter(|bounds| {
            (bounds.width - VISUALIZATION_COLUMN_WIDTH).abs() < 0.01 && bounds.height <= step + 0.01
        })
        .collect();
    let first_column: Vec<Rectangle> = segments
        .iter()
        .copied()
        .filter(|bounds| bounds.x < VISUALIZATION_COLUMN_WIDTH)
        .collect();
    assert_eq!(
        first_column.len(),
        12,
        "a full bar must draw every ramp step: {first_column:?}"
    );
    assert!(
        (first_column.iter().map(|bounds| bounds.height).sum::<f32>() - VISUALIZATION_FIELD_HEIGHT)
            .abs()
            < 0.01,
        "the steps must fill the field: {first_column:?}"
    );
    assert!(
        segments
            .iter()
            .all(|bounds| bounds.x < VISUALIZATION_COLUMN_WIDTH),
        "only the live bin may draw segments: {segments:?}"
    );

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        view_visualization_field(Some(spectrum), None, VisualizerMode::Spectrum);
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let top = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(10.0, 10.0));
    let bottom = Rectangle::new(
        iced::Point::new(0.0, VISUALIZATION_FIELD_HEIGHT - 10.0),
        Size::new(10.0, 10.0),
    );
    let top_red = pixels.max_red_in(top);
    let bottom_red = pixels.max_red_in(bottom);
    assert!(
        top_red > bottom_red + 100,
        "a full bar must be orange at its top and dark green at its bottom: \
         top red {top_red}, bottom red {bottom_red}"
    );
}

// A held peak draws the LCD's gray one-pixel marker above its fallen bar, at
// the top of the field when the peak reaches full height.
#[test]
fn view_visualization_field_draws_a_gray_peak_marker_above_a_fallen_bar() {
    let mut bars = [0.0; ANALYZER_BINS];
    bars[0] = 0.5;
    let mut peaks = [0.0; ANALYZER_BINS];
    peaks[0] = 1.0;
    let spectrum = Spectrum {
        bars,
        ..Spectrum::default()
    };
    let peaks = Spectrum {
        bars: peaks,
        ..Spectrum::default()
    };
    let (_, containers) = captured_field(Some(spectrum), Some(peaks), VisualizerMode::Spectrum);
    let marker = containers
        .iter()
        .copied()
        .find(|bounds| {
            bounds.x.abs() < 0.01
                && bounds.y.abs() < 0.01
                && (bounds.width - VISUALIZATION_COLUMN_WIDTH).abs() < 0.01
                && (bounds.height - 1.0).abs() < 0.01
        })
        .unwrap_or_else(|| {
            panic!("the full peak must draw a one-pixel marker at the field top: {containers:?}")
        });

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        view_visualization_field(Some(spectrum), Some(peaks), VisualizerMode::Spectrum);
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let below = Rectangle::new(
        iced::Point::new(marker.x, marker.y + marker.height),
        Size::new(marker.width, 1.0),
    );
    assert!(pixels.max_blue_in(marker) > 100);
    assert!(pixels.max_blue_in(below) < 100);
}

// Scope mode follows the waveform: one one-pixel green marker per column
// around the field's midline, with +1 at the top row and -1 at the bottom.
#[test]
fn view_visualization_field_scope_draws_the_waveform_markers() {
    let mut wave = [0.0; ANALYZER_BINS];
    wave[0] = 1.0;
    wave[1] = -1.0;
    let wave_spectrum = Spectrum {
        wave,
        ..Spectrum::default()
    };
    let (bounds, containers) = captured_field(Some(wave_spectrum), None, VisualizerMode::Scope);
    assert_eq!(bounds.height, VISUALIZATION_FIELD_HEIGHT);

    let markers: Vec<Rectangle> = containers
        .iter()
        .copied()
        .filter(|bounds| (bounds.width - 1.0).abs() < 0.01 && (bounds.height - 1.0).abs() < 0.01)
        .collect();
    assert_eq!(
        markers.len(),
        ANALYZER_BINS,
        "the scope must draw one marker per column: {markers:?}"
    );
    assert!(
        markers
            .iter()
            .any(|marker| marker.x.abs() < 0.01 && marker.y.abs() < 0.01),
        "the +1.0 sample must draw at the top row: {markers:?}"
    );
    assert!(
        markers
            .iter()
            .any(|marker| { (marker.y - (VISUALIZATION_FIELD_HEIGHT - 1.0)).abs() < 0.01 }),
        "the -1.0 sample must draw at the bottom row: {markers:?}"
    );

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        view_visualization_field(Some(wave_spectrum), None, VisualizerMode::Scope);
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let first = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(1.0, 1.0));
    assert!(
        pixels.max_green_in(first) > 100,
        "the scope marker must use the LCD green"
    );
}

// Off leaves the field black at its full size, whatever the stored spectrum
// and peaks hold.
#[test]
fn view_visualization_field_off_draws_a_black_field() {
    let full = Spectrum {
        bars: [1.0; ANALYZER_BINS],
        wave: [1.0; ANALYZER_BINS],
        ..Spectrum::default()
    };
    let (bounds, containers) = captured_field(Some(full), Some(full), VisualizerMode::Off);
    assert_eq!(bounds.width, 480.0);
    assert_eq!(bounds.height, VISUALIZATION_FIELD_HEIGHT);
    let step = VISUALIZATION_FIELD_HEIGHT / 12.0;
    assert!(
        containers.iter().all(|bounds| {
            !((bounds.width - VISUALIZATION_COLUMN_WIDTH).abs() < 0.01
                && bounds.height <= step + 0.01
                || (bounds.width - 1.0).abs() < 0.01 && (bounds.height - 1.0).abs() < 0.01)
        }),
        "Off must draw no ramp segments or scope markers: {containers:?}"
    );

    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        view_visualization_field(Some(full), Some(full), VisualizerMode::Off);
    let (_text, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let field = Rectangle::new(
        iced::Point::new(0.0, 0.0),
        Size::new(480.0, VISUALIZATION_FIELD_HEIGHT),
    );
    assert_eq!(pixels.max_green_in(field), 0);
    assert_eq!(pixels.max_red_in(field), 0);
    assert_eq!(pixels.max_blue_in(field), 0);
}

// The window's resize grip is the only control that starts the OS resize, so
// its press must publish that message and nothing else.
#[test]
fn visualization_resize_grip_press_publishes_the_resize_drag() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_visualization_resize_grip();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    assert_eq!(
        capture.size(),
        iced::Size::new(RESIZE_GRIP_WIDTH, MINI_TRANSPORT_HEIGHT)
    );

    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(6.0, MINI_TRANSPORT_HEIGHT / 2.0),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::VisualizationWindowResizeDragged))
            .count(),
        1,
        "a press on the resize grip must publish exactly one \
         VisualizationWindowResizeDragged: {messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, Message::VisualizationWindowDragged)),
        "the resize grip must not start a window move: {messages:?}"
    );
}

// The filling field is cached by the levels it draws, its mode, and its size:
// an unchanged field reuses the built analyzer columns and their resolved
// layout, while a spectrum reply or a window resize rebuilds them. The
// visualization window lays its tree out on every message — the position and
// marquee polls included — so an uncached field would rebuild all 78 columns
// for messages that cannot change them.
#[test]
fn filling_visualization_field_reuses_its_layout_until_the_spectrum_or_size_changes() {
    fn field(bars: f32) -> iced::Element<'static, Message, iced::Theme, ()> {
        view_visualization_field_filling(
            Some(Spectrum {
                bars: [bars; ANALYZER_BINS],
                ..Spectrum::default()
            }),
            None,
            VisualizerMode::Spectrum,
        )
    }

    let before = layout_computation_count();
    let mut first = field(0.5);
    let mut tree = Tree::new(first.as_widget());
    let _ = first
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        1,
        "the first view lays the field out once"
    );

    let mut same = field(0.5);
    tree.diff(same.as_widget());
    let _ = same
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        1,
        "an unchanged field reuses its resolved layout"
    );

    let mut changed = field(0.9);
    tree.diff(changed.as_widget());
    let _ = changed
        .as_widget_mut()
        .layout(&mut tree, &(), &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        2,
        "a spectrum reply rebuilds the field"
    );

    let mut narrower = field(0.9);
    tree.diff(narrower.as_widget());
    let _ = narrower.as_widget_mut().layout(
        &mut tree,
        &(),
        &iced::advanced::layout::Limits::new(iced::Size::ZERO, iced::Size::new(800.0, 1000.0)),
    );
    assert_eq!(
        layout_computation_count() - before,
        3,
        "a width-only resize rebuilds the field"
    );

    let mut shorter = field(0.9);
    tree.diff(shorter.as_widget());
    let _ = shorter.as_widget_mut().layout(
        &mut tree,
        &(),
        &iced::advanced::layout::Limits::new(iced::Size::ZERO, iced::Size::new(800.0, 800.0)),
    );
    assert_eq!(
        layout_computation_count() - before,
        4,
        "a height-only resize rebuilds the field"
    );

    let mut scoped: iced::Element<'_, Message, iced::Theme, ()> = view_visualization_field_filling(
        Some(Spectrum {
            bars: [0.9; ANALYZER_BINS],
            ..Spectrum::default()
        }),
        None,
        VisualizerMode::Scope,
    );
    tree.diff(scoped.as_widget());
    let _ = scoped.as_widget_mut().layout(
        &mut tree,
        &(),
        &iced::advanced::layout::Limits::new(iced::Size::ZERO, iced::Size::new(800.0, 800.0)),
    );
    assert_eq!(
        layout_computation_count() - before,
        5,
        "a mode change rebuilds the field"
    );
}
