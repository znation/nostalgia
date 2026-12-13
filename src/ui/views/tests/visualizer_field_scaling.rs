//! The parameterized visualizer field-scaling geometry: the bar heights, ramp
//! segments, scope marker tops, and peak marker bottoms that scale the drawing
//! to any field height, including the visualization window's 258 px body.

use super::*;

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
