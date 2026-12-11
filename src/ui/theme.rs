//! The Winamp 2.x base-skin palette and the custom [`iced::Theme`] built from
//! it.
//!
//! The player's widgets render in iced's default theme unless one is applied
//! app-wide, so this module names the base-skin colors once and exposes them
//! as a single [`winamp_theme`] the `init_ui` builder installs. The colors
//! live in one runtime [`Colors`] value, read through named accessors rather
//! than inlined in each view, so the views and chrome styles share one
//! palette that a loaded skin pack can replace. The process-wide palette and
//! the cached app-wide theme live in [`boot`]; mapping a pack's images and
//! playlist colors onto [`Colors`] lives in `skin`.
use iced::{Color, Font};

mod boot;
mod skin;

pub use boot::{boot_colors, colors, install_colors, winamp_theme};

#[cfg(test)]
mod tests;

/// The chrome's full color palette as runtime data: one field per chrome
/// color, plus the analyzer's ramp and peak marker. [`Colors::base()`] holds
/// the Winamp 2.x base-skin values; a loaded skin pack supplies a different
/// value with the same field names, so every view reads colors through the
/// accessor functions below rather than a compiled-in constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub window_background: Color,
    pub text: Color,
    pub title_blue: Color,
    pub title_bar_fill: Color,
    pub title_text: Color,
    pub title_tape: Color,
    pub title_tape_shadow: Color,
    pub title_tape_brushed: Color,
    pub lcd_green: Color,
    pub lcd_green_dim: Color,
    pub lcd_red: Color,
    pub row_highlight: Color,
    pub playing_row_text: Color,
    pub panel_edge_light: Color,
    pub panel_edge_dark: Color,
    pub window_edge_outline: Color,
    pub button_face: Color,
    pub button_face_hovered: Color,
    pub button_face_pressed: Color,
    pub button_text: Color,
    pub button_edge_light: Color,
    pub led_on: Color,
    pub led_off: Color,
    pub lcd_background: Color,
    pub lcd_inset_black: Color,
    pub playlist_background: Color,
    pub volume_slider_fill: Color,
    pub balance_slider_fill: Color,
    pub eq_gain_low: Color,
    pub eq_gain_mid: Color,
    pub eq_gain_high: Color,
    pub analyzer_ramp: [Color; 12],
    pub analyzer_peak: Color,
}

impl Colors {
    /// The base-skin palette: the exact values the chrome has always drawn
    /// with no skin pack installed.
    pub fn base() -> Self {
        Self {
            window_background: Color::from_rgb8(53, 53, 84),
            text: Color::from_rgb(0.87, 0.87, 0.87),
            title_blue: Color::from_rgb(0.0, 0.0, 0.55),
            title_bar_fill: Color::from_rgb8(33, 33, 49),
            title_text: Color::from_rgb8(255, 255, 255),
            title_tape: Color::from_rgb8(225, 222, 117),
            title_tape_shadow: Color::from_rgb8(47, 44, 33),
            title_tape_brushed: Color::from_rgb8(142, 143, 72),
            lcd_green: Color::from_rgb8(0, 198, 0),
            lcd_green_dim: Color::from_rgb(0.0, 0.35, 0.0),
            lcd_red: Color::from_rgb(1.0, 0.1, 0.1),
            row_highlight: Color::from_rgb8(0, 0, 188),
            playing_row_text: Color::from_rgb(1.0, 1.0, 1.0),
            panel_edge_light: Color::from_rgb8(98, 98, 118),
            panel_edge_dark: Color::from_rgb8(49, 57, 74),
            window_edge_outline: Color::from_rgb8(20, 20, 31),
            button_face: Color::from_rgb8(185, 196, 209),
            button_face_hovered: Color::from_rgb8(195, 206, 219),
            button_face_pressed: Color::from_rgb8(167, 178, 191),
            button_text: Color::from_rgb8(57, 57, 90),
            button_edge_light: Color::from_rgb8(239, 255, 255),
            led_on: Color::from_rgb8(0, 232, 0),
            led_off: Color::from_rgb8(16, 20, 15),
            lcd_background: Color::from_rgb(0.05, 0.05, 0.05),
            lcd_inset_black: Color::from_rgb8(0, 0, 0),
            playlist_background: Color::from_rgb8(0, 0, 0),
            volume_slider_fill: Color::from_rgb(0.88, 0.49, 0.15),
            balance_slider_fill: Color::from_rgb(0.09, 0.57, 0.04),
            eq_gain_low: Color::from_rgb8(0, 198, 0),
            eq_gain_mid: Color::from_rgb(0.85, 0.85, 0.0),
            eq_gain_high: Color::from_rgb(1.0, 0.2, 0.1),
            analyzer_ramp: [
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
            ],
            analyzer_peak: Color::from_rgb8(150, 150, 150),
        }
    }
}

