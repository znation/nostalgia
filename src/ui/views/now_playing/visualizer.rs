//! The LCD's visualizer row: the stored spectrum's clamped bar heights, the
//! one-pixel-wide analyzer columns that draw them, the held peak markers above
//! the bars, and the flag that hides both while the spectrum poll keeps
//! running.

use iced::{
    Color, Length,
    alignment::Vertical,
    mouse::Interaction,
    widget::{Column, Container, MouseArea, Row, Space, container},
};

use crate::audio::{ANALYZER_BINS, Spectrum};
use crate::clamp::clamp_with_nan_fallback;
use crate::equalizer::BAND_COUNT;
use crate::settings::VisualizerMode;
use crate::ui::{Message, theme};

/// The fixed height of the LCD's visualizer row, in pixels, and the maximum
/// height of one bar. The row keeps this height whether or not a preview
/// reports a spectrum, so loading one does not move the title or status text.
const LCD_VISUALIZER_HEIGHT: f32 = 24.0;

/// The fixed width of one visualizer column, in pixels. The reference capture
/// draws its analyzer as one-pixel-wide bars at one-pixel pitch, so a column
/// keeps its place as its height changes.
const LCD_VISUALIZER_BAR_WIDTH: f32 = 1.0;

/// The height of one ramp step, in pixels. The steps are absolute rows above
/// the rail rather than a gradient stretched over each bar, so a bar's color
/// follows its height: a short bar stops at the green low steps, and only a
/// full-height bar reaches the orange peak.
const LCD_VISUALIZER_RAMP_STEP: f32 = 2.0;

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

/// The peak marker's color: the base skin's `viscolor.txt` peak-dot gray.
const LCD_VISUALIZER_PEAK_COLOR: Color = Color::from_rgb8(150, 150, 150);

