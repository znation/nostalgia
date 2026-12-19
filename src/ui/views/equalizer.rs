//! The equalizer panel: the on/off button, the AUTO toggle, the sunken preset field, the response
//! curve with its dim 0 dB and band guides, and one row of a vertical preamp slider, a dB scale,
//! and the [`BAND_COUNT`] vertical band sliders.

use iced::{
    Element, Length,
    mouse::{Interaction, ScrollDelta},
    widget::{Column, Container, MouseArea, Row, Space, Text, VerticalSlider, container},
};

use crate::equalizer::{
    BAND_COUNT, BAND_FREQUENCIES, CustomPreset, GAIN_MAX_DB, GAIN_MIN_DB, PRESETS, Preset,
    PresetChoice, clamp_gain,
};
use crate::ui::{Message, bevel, style, theme};

use iced::widget::Button;

use super::browse::rows::LazyRow;
use super::modal::{modal_overlay, panel_heading};
use super::options::options_row_style;
use super::{EQ_STEP, fixed_width_toggle_button, spacer, toggle_button};

/// The horizontal gap between adjacent equalizer band columns. Without it the labels sit edge to
/// edge, so `170`, `310`, `600`, and `1K` read as one number in the rendered panel.
const BAND_ROW_SPACING: f32 = 6.0;

/// The pinned width of every band slider column, in pixels: the widest frequency label (`600`)
/// advances 36 px at [`EQ_TEXT_SIZE`], and the pin carries 4 px of slack over it, so a label
/// change that widens a frequency past the pin fails the fit test instead of overflowing into the
/// next column. Pinning every column to one width makes the band row's width the constant
/// [`BAND_ROW_WIDTH`], which the response curve's plot pins to as well.
pub(super) const EQ_BAND_COLUMN_WIDTH: f32 = 40.0;

/// The width the band row lays out at, in pixels: the ten pinned band columns plus the
/// [`BAND_ROW_SPACING`] gaps between them. The response curve pins its plot to this width, so
/// the curve's x-range — and every band guide over it — matches the sliders beneath it whatever
/// the panel's width.
pub(super) const BAND_ROW_WIDTH: f32 =
    BAND_COUNT as f32 * EQ_BAND_COLUMN_WIDTH + (BAND_COUNT - 1) as f32 * BAND_ROW_SPACING;

/// The height of every equalizer slider's rail, in pixels. The preamp, the dB scale, and the band
/// sliders share it so their labels land on one row.
pub(super) const EQ_SLIDER_HEIGHT: f32 = 100.0;

/// The preamp slider's container id, used only by the layout tests to find the laid-out slider and
/// publish a wheel roll over it.
#[cfg(test)]
pub(crate) const EQ_PREAMP_SLIDER_ID: &str = "equalizer-preamp";

/// The container id for equalizer band `index`, the test-only counterpart of
/// [`EQ_PREAMP_SLIDER_ID`].
#[cfg(test)]
pub(crate) fn eq_band_slider_id(index: usize) -> String {
    format!("equalizer-band-{index}")
}

/// The response curve's horizontal resolution: one green segment per column, so the line reads as a
/// smooth trace over the ten band sliders.
pub(super) const RESPONSE_CURVE_COLUMNS: usize = 64;

/// The fixed height of the response curve's plot, in pixels: tall enough for the trace's boost
/// and cut swings to read as a curve rather than a thin strip, the classic EQ graph's proportion
/// of the panel at this project's scale. The panel keeps it whether the curve is flat or shaped,
/// so the band sliders below never move.
pub(super) const RESPONSE_CURVE_HEIGHT: f32 = 64.0;

/// The height of one response-curve segment, in pixels. Adjacent segments touch, so the dots read
/// as one continuous line.
pub(super) const RESPONSE_CURVE_LINE_HEIGHT: f32 = 2.0;

/// The thickness of the response curve's reference guide, in pixels: the size of each dot on the 0
/// dB line and the width of each band marker. It is kept distinct from
/// [`RESPONSE_CURVE_LINE_HEIGHT`] so the trace's height filter still counts only trace segments.
pub(super) const RESPONSE_CURVE_GUIDE_THICKNESS: f32 = 1.0;

