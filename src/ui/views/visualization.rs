//! The visualization window's field and title bar: the live analyzer or
//! waveform filling the window below the draggable `NOSTALGIA VISUALIZATION`
//! band.

use iced::alignment::Vertical;
use iced::widget::{Container, MouseArea, Row, container};
use iced::{Color, Element, Length};

use crate::audio::{ANALYZER_BINS, Spectrum};
use crate::settings::VisualizerMode;
use crate::ui::handlers::window::VISUALIZATION_WINDOW_TITLE;
use crate::ui::{Message, bevel, style, theme};

use super::now_playing::visualizer::{bar_column_for, bar_heights_for, scope_column_for};
use super::title_bar::{
    TITLE_BAR_BUTTON_WIDTH, TITLE_BAR_HEIGHT, title_band_content, title_bar_glyph_button,
};

/// The visualization field's width, in pixels: the window's 480 px body.
const VISUALIZATION_FIELD_WIDTH: f32 = 480.0;

/// The visualization field's height, in pixels: the 270 px window body below
/// the 12 px title band.
pub const VISUALIZATION_FIELD_HEIGHT: f32 = 270.0 - TITLE_BAR_HEIGHT;

/// The width of one analyzer column across the field. The fine analyzer has
/// [`ANALYZER_BINS`] bins, so the columns divide the window's 480 px width
/// evenly instead of the LCD's one-pixel pitch.
pub const VISUALIZATION_COLUMN_WIDTH: f32 = VISUALIZATION_FIELD_WIDTH / ANALYZER_BINS as f32;

/// The height of one peak marker in the field: the LCD's one-pixel gray peak
/// row, kept thin against the much taller field.
const VISUALIZATION_PEAK_HEIGHT: f32 = 1.0;

/// The visualization window's field: one bottom-aligned column per analyzer
/// bin across the 480 px body. [`VisualizerMode::Spectrum`] draws each bin's
/// ramp-shaded bar and gray peak marker, [`VisualizerMode::Scope`] draws one
/// one-pixel green marker per waveform sample around the field's midline, and
/// [`VisualizerMode::Off`] leaves the field black. The field keeps its fixed
/// size without a spectrum, so a silent preview never moves the title band.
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
    let row = if mode == VisualizerMode::Scope {
        let wave = spectrum.map_or([0.0; ANALYZER_BINS], |spectrum| spectrum.wave);
        wave.into_iter().fold(
            Row::new()
                .width(Length::Fixed(VISUALIZATION_FIELD_WIDTH))
                .height(Length::Fixed(VISUALIZATION_FIELD_HEIGHT))
                .align_y(Vertical::Bottom),
            |row, sample| {
                row.push(scope_column_for(
                    sample,
                    VISUALIZATION_FIELD_HEIGHT,
                    VISUALIZATION_COLUMN_WIDTH,
                ))
            },
        )
    } else {
        let visible = mode.visible();
        let spectrum = spectrum.filter(|_| visible);
        let peaks = peaks.filter(|_| visible);
        let peak_heights =
            bar_heights_for(peaks.map(|peaks| peaks.bars), VISUALIZATION_FIELD_HEIGHT);
        bar_heights_for(
            spectrum.map(|spectrum| spectrum.bars),
            VISUALIZATION_FIELD_HEIGHT,
        )
        .into_iter()
        .zip(peak_heights)
        .fold(
            Row::new()
                .width(Length::Fixed(VISUALIZATION_FIELD_WIDTH))
                .height(Length::Fixed(VISUALIZATION_FIELD_HEIGHT))
                .align_y(Vertical::Bottom),
            |row, (height, peak_height)| {
                row.push(bar_column_for(
                    height,
                    peak_height,
                    VISUALIZATION_FIELD_HEIGHT,
                    VISUALIZATION_COLUMN_WIDTH,
                    VISUALIZATION_PEAK_HEIGHT,
                ))
            },
        )
    };

    Container::new(row)
        .width(Length::Fixed(VISUALIZATION_FIELD_WIDTH))
        .height(Length::Fixed(VISUALIZATION_FIELD_HEIGHT))
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            ..container::Style::default()
        })
        .into()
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
