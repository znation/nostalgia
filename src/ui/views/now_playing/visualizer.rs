//! The LCD's visualizer row: the stored spectrum's clamped bar heights, the
//! one-pixel-wide analyzer columns that draw them, the held peak markers above
//! the bars, and the flag that hides both while the spectrum poll keeps
//! running.

use std::hash::{Hash, Hasher};

use iced::{
    Color, Element, Length, Size,
    alignment::Vertical,
    mouse::Interaction,
    widget::{Column, Container, MouseArea, Row, Space, container},
};

use crate::audio::{ANALYZER_BINS, Spectrum};
use crate::clamp::clamp_with_nan_fallback;
use crate::equalizer::BAND_COUNT;
use crate::settings::VisualizerMode;
use crate::ui::views::browse::rows::LazyRow;
use crate::ui::{Message, theme};

/// The fixed height of the LCD's visualizer row, in pixels, and the maximum
/// height of one bar. The row keeps this height whether or not a preview
/// reports a spectrum, so loading one does not move the title or status text.
const LCD_VISUALIZER_HEIGHT: f32 = 24.0;

/// The fixed width of one visualizer column, in pixels. The reference capture
/// draws its analyzer as one-pixel-wide bars at one-pixel pitch, so a column
/// keeps its place as its height changes.
const LCD_VISUALIZER_BAR_WIDTH: f32 = 1.0;

/// How far a held peak drops on each spectrum reply, as a fraction of full
/// height: 3 px of the 24 px strip, so a peak falls the whole strip in about
/// two seconds at the poll's four replies a second.
const LCD_VISUALIZER_PEAK_FALL: f32 = 0.125;

/// How far a bar may drop on each spectrum reply, as a fraction of full
/// height, so a band falls from full to the rail in four polls (about one
/// second at the poll's four replies a second).
const LCD_VISUALIZER_BAR_FALL: f32 = 0.25;

/// The height of one peak marker, in pixels.
const LCD_VISUALIZER_PEAK_HEIGHT: f32 = 1.0;

/// The spectrum the LCD should draw: the stored bars only while the visualizer
/// is visible, otherwise nothing. Hiding changes only what the LCD draws —
/// `WinampPlayer::spectrum` and the spectrum poll keep running, so turning the
/// visualizer back on shows the current bars instead of waiting for a new
/// reply.
pub fn visible_spectrum(spectrum: Option<Spectrum>, visualizer_visible: bool) -> Option<Spectrum> {
    if visualizer_visible { spectrum } else { None }
}

/// The peak levels after a spectrum reply: each band holds the higher of its
/// reported level and the previous peak less [`LCD_VISUALIZER_PEAK_FALL`],
/// floored at zero. Reported bands are clamped to `0.0..=1.0` with NaN as
/// zero, and a missing `previous` counts as all zeros. A missing `spectrum`
/// clears the peaks. Pure so the hold-and-fall rule is testable.
pub fn next_spectrum_peaks(
    previous: Option<Spectrum>,
    spectrum: Option<Spectrum>,
) -> Option<Spectrum> {
    fall_toward(previous, spectrum, LCD_VISUALIZER_PEAK_FALL)
}

/// The bar levels after a spectrum reply: each band jumps to a louder reported
/// level at once and otherwise drops at most [`LCD_VISUALIZER_BAR_FALL`] below
/// the previous bar, floored at zero. Clamping and the missing-`previous` and
/// missing-`spectrum` cases follow [`next_spectrum_peaks`]. Pure so the
/// falloff is testable.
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

/// The row a scope sample's one-pixel marker draws on inside a
/// `field_height`-tall strip, measured from the strip's top: `sample` clamps to
/// `-1.0..=1.0` with NaN as zero, `1.0` reaches the top row, `-1.0` the bottom
/// row, and zero sits on the midline. The row is rounded to a whole pixel so
/// the scope's line stays crisp. Pure so the waveform-to-screen mapping is
/// testable without a renderer.
pub fn scope_marker_top_for(sample: f32, field_height: f32) -> f32 {
    let sample = clamp_with_nan_fallback(sample, -1.0, 1.0, 0.0);
    let midline = (field_height - LCD_VISUALIZER_BAR_WIDTH) / 2.0;
    (midline - sample * midline).round()
}

/// The LCD's scope row: [`scope_marker_top_for`] with the fixed row height.
pub fn scope_marker_top(sample: f32) -> f32 {
    scope_marker_top_for(sample, LCD_VISUALIZER_HEIGHT)
}

/// The peak marker's color: the same gray the LCD draws above a fallen bar, so
/// the visualization window's larger field keeps the reference's peak row.
pub(in crate::ui::views) fn peak_marker_color() -> Color {
    theme::analyzer_peak()
}

/// Builds one scope column from an already-resolved marker `top`: a fixed
/// `column_width`-wide, `field_height`-tall slot with a one-pixel
/// [`theme::lcd_green()`] marker on that row and spacers filling the rest of
/// the strip. Every column keeps its fixed-width slot even when its sample
/// sits on the midline, so the whole waveform stays aligned under the
/// spectrum's columns.
fn scope_column_from_top<'a, Theme, Renderer>(
    top: f32,
    field_height: f32,
    column_width: f32,
) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    let mut column = Column::new()
        .width(Length::Fixed(column_width))
        .height(Length::Fixed(field_height));
    if top > 0.0 {
        column = column.push(Space::new().height(Length::Fixed(top)));
    }
    column = column.push(
        Container::new(Space::new())
            .width(Length::Fixed(LCD_VISUALIZER_BAR_WIDTH))
            .height(Length::Fixed(LCD_VISUALIZER_BAR_WIDTH))
            .style(|_theme| container::Style {
                background: Some(theme::lcd_green().into()),
                ..container::Style::default()
            }),
    );
    let below = field_height - top - LCD_VISUALIZER_BAR_WIDTH;
    if below > 0.0 {
        column = column.push(Space::new().height(Length::Fixed(below)));
    }
    column
}

