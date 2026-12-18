//! The transport row's widgets: the Previous, Play, Pause, Stop, Next, Repeat, and Shuffle buttons,
//! the volume slider, the balance slider, the EQ and PL panel toggles, and the options-menu button,
//! plus the pure glyph, word, and button-label helpers they use.

use iced::{
    Element, Length,
    widget::{Button, MouseArea, Row, Text, Tooltip, tooltip},
};

use crate::ui::{Message, style, theme};

use super::{
    BALANCE_MAX, BALANCE_MIN, BALANCE_STEP, VOLUME_MAX, VOLUME_MIN, VOLUME_STEP, chrome_slider,
    fixed_width_sized_button, fixed_width_toggle_button, spacer,
};
#[cfg(test)]
use iced::widget::Container;

/// The five transport glyph buttons' shared spec, in row order: Previous, Play, Pause, Stop, and
/// Next. Each tuple is `(glyph, tooltip word, fixed width, message)`; the width is the compact
/// strips' (the shade strip and the library footer), which draw the glyphs at iced's default text
/// size inside their `MINI_TRANSPORT_HEIGHT` strip.
///
/// The main row and both compact strips build from this one list, so their glyphs, order, and
/// messages cannot drift apart; the main row pairs each glyph with [`GLYPH_WIDTHS`] and
/// [`GLYPH_SIZE`] instead, because its taller row draws the glyphs larger. The spec is
/// playback-independent: Play always resumes (or restarts) the preview, while Pause pauses a
/// playing preview and resumes a paused one, like the X and C keys.
/// Previous and Next send the button messages, which jump to the list's edge while Control is held;
/// Stop sends its button message, which fades out while Shift is held.
pub(super) fn transport_glyphs() -> [(&'static str, &'static str, f32, Message); 5] {
    [
        ("◀◀", "Previous", 34.0, Message::PreviousButton),
        ("▶", "Play", 30.0, Message::Play),
        ("II", "Pause", 30.0, Message::Pause),
        ("■", "Stop", 30.0, Message::StopButton),
        ("▶▶", "Next", 34.0, Message::NextButton),
    ]
}

/// The glyph buttons' hover-tooltip word size in pixels: a multiple of 8, so
/// the letterform face draws each word crisp (the split's on-grid mapping,
/// 12 → 16). Consequently the compact strips' face glyphs keep iced's own
/// 16; the main row draws its glyphs larger, at [`GLYPH_SIZE`].
const TOOLTIP_WORD_SIZE: f32 = 16.0;

/// The main row's glyph size, in pixels: a multiple of 8, so the vendored
/// shape face draws each glyph crisp on the grid the pixel-font split set,
/// and larger than iced's default 16 so the glyphs fill their faces the way
/// the base skin's transport glyphs fill theirs.
pub(super) const GLYPH_SIZE: f32 = 24.0;

/// The main row's five glyph buttons' fixed widths, in row order: Previous,
/// Play, Pause, Stop, and Next. Each is the glyph's own advance at
/// [`GLYPH_SIZE`] (24, 12, 12, 15, 24 — probed in
/// `transport_glyph_buttons_draw_the_vendored_shape_face`) plus iced's default
/// 20px side padding plus at least 2px of slack, so no glyph overflows its
/// face the way the 92px Shuffle pin let the `SHUFFLE` word (see
/// `BUGS-FIXED.md`). Paired with [`transport_glyphs`]' glyphs and messages in
/// [`transport_buttons`], so the two rows cannot drift on identity.
pub(super) const GLYPH_WIDTHS: [f32; 5] = [48.0, 36.0, 36.0, 39.0, 48.0];

