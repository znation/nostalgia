//! The Now Playing bar's LCD widget construction: the LCD well and its
//! readout stack — the analyzer field, the marquee title row with the time
//! readout at its right end, the bitrate/sample-rate status row, and the
//! seek-bar groove the base skin keeps inside the display area. The indicator
//! strip, status row, and visualizer row each build their own widgets in
//! [`indicator`], [`status`], and [`visualizer`]; the strings they draw are
//! resolved in [`text`], and the mixer drag readout in [`mixer_readout`].

use std::borrow::Cow;
use std::time::Duration;

use iced::{
    Color, Element, Length,
    mouse::Interaction,
    widget::{Column, Container, MouseArea, Row, Space, Text},
};

use super::view_seek_bar;

use crate::audio::{PlaybackFormat, Spectrum};
use crate::library::display_title_for;
use crate::settings::VisualizerMode;
use crate::state::TransportMode;
use crate::ui::{Message, bevel, theme};

pub(super) mod indicator;
pub(super) mod mixer_readout;
pub(super) mod status;
pub(super) mod text;
pub(super) mod visualizer;

pub use indicator::{IndicatorModes, lcd_indicator_strip};
pub use mixer_readout::{MixerDrag, mixer_readout_text, seek_readout_text};
use status::now_playing_status_row;
pub use text::{
    KnownTrack, TimeDisplay, channel_mode_label, dragged_marquee_offset, format_playback_prefix,
    marquee_cycle_len, needs_marquee, now_playing_artist, now_playing_elapsed, now_playing_label,
    now_playing_number, now_playing_time, stream_url,
};
pub(in crate::ui::views) use text::{MARQUEE_WIDTH, display_len, marquee_text};
use visualizer::now_playing_visualizer_row;
pub use visualizer::{next_spectrum_bars, next_spectrum_peaks, visible_spectrum};

/// The transport glyph's size in pixels: a multiple of 8 so the shape face
/// draws it crisp (22 -> 24), small enough to sit beside the title line's
/// text.
const LCD_TRANSPORT_SIZE: f32 = 24.0;

/// The fixed width of the transport glyph's slot in pixels. Keeping the slot
/// fixed leaves the title's start at the same x position as the glyph
/// changes between `▶`, `II`, and `■`.
const LCD_TRANSPORT_WIDTH: f32 = 16.0;

/// The Now Playing line's green fragments' size in pixels: a multiple of 8 so
/// the letterform face draws them crisp and a single constant so the title,
/// the right-end time readout, and every other [`lcd_text`] fragment cannot
/// drift apart.
const LCD_TEXT_SIZE: f32 = 24.0;

/// The Now Playing bar, in the base skin's readout stack: a small `O A I D V`
/// strip down the LCD's left edge (with `O` opening the options menu, `A`
/// toggling always-on-top, `I` opening File info, and `V` the visualizer while
/// `D` stays decorative), then — top to bottom — the classic spectrum-analyzer
/// field, the title line carrying only the current track's scrolling title
/// (the playlist number prefix from [`now_playing_number`], the resolved
/// artist from [`now_playing_artist`], and the label, or "Nothing" when
/// nothing is current) with the elapsed/remaining time readout at its right
/// end, the bitrate/sample-rate status row, and the seek-bar groove the base
/// skin keeps inside the display area. The number is pushed only when it is
/// non-empty, then the artist before the title with a `" - "` separator only
/// when the artist is non-empty, so an artist-less track still reads `<title>`.
/// A line within [`MARQUEE_WIDTH`] characters keeps that borrowed, still
/// layout; a longer one is combined into one string and windowed by
/// [`marquee_text`] at `marquee_offset`, scrolling one character per tick
/// through the gap and back to its start, prefix included. The character
/// budget is an approximation of the LCD's pixel width beside the glyph slot
/// and the right-end time readout. Takes the already resolved elapsed, label,
/// artist, and number strings so this per-frame widget build does no song
/// lookup or formatting itself. The text values are [`Cow`]s: the borrowed
/// cases keep the strings owned by the caller's index (no allocation), while
/// the owned fallbacks are moved into the widget, so the built element never
/// borrows a temporary; the scrolling branch allocates only its window, as the
/// fitting branch allocates nothing. `seek_position` and `seek_duration` drive
/// the LCD's seek groove (see [`super::view_seek_bar`]); `modes` carries the
/// four flags the indicator strip lights (the options menu, always-on-top,
/// File info, and the visualizer).
// The resolved LCD readouts and playback state; grouping them into a wrapper
// would add a concept without making the call site clearer, as in `view_songs`.
#[allow(clippy::too_many_arguments)]
pub fn view_now_playing<'a>(
    elapsed: Cow<'a, str>,
    label: Cow<'a, str>,
    artist: Cow<'a, str>,
    number: Cow<'a, str>,
    marquee_offset: usize,
    format: Option<PlaybackFormat>,
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    visualizer_mode: VisualizerMode,
    mode: TransportMode,
    elapsed_visible: bool,
    mixer_readout: Option<String>,
    modes: IndicatorModes,
    seek_position: Option<Duration>,
    seek_duration: Option<Duration>,
) -> Element<'a, Message> {
    bevel::lcd_well(now_playing_content(
        elapsed,
        label,
        artist,
        number,
        marquee_offset,
        format,
        spectrum,
        peaks,
        visualizer_mode,
        mode,
        elapsed_visible,
        mixer_readout,
        modes,
        seek_position,
        seek_duration,
    ))
}