/// The steel-blue window face every panel is drawn on, sampled from the
/// mockups' chrome face (`docs/screenshots/player.png` reads (53,53,84) at
/// (5,20)), which matches the base-skin capture's hue (`winamp-2.x-stack.png`
/// reads (24,24,41) on the face) at the mockup's flat-render brightness.
pub fn window_background() -> Color {
    colors().window_background
}

/// The light chrome text color used for captions and labels.
pub fn text() -> Color {
    colors().text
}

/// Winamp's selection blue (also the palette's primary accent).
pub fn title_blue() -> Color {
    colors().title_blue
}

/// The title bar's dark navy fill. `winamp-screenshots/winamp-2.x-stack.png`'s
/// main-window bar is a navy dither around (33,33,49) ((60,3) reads that
/// value) — nothing like the mockups' bright blue band this app painted
/// before.
pub fn title_bar_fill() -> Color {
    colors().title_bar_fill
}

/// The white the title bar's label draws in: the base skin's bar draws
/// (255,255,255) text between its tapes (e.g. (120,6)), not the chrome's gray
/// [`text()`]. The same white is the ribbon's shine slat, which rides the bar's
/// own center row across the whole tape.
pub fn title_text() -> Color {
    colors().title_text
}

/// The title tape's bright gold face, the base skin's ribbon gold sampled
/// from `winamp-2.x-stack.png` ((25,5) reads (225,222,117) — a greener gold
/// than the mockups' tan).
pub fn title_tape() -> Color {
    colors().title_tape
}

/// The title tape's dark groove directly under the shine slat
/// (`winamp-2.x-stack.png` (60,7) reads (47,44,33)).
pub fn title_tape_shadow() -> Color {
    colors().title_tape_shadow
}

/// The title tape's brushed-gold lower face between the groove and the
/// bottom gold row (`winamp-2.x-stack.png` (60,8) reads (142,143,72)).
pub fn title_tape_brushed() -> Color {
    colors().title_tape_brushed
}

/// The playlist/LCD green, used for the Now Playing title, the browse rows,
/// and the green readouts.
///
/// The base skin's ordinary green is its dimmer `(0,198,0)` stop, not pure
/// `#00FF00`: every playlist-row glyph outside the current track samples
/// `(0,198,0)` in `winamp-screenshots/winamp-2.x-stack.png` (e.g. at (28,254)),
/// and the windowshade strip's marquee glyphs in
/// `winamp-screenshots/winamp-2.05-windowshade.gif` sample the same. The
/// mockups' `(0,248,0)`-ish stop was mistaken for the base skin's when this
/// constant was first written; the reference captures are the ground truth.
pub fn lcd_green() -> Color {
    colors().lcd_green
}

/// The unlit LCD indicator color: a dark green for the channel label that is
/// not the loaded preview's reported mode.
pub fn lcd_green_dim() -> Color {
    colors().lcd_green_dim
}

/// The stopped-transport glyph color on the Now Playing LCD, a red square
/// that tells Stop apart from the green playing and paused glyphs.
pub fn lcd_red() -> Color {
    colors().lcd_red
}