/// The equalizer on/off button's label: the base skin's plain `EQ`. The button's
/// chrome carries the on/off state — sunken while on — not the word, so the
/// label never swaps and the row beside it never reflows.
pub(super) const EQ_LABEL: &str = "EQ";

/// The equalizer AUTO button's label: the base skin's plain `AUTO`, sunken while
/// genre-matched presets are on.
pub(super) const AUTO_LABEL: &str = "AUTO";

/// The AUTO button's fixed width, pinned wide enough for `AUTO` in the
/// letterform face at 16 (46 px of text plus the button's 20 px horizontal
/// padding) so a label change cannot reflow the preset field beside it.
pub(super) const AUTO_BUTTON_WIDTH: f32 = 66.0;

/// The on-grid size the equalizer's dB-scale and band/preamp labels hand iced,
/// in pixels: the out-of-grid 12 they replaced, rebased onto the 8-px grid the
/// vendored faces shape crisply (only multiples of 8 are crisp), drawn in
/// [`theme::ui_font`].
const EQ_TEXT_SIZE: f32 = 16.0;

/// The on-grid size of the preset field's closed label and the preset menu's
/// rows, the 12 they replaced — [`theme::ui_font`] again.
const PICK_LIST_TEXT_SIZE: f32 = 16.0;

/// The equalizer on/off button: sunken while `enabled`, ordinary while off.
pub(super) fn eq_toggle(enabled: bool) -> Button<'static, Message> {
    toggle_button(
        EQ_LABEL,
        theme::ui_font(),
        Message::ToggleEqualizer,
        enabled,
    )
}

/// The AUTO button: sunken while `auto`, ordinary while off, pinned to [`AUTO_BUTTON_WIDTH`].
pub(super) fn auto_toggle(auto: bool) -> Button<'static, Message> {
    fixed_width_toggle_button(
        AUTO_LABEL,
        AUTO_BUTTON_WIDTH,
        theme::ui_font(),
        Message::ToggleEqAuto,
        auto,
    )
}

/// The preset pick list's label when no named preset is applied. Classic Winamp names a hand-tuned
/// curve `Custom`, so the closed control names the curve instead of showing an empty placeholder
/// while `AppState::eq_preset` is `None`, including a fresh launch with a flat curve.
pub(super) const CUSTOM_PRESET_LABEL: &str = "Custom";

/// The equalizer preset field's closed label: an applied preset's name, or
/// [`CUSTOM_PRESET_LABEL`] for a hand-tuned curve. The field's button draws it
/// while no built-in preset is applied, so the control names the curve instead
/// of showing an empty placeholder.
pub(super) fn preset_pick_list_label(preset: Option<Preset>) -> &'static str {
    preset.map_or(CUSTOM_PRESET_LABEL, |preset| preset.name)
}

/// Builds the preset menu's items for one refresh: the `Save preset…` row
/// first, then `Rename preset…` and `Delete preset…` when `has_applied_custom`,
/// then the built-ins in [`PRESETS`] order, then `customs` in stored order.
/// Rebuilt every
/// refresh — [`PRESETS`] is static, but a saved custom's row appears the
/// moment the naming panel saves it — and pure so the order is testable
/// without an iced `Element`. The closed label still resolves through
/// [`preset_pick_list_label`] unchanged: it names only built-ins, so an
/// applied custom keeps reading [`CUSTOM_PRESET_LABEL`].
pub(in crate::ui) fn preset_choices(
    customs: &[CustomPreset],
    has_applied_custom: bool,
) -> Vec<PresetChoice> {
    let mut choices = Vec::with_capacity(PRESETS.len() + customs.len() + 3);
    choices.push(PresetChoice::Save);
    if has_applied_custom {
        choices.push(PresetChoice::Rename);
        choices.push(PresetChoice::Delete);
    }
    choices.extend(PRESETS.iter().copied().map(PresetChoice::BuiltIn));
    choices.extend(customs.iter().cloned().map(PresetChoice::Custom));
    choices
}

