//! The spectrum's drawing: the held bar and peak levels a reply falls toward,
//! the bar and peak-marker geometry, the ramp segments, and the bar columns
//! that paint them.

use iced::{
    Color, Length,
    widget::{Column, Container, Space, container},
};

use crate::audio::{ANALYZER_BINS, Spectrum};
use crate::clamp::clamp_with_nan_fallback;
use crate::equalizer::BAND_COUNT;
use crate::ui::{Message, theme};

use super::{
    LCD_VISUALIZER_BAR_FALL, LCD_VISUALIZER_BAR_WIDTH, LCD_VISUALIZER_HEIGHT,
    LCD_VISUALIZER_PEAK_FALL, LCD_VISUALIZER_PEAK_HEIGHT,
};

/// The peak levels after a spectrum reply: each equalizer band and analyzer bin
/// holds the higher of its reported level and the previous peak less
/// [`LCD_VISUALIZER_PEAK_FALL`], floored at zero. Reported levels are clamped
/// to `0.0..=1.0` with NaN as zero, and a missing `previous` counts as all
/// zeros. A missing `spectrum` clears the peaks. Pure so the hold-and-fall rule
/// is testable.
pub fn next_spectrum_peaks(
    previous: Option<Spectrum>,
    spectrum: Option<Spectrum>,
) -> Option<Spectrum> {
    fall_toward(previous, spectrum, LCD_VISUALIZER_PEAK_FALL)
}

/// The bar levels after a spectrum reply: each equalizer band and analyzer bin
/// jumps to a louder reported level at once and otherwise drops at most
/// [`LCD_VISUALIZER_BAR_FALL`] below the previous bar, floored at zero.
/// Clamping and the missing-`previous` and missing-`spectrum` cases follow
/// [`next_spectrum_peaks`]. Pure so the falloff is testable.
pub fn next_spectrum_bars(
    previous: Option<Spectrum>,
    spectrum: Option<Spectrum>,
) -> Option<Spectrum> {
    fall_toward(previous, spectrum, LCD_VISUALIZER_BAR_FALL)
}

/// Shared rule behind the bars and peaks: for both the ten equalizer bands and
/// the fine analyzer bins, the higher of the clamped reported level and the
/// previous level less `fall`, floored at zero.
fn fall_toward(
    previous: Option<Spectrum>,
    spectrum: Option<Spectrum>,
    fall: f32,
) -> Option<Spectrum> {
    let spectrum = spectrum?;
    let previous = previous.unwrap_or(Spectrum {
        bands: [0.0; BAND_COUNT],
        bars: [0.0; ANALYZER_BINS],
        wave: [0.0; ANALYZER_BINS],
    });
    Some(Spectrum {
        bands: fall_levels(spectrum.bands, previous.bands, fall),
        bars: fall_levels(spectrum.bars, previous.bars, fall),
        wave: spectrum.wave,
    })
}

/// Levels one reply resolves to: each is the higher of its clamped `reported`
/// value and its `held` value less `fall`, floored at zero.
fn fall_levels<const N: usize>(reported: [f32; N], held: [f32; N], fall: f32) -> [f32; N] {
    let mut levels = [0.0; N];
    for (level, (reported, held)) in levels.iter_mut().zip(reported.into_iter().zip(held)) {
        let reported = clamp_with_nan_fallback(reported, 0.0, 1.0, 0.0);
        *level = reported.max(held - fall).max(0.0);
    }
    levels
}

/// The bottom edge of a band's peak marker inside a `field_height`-tall strip,
/// in pixels above the rail, or `None` when `peak_height` is not above zero
/// (NaN included). It is the higher of the peak and the bar `height`, clamped
/// so the marker never sits inside its bar and always stays inside the strip.
pub fn visualizer_peak_marker_bottom_for(
    height: f32,
    peak_height: f32,
    field_height: f32,
    marker_height: f32,
) -> Option<f32> {
    if peak_height.is_nan() || peak_height <= 0.0 {
        return None;
    }
    let top = (field_height - marker_height).max(0.0);
    Some(peak_height.max(height).clamp(0.0, top))
}

/// The LCD's peak marker: [`visualizer_peak_marker_bottom_for`] with the LCD's
/// fixed strip and one-pixel marker.
pub fn visualizer_peak_marker_bottom(height: f32, peak_height: f32) -> Option<f32> {
    visualizer_peak_marker_bottom_for(
        height,
        peak_height,
        LCD_VISUALIZER_HEIGHT,
        LCD_VISUALIZER_PEAK_HEIGHT,
    )
}

/// Resolves bar heights from reported levels for a `field_height`-tall strip:
/// missing levels yield all-zero bars, and each level is clamped to
/// `0.0..=1.0` before it scales the strip height, so the bars stay inside it.
/// Generic over the array length so the same rule scales the fine analyzer
/// bins and the ten equalizer bands a caller may read. Pure so the scaling is
/// testable without a renderer.
pub fn bar_heights_for<const N: usize>(levels: Option<[f32; N]>, field_height: f32) -> [f32; N] {
    levels.map_or([0.0; N], |levels| {
        levels.map(|level| clamp_with_nan_fallback(level, 0.0, 1.0, 0.0) * field_height)
    })
}

