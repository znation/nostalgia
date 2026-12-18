//! The shared compact transport row: Previous, Play, Pause, Stop, Next, the elapsed-over-total time
//! readout, and a volume slider.
//!
//! The library footer builds this row, so its glyphs, order, fixed widths, messages, and slider
//! spec are pinned here for the full-size transport row's spec tests to check against (the shade
//! bar builds the same spec at the title bar's smaller text sizes — see `super::shade`). It is
//! presentation only: every control emits the same [`Message`] as the full-size transport row, and
//! the slider writes [`Message::VolumeChange`]. While playing or paused the time readout publishes
//! [`Message::ToggleTimeDisplay`] under the LCD's own
//! [`super::now_playing::elapsed_readout_clickable`] guard; while stopped it stays inert. While
//! paused the readout blinks in step with the LCD's time readout (see [`compact_readout_color`]).

use iced::{
    Color, Element, Length,
    alignment::Vertical,
    widget::{Container, MouseArea, Row, Slider, Space, Text},
};
use std::borrow::Cow;

use crate::state::TransportMode;
use crate::ui::{Message, bevel, style, theme};

use super::{
    VOLUME_MAX, VOLUME_MIN, VOLUME_STEP, fixed_width_button, spacer, transport::transport_glyphs,
};

/// The compact row readout's size in pixels: a multiple of 8, so the
/// letterform face draws it crisp (the split's on-grid mapping, 14 → 16).
const MINI_TRANSPORT_READOUT_SIZE: f32 = 16.0;

/// The horizontal padding the readout's black socket adds around the time
/// text, in px: the inset reads as a block of chrome cut into the strip
/// rather than text touching its fill's edge.
const READOUT_SOCKET_PAD_X: f32 = 4.0;

/// The compact row's fixed height in px. The library footer occupies exactly
/// this height. (The shade bar builds its own smaller row — see `super::shade`.)
pub(crate) const MINI_TRANSPORT_HEIGHT: f32 = 28.0;

/// The compact row's volume slider width in px: narrow enough to leave the time readout and five
/// buttons room.
pub(super) const MINI_VOLUME_WIDTH: f32 = 80.0;

/// The id of the compact row's volume-slider container. Only one compact strip is in the tree at a
/// time (the library footer in normal mode, the shade bar in shade mode), so the shared id never
/// collides. An explicit [`Id`] lets a test find the slider's laid-out bounds and pin its
/// right-edge placement.
///
/// [`Id`]: iced::advanced::widget::Id
pub(crate) const MINI_VOLUME_ID: &str = "mini-transport-volume";

/// The id of the compact row's seek-slider container. Only the shade bar draws
/// one (the library footer builds none), so the id never collides; a test finds the slider's
/// laid-out bounds through it.
///
/// [`Id`]: iced::advanced::widget::Id
pub(crate) const MINI_SEEK_ID: &str = "mini-transport-seek";

/// The compact row's five chrome buttons, in row order: Previous, Play, Pause, Stop, and Next. It
/// drops the tooltip words from [`transport_glyphs`] so both compact strips and the full transport
/// row share one glyph, order, width, and message spec.
///
/// Returned as plain `(label, width, message)` tuples rather than widgets, so the labels, messages,
/// and widths are testable without an iced renderer.
pub(super) fn mini_transport_controls() -> [(&'static str, f32, Message); 5] {
    transport_glyphs().map(|(glyph, _word, width, message)| (glyph, width, message))
}

/// The compact row's volume slider parameters, in `chrome_slider` order: the shared volume range
/// and step, [`MINI_VOLUME_WIDTH`], and [`Message::VolumeChange`]. Kept pure so a test can pin the
/// range and callback the row builds.
pub(super) fn mini_volume_spec() -> (f32, f32, f32, f32, fn(f32) -> Message) {
    (
        VOLUME_MIN,
        VOLUME_MAX,
        VOLUME_STEP,
        MINI_VOLUME_WIDTH,
        Message::VolumeChange,
    )
}

/// The compact row's readout: the elapsed (or remaining) time over the track's total, such as
/// `00:53/3:30`.
///
/// `elapsed` is passed through unchanged when `total` is the `--:--` placeholder, so the empty and
/// unknown-track states keep their single placeholder instead of drawing `--:--/--:--`. Shared with
/// the remote `now-playing` query's handler (re-exported from [`super`]), so the query prints the
/// same time string the compact row draws.
pub(in crate::ui) fn mini_transport_readout<'a>(
    elapsed: Cow<'a, str>,
    total: Cow<'a, str>,
) -> Cow<'a, str> {
    if total == "--:--" {
        elapsed
    } else {
        Cow::Owned(format!("{elapsed}/{total}"))
    }
}