/// Builds the content [`view_now_playing`] wraps in the LCD well, in the base
/// skin's order: the indicator strip lit by `modes`, then a filling column of
/// the analyzer field, the title row (time readout at its right end), the
/// status row, and the seek-bar groove. Generic over the renderer, unlike the
/// concrete well wrapper, so the tests can lay it out with iced's null
/// renderer and read back the text it would draw. The theme is iced's: the
/// visualizer row caches its `'static` element, and a concrete theme keeps its
/// style classes available at every lifetime.
// Mirrors `view_now_playing`'s arguments (without the well wrapper) so the
// tests can lay out the same content headlessly.
#[allow(clippy::too_many_arguments)]
pub(super) fn now_playing_content<'a, Renderer>(
    elapsed: Cow<'a, str>,
    label: Cow<'a, str>,
    artist: Cow<'a, str>,
    number: Cow<'a, str>,
    marquee_offset: usize,
    format: Option<PlaybackFormat>,
    spectrum: Option<Spectrum>,
    peaks: Option<Spectrum>,
    visualizer_mode: VisualizerMode,
    mode: TransportMode,
    elapsed_visible: bool,
    mixer_readout: Option<String>,
    modes: IndicatorModes,
    seek_position: Option<Duration>,
    seek_duration: Option<Duration>,
) -> Row<'a, Message, iced::Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer + iced::advanced::Renderer + 'a + 'static,
    <Renderer as iced::advanced::text::Renderer>::Font: From<iced::Font>,
{
    Row::new().push(lcd_indicator_strip(modes)).push(
        Column::new()
            .width(Length::Fill)
            .push(bevel::lcd_inset(
                now_playing_visualizer_row(spectrum, peaks, visualizer_mode),
                Length::Fill,
            ))
            .push(now_playing_row(
                elapsed,
                label,
                artist,
                number,
                marquee_offset,
                mode,
                elapsed_visible,
                mixer_readout,
            ))
            .push(now_playing_status_row(format))
            .push(view_seek_bar(seek_position, seek_duration)),
    )
}

/// The LCD's text style: 24px in [`theme::lcd_green()`], shared by every green
/// fragment of the Now Playing line so no branch drifts from another.
fn lcd_text<'a, Theme, Renderer>(
    fragment: impl iced::widget::text::IntoFragment<'a>,
) -> Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog + 'a,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer,
    <Renderer as iced::advanced::text::Renderer>::Font: From<iced::Font>,
{
    lcd_text_colored(fragment, theme::lcd_green())
}