/// The LCD's bar heights: [`bar_heights_for`] with the fixed row height.
pub fn visualizer_bar_heights<const N: usize>(levels: Option<[f32; N]>) -> [f32; N] {
    bar_heights_for(levels, LCD_VISUALIZER_HEIGHT)
}

/// Splits a bar `height` into the ramp steps it reaches for a
/// `field_height`-tall strip, bottom first: each entry is the segment's visible
/// height and its color. The twelve ramp colors divide the strip into equal
/// absolute rows above the rail, so a taller bar adds the next color rather
/// than stretching the ramp over itself. The height clamps to
/// `0.0..=field_height` with NaN mapped to zero, and the returned heights sum
/// to the clamped height so a bar keeps its measured size. Zero-height steps
/// are omitted.
pub fn bar_segments_for(height: f32, field_height: f32) -> Vec<(f32, Color)> {
    let height = clamp_with_nan_fallback(height, 0.0, field_height, 0.0);
    let ramp_step = field_height / theme::analyzer_ramp().len() as f32;
    theme::analyzer_ramp()
        .iter()
        .enumerate()
        .filter_map(|(index, color)| {
            let shown = (height - index as f32 * ramp_step).clamp(0.0, ramp_step);
            (shown > 0.0).then_some((shown, *color))
        })
        .collect()
}

/// The LCD's bar segments: [`bar_segments_for`] with the fixed row height.
pub fn visualizer_bar_segments(height: f32) -> Vec<(f32, Color)> {
    bar_segments_for(height, LCD_VISUALIZER_HEIGHT)
}

/// The peak marker's color: the same gray the LCD draws above a fallen bar, so
/// the visualization window's larger field keeps the reference's peak row.
pub(in crate::ui::views) fn peak_marker_color() -> Color {
    theme::analyzer_peak()
}

/// Builds one bottom-aligned bar column from an already-resolved marker and
/// ramp segments: the peak marker, the spacers, and the segments stacked from
/// the top down.
fn bar_column_from_parts<'a, Theme, Renderer>(
    height: f32,
    marker_bottom: Option<f32>,
    segments: Vec<(f32, Color)>,
    field_height: f32,
    column_width: f32,
    marker_height: f32,
) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    // The bar's ramp segments stack from the top down, above a spacer
    // that fills the part of the strip its height does not reach. A
    // silent bar keeps its fixed-width slot through the column alone:
    // it draws no segment, but the column still has a nonzero fixed
    // size, so `Row::push` does not drop it.
    let mut column = Column::new()
        .width(Length::Fixed(column_width))
        .height(Length::Fixed(field_height));
    // The marker's bottom edge caps the drawn bar, so a full-height
    // bar gives its top pixel to the marker.
    let drawn = marker_bottom.map_or(height, |bottom| height.min(bottom));
    let spacer_height = match marker_bottom {
        Some(bottom) => {
            let above = field_height - bottom - marker_height;
            if above > 0.0 {
                column = column.push(Space::new().height(Length::Fixed(above)));
            }
            column = column.push(
                Container::new(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fixed(marker_height))
                    .style(|_theme| container::Style {
                        background: Some(peak_marker_color().into()),
                        ..container::Style::default()
                    }),
            );
            bottom - drawn
        }
        None => field_height - drawn,
    };
    if spacer_height > 0.0 {
        column = column.push(Space::new().height(Length::Fixed(spacer_height)));
    }
    for (segment_height, color) in segments.into_iter().rev() {
        column = column.push(
            Container::new(Space::new())
                .width(Length::Fill)
                .height(Length::Fixed(segment_height))
                .style(move |_theme| container::Style {
                    background: Some(color.into()),
                    ..container::Style::default()
                }),
        );
    }
    column
}

/// Builds one bottom-aligned bar column of `column_width` inside a
/// `field_height`-tall field, with an optional `marker_height`-tall peak marker
/// at `peak_height`: the ramp segments, the peak marker, and the spacers around
/// them.
pub(in crate::ui::views) fn bar_column_for<'a, Theme, Renderer>(
    height: f32,
    peak_height: f32,
    field_height: f32,
    column_width: f32,
    marker_height: f32,
) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    let marker_bottom =
        visualizer_peak_marker_bottom_for(height, peak_height, field_height, marker_height);
    let drawn = marker_bottom.map_or(height, |bottom| height.min(bottom));
    bar_column_from_parts(
        height,
        marker_bottom,
        bar_segments_for(drawn, field_height),
        field_height,
        column_width,
        marker_height,
    )
}

/// The LCD's bar column: the fixed one-pixel slot and one-pixel peak marker,
/// with the LCD's own peak and segment rules.
pub(super) fn visualizer_bar_column<'a, Theme, Renderer>(
    height: f32,
    peak_height: f32,
) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    let marker_bottom = visualizer_peak_marker_bottom(height, peak_height);
    let drawn = marker_bottom.map_or(height, |bottom| height.min(bottom));
    bar_column_from_parts(
        height,
        marker_bottom,
        visualizer_bar_segments(drawn),
        LCD_VISUALIZER_HEIGHT,
        LCD_VISUALIZER_BAR_WIDTH,
        LCD_VISUALIZER_PEAK_HEIGHT,
    )
}