/// The highlight color behind the selected row in a browse list, Winamp's
/// playlist selection bar (`#0000BC`, a deep saturated blue —
/// `winamp-2.x-stack.png` (100,261) reads (0,0,188)).
pub fn row_highlight() -> Color {
    colors().row_highlight
}

/// The white text of the playing browse row, which stands out from the green
/// text of an ordinary row without a selection bar.
pub fn playing_row_text() -> Color {
    colors().playing_row_text
}

/// The light top/left edge of a raised panel bevel, and the dark bottom/right
/// edge of a sunken one: the mockups' blue-tinted bevel highlight
/// (`docs/screenshots/player.png` reads (98,98,118) on its window-edge
/// bevel), which matches the base-skin capture's bevel hue
/// (`winamp-2.x-stack.png` reads (140,156,181) at (271,13)) at the mockup's
/// flat-render brightness.
pub fn panel_edge_light() -> Color {
    colors().panel_edge_light
}

/// The dark bottom/right edge of a raised panel bevel, and the light top/left
/// edge of a sunken one: the base-skin capture's blue-tinted dark bevel
/// (`winamp-2.x-stack.png` reads (49,57,74) at (140,113), the main window's
/// bottom edge).
pub fn panel_edge_dark() -> Color {
    colors().panel_edge_dark
}

/// The near-black ring the base skin draws on every window edge *outside*
/// the light bevel (`winamp-2.x-stack.png` reads (0,0,8) on the outline,
/// `docs/screenshots/player.png` (20,20,31) at the same mockup edge).
pub fn window_edge_outline() -> Color {
    colors().window_edge_outline
}

/// The raised chrome button face: the mockups' light metal
/// (`docs/screenshots/player.png` reads (185,196,209) on a resting transport
/// button), matching the base skin's light metal faces
/// (`winamp-2.x-stack.png` reads (189,198,198) and (173,181,181) on its
/// transport row) at the mockup's flat-render brightness.
pub fn button_face() -> Color {
    colors().button_face
}

/// The button face while hovered, a slightly lighter lift of
/// [`button_face()`].
pub fn button_face_hovered() -> Color {
    colors().button_face_hovered
}

/// The pressed (sunken) button face, darker than the resting face.
pub fn button_face_pressed() -> Color {
    colors().button_face_pressed
}

/// The glyph color engraved into the light metal button faces: the mockups'
/// dark navy text (`docs/screenshots/player.png` reads (57,57,90) on a
/// transport button's glyph), dark against [`button_face()`] as the base
/// skin's near-black engraved glyphs read against their light metal
/// (`winamp-2.x-stack.png` (16..40, 88..103)).
pub fn button_text() -> Color {
    colors().button_text
}

/// The near-white top-left bevel highlight of a light metal button
/// (`docs/screenshots/player.png` reads (239,255,255) on a resting transport
/// button's top edge). The window's own [`panel_edge_light()`] bevel — a
/// mid-value blue-gray — disappears into the metal face, so light metal
/// chrome takes this highlight instead.
pub fn button_edge_light() -> Color {
    colors().button_edge_light
}

/// The transport row's Repeat and Shuffle buttons carry a small square LED on
/// their light metal face. This is its fill while the flag it marks is on: the
/// mockups' lit LED (`docs/screenshots/transport.png` reads (0,232,0) inside
/// the repeat button's LED in its Repeat-on panel, where the shuffle LED
/// beside it stays dark), a brighter stop than the ordinary [`lcd_green()`]
/// the LCD readouts use but not their former pure green, so a lit LED reads
/// as its own status marker and not as an ordinary green readout.
pub fn led_on() -> Color {
    colors().led_on
}

/// The square LED on the transport row's Repeat and Shuffle faces while the
/// flag it marks is off: the mockups' unlit LED
/// (`docs/screenshots/player.png` reads (16,20,15) inside the resting
/// Shuffle button's LED), near-black against the [`button_face()`] metal.
pub fn led_off() -> Color {
    colors().led_off
}