/// The LCD's text style at [`LCD_TEXT_SIZE`] in `color`: the time readout's
/// color follows [`elapsed_readout_color`]'s blink and stopped rule, while the
/// line's other fragments stay [`theme::lcd_green()`], so both share one size
/// and font and differ only in color.
fn lcd_text_colored<'a, Theme, Renderer>(
    fragment: impl iced::widget::text::IntoFragment<'a>,
    color: Color,
) -> Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog + 'a,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer,
    <Renderer as iced::advanced::text::Renderer>::Font: From<iced::Font>,
{
    Text::new(fragment)
        .size(LCD_TEXT_SIZE)
        .font(theme::ui_font())
        .color(color)
}

/// The transport glyph [`now_playing_row`] draws for `mode`: a green `▶`
/// while playing, a green `II` while paused, and a red `■` while stopped.
/// Pure so the exact glyphs are testable without a renderer.
pub(super) fn transport_glyph(mode: TransportMode) -> &'static str {
    match mode {
        TransportMode::Playing => "▶",
        TransportMode::Paused => "II",
        TransportMode::Stopped => "■",
    }
}

/// The transport glyph's color: [`theme::lcd_green()`] while playing or paused,
/// and [`theme::lcd_red()`] while stopped. Pure so the exact colors are testable
/// without a renderer.
pub(super) fn transport_glyph_color(mode: TransportMode) -> Color {
    match mode {
        TransportMode::Playing | TransportMode::Paused => theme::lcd_green(),
        TransportMode::Stopped => theme::lcd_red(),
    }
}

/// The time readout's color: fully transparent while the transport
/// is stopped for a current track and while the paused readout's blink phase
/// is hidden, and [`theme::lcd_green()`] in every other mode or phase. The
/// `--:--` placeholder stays green even while stopped: it reports that there
/// is no track or no known time, not a time to clear. Drawing the stopped
/// readout transparent rather than removing it keeps its bounds, so the
/// title and status row stay in place. Pure so the exact colors are
/// testable without a renderer.
pub(super) fn elapsed_readout_color(mode: TransportMode, visible: bool, elapsed: &str) -> Color {
    match (mode, visible) {
        (TransportMode::Stopped, _) if elapsed != "--:--" => Color::from_rgba(0.0, 0.0, 0.0, 0.0),
        (TransportMode::Paused, false) => Color::from_rgba(0.0, 0.0, 0.0, 0.0),
        _ => theme::lcd_green(),
    }
}

/// Whether the LCD's time readout responds to a click in `mode`: it does
/// while playing or paused, and not while stopped, where the readout clears
/// any time (except the `--:--` placeholder) and a click must not silently
/// switch the persisted time mode. Pure so the exact gating is testable
/// without a renderer.
pub(super) fn elapsed_readout_clickable(mode: TransportMode) -> bool {
    !matches!(mode, TransportMode::Stopped)
}

/// The clickable readout wrap the three time readouts share: a `MouseArea`
/// whose left press publishes [`Message::ToggleTimeDisplay`] — the
/// elapsed/remaining toggle — with pointer interaction, so the cursor signals
/// the click. Callers: the LCD's right-end time readout ([`now_playing_row`]), the
/// compact transport row's readout (`super::mini_transport`), and the shade
/// bar's readout (`super::shade`), each gated by
/// [`elapsed_readout_clickable`]. What a readout does instead while stopped
/// belongs to its builder, because the reasons differ: the LCD takes no
/// interaction at all, while the compact rows — which sit under an ancestor
/// restore target — swallow the double-click with a no-op.
pub(super) fn time_toggle_click_area<'a, Theme, Renderer>(
    readout: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> MouseArea<'a, Message, Theme, Renderer> {
    MouseArea::new(readout)
        .on_press(Message::ToggleTimeDisplay)
        .interaction(Interaction::Pointer)
}