/// Resolves the response curve's segment offsets from the stored band gains.
///
/// The result holds exactly `columns` values, each the segment's height above the plot's bottom:
/// `0.0` at [`GAIN_MIN_DB`], `0.5` at `0.0`, and `1.0` at [`GAIN_MAX_DB`]. Column 0 sits on the
/// first band and the last column on the last band; each span between adjacent bands is eased with
/// the cubic smoothstep `f * f * (3 - 2f)`, so the line meets every band at a zero slope instead of
/// leaving a corner. The curve still passes exactly through each band's gain, so it follows the
/// same gains the sliders and `BandFilter` use. A flat, all-minimum, or all-maximum curve is
/// unchanged. Each band passes through [`clamp_gain`] first, so a NaN or out-of-range stored gain
/// cannot leave the plot; the smoothstep is monotone and the endpoint offsets are clamped, so no
/// eased value leaves `0.0..=1.0` either.
///
/// `columns == 0` returns an empty vector, and `columns == 1` returns the first band's offset
/// rather than dividing by zero. Pure so the shape is testable without an iced `Element`.
pub(super) fn response_curve_offsets(bands: &[f32; BAND_COUNT], columns: usize) -> Vec<f32> {
    if columns == 0 {
        return Vec::new();
    }

    let offsets: Vec<f32> = bands
        .iter()
        .map(|gain| (clamp_gain(*gain) - GAIN_MIN_DB) / (GAIN_MAX_DB - GAIN_MIN_DB))
        .collect();
    if columns == 1 {
        return vec![offsets[0]];
    }

    let band_span = (BAND_COUNT - 1) as f32;
    let column_step = band_span / (columns - 1) as f32;
    (0..columns)
        .map(|column| {
            let position = column as f32 * column_step;
            let lower = (position.floor() as usize).min(BAND_COUNT - 1);
            if lower + 1 == BAND_COUNT {
                return offsets[lower];
            }
            let fraction = position - lower as f32;
            let eased = fraction * fraction * (3.0 - 2.0 * fraction);
            offsets[lower] + eased * (offsets[lower + 1] - offsets[lower])
        })
        .collect()
}

/// Builds the equalizer's dB scale: `+12 DB` at the rail's top, `0 DB` in the middle, and `-12 DB`
/// at its bottom. The column is exactly [`EQ_SLIDER_HEIGHT`] tall and its two fill `Space`s split
/// the leftover height evenly, so the middle label centers on the rail beside it. Pressing a label
/// sends [`Message::EqBandsSetAll`] with its gain, as in Winamp.
pub(super) fn db_scale_column() -> Column<'static, Message> {
    Column::new()
        .width(Length::Shrink)
        .height(Length::Fixed(EQ_SLIDER_HEIGHT))
        .push(scale_label("+12 DB", GAIN_MAX_DB))
        .push(Space::new().height(Length::Fill))
        .push(scale_label("0 DB", 0.0))
        .push(Space::new().height(Length::Fill))
        .push(scale_label("-12 DB", GAIN_MIN_DB))
}