/// The transport row's seven chrome buttons, in row order: Previous, Play, Pause, Stop, Next,
/// Repeat, and Shuffle. `repeat` and `shuffle` light their button's glyph instead of changing it,
/// so the other labels and tooltips are static literals.
///
/// The five glyph buttons come from [`transport_glyphs`] at [`GLYPH_WIDTHS`] and [`GLYPH_SIZE`],
/// each wrapped in a hover tooltip carrying its word. Every button is pinned to a fixed width, so
/// neither toggle's state change (a glyph color, not a word) can resize it and reflow every widget
/// after it in the row. Returned as `Element`s so the width each button requests is observable in a
/// test.
pub(super) fn transport_buttons(repeat: bool, shuffle: bool) -> [Element<'static, Message>; 7] {
    // The five glyph buttons, each at its `GLYPH_WIDTHS` pin and `GLYPH_SIZE`, wrapped in a hover
    // tooltip holding its word. The two state toggles pushed after them pin their own fixed
    // widths (`REPEAT_WIDTH`, `SHUFFLE_WIDTH`), so the glyph's color swap cannot resize them or
    // reflow the row.
    let specs = transport_glyphs();
    let [previous, play, pause, stop, next] = std::array::from_fn(|index| {
        let (glyph, word, _, message) = specs[index].clone();
        let button = fixed_width_sized_button(
            glyph,
            GLYPH_WIDTHS[index],
            GLYPH_SIZE,
            theme::shape_font(),
            message,
        );
        Element::from(Tooltip::new(
            button,
            // Tooltip words draw in the app face at the split's on-grid
            // word size: 12 left the system sans and is off the 8px grid.
            Text::new(word)
                .size(TOOLTIP_WORD_SIZE)
                .font(theme::ui_font()),
            tooltip::Position::Top,
        ))
    });

    [
        previous,
        play,
        pause,
        stop,
        next,
        repeat_toggle(repeat).into(),
        shuffle_toggle(shuffle).into(),
    ]
}

/// The Repeat button's fixed width, in pixels: the loop glyph's own advance at
/// [`GLYPH_SIZE`] (19.6 px, probed in `repeat_face_glyph_measures_and_paints
/// _the_loop_icon`) plus iced's default 20px side padding plus slack, pinned
/// so neither the glyph's size nor its color change can reflow the row. The
/// base skin's row carries Repeat and Shuffle as small square glyph-only
/// buttons, so the pin leaves the glyph the whole face between the padding
/// (`winamp-screenshots/winamp-2.95-stack.png`, `winamp-2.05-main.jpg`).
pub(super) const REPEAT_WIDTH: f32 = 44.0;

/// The Shuffle button's fixed width, in pixels, pinned like [`REPEAT_WIDTH`]: the shuffle glyph's
/// advance at [`GLYPH_SIZE`] plus the 20px side padding plus slack. The vendored shape face
/// carries no crossing-arrows mark, so `⇄` draws from the platform's fallback font and its
/// advance differs by platform: 14.4 px where the pin was first probed (macOS), but 20.1 px on
/// the Linux CI runner, where the old 40 px pin left a 20 px content box and the glyph
/// overflowed it by 0.1 px (CI run 50371329414). The pin covers the wider fallback with the
/// same slack as [`REPEAT_WIDTH`]: 44 px. The pin replaces the 110 px one that carried the
/// engraved `SHUFFLE` word, which the base-skin captures show as a glyph-only square button
/// instead; the 76 px word's fit is pinned no longer because the word is gone from the face
/// (the options menu keeps its `Shuffle: On/Off` row).
pub(super) const SHUFFLE_WIDTH: f32 = 44.0;

/// The Repeat button's face glyph: a repeat loop icon like the base skin's
/// repeat glyph, on a glyph-only square face. `DejaVu Sans` draws `↻` with a
/// real advance — its higher-codepoint cousin `⟳` measured no advance and drew
/// nothing.
const REPEAT_GLYPH: &str = "↻";

/// The Shuffle button's face glyph: the base skin's shuffle mark as the
/// closest text glyph the headless font set draws — the vendored shape face
/// covers no crossing-arrows mark, and `⇄` (rightwards arrow above leftwards
/// arrow) draws with a real advance like [`REPEAT_GLYPH`], while `⇆` crashes
/// the headless renderer's clip mask and `🔀` is a color emoji. It carries the
/// chrome style like every other face in the row.
const SHUFFLE_GLYPH: &str = "⇄";

/// The Repeat button: raised chrome carrying only its loop glyph, lit
/// [`theme::led_on()`] while `repeat` is on and engraved [`theme::button_text()`]
/// while off, publishing [`Message::ToggleRepeat`]. The base skin's row keeps
/// both toggles as small square glyph-only buttons and marks the state on the
/// glyph, and its chrome stays raised at rest in both states; pressing sinks
/// it only while the mouse holds the button down.
pub(super) fn repeat_toggle(repeat: bool) -> Button<'static, Message> {
    state_glyph_button(REPEAT_GLYPH, REPEAT_WIDTH, Message::ToggleRepeat, repeat)
}