/// The compact readout's color: fully transparent in the hidden phase of the paused blink, else
/// [`theme::lcd_green()`].
///
/// The hidden phase keeps the text in the layout and only hides it, so the strip's controls do not
/// move. `visible` is [`WinampPlayer::blink_visible`], the same phase the LCD's time readout uses.
///
/// [`WinampPlayer::blink_visible`]: crate::ui::WinampPlayer::blink_visible
pub(super) fn compact_readout_color(mode: TransportMode, visible: bool) -> Color {
    if mode == TransportMode::Paused && !visible {
        Color::from_rgba(0.0, 0.0, 0.0, 0.0)
    } else {
        theme::lcd_green()
    }
}

/// One full-width compact row: the five fixed-width buttons separated by a 6px gap, the
/// elapsed-over-total time readout, a fill spacer, and the volume slider pinned to the row's right
/// edge.
///
/// `mode` decides whether the readout is a click target, and while paused `elapsed_visible` is the
/// blink phase that hides it (see [`compact_readout_color`]); while playing or paused it publishes
/// [`Message::ToggleTimeDisplay`], and a stopped readout stays inert but still captures the press,
/// but a double-click never reaches an ancestor restore. `volume` is the slider's value; `elapsed`
/// and `total` are the same strings [`WinampPlayer::now_playing_elapsed`] and
/// [`WinampPlayer::now_playing_time`] resolve, the elapsed resolution shared with the LCD's time
/// readout, so the elapsed/remaining choice and the track's total are shown here too. When the
/// total is unknown the readout stays the plain `elapsed` string (see [`mini_transport_readout`]).
/// A stopped readout publishes nothing but still captures the press, so a descendant-of-restore
/// double-click target still never sees one.
///
/// [`WinampPlayer::now_playing_elapsed`]: crate::ui::WinampPlayer::now_playing_elapsed
/// [`WinampPlayer::now_playing_time`]: crate::ui::WinampPlayer::now_playing_time
pub(super) fn mini_transport_row<'a>(
    mode: TransportMode,
    elapsed_visible: bool,
    volume: f32,
    elapsed: Cow<'a, str>,
    total: Cow<'a, str>,
) -> Row<'a, Message> {
    mini_transport_row_with_optional_seek(mode, elapsed_visible, volume, elapsed, total, None)
}

/// Builds the compact row's shared leading controls — the five buttons and the elapsed-over-total
/// readout — then the optional seek slot or the fill spacer, and finally the right-edge volume
/// slider. The library footer passes none; the shade bar builds its own on the smaller row (see
/// `super::shade`), so none of the row's sizes assumed here are shared into that bar.
fn mini_transport_row_with_optional_seek<'a>(
    mode: TransportMode,
    elapsed_visible: bool,
    volume: f32,
    elapsed: Cow<'a, str>,
    total: Cow<'a, str>,
    seek: Option<Element<'a, Message>>,
) -> Row<'a, Message> {
    let mut row: Row<'a, Message> = Row::new().width(Length::Fill).align_y(Vertical::Center);
    for (label, width, message) in mini_transport_controls() {
        // The button is `'static`; shorten it to the row's lifetime so the
        // borrowed time readout can share the row.
        let button: Element<'static, Message> =
            fixed_width_button(label, width, theme::shape_font(), message).into();
        let button: Element<'a, Message> = button;
        row = row.push(button).push(spacer(6.0));
    }
    let readout = Text::new(mini_transport_readout(elapsed, total))
        .size(MINI_TRANSPORT_READOUT_SIZE)
        .font(theme::ui_font())
        .color(compact_readout_color(mode, elapsed_visible));
    let readout: Element<'a, Message> = if super::now_playing::elapsed_readout_clickable(mode) {
        super::now_playing::time_toggle_click_area(readout).into()
    } else {
        // The stopped readout publishes nothing, but `MouseArea` only
        // captures a press when it has a handler, and an ancestor restore target (the
        // shade bar's drag region in the tests) never sees one. A no-op double-click
        // handler swallows the press here so a double-click on the readout
        // cannot reach that restore.
        MouseArea::new(readout)
            .on_double_click(Message::Ignored)
            .into()
    };
    // The readout sits in a pure-black socket with a few px of horizontal
    // padding — the display-inset treatment the LCD's large readout takes
    // (see `super::now_playing::now_playing_row`) — so the time reads as
    // compact chrome instead of text floating on the panel. The socket keeps
    // its black fill through the paused blink's hidden phase: only the text
    // hides, so the strip's controls do not move.
    let socket: Element<'a, Message> = bevel::lcd_inset(
        Container::new(readout).padding([0.0, READOUT_SOCKET_PAD_X]),
        Length::Shrink,
    );
    row = row.push(socket);
    match seek {
        Some(seek) => row = row.push(seek).push(spacer(6.0)),
        None => row = row.push(Space::new().width(Length::Fill)),
    }
    row.push(
        Container::new(mini_volume_slider(volume))
            .id(MINI_VOLUME_ID)
            .width(Length::Fixed(MINI_VOLUME_WIDTH)),
    )
}