/// One clickable dB scale label that sets every band to `gain`.
fn scale_label(label: &'static str, gain: f32) -> MouseArea<'static, Message> {
    MouseArea::new(Text::new(label).size(EQ_TEXT_SIZE).font(theme::ui_font()))
        .on_press(Message::EqBandsSetAll(gain))
        .interaction(Interaction::Pointer)
}

/// Builds one equalizer slider column: a [`VerticalSlider`] over a gain, sized to
/// [`EQ_SLIDER_HEIGHT`] and stepped by [`EQ_STEP`], with its `label` beneath it at the band labels'
/// text size. The preamp column and each of the ten band columns share this shape; only the
/// slider's value and change message differ, so the construction lives here once. Every EQ slider
/// draws the shared base-skin [`style::chrome_slider_style`] chrome — the dark sunken groove and
/// blocky chrome thumb — untinted by the gain it carries, so a band's position reads from the
/// thumb alone. Releasing the slider sends [`Message::MixerReleased`], ending the LCD's gain
/// readout.
///
/// `on_scroll` receives a plain wheel roll over the slider and returns that slider's wheel message;
/// the slider's own Ctrl+wheel step still runs first and keeps the wheel when it captures it.
fn eq_slider_column<'a>(
    value: f32,
    label: &'a str,
    on_change: impl Fn(f32) -> Message + 'a,
    on_scroll: impl Fn(ScrollDelta) -> Message + 'a,
) -> Column<'a, Message> {
    Column::new()
        .push(
            MouseArea::new(
                VerticalSlider::new(GAIN_MIN_DB..=GAIN_MAX_DB, value, on_change)
                    .step(EQ_STEP)
                    .on_release(Message::MixerReleased)
                    .height(Length::Fixed(EQ_SLIDER_HEIGHT))
                    .style(|_theme, status| style::chrome_slider_style(status)),
            )
            .on_scroll(on_scroll),
        )
        .push(Text::new(label).size(EQ_TEXT_SIZE).font(theme::ui_font()))
}

/// Builds the equalizer's preamp column: a [`VerticalSlider`] over the `Preamp` label, matching a
/// band column's shape so it sits in the band row. The slider spans `GAIN_MIN_DB..=GAIN_MAX_DB` in
/// [`EQ_STEP`] increments and draws the same base-skin chrome every band slider does.
pub(super) fn preamp_column(preamp: f32) -> Column<'static, Message> {
    eq_slider_column(
        preamp,
        "Preamp",
        Message::EqPreampChange,
        super::eq_preamp_wheel_message,
    )
}

/// Builds the response curve row: one green line segment per
/// [`RESPONSE_CURVE_COLUMNS`] column, placed at the height
/// [`response_curve_offsets`] gives for the stored band gains. Behind the trace
/// it draws a dim reference grid: a dotted line on the 0 dB midline and one
/// full-height marker at each band's `i / (BAND_COUNT - 1)` position, from the
/// plot's left edge to its right edge, both in [`theme::lcd_green_dim()`]. The
/// trace draws last, over the guide. The row keeps the fixed
/// [`RESPONSE_CURVE_HEIGHT`] for every curve, flat included, so the band sliders
/// below keep their places, and pins its width to [`BAND_ROW_WIDTH`] — the
/// band row's own width — so the plot spans exactly the sliders beneath it,
/// never the panel's whole width. The preamp is not plotted: it is a uniform
/// gain offset, not a bend in the curve. Generic over the theme and renderer
/// so the tests can lay it out with iced's null renderer.
///
/// The row is cached by [`ResponseCurveKey`]: its built trace, guide, and
/// markers depend only on the stored band gains, so a view refresh that leaves
/// them alone — a position, spectrum, or marquee poll, or a mouse move — reuses
/// the built element and its resolved layout instead of rebuilding the 64
/// trace columns and guide dots. A band change (a slider drag, wheel, preset
/// pick, or remote command) revises the key and rebuilds the row.
pub(super) fn response_curve_row<Theme, Renderer>(
    bands: &[f32; BAND_COUNT],
) -> Element<'static, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'static,
    <Theme as iced::widget::container::Catalog>::Class<'static>:
        From<iced::widget::container::StyleFn<'static, Theme>>,
    Renderer: iced::advanced::Renderer + 'static,
{
    LazyRow::with_size_hint(
        ResponseCurveKey { bands: *bands },
        iced::Size::new(
            Length::Fixed(BAND_ROW_WIDTH),
            Length::Fixed(RESPONSE_CURVE_HEIGHT),
        ),
        |key: &ResponseCurveKey| -> Element<'static, Message, Theme, Renderer> {
            build_response_curve_row(key.bands)
        },
    )
    .into()
}

/// The response curve row's cache key: the band gains it plots, compared by
/// value. Nothing else the row draws varies, so an unchanged curve can reuse
/// the built row and its layout.
#[derive(Clone, Copy, PartialEq)]
struct ResponseCurveKey {
    bands: [f32; BAND_COUNT],
}