/// Builds the LCD's title row before the bevel wraps it, generic over the
/// theme and renderer so the tests can lay it out with iced's null renderer
/// and read back the text it would draw. The transport glyph leads the row in
/// a fixed [`LCD_TRANSPORT_WIDTH`] slot, so the title's start does not move as
/// the glyph changes; the time readout sits at the row's right end, past a
/// filling gap, so the title's length never moves it.
// Mirrors `now_playing_content`'s arguments (without the status, visualizer,
// and seek rows) so the row can be laid out headlessly on its own.
#[allow(clippy::too_many_arguments)]
pub(super) fn now_playing_row<'a, Theme, Renderer>(
    elapsed: Cow<'a, str>,
    label: Cow<'a, str>,
    artist: Cow<'a, str>,
    number: Cow<'a, str>,
    marquee_offset: usize,
    mode: TransportMode,
    elapsed_visible: bool,
    mixer_readout: Option<String>,
) -> Row<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog + iced::widget::container::Catalog + 'a,
    <Theme as iced::widget::text::Catalog>::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
    <Theme as iced::widget::container::Catalog>::Class<'a>:
        From<iced::widget::container::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
    <Renderer as iced::advanced::text::Renderer>::Font: From<iced::Font>,
{
    let line_len = display_len(&label, &artist, &number);
    let mut row = Row::new().push(
        Container::new(
            Text::new(transport_glyph(mode))
                .size(LCD_TRANSPORT_SIZE)
                .font(theme::shape_font())
                .color(transport_glyph_color(mode)),
        )
        .width(Length::Fixed(LCD_TRANSPORT_WIDTH)),
    );
    if let Some(text) = mixer_readout {
        row = row.push(lcd_text(text));
    } else {
        row = push_title(row, label, artist, number, marquee_offset, line_len);
    }
    row = row.push(Space::new().width(Length::Fill));
    let color = elapsed_readout_color(mode, elapsed_visible, elapsed.as_ref());
    let readout = lcd_text_colored(elapsed, color);
    if elapsed_readout_clickable(mode) {
        row = row.push(time_toggle_click_area(readout));
    } else {
        row = row.push(MouseArea::new(readout).interaction(Interaction::None));
    }
    row
}

/// Pushes the title portion of the LCD row: the whole number, artist, and
/// label when they fit, else the marquee window at `marquee_offset`.
fn push_title<'a, Theme, Renderer>(
    mut row: Row<'a, Message, Theme, Renderer>,
    label: Cow<'a, str>,
    artist: Cow<'a, str>,
    number: Cow<'a, str>,
    marquee_offset: usize,
    line_len: usize,
) -> Row<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog + 'a,
    <Theme as iced::widget::text::Catalog>::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
    Renderer: iced::advanced::text::Renderer + 'a,
    <Renderer as iced::advanced::text::Renderer>::Font: From<iced::Font>,
{
    if line_len <= MARQUEE_WIDTH {
        if !number.is_empty() {
            row = row.push(lcd_text(number));
        }
        if !artist.is_empty() {
            row = row.push(lcd_text(artist)).push(lcd_text(" - "));
        }
        row = row.push(lcd_text(label));
    } else {
        let display = format!("{number}{}", display_title_for(&artist, &label));
        row = row.push(
            MouseArea::new(lcd_text(marquee_text(
                &display,
                marquee_offset,
                MARQUEE_WIDTH,
            )))
            .on_press(Message::TitleDragPressed)
            .interaction(Interaction::Grab),
        );
    }
    row
}

#[cfg(test)]
mod size_pins {
    // Part 2/4 of the pixel-font split re-based every size the LCD hands
    // iced onto the 8px grid — only multiples of 8 keep the embedded faces
    // crisp — so pin each size on the grid and its exact re-based value.
    // The retired large elapsed readout's 32 px left the stack when the LCD
    // adopted the base skin's readout order; the title, glyph, and the
    // right-end time readout share the one 24 px line size.
    use super::{LCD_TEXT_SIZE, LCD_TRANSPORT_SIZE};

    #[test]
    fn lcd_text_sizes_stay_on_the_pixel_grid() {
        for (size, re_based_from, new) in [
            (LCD_TRANSPORT_SIZE, 22.0, 24.0),
            (LCD_TEXT_SIZE, 20.0, 24.0),
        ] {
            assert_eq!(size, new);
            assert_eq!(size % 8.0, 0.0, "re-based from {re_based_from}");
        }
    }
}