/// The compact row's volume slider, built from [`mini_volume_spec`]: the shared
/// chrome slider's sunken groove and chrome thumb with both rail halves tinted
/// by [`style::volume_level_color`], the one level slider that keeps the
/// groove tint (the full-size transport row's sliders draw the neutral groove).
pub(super) fn mini_volume_slider(volume: f32) -> Element<'static, Message> {
    let (min, max, step, width, on_change) = mini_volume_spec();
    let fill = style::volume_level_color(volume);
    Slider::new(min..=max, volume, on_change)
        .step(step)
        .width(Length::Fixed(width))
        .style(move |_theme, status| style::level_slider_style(fill, status))
        .on_release(Message::MixerReleased)
        .into()
}

/// The compact row in its strip geometry: full width, `height` tall, vertically centered,
/// and padded 6px horizontally. The caller supplies the height and wraps the result in its chrome,
/// so the strip cannot drift from the row spec.
pub(super) fn mini_transport_strip<'a>(
    mode: TransportMode,
    elapsed_visible: bool,
    volume: f32,
    elapsed: Cow<'a, str>,
    total: Cow<'a, str>,
    height: f32,
) -> Container<'a, Message> {
    mini_transport_strip_container(
        mini_transport_row(mode, elapsed_visible, volume, elapsed, total),
        height,
    )
}

/// Wraps the library strip's compact row in the fill-width, fixed-height, centered, 6px-padded
/// container, so its geometry follows the row spec rather than the caller's.
fn mini_transport_strip_container<'a>(
    row: Row<'a, Message>,
    height: f32,
) -> Container<'a, Message> {
    Container::new(row)
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .align_y(Vertical::Center)
        .padding([0, 6])
}

/// The normal-mode library footer: the shared compact row beneath the browse list, on the window
/// face's raised chrome.
///
/// `elapsed` and `total` are the same time strings the LCD shows, so the footer's readout is the
/// elapsed (or remaining) time over the track's total; `mode` makes that readout toggle the mode
/// while playing or paused and stay inert while stopped. It keeps the row's fixed
/// [`MINI_TRANSPORT_HEIGHT`] and its 6px horizontal padding, so the slider lands at the same
/// right edge. While paused the readout blinks with `elapsed_visible`, the LCD's
/// blink phase.
pub fn view_library_strip<'a>(
    mode: TransportMode,
    elapsed_visible: bool,
    volume: f32,
    elapsed: Cow<'a, str>,
    total: Cow<'a, str>,
) -> Element<'a, Message> {
    bevel::raised_panel(mini_transport_strip(
        mode,
        elapsed_visible,
        volume,
        elapsed,
        total,
        MINI_TRANSPORT_HEIGHT,
    ))
}

#[cfg(test)]
mod size_pins {
    // Part 2/4 of the pixel-font split re-based every size the compact strips
    // hand iced onto the 8px grid — only multiples of 8 keep the embedded
    // faces crisp — so pin the readout's size on the grid.
    use super::MINI_TRANSPORT_READOUT_SIZE;

    #[test]
    fn mini_transport_text_sizes_stay_on_the_pixel_grid() {
        assert_eq!(MINI_TRANSPORT_READOUT_SIZE, 16.0);
        assert_eq!(MINI_TRANSPORT_READOUT_SIZE % 8.0, 0.0);
    }
}