/// Builds the uncached row [`response_curve_row`] hands to its [`LazyRow`].
/// Owns the gains it plots, so the cached element is `'static`.
fn build_response_curve_row<Theme, Renderer>(
    bands: [f32; BAND_COUNT],
) -> Element<'static, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog + 'static,
    <Theme as iced::widget::container::Catalog>::Class<'static>:
        From<iced::widget::container::StyleFn<'static, Theme>>,
    Renderer: iced::advanced::Renderer + 'static,
{
    let guide_style = |_theme: &Theme| container::Style {
        background: Some(theme::lcd_green_dim().into()),
        ..container::Style::default()
    };

    let mut markers = Row::new().width(Length::Fill).height(Length::Fill);
    for index in 0..BAND_COUNT {
        markers = markers.push(
            Container::new(Space::new())
                .width(Length::Fixed(RESPONSE_CURVE_GUIDE_THICKNESS))
                .height(Length::Fill)
                .style(guide_style),
        );
        if index + 1 < BAND_COUNT {
            markers = markers.push(Space::new().width(Length::Fill));
        }
    }

    let mut zero_guide = Row::new()
        .width(Length::Fill)
        .height(Length::Fixed(RESPONSE_CURVE_GUIDE_THICKNESS));
    for _ in 0..RESPONSE_CURVE_COLUMNS {
        let dot = Container::new(Space::new())
            .width(Length::Fixed(RESPONSE_CURVE_GUIDE_THICKNESS))
            .height(Length::Fixed(RESPONSE_CURVE_GUIDE_THICKNESS))
            .style(guide_style);
        zero_guide = zero_guide.push(Container::new(dot).center_x(Length::Fill));
    }
    let guide_half = (RESPONSE_CURVE_HEIGHT - RESPONSE_CURVE_GUIDE_THICKNESS) / 2.0;
    let zero_guide = Column::new()
        .width(Length::Fill)
        .height(Length::Fixed(RESPONSE_CURVE_HEIGHT))
        .push(Space::new().height(Length::Fixed(guide_half)))
        .push(zero_guide)
        .push(Space::new().height(Length::Fixed(guide_half)));

    let line_span = RESPONSE_CURVE_HEIGHT - RESPONSE_CURVE_LINE_HEIGHT;
    let mut row = Row::new().width(Length::Fill).height(Length::Fill);
    for offset in response_curve_offsets(&bands, RESPONSE_CURVE_COLUMNS) {
        let above = (1.0 - offset) * line_span;
        let below = offset * line_span;
        let segment = Container::new(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(RESPONSE_CURVE_LINE_HEIGHT))
            .style(|_theme| container::Style {
                background: Some(theme::lcd_green().into()),
                ..container::Style::default()
            });
        row = row.push(
            Container::new(
                Column::new()
                    .width(Length::Fill)
                    .push(Space::new().height(Length::Fixed(above)))
                    .push(segment)
                    .push(Space::new().height(Length::Fixed(below))),
            )
            .width(Length::Fill),
        );
    }

    let stack = iced::widget::stack([markers.into(), zero_guide.into(), row.into()])
        .width(Length::Fill)
        .height(Length::Fixed(RESPONSE_CURVE_HEIGHT));

    // The outer container carries the row's fixed width, not `Length::Fill`:
    // a Fill-width hint turns the parent band column into a Fill column that
    // stretches to the panel's width, which is what left the curve spanning
    // empty panel beside the band row. The built element reports this width as
    // its own size hint, matching the `LazyRow`'s unbuilt hint, so the parent
    // column sees the same width before and after the first build.
    Container::new(stack)
        .width(Length::Fixed(BAND_ROW_WIDTH))
        .height(Length::Fixed(RESPONSE_CURVE_HEIGHT))
        .style(|_theme| container::Style {
            background: Some(theme::lcd_background().into()),
            ..container::Style::default()
        })
        .into()
}