/// Builds one scope column with [`scope_marker_top_for`] resolving its marker
/// row for `field_height`.
pub(in crate::ui::views) fn scope_column_for<'a, Theme, Renderer>(
    sample: f32,
    field_height: f32,
    column_width: f32,
) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    scope_column_from_top(
        scope_marker_top_for(sample, field_height),
        field_height,
        column_width,
    )
}

/// The LCD's scope column: the fixed one-pixel slot with the LCD's marker row.
fn scope_column<'a, Theme, Renderer>(sample: f32) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    scope_column_from_top(
        scope_marker_top(sample),
        LCD_VISUALIZER_HEIGHT,
        LCD_VISUALIZER_BAR_WIDTH,
    )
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
fn visualizer_bar_column<'a, Theme, Renderer>(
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

/// Builds the LCD's visualizer row: [`ANALYZER_BINS`] bottom-aligned,
/// one-pixel-wide columns, left to right in increasing-frequency order, inside
/// a row of fixed [`LCD_VISUALIZER_HEIGHT`]. In [`VisualizerMode::Spectrum`]
/// each column is a shaded bar, from dark green at the rail up its earned ramp
/// steps to orange at its top, with the held peak marker above it; in
/// [`VisualizerMode::Scope`] each column is a one-pixel green marker whose row
/// follows the waveform sample [`scope_marker_top`] resolves around the
/// midline; in [`VisualizerMode::Off`] every column is empty but keeps its
/// slot. Every bin keeps a fixed-width slot even when its height is zero, so a
/// real spectrum with silent bins still draws the whole field. A missing
/// spectrum draws the same row with zero-height bars (or a flat scope line),
/// so the title and status text keep their places in every playback state.
/// Generic over the theme and renderer so the tests can lay it out with
/// iced's null renderer. The row is a mouse area: a left press publishes
/// [`Message::CycleVisualizerMode`] in every playback state, whether the bars
/// are shown or hidden, cycling spectrum → scope → off. A spectrum bin with a
/// positive entry in `peaks` also draws a 1 px gray marker above its bar (see
/// [`visualizer_peak_marker_bottom`]); a bar at full height gives its top pixel
/// to the marker, and a bin without one draws only its bar.
///
/// The row's element is cached by [`VisualizerRowKey`]: a spectrum reply
/// changes the key and rebuilds the [`ANALYZER_BINS`] columns, while a
/// position or marquee tick leaves it unchanged and reuses the built row and
/// its resolved layout, so the LCD does not rebuild every analyzer column on
/// every message.
pub fn now_playing_visualizer_row<'a, Renderer>(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
) -> MouseArea<'a, Message, iced::Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer + iced::advanced::Renderer + 'a + 'static,
{
    let row = LazyRow::with_size_hint(
        VisualizerRowKey {
            spectrum,
            peaks,
            mode,
        },
        Size::new(Length::Shrink, Length::Fixed(LCD_VISUALIZER_HEIGHT)),
        |key: &VisualizerRowKey| -> Element<'static, Message, iced::Theme, Renderer> {
            lcd_visualizer_row(key.spectrum, key.peaks, key.mode).into()
        },
    );
    MouseArea::new(row)
        .on_press(Message::CycleVisualizerMode)
        .interaction(Interaction::Pointer)
}

/// The LCD visualizer row's cache key: the drawing mode and the levels it
/// draws. A spectrum reply revises it; the other playback polls leave it
/// alone.
#[derive(Clone, Copy)]
struct VisualizerRowKey {
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
}

impl Hash for VisualizerRowKey {
    /// Hashes the levels the built row draws. `f32` has no [`Hash`]
    /// implementation (NaN is not equal to itself), so each level is hashed by
    /// its bit pattern; the row draws `bars` in spectrum mode and `wave` in
    /// scope mode, so both arrays take part and a changed drawing always
    /// rebuilds it. The unused `bands` array is left out.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.mode.hash(state);
        for spectrum in [self.spectrum, self.peaks] {
            match spectrum {
                Some(spectrum) => {
                    state.write_u8(1);
                    for level in spectrum.bars.iter().chain(spectrum.wave.iter()) {
                        state.write_u32(level.to_bits());
                    }
                }
                None => state.write_u8(0),
            }
        }
    }
}

/// Builds the uncached element [`now_playing_visualizer_row`] hands to its
/// [`LazyRow`]. Owns the levels it draws, so the cached element is `'static`.
fn lcd_visualizer_row<Renderer>(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
) -> Row<'static, Message, iced::Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer + 'static,
{
    if mode == VisualizerMode::Scope {
        let wave = spectrum.map_or([0.0; ANALYZER_BINS], |spectrum| spectrum.wave);
        wave.into_iter().fold(
            Row::new()
                .height(Length::Fixed(LCD_VISUALIZER_HEIGHT))
                .align_y(Vertical::Bottom),
            |row, sample| row.push(scope_column(sample)),
        )
    } else {
        let visible = mode.visible();
        let spectrum = spectrum.filter(|_| visible);
        let peaks = peaks.filter(|_| visible);
        let peak_heights = visualizer_bar_heights(peaks.map(|peaks| peaks.bars));
        visualizer_bar_heights(spectrum.map(|spectrum| spectrum.bars))
            .into_iter()
            .zip(peak_heights)
            .fold(
                Row::new()
                    .height(Length::Fixed(LCD_VISUALIZER_HEIGHT))
                    .align_y(Vertical::Bottom),
                |row, (height, peak_height)| row.push(visualizer_bar_column(height, peak_height)),
            )
    }
}