/// The neutral near-black fill of the seek bar's groove and the equalizer
/// preamp. Formerly the display area's recess (see
/// [`lcd_inset_black()`]): the base skin's display surface reads the window
/// face, not this darker recess.
pub fn lcd_background() -> Color {
    colors().lcd_background
}

/// The base skin's pure-black display inset: the fill inside the display's
/// visualizer and time blocks (`winamp-2.x-stack.png` reads (0,0,0) inside
/// those blocks while its display surface reads the face). Distinct from the
/// neutral [`lcd_background()`] groove: a groove is near-black against a
/// face-colored well, an inset is pure black. The playlist well has its own
/// [`playlist_background()`] because a pack may recolor it.
pub fn lcd_inset_black() -> Color {
    colors().lcd_inset_black
}

/// The playlist editor's well fill, behind the browse and playlist rows and
/// the Jump to File match list. The base skin is pure black, sampled at
/// (200,300) in `winamp-2.x-stack.png`; a pack's `pledit.txt` `NormalBG`
/// replaces it so the pack completes its own list palette.
pub fn playlist_background() -> Color {
    colors().playlist_background
}

/// The transport and shade volume sliders' groove fill: the mockup's orange
/// rail, distinct from the neutral [`lcd_background()`] groove of the seek bar
/// and equalizer preamp.
pub fn volume_slider_fill() -> Color {
    colors().volume_slider_fill
}

/// The transport balance slider's groove fill: the mockup's green rail.
pub fn balance_slider_fill() -> Color {
    colors().balance_slider_fill
}

/// The equalizer band tint at [`GAIN_MIN_DB`](crate::equalizer::GAIN_MIN_DB):
/// a full cut, matching the LCD green's "quiet" reading.
pub fn eq_gain_low() -> Color {
    colors().eq_gain_low
}

/// The equalizer band tint at `0 dB`, the flat gain: yellow, so a neutral
/// band reads neither boosted nor cut.
pub fn eq_gain_mid() -> Color {
    colors().eq_gain_mid
}

/// The equalizer band tint at [`GAIN_MAX_DB`](crate::equalizer::GAIN_MAX_DB):
/// a full boost, a hot red-orange.
pub fn eq_gain_high() -> Color {
    colors().eq_gain_high
}

/// The analyzer's color ramp, bottom to top: dark green at the rail through
/// yellow to orange at the peaks, sampled from the mockup's 24 px analyzer.
pub fn analyzer_ramp() -> [Color; 12] {
    colors().analyzer_ramp
}

/// The analyzer's held peak marker: the base skin's `viscolor.txt` peak-dot
/// gray.
pub fn analyzer_peak() -> Color {
    colors().analyzer_peak
}

/// The family name of the vendored letterform face the chrome's labels
/// render in: the bitmap-text look of the reference captures. The TTF ships
/// as `assets/fonts/Silkscreen-Regular.ttf` with its source recorded in
/// `assets/fonts/README.md`.
///
/// The family name of the vendored letterform face the chrome's text renders
/// in. The TTF ships as `assets/fonts/Silkscreen-Regular.ttf` with its source
/// recorded in `assets/fonts/README.md`.
pub const UI_FONT_FAMILY: &str = "Silkscreen";

/// The family name of the vendored shape-glyph face the transport's markers
/// render in. The TTF ships as `assets/fonts/Tiny5.ttf` with its source
/// recorded in `assets/fonts/README.md`.
///
pub const SHAPE_FONT_FAMILY: &str = "Tiny5";

/// The letterform face the chrome's text renders in, addressed by
/// [`UI_FONT_FAMILY`] so no view spells the family as a literal.
pub fn ui_font() -> Font {
    Font::with_name(UI_FONT_FAMILY)
}

/// The shape-glyph face the chrome's markers render in, addressed by
/// [`SHAPE_FONT_FAMILY`] so no view spells the family as a literal.
pub fn shape_font() -> Font {
    Font::with_name(SHAPE_FONT_FAMILY)
}