/// The equalizer panel: the plain-labelled `EQ` and `AUTO` toggles (sunken while on), the sunken
/// preset field that opens the preset menu, a response curve above the [`BAND_COUNT`] band
/// sliders, and to their left the vertical preamp slider and the `+12 DB` / `0 DB` / `-12 DB`
/// scale. The curve starts at the first band, so its column 0 sits on that band rather than over
/// the preamp.
///
/// `enabled` is the shared EQ on/off flag shown on the button and toggled by pressing it; `auto` is
/// the genre-matched preset flag shown on the AUTO button and toggled by pressing it; `preset` is
/// the applied curve the preset field shows (or `None`, drawn as [`CUSTOM_PRESET_LABEL`]), and
/// pressing the field emits [`Message::ToggleEqPresetMenu`], which opens the preset menu as a
/// centered modal overlay whose rows are rebuilt every refresh from the
/// player's state into a fresh `Vec<PresetChoice>` — the `Save preset…` row
/// first, then `Rename preset…` and `Delete preset…` while a saved custom is
/// applied, then the built-ins in [`PRESETS`] order, then the player's saved
/// customs in stored order (see [`preset_choices`] and
/// [`view_eq_preset_menu_overlay`]). `preamp` and `bands` are
/// the stored gains the sliders
/// start from. Every slider spans `GAIN_MIN_DB..=GAIN_MAX_DB` in 1 dB steps and emits its own
/// change message, so dragging one routes a clamped gain back into shared state. Every slider draws
/// the shared base-skin chrome groove and thumb, untinted by gain. The response curve
/// traces the stored `bands` whether the EQ is on or off, at exactly the band row's width. The
/// band row is built by index so each slider's closure captures its own band number — the
/// vertical twin of the volume slider in
/// [`view_transport_controls`](super::transport::view_transport_controls).
pub fn view_equalizer(
    enabled: bool,
    auto: bool,
    preamp: f32,
    bands: &[f32; BAND_COUNT],
    preset: Option<Preset>,
) -> Element<'static, Message> {
    let mut bands_row = Row::new().spacing(BAND_ROW_SPACING);
    for (index, frequency) in BAND_FREQUENCIES.iter().enumerate() {
        let gain = bands[index];
        // Every band column carries the same pinned width, so the row's width
        // is the constant `BAND_ROW_WIDTH` the response curve plots across.
        // The preamp column keeps its natural width: its `Preamp` label is
        // wider than the band labels and must not clip.
        let column = eq_slider_column(
            gain,
            frequency,
            move |gain| Message::EqBandChange(index, gain),
            move |delta| super::eq_band_wheel_message(index, delta),
        )
        .width(Length::Fixed(EQ_BAND_COLUMN_WIDTH));
        #[cfg(test)]
        let column = Container::new(column).id(eq_band_slider_id(index));
        bands_row = bands_row.push(column);
    }

    let preamp = preamp_column(preamp);
    #[cfg(test)]
    let preamp = Container::new(preamp).id(EQ_PREAMP_SLIDER_ID);
    let preamp_and_scale = Row::new()
        .spacing(BAND_ROW_SPACING)
        .push(preamp)
        .push(db_scale_column());

    // The curve spans only the band area, at exactly the band row's width:
    // the left column's curve-height spacer keeps the preamp and scale in the
    // band row while the right column starts both the curve and the bands at
    // the first band's x, and the curve's pinned width is the band row's own
    // `BAND_ROW_WIDTH`, so the curve's column 0 sits on the first band and its
    // right edge ends on the last band instead of over empty panel.
    let sliders = Row::new()
        .spacing(BAND_ROW_SPACING)
        .push(
            Column::new()
                .push(Space::new().height(Length::Fixed(RESPONSE_CURVE_HEIGHT)))
                .push(preamp_and_scale),
        )
        .push(
            Column::new()
                .push(response_curve_row(bands))
                .push(bands_row),
        );

    bevel::raised_panel(
        Column::new()
            .push(
                Row::new()
                    .push(eq_toggle(enabled))
                    .push(spacer(8.0))
                    .push(auto_toggle(auto))
                    .push(spacer(8.0))
                    .push(
                        // The items are a fresh `Vec<PresetChoice>` per
                        // refresh (see [`preset_choices`]): the save, rename,
                        // and delete rows, the built-ins, and the saved
                        // customs. The closed field is a sunken well button
                        // whose press opens the preset menu as a centered
                        // modal overlay (see
                        // [`view_eq_preset_menu_overlay`]); its label
                        // resolves through `preset_pick_list_label`
                        // unchanged — an applied custom selects no built-in
                        // and keeps reading `Custom`.
                        Button::new(
                            Text::new(preset_pick_list_label(preset))
                                .font(theme::ui_font())
                                .size(PICK_LIST_TEXT_SIZE),
                        )
                        .on_press(Message::ToggleEqPresetMenu)
                        .style(|_theme, _status| style::eq_preset_field_button_style()),
                    ),
            )
            .push(sliders),
    )
}

