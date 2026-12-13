//! The LCD's visualizer row: the geometry constants both drawing modes share,
//! the flag that hides the stored spectrum while the poll keeps running, and
//! the cached row built from the `spectrum` and `scope` child modules.

use iced::{
    Element, Length, Size,
    alignment::Vertical,
    mouse::Interaction,
    widget::{MouseArea, Row},
};

use crate::audio::{ANALYZER_BINS, Spectrum};
use crate::settings::VisualizerMode;
use crate::ui::Message;
use crate::ui::views::browse::rows::LazyRow;

mod scope;
mod spectrum;

pub use self::scope::*;
pub use self::spectrum::*;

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
/// alone. The key is compared by value ([`Spectrum`] derives
/// [`PartialEq`]), so a reply that draws the same row reuses it.
#[derive(Clone, Copy, PartialEq)]
struct VisualizerRowKey {
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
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