/// The Shuffle button: raised chrome carrying only its shuffle glyph, lit
/// [`theme::led_on()`] while `shuffle` is on and engraved
/// [`theme::button_text()`] while off, like [`repeat_toggle`] but for
/// [`Message::ToggleShuffle`].
pub(super) fn shuffle_toggle(shuffle: bool) -> Button<'static, Message> {
    state_glyph_button(
        SHUFFLE_GLYPH,
        SHUFFLE_WIDTH,
        Message::ToggleShuffle,
        shuffle,
    )
}

/// One of the transport row's state-marked glyph toggles: a fixed-width chrome
/// button whose only face content is its glyph, drawn in [`theme::led_on()`]
/// while `on` and the engraved [`theme::button_text()`] while off. Repeat and
/// Shuffle both build through this one builder, so their glyphs, chrome, and
/// state rule cannot drift apart. The glyph carries its own color on the text
/// widget rather than through the button style, so the lit and engraved
/// inks draw at their exact colors.
fn state_glyph_button(
    glyph: &'static str,
    width: f32,
    message: Message,
    on: bool,
) -> Button<'static, Message> {
    Button::new(
        Text::new(glyph)
            .font(theme::shape_font())
            .size(GLYPH_SIZE)
            .color(if on {
                theme::led_on()
            } else {
                theme::button_text()
            }),
    )
    .on_press(message)
    .width(Length::Fixed(width))
    .style(|_theme, status| style::chrome_button_style(status))
}

/// The equalizer-panel toggle's fixed width, in pixels: its `EQ` label's
/// Silkscreen advance (22.0 px, probed in
/// `eq_and_pl_labels_fit_their_pinned_faces`) plus iced's default 20px side
/// padding plus 2px of slack — the 30 px pin left a 10 px content box, so the
/// label painted past the face the way the 92px Shuffle pin let the `SHUFFLE`
/// word (see `BUGS-FIXED.md`). Pinned so the panel's visibility cannot reflow
/// the row.
pub(super) const EQ_PANEL_BUTTON_WIDTH: f32 = 44.0;

/// The player row's EQ toggle spec: `(label, fixed width, message)`. Pressing it shows or hides the
/// equalizer panel without changing the equalizer's on/off state, curve, or preset.
pub(super) fn eq_panel_toggle() -> (&'static str, f32, Message) {
    ("EQ", EQ_PANEL_BUTTON_WIDTH, Message::ToggleEqualizerPanel)
}

/// The playlist-window toggle's fixed width, in pixels, pinned like
/// [`EQ_PANEL_BUTTON_WIDTH`]: its `PL` label's 22.0 px advance plus the 20px
/// side padding plus slack. Pinned so the window's open state cannot reflow
/// the row.
pub(super) const PLAYLIST_WINDOW_BUTTON_WIDTH: f32 = 44.0;

/// The player row's PL toggle spec: `(label, fixed width, message)`. Pressing it opens or closes
/// the separate playlist editor window; it no longer changes the docked library section, which
/// the options menu's `Library: Shown/Hidden` row controls.
pub(super) fn playlist_window_toggle() -> (&'static str, f32, Message) {
    (
        "PL",
        PLAYLIST_WINDOW_BUTTON_WIDTH,
        Message::TogglePlaylistWindow,
    )
}

/// The options-menu button's fixed width, in pixels, pinned like the row's
/// glyph buttons so a glyph change cannot reflow the row: the `≡` glyph's own
/// advance at [`GLYPH_SIZE`] (12 px) plus iced's default 20px side padding
/// plus slack.
pub(super) const OPTIONS_BUTTON_WIDTH: f32 = 36.0;

/// The options button (`≡`, the shape face's substitute for the lightning
/// `⚡` the split's part 2/4 swapped out when it re-based the chrome's
/// glyphs) at the end of the player row: opens the same transient options menu as the
/// LCD strip's `O` through [`Message::ToggleOptions`]. It draws at [`GLYPH_SIZE`]
/// like the row's other glyph buttons, so the necessary replacement carries the
/// same chrome and the same glyph scale.
pub(super) fn options_button() -> Element<'static, Message> {
    // `⚡` is uncovered by both embedded faces (see part 1/4's probe in
    // `PLANS-DONE.md`); `≡` is the closest covered substitute and draws crisp in
    // Tiny5.
    fixed_width_sized_button(
        "≡",
        OPTIONS_BUTTON_WIDTH,
        GLYPH_SIZE,
        theme::shape_font(),
        Message::ToggleOptions,
    )
    .into()
}

