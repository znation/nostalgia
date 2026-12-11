//! The visualization window's field and title bar: the live analyzer or
//! waveform filling the window below the draggable `NOSTALGIA VISUALIZATION`
//! band.

use std::hash::{Hash, Hasher};

use iced::alignment::Vertical;
use iced::widget::{Container, MouseArea, Row, container, responsive};
use iced::{Color, Element, Length, Size};

use crate::audio::{ANALYZER_BINS, Spectrum};
use crate::settings::VisualizerMode;
use crate::ui::handlers::window::VISUALIZATION_WINDOW_TITLE;
use crate::ui::views::browse::rows::LazyRow;
use crate::ui::{Message, bevel, style, theme};

use super::now_playing::visualizer::{bar_column_for, bar_heights_for, scope_column_for};
use super::title_bar::{
    TITLE_BAR_BUTTON_WIDTH, TITLE_BAR_HEIGHT, title_band_content, title_bar_glyph_button,
};

/// The visualization field's windowed width, in pixels: the window's 480 px
/// body. The field fills larger windows too; this is the default
/// [`view_visualization_field`] size.
#[cfg(test)]
const VISUALIZATION_FIELD_WIDTH: f32 = 480.0;

/// The visualization field's windowed height, in pixels: the 270 px window
/// body below the 12 px title band.
#[cfg(test)]
pub const VISUALIZATION_FIELD_HEIGHT: f32 = 270.0 - TITLE_BAR_HEIGHT;

/// The width of one analyzer column across the windowed field. The fine
/// analyzer has [`ANALYZER_BINS`] bins, so the columns divide the window's
/// 480 px width evenly instead of the LCD's one-pixel pitch; a larger field
/// divides its own width by the same bin count.
#[cfg(test)]
pub const VISUALIZATION_COLUMN_WIDTH: f32 = VISUALIZATION_FIELD_WIDTH / ANALYZER_BINS as f32;

/// The height of one peak marker in the field: the LCD's one-pixel gray peak
/// row, kept thin against the much taller field.
const VISUALIZATION_PEAK_HEIGHT: f32 = 1.0;

/// The visualization window's field at its windowed size: [`VISUALIZATION_FIELD_WIDTH`]
/// by [`VISUALIZATION_FIELD_HEIGHT`]. See [`view_visualization_field_sized`]
/// for the drawing contract. Test-only, since the window uses the filling
/// builder; the fixed size is the reference a resize must scale beyond.
#[cfg(test)]
pub fn view_visualization_field<'a, Theme, Renderer>(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
) -> Element<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    view_visualization_field_sized(
        spectrum,
        peaks,
        mode,
        VISUALIZATION_FIELD_WIDTH,
        VISUALIZATION_FIELD_HEIGHT,
    )
}

/// The visualization window's field at `width` by `height`: one bottom-aligned
/// column per analyzer bin, each `width / ANALYZER_BINS` wide, with every bar
/// or scope row scaled to `height`. [`VisualizerMode::Spectrum`] draws each
/// bin's ramp-shaded bar and gray peak marker, [`VisualizerMode::Scope`] draws
/// one one-pixel green marker per waveform sample around the field's midline,
/// and [`VisualizerMode::Off`] leaves the field black. The field keeps its
/// size without a spectrum, so a silent preview never moves the title band.
pub fn view_visualization_field_sized<'a, Theme, Renderer>(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
    width: f32,
    height: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
{
    let width = width.max(1.0);
    let height = height.max(1.0);
    let column_width = width / ANALYZER_BINS as f32;
    let row = if mode == VisualizerMode::Scope {
        let wave = spectrum.map_or([0.0; ANALYZER_BINS], |spectrum| spectrum.wave);
        wave.into_iter().fold(
            Row::new()
                .width(Length::Fixed(width))
                .height(Length::Fixed(height))
                .align_y(Vertical::Bottom),
            |row, sample| row.push(scope_column_for(sample, height, column_width)),
        )
    } else {
        let visible = mode.visible();
        let spectrum = spectrum.filter(|_| visible);
        let peaks = peaks.filter(|_| visible);
        let peak_heights = bar_heights_for(peaks.map(|peaks| peaks.bars), height);
        bar_heights_for(spectrum.map(|spectrum| spectrum.bars), height)
            .into_iter()
            .zip(peak_heights)
            .fold(
                Row::new()
                    .width(Length::Fixed(width))
                    .height(Length::Fixed(height))
                    .align_y(Vertical::Bottom),
                |row, (bar_height, peak_height)| {
                    row.push(bar_column_for(
                        bar_height,
                        peak_height,
                        height,
                        column_width,
                        VISUALIZATION_PEAK_HEIGHT,
                    ))
                },
            )
    };

    Container::new(row)
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            ..container::Style::default()
        })
        .into()
}