/// The analyzer's color ramp, bottom to top: dark green at the rail through
/// yellow to orange at the peaks, sampled from the mockup's 24 px analyzer.
const LCD_VISUALIZER_RAMP: [Color; 12] = [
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

/// The bottom edge of a band's peak marker, in pixels above the rail, or
/// `None` when `peak_height` is not above zero (NaN included). It is the
/// higher of the peak and the bar `height`, clamped so the marker never sits
/// inside its bar and always stays inside the strip.
pub fn visualizer_peak_marker_bottom(height: f32, peak_height: f32) -> Option<f32> {
    if peak_height.is_nan() || peak_height <= 0.0 {
        return None;
    }
    let top = LCD_VISUALIZER_HEIGHT - LCD_VISUALIZER_PEAK_HEIGHT;
    Some(peak_height.max(height).clamp(0.0, top))
}

/// Resolves the visualizer's bar heights from reported levels: missing levels
/// yield all-zero bars, and each level is clamped to `0.0..=1.0` before it
/// scales the fixed row height, so the bars stay inside their strip. Generic
/// over the array length so the same rule scales the fine analyzer bins the row
/// draws and the ten equalizer bands a caller may read. Pure so the scaling is
/// testable without a renderer.
pub fn visualizer_bar_heights<const N: usize>(levels: Option<[f32; N]>) -> [f32; N] {
    levels.map_or([0.0; N], |levels| {
        levels.map(|level| clamp_with_nan_fallback(level, 0.0, 1.0, 0.0) * LCD_VISUALIZER_HEIGHT)
    })
}

/// Splits a bar `height` into the ramp steps it reaches, bottom first: each
/// entry is the segment's visible height and its color. A step is one
/// [`LCD_VISUALIZER_RAMP_STEP`]-tall absolute row above the rail, so a taller
/// bar adds the next color rather than stretching the ramp over itself. The
/// height clamps to `0.0..=LCD_VISUALIZER_HEIGHT` with NaN mapped to zero, and
/// the returned heights sum to the clamped height so a bar keeps its measured
/// size. Zero-height steps are omitted.
pub fn visualizer_bar_segments(height: f32) -> Vec<(f32, Color)> {
    let height = clamp_with_nan_fallback(height, 0.0, LCD_VISUALIZER_HEIGHT, 0.0);
    LCD_VISUALIZER_RAMP
        .iter()
        .enumerate()
        .filter_map(|(index, color)| {
            let shown = (height - index as f32 * LCD_VISUALIZER_RAMP_STEP)
                .clamp(0.0, LCD_VISUALIZER_RAMP_STEP);
            (shown > 0.0).then_some((shown, *color))
        })
        .collect()
}

/// The scope's midline, in pixels from the strip's top: a waveform sample of
/// zero draws its one-pixel marker on this row.
const LCD_SCOPE_MIDLINE: f32 = (LCD_VISUALIZER_HEIGHT - LCD_VISUALIZER_BAR_WIDTH) / 2.0;

/// The row a scope sample's one-pixel marker draws on, measured from the
/// strip's top: `sample` clamps to `-1.0..=1.0` with NaN as zero, `1.0` reaches
/// the top row, `-1.0` the bottom row, and zero sits on the midline. The row is
/// rounded to a whole pixel so the scope's line stays crisp. Pure so the
/// waveform-to-screen mapping is testable without a renderer.
pub fn scope_marker_top(sample: f32) -> f32 {
    let sample = clamp_with_nan_fallback(sample, -1.0, 1.0, 0.0);
    (LCD_SCOPE_MIDLINE - sample * LCD_SCOPE_MIDLINE).round()
}

/// Builds one scope column: a fixed one-pixel-wide, full-height slot with a
/// one-pixel [`theme::LCD_GREEN`] marker on the row [`scope_marker_top`]
/// resolves, and spacers filling the rest of the strip. Every column keeps its
/// fixed-width slot even when its sample sits on the midline, so the whole
/// waveform stays aligned under the spectrum's columns.
fn scope_column<'a, Theme, Renderer>(sample: f32) -> Column<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    let top = scope_marker_top(sample);
    let mut column = Column::new()
        .width(Length::Fixed(LCD_VISUALIZER_BAR_WIDTH))
        .height(Length::Fixed(LCD_VISUALIZER_HEIGHT));
    if top > 0.0 {
        column = column.push(Space::new().height(Length::Fixed(top)));
    }
    column = column.push(
        Container::new(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(LCD_VISUALIZER_BAR_WIDTH))
            .style(|_theme| container::Style {
                background: Some(theme::LCD_GREEN.into()),
                ..container::Style::default()
            }),
    );
    let below = LCD_VISUALIZER_HEIGHT - top - LCD_VISUALIZER_BAR_WIDTH;
    if below > 0.0 {
        column = column.push(Space::new().height(Length::Fixed(below)));
    }
    column
}
/// peak marker at `peak_height`, drawing the ramp segments, the peak marker,
/// and the spacers around them.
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
    // The bar's ramp segments stack from the top down, above a spacer
    // that fills the part of the strip its height does not reach. A
    // silent bar keeps its fixed-width slot through the column alone:
    // it draws no segment, but the column still has a nonzero fixed
    // size, so `Row::push` does not drop it.
    let mut column = Column::new()
        .width(Length::Fixed(LCD_VISUALIZER_BAR_WIDTH))
        .height(Length::Fixed(LCD_VISUALIZER_HEIGHT));
    let marker_bottom = visualizer_peak_marker_bottom(height, peak_height);
    // The marker's bottom edge caps the drawn bar, so a full-height
    // bar gives its top pixel to the marker.
    let drawn = marker_bottom.map_or(height, |bottom| height.min(bottom));
    let segments = visualizer_bar_segments(drawn);
    let spacer_height = match marker_bottom {
        Some(bottom) => {
            let above = LCD_VISUALIZER_HEIGHT - bottom - LCD_VISUALIZER_PEAK_HEIGHT;
            if above > 0.0 {
                column = column.push(Space::new().height(Length::Fixed(above)));
            }
            column = column.push(
                Container::new(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fixed(LCD_VISUALIZER_PEAK_HEIGHT))
                    .style(|_theme| container::Style {
                        background: Some(LCD_VISUALIZER_PEAK_COLOR.into()),
                        ..container::Style::default()
                    }),
            );
            bottom - drawn
        }
        None => LCD_VISUALIZER_HEIGHT - drawn,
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
pub fn now_playing_visualizer_row<'a, Theme, Renderer>(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
) -> MouseArea<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog + iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::text::Catalog>::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    let row = if mode == VisualizerMode::Scope {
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
    };
    MouseArea::new(row)
        .on_press(Message::CycleVisualizerMode)
        .interaction(Interaction::Pointer)
}