/// One of the transport row's panel toggles, built from its spec and pinned to the spec's width.
/// `open` sinks the chrome while the panel it controls is shown (see
/// [`style::toggle_button_style`]), the same on/off rule as the title bar's `M` toggle (the LCD
/// strip's `A` is a lit letter, not sunken chrome). The EQ and PL toggles both build through here,
/// so neither can drift from that rule.
fn panel_toggle_button(
    (label, width, message): (&'static str, f32, Message),
    open: bool,
) -> Button<'static, Message> {
    fixed_width_toggle_button(label, width, theme::ui_font(), message, open)
}

/// The balance slider's container id, used only by the layout tests to find the laid-out slider and
/// publish a wheel roll over it, like `SEEK_BAR_ID`.
#[cfg(test)]
pub(crate) const BALANCE_SLIDER_ID: &str = "transport-balance";

/// The transport row: the Previous, Play, Pause, Stop, Next, Repeat, and Shuffle buttons, the
/// volume slider, the balance slider, the fixed-width `EQ` and `PL` panel toggles, and the `≡`
/// options-menu button. `volume` and `balance` are the sliders' current values; dragging them emits
/// `Message::VolumeChange` and `Message::BalanceChange` respectively. `repeat` is the shared Repeat
/// flag and `shuffle` the shared Shuffle flag, each shown on its button by its lit glyph and
/// toggled by pressing it: pressing a toggle swaps the glyph between the lit and the engraved
/// ink, not the chrome. The five glyph buttons carry word tooltips. `eq_panel_visible` sinks the EQ
/// button while the equalizer section is drawn and leaves its chrome raised while the section is
/// hidden; `playlist_window_visible` does the same for the PL button while the playlist editor
/// window is open. The options button publishes [`Message::ToggleOptions`] and is separated from PL
/// by the row's usual gap. The volume and balance sliders draw the classic sunken groove and
/// chrome thumb ([`style::chrome_slider_style`]) with no level tint, like the base skin's row.
pub fn view_transport_controls(
    volume: f32,
    balance: f32,
    repeat: bool,
    shuffle: bool,
    eq_panel_visible: bool,
    playlist_window_visible: bool,
) -> Element<'static, Message> {
    let mut row = Row::new();
    for button in transport_buttons(repeat, shuffle) {
        row = row.push(button).push(spacer(20.0));
    }
    row = row.push(chrome_slider(
        VOLUME_MIN,
        VOLUME_MAX,
        volume,
        VOLUME_STEP,
        100.0,
        Message::VolumeChange,
    ));
    // The balance slider's own wheel handling wraps the slider inside the
    // player-panel area, so a plain roll moves the balance instead of the
    // volume while the slider's own Ctrl+wheel step still runs first.
    let balance_slider = MouseArea::new(chrome_slider(
        BALANCE_MIN,
        BALANCE_MAX,
        balance,
        BALANCE_STEP,
        100.0,
        Message::BalanceChange,
    ))
    .on_scroll(super::balance_wheel_message);
    #[cfg(test)]
    let balance_slider = Container::new(balance_slider).id(BALANCE_SLIDER_ID);
    row = row
        .push(balance_slider)
        .push(spacer(20.0))
        .push(panel_toggle_button(eq_panel_toggle(), eq_panel_visible))
        .push(panel_toggle_button(
            playlist_window_toggle(),
            playlist_window_visible,
        ))
        .push(spacer(20.0))
        .push(options_button());
    row.into()
}

#[cfg(test)]
mod size_pins {
    // Part 2/4 of the pixel-font split re-based every size the transport row
    // hands iced onto the 8px grid — only multiples of 8 keep the embedded
    // faces crisp — so pin the tooltip word's size on the grid.
    use super::TOOLTIP_WORD_SIZE;

    #[test]
    fn transport_text_sizes_stay_on_the_pixel_grid() {
        assert_eq!(TOOLTIP_WORD_SIZE, 16.0);
        assert_eq!(TOOLTIP_WORD_SIZE % 8.0, 0.0);
    }
}