/// The visualization window's field filling the space its window gives it:
/// [`view_visualization_field_sized`] inside iced's responsive widget, so a
/// fullscreen window's field grows with the screen instead of staying at the
/// windowed 480×258 size.
pub fn view_visualization_field_filling<'a, Theme, Renderer>(
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
) -> Element<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'static,
    <Theme as iced::widget::container::Catalog>::Class<'static>:
        From<iced::widget::container::StyleFn<'static, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'static,
{
    // iced's `responsive` rebuilds its content on every layout, and every
    // window is rebuilt and laid out on every message — the position and
    // marquee polls included. The built field is cached by
    // [`VisualizationFieldKey`], so only a spectrum reply (four a second), a
    // mode change, or a resize rebuilds its 78 columns.
    responsive(move |size| {
        let width = size.width.max(1.0);
        let height = size.height.max(1.0);
        let field = LazyRow::with_size_hint(
            VisualizationFieldKey {
                spectrum,
                peaks,
                mode,
                width,
                height,
            },
            Size::new(Length::Fixed(width), Length::Fixed(height)),
            |key: &VisualizationFieldKey| -> Element<'static, Message, Theme, Renderer> {
                view_visualization_field_sized(
                    key.spectrum,
                    key.peaks,
                    key.mode,
                    key.width,
                    key.height,
                )
            },
        );
        field.into()
    })
    .into()
}

/// The filling field's cache key: the drawing mode, the levels it draws, and
/// the size the window gives it. A spectrum reply or a resize revises it; the
/// other playback messages leave it alone.
#[derive(Clone, Copy)]
struct VisualizationFieldKey {
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    mode: VisualizerMode,
    width: f32,
    height: f32,
}

impl Hash for VisualizationFieldKey {
    /// Hashes the levels the built field draws. `f32` has no [`Hash`]
    /// implementation (NaN is not equal to itself), so each level and the size
    /// are hashed by their bit patterns; the field draws `bars` in spectrum
    /// mode and `wave` in scope mode, so both arrays take part and a changed
    /// drawing always rebuilds it. The unused `bands` array is left out.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.mode.hash(state);
        state.write_u32(self.width.to_bits());
        state.write_u32(self.height.to_bits());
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

/// The visualization window's bottom-right resize grip: the shared
/// [`super::view_resize_grip`] on the raised window face, whose press
/// publishes [`Message::VisualizationWindowResizeDragged`], matching the base
/// skin's corner grip.
pub fn view_visualization_resize_grip() -> Element<'static, Message> {
    super::view_resize_grip(Message::VisualizationWindowResizeDragged)
}

/// The visualization window's title bar: the app's tape-and-label band on a
/// raised [`theme::title_bar_fill()`] panel at [`TITLE_BAR_HEIGHT`]. The band
/// except the button is a [`MouseArea`], so a press anywhere on it emits
/// [`Message::VisualizationWindowDragged`] and the update loop begins dragging
/// that window; the `✕` button emits
/// [`Message::CloseVisualizationWindow`], which closes only this window.
pub fn view_visualization_title_bar() -> Element<'static, Message> {
    let drag_region = MouseArea::new(
        Container::new(title_band_content(VISUALIZATION_WINDOW_TITLE))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::VisualizationWindowDragged);

    bevel::raised_panel(
        Container::new(Row::new().push(drag_region).push(title_bar_glyph_button(
            "✕",
            TITLE_BAR_BUTTON_WIDTH,
            theme::shape_font(),
            Message::CloseVisualizationWindow,
        )))
        .width(Length::Fill)
        .height(Length::Fixed(TITLE_BAR_HEIGHT))
        .style(|_theme| style::title_bar_style()),
    )
}
