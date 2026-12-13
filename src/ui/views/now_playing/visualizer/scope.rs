//! The oscilloscope's drawing: the sample-to-row mapping and the fixed-width
//! waveform columns that mark each sample on its row.

use iced::{
    Length,
    widget::{Column, Container, Space, container},
};

use crate::clamp::clamp_with_nan_fallback;
use crate::ui::{Message, theme};

use super::{LCD_VISUALIZER_BAR_WIDTH, LCD_VISUALIZER_HEIGHT};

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
pub(super) fn scope_column<'a, Theme, Renderer>(sample: f32) -> Column<'a, Message, Theme, Renderer>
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