/// Stacks the transient preset menu over `base` through [`modal_overlay`]: the
/// tape `EQ PRESET` heading, one button per [`preset_choices`] row publishing
/// [`Message::EqPresetSelected`] with its own choice — which applies the curve
/// or opens the naming panels, and closes the menu through the update arm —
/// and the backdrop press closing the menu through [`Message::ToggleEqPresetMenu`].
/// `selected` highlights the keyboard row — the OPTIONS menu's row-highlight
/// style — without changing the labels or mouse messages. Like the options
/// menu and the Sort panel the menu maps `base` to [`Message::Ignored`], so a
/// covered control cannot act behind it. Escape closes the menu through the
/// shared transient-panel closer without applying anything.
pub fn view_eq_preset_menu_overlay<'a>(
    base: Element<'a, Message>,
    choices: &[PresetChoice],
    selected: usize,
) -> Element<'a, Message> {
    // The preset menu keeps the options menu's tighter 8-px row spacing, so it
    // starts from a bare Column but shares the panels' tape heading.
    let mut content = Column::new()
        .spacing(8)
        .align_x(iced::alignment::Horizontal::Center)
        .push(panel_heading("EQ PRESET"));
    for (index, choice) in choices.iter().enumerate() {
        content = content.push(
            Button::new(Text::new(choice.to_string()).font(theme::ui_font()))
                .on_press(Message::EqPresetSelected(choice.clone()))
                .style(move |_, status| options_row_style(index == selected, status)),
        );
    }

    modal_overlay(
        base.map(|_| Message::Ignored),
        content,
        Message::ToggleEqPresetMenu,
    )
}

/// The equalizer's text sizes are literals iced exposes no way to read back,
/// so these tests pin them to the 8-px grid the vendored pixel faces render
/// sharply — off-grid sizes blend instead (see the pixel-font split in
/// `PLANS-DONE.md`).
#[cfg(test)]
mod size_pins {
    use super::{EQ_TEXT_SIZE, PICK_LIST_TEXT_SIZE, RESPONSE_CURVE_HEIGHT};

    #[test]
    fn equalizer_text_sizes_stay_on_the_pixel_grid() {
        assert_eq!(EQ_TEXT_SIZE, 16.0);
        assert_eq!(PICK_LIST_TEXT_SIZE, 16.0);
        assert_eq!(EQ_TEXT_SIZE % 8.0, 0.0);
        assert_eq!(PICK_LIST_TEXT_SIZE % 8.0, 0.0);
    }

    // The response curve plot is the panel's whole-curve readout: it grew
    // from the thin 24 px strip the classic EQ graph's proportions rule out,
    // onto the 8-px grid, so the green trace and the dim 0 dB line read as a
    // curve rather than a line.
    #[test]
    fn response_curve_plot_is_taller_than_the_thin_strip_it_replaced() {
        assert_eq!(RESPONSE_CURVE_HEIGHT, 64.0);
        assert_eq!(RESPONSE_CURVE_HEIGHT % 8.0, 0.0);
    }
}
