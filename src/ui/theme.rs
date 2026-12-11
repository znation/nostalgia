//! The Winamp 2.x base-skin palette and the custom [`iced::Theme`] built from
//! it.
//!
//! The player's widgets render in iced's default theme unless one is applied
//! app-wide, so this module names the base-skin colors once and exposes them
//! as a single [`winamp_theme`] the `init_ui` builder installs. The colors
//! live in one runtime [`Colors`] value, read through named accessors rather
//! than inlined in each view, so the views and chrome styles share one
//! palette that a loaded skin pack can replace.

use std::sync::OnceLock;

use iced::{Color, Font, Theme};

use crate::skin::{Image, Skin};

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

    /// Derive a palette from a loaded pack.
    ///
    /// The face comes from `main.bmp`'s dominant color, the glyph colors from
    /// `numbers.bmp`, `volume.bmp` and `balance.bmp` (each image's most
    /// frequent color is treated as its background), and the playlist colors
    /// from `pledit.txt`. The bevels, button faces, title bar and text colors
    /// are derived from the face by the fractions documented on the private
    /// `lighten`/`darken` helpers. A pack that supplies fewer images or color
    /// tables still yields a complete palette: each missing input keeps the
    /// corresponding [`Self::base`] value.
    ///
    /// The title tape's gold face, shadow and brushed fill always keep the
    /// base values: the tape is drawn chrome and a classic pack has no
    /// reliable color source for it.
    #[must_use]
    pub fn from_skin(skin: &Skin) -> Self {
        let base = Self::base();
        let face = skin
            .images
            .get("main.bmp")
            .and_then(Image::dominant_color)
            .map(color)
            .unwrap_or(base.window_background);
        let glyph = skin.images.get("numbers.bmp").and_then(glyph_color);
        let volume = skin.images.get("volume.bmp").and_then(glyph_color);
        let balance = skin.images.get("balance.bmp").and_then(glyph_color);
        let title_bar_fill = darken(face, 0.10);
        let row_highlight = skin
            .playlist
            .selected_bg
            .map(color)
            .unwrap_or_else(|| lighten(face, 0.30));
        let button_face = lighten(face, 0.35);
        let lcd_green = glyph.unwrap_or(base.lcd_green);
        let led_on = glyph.unwrap_or(base.led_on);

        let mut colors = Self {
            window_background: face,
            text: skin
                .playlist
                .normal
                .map(color)
                .unwrap_or_else(|| contrast(face)),
            title_blue: row_highlight,
            title_bar_fill,
            title_text: contrast(title_bar_fill),
            title_tape: base.title_tape,
            title_tape_shadow: base.title_tape_shadow,
            title_tape_brushed: base.title_tape_brushed,
            lcd_green,
            lcd_green_dim: scale(lcd_green, 0.35),
            lcd_red: base.lcd_red,
            row_highlight,
            playing_row_text: skin
                .playlist
                .current
                .map(color)
                .unwrap_or_else(|| contrast(row_highlight)),
            panel_edge_light: lighten(face, 0.20),
            panel_edge_dark: darken(face, 0.12),
            window_edge_outline: darken(face, 0.25),
            button_face,
            button_face_hovered: lighten(face, 0.40),
            button_face_pressed: lighten(face, 0.26),
            button_text: contrast(button_face),
            button_edge_light: lighten(button_face, 0.25),
            led_on,
            led_off: darken(led_on, 0.80),
            lcd_background: darken(face, 0.35),
            lcd_inset_black: Color::from_rgb8(0, 0, 0),
            volume_slider_fill: volume.unwrap_or(base.volume_slider_fill),
            balance_slider_fill: balance.unwrap_or(base.balance_slider_fill),
            eq_gain_low: base.eq_gain_low,
            eq_gain_mid: base.eq_gain_mid,
            eq_gain_high: base.eq_gain_high,
            analyzer_ramp: base.analyzer_ramp,
            analyzer_peak: base.analyzer_peak,
        };

        if skin.vis.len() >= 24 {
            for (step, swatch) in colors.analyzer_ramp.iter_mut().enumerate() {
                *swatch = color(skin.vis[step * 2]);
            }
            colors.analyzer_peak = color(skin.vis[skin.vis.len() - 1]);
            colors.eq_gain_low = colors.analyzer_ramp[3];
            colors.eq_gain_mid = colors.analyzer_ramp[8];
            colors.eq_gain_high = colors.analyzer_ramp[11];
        }
        colors
    }
}

/// Convert an 8-bit RGB triple to a color.
fn color(rgb: [u8; 3]) -> Color {
    Color::from_rgb8(rgb[0], rgb[1], rgb[2])
}

/// Multiply each channel by `fraction`, clamped to the color's range.
///
/// The alpha channel is kept, so a derived palette color is as opaque as the
/// color it came from.
fn scale(color: Color, fraction: f32) -> Color {
    let channel = |value: f32| (value * fraction).clamp(0.0, 1.0);
    Color::from_rgba(
        channel(color.r),
        channel(color.g),
        channel(color.b),
        color.a,
    )
}

/// Scale each channel by `1 + fraction`: `lighten(face, 0.20)` adds 20% to
/// every channel, so a face at half intensity becomes 60%.
fn lighten(color: Color, fraction: f32) -> Color {
    scale(color, 1.0 + fraction)
}

/// Scale each channel by `1 - fraction`: `darken(face, 0.20)` removes 20%
/// from every channel, so a face at half intensity becomes 40%.
fn darken(color: Color, fraction: f32) -> Color {
    scale(color, 1.0 - fraction)
}

/// White or black, whichever contrasts with `color` by its luminance.
///
/// A color brighter than the midpoint gets black; a darker one gets white.
fn contrast(color: Color) -> Color {
    let luminance = 0.299 * color.r + 0.587 * color.g + 0.114 * color.b;
    if luminance > 0.5 {
        Color::from_rgb8(0, 0, 0)
    } else {
        Color::from_rgb8(255, 255, 255)
    }
}

/// The most frequent color other than the image's own most frequent color,
/// or `None` when the image is empty or draws one color only.
fn glyph_color(image: &Image) -> Option<Color> {
    let background = image.dominant_color()?;
    image.dominant_color_except(background).map(color)
}

/// The process-wide palette, initialized once from [`Colors::base`] until a
/// skin pack replaces it.
static COLORS: OnceLock<Colors> = OnceLock::new();

/// The palette every chrome color accessor reads.
pub fn colors() -> &'static Colors {
    COLORS.get_or_init(Colors::base)
}

/// Install `colors` as the process-wide palette.
///
/// The first installer wins; a later call leaves the installed palette alone
/// and returns `false`. [`boot_colors`] is the launch path that calls this
/// before the first view reads an accessor.
#[must_use]
pub fn install_colors(colors: Colors) -> bool {
    COLORS.set(colors).is_ok()
}

/// Resolve the launch palette from the saved `skin=` path.
///
/// `None` returns the base palette with no report. A readable pack is mapped
/// through [`Colors::from_skin`]. A path that cannot be read or parsed falls
/// back to the base palette with a report naming the path, the reason, and
/// the fallback, for the caller to print once on stderr.
#[must_use]
pub fn boot_colors(path: Option<&str>) -> (Colors, Option<String>) {
    let Some(path) = path else {
        return (Colors::base(), None);
    };
    match crate::skin::load_file(std::path::Path::new(path)) {
        Ok(skin) => (Colors::from_skin(&skin), None),
        Err(error) => (Colors::base(), Some(skin_failure_report(path, &error))),
    }
}

/// The one-line report a launch prints when its saved pack cannot be used.
fn skin_failure_report(path: &str, error: &crate::skin::SkinError) -> String {
    format!("could not load skin {path}: {error}; using the base skin")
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
/// those blocks while its display surface reads the face), and the playlist
/// editor's well ((200,300) reads (0,0,0)). Distinct from the neutral
/// [`lcd_background()`] groove: a groove is near-black against a
/// face-colored well, an inset is pure black.
pub fn lcd_inset_black() -> Color {
    colors().lcd_inset_black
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

/// The base-skin colors as an iced [`Palette`](iced::theme::Palette): the
/// dark window face and light text are the background/foreground pair,
/// [`title_blue()`] drives interactive accents, and [`lcd_green()`] is the
/// success color. Warning and danger keep conventional amber/red so a
/// future error state reads correctly against the dark face.
fn palette() -> iced::theme::Palette {
    iced::theme::Palette {
        background: window_background(),
        text: text(),
        primary: title_blue(),
        success: lcd_green(),
        warning: Color::from_rgb(1.0, 0.65, 0.0),
        danger: Color::from_rgb(1.0, 0.2, 0.2),
    }
}

/// The process-wide cache behind [`winamp_theme`], so the theme is built at
/// most once.
static WINAMP_THEME: OnceLock<Theme> = OnceLock::new();

/// Returns the shared Winamp theme, building it at most once.
///
/// iced calls the app's theme function on every UI rebuild — every message,
/// including each slider tick — and `Theme::custom` allocates its `Arc` and
/// generates the full extended palette each time it runs. Caching the theme
/// here turns that per-rebuild construction into an `Arc` clone; the palette
/// is installed once at launch before the first view and does not change
/// afterward, so every rebuild can share one instance.
fn cached_theme() -> &'static Theme {
    WINAMP_THEME.get_or_init(|| Theme::custom("Winamp", palette()))
}

/// The app-wide Winamp theme: a custom [`Theme`] named `"Winamp"` over the
/// base-skin `palette`. Applied by `init_ui` so every widget that follows
/// the theme renders on the dark Winamp face. A cheap clone of the cached
/// [`cached_theme`], so the per-rebuild call allocates nothing new.
pub fn winamp_theme() -> Theme {
    cached_theme().clone()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::skin::{Image, PlaylistColors, Skin};

    use super::*;

    #[test]
    fn palette_uses_the_named_base_skin_colors() {
        let palette = winamp_theme().palette();
        assert_eq!(palette.background, window_background());
        assert_eq!(palette.text, text());
        assert_eq!(palette.primary, title_blue());
        assert_eq!(palette.success, lcd_green());
    }

    // The named-color test above pins four of the palette's six slots; the
    // remaining two, `warning` and `danger`, are inline literals in `palette`
    // with no named accessor, so an accidental swap or edit would clear the
    // whole suite while iced's extended palette rendered the wrong amber/red
    // ramp for a future error state. Pin the documented
    // conventional values, and that the two stay distinct from each other and
    // from the success green.
    #[test]
    fn palette_keeps_conventional_warning_and_danger_colors() {
        let palette = winamp_theme().palette();
        assert_eq!(palette.warning, Color::from_rgb(1.0, 0.65, 0.0));
        assert_eq!(palette.danger, Color::from_rgb(1.0, 0.2, 0.2));
        assert_ne!(palette.warning, palette.danger);
        assert_ne!(palette.warning, palette.success);
        assert_ne!(palette.danger, palette.success);
    }

    // The palette tests above read the six palette slots. The row highlight,
    // the playing row's white text, and the LCD's pure-black display inset
    // are base-skin colors that inline style closures apply:
    // `views::browse::rows::scrollable_list` and `bevel::lcd_inset` read them
    // where iced's `Element` API exposes no way to introspect. Their RGB
    // values are the skin contract — a regression could turn the playlist
    // selection bar or an inset into any other color and clear the whole
    // suite. Pin all of them, and that they keep their documented roles: the
    // display inset is pure black against the face-colored well it breaks,
    // the selection bar stands apart from both, and the playing text stands
    // apart from an ordinary row's green.
    #[test]
    fn panel_recess_and_row_highlight_keep_their_base_skin_colors() {
        assert_eq!(lcd_inset_black(), Color::from_rgb8(0, 0, 0));
        assert_eq!(lcd_background(), Color::from_rgb(0.05, 0.05, 0.05));
        assert_eq!(row_highlight(), Color::from_rgb8(0, 0, 188));
        assert_eq!(playing_row_text(), Color::from_rgb(1.0, 1.0, 1.0));
        // The playing row relies on white text alone, so it must not look like
        // an ordinary green row.
        assert_ne!(playing_row_text(), lcd_green());

        // An inset reads as a block cut into the face only if it is darker
        // than the face-colored well it sits on, and pure black against the
        // face is darker than the old near-black groove would be in either
        // channel. Bound to locals so the comparison is a runtime check
        // rather than the constant assertion clippy rejects.
        let inset = lcd_inset_black();
        let face = window_background();
        assert!(inset.r < face.r);
        assert!(inset.g < face.g);
        assert!(inset.b < face.b);
        assert_ne!(inset, lcd_background());

        // The selection bar must stand out from the window face and the
        // playlist well's black.
        assert_ne!(row_highlight(), window_background());
        assert_ne!(row_highlight(), lcd_inset_black());
    }

    // The named-color tests above compare accessors with one another, so a
    // recolored `Colors` field still passes them. The base-skin RGB values
    // are this project's visual contract — a Winamp 2.x clone lives or dies
    // on its palette — and the remaining named colors are read only
    // accessor-to-accessor (or by inline widget closures iced exposes no way
    // to introspect). Pin every literal here, plus the bevel and button-face
    // orderings their doc comments promise, so an accidental recolor is
    // caught rather than shipped.
    #[test]
    fn base_skin_colors_keep_their_documented_literal_values() {
        assert_eq!(window_background(), Color::from_rgb8(53, 53, 84));
        assert_eq!(text(), Color::from_rgb(0.87, 0.87, 0.87));
        assert_eq!(title_blue(), Color::from_rgb(0.0, 0.0, 0.55));
        // The title bar is the base skin's navy fill with a white label, not
        // the mockups' bright blue band: `winamp-2.x-stack.png` (60,3) reads
        // (33,33,49) on the bar and (120,6) reads white on the label.
        assert_eq!(title_bar_fill(), Color::from_rgb8(33, 33, 49));
        assert_eq!(title_text(), Color::from_rgb8(255, 255, 255));
        // The tape colors are the base skin's ribbon, not the mockups': the
        // 2.95 stack capture draws the title-bar ribbon's gold face as
        // (225,222,117) (e.g. at (25,5)), an olive groove directly under
        // the white shine slat ((60,7) reads (47,44,33)), and a brushed-gold
        // lower face ((60,8) reads (142,143,72)).
        assert_eq!(title_tape(), Color::from_rgb8(225, 222, 117));
        assert_eq!(title_tape_shadow(), Color::from_rgb8(47, 44, 33));
        assert_eq!(title_tape_brushed(), Color::from_rgb8(142, 143, 72));
        // The green is the base skin's dimmer stop, not pure #00FF00: the
        // 2.95 stack capture's playlist glyphs sample (0,198,0), as do the
        // windowshade marquee's glyphs in `winamp-2.05-windowshade.gif`.
        assert_eq!(lcd_green(), Color::from_rgb8(0, 198, 0));
        assert_eq!(lcd_green_dim(), Color::from_rgb(0.0, 0.35, 0.0));
        assert_eq!(lcd_red(), Color::from_rgb(1.0, 0.1, 0.1));
        assert_eq!(row_highlight(), Color::from_rgb8(0, 0, 188));
        assert_eq!(playing_row_text(), Color::from_rgb(1.0, 1.0, 1.0));
        assert_eq!(panel_edge_light(), Color::from_rgb8(98, 98, 118));
        assert_eq!(panel_edge_dark(), Color::from_rgb8(49, 57, 74));
        assert_eq!(window_edge_outline(), Color::from_rgb8(20, 20, 31));
        assert_eq!(button_face(), Color::from_rgb8(185, 196, 209));
        assert_eq!(button_face_hovered(), Color::from_rgb8(195, 206, 219));
        assert_eq!(button_face_pressed(), Color::from_rgb8(167, 178, 191));
        assert_eq!(button_text(), Color::from_rgb8(57, 57, 90));
        assert_eq!(button_edge_light(), Color::from_rgb8(239, 255, 255));
        assert_eq!(led_on(), Color::from_rgb8(0, 232, 0));
        assert_eq!(led_off(), Color::from_rgb8(16, 20, 15));
        // The display inset is pure black — the base skin's socket fill
        // ((0,0,0) inside the visualizer and time blocks and the playlist
        // editor's well) — not the groove's near-black, which is one notch
        // up.
        assert_eq!(lcd_inset_black(), Color::from_rgb8(0, 0, 0));
        assert_ne!(lcd_inset_black(), lcd_background());
        // The LED must read as its own status marker, not as one of the LCD's
        // green readouts used beside it on the same row.
        assert_ne!(led_on(), lcd_green());
        // The light-metal convention the transport row is measured against: the
        // face and its bezel highlight are lighter than the engraved glyph color.
        let (face, text, edge_light) = (button_face(), button_text(), button_edge_light());
        assert!(face.r + face.g + face.b > text.r + text.g + text.b);
        assert!(edge_light.r + edge_light.g + edge_light.b > text.r + text.g + text.b);
        // The LED square's two states must stay distinguishable against the
        // light metal face they sit on and the dark engraved glyph beside
        // them: the dark square dimmer than the engraved color, so it cannot
        // read as a third glyph, and the lit square brighter green than the
        // face, so it cannot disappear into the metal.
        let (led_on, led_off) = (led_on(), led_off());
        assert!(led_off.r + led_off.g + led_off.b < led_on.r + led_on.g + led_on.b);
        assert!(led_off.g < text.g);
        assert!(led_on.g > face.g);
        assert_eq!(volume_slider_fill(), Color::from_rgb(0.88, 0.49, 0.15));
        assert_eq!(balance_slider_fill(), Color::from_rgb(0.09, 0.57, 0.04));
        assert_eq!(eq_gain_low(), lcd_green());
        assert_eq!(eq_gain_mid(), Color::from_rgb(0.85, 0.85, 0.0));
        assert_eq!(eq_gain_high(), Color::from_rgb(1.0, 0.2, 0.1));
        // The analyzer ramp and peak are chrome colors too: pin every step so
        // a moved or recolored ramp cannot pass on the view tests alone.
        assert_eq!(
            analyzer_ramp(),
            [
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
            ]
        );
        assert_eq!(analyzer_peak(), Color::from_rgb8(150, 150, 150));

        // The two level fills must read apart from each other and from the
        // neutral groove, or the volume and balance sliders would look
        // identical again.
        let (volume_fill, balance_fill, groove) = (
            volume_slider_fill(),
            balance_slider_fill(),
            lcd_background(),
        );
        assert_ne!(volume_fill, balance_fill);
        assert_ne!(volume_fill, groove);
        assert_ne!(balance_fill, groove);

        // The title tapes must read apart from the blue band they cross, or
        // the strip disappears into the title bar.
        let (tape, tape_shadow, title_blue) = (title_tape(), title_tape_shadow(), title_blue());
        assert_ne!(tape, title_blue);
        assert_ne!(tape_shadow, title_blue);
        assert_ne!(tape, tape_shadow);

        // The bevel's two edges must stay distinct, with the light edge
        // actually lighter, or a raised panel reads flat and a sunken one
        // disappears. Bound to locals so each comparison is a runtime check
        // rather than the constant assertion clippy rejects.
        let (light, dark) = (panel_edge_light(), panel_edge_dark());
        assert!(light.r > dark.r);

        // The button face must sit above the window face and darken on hover,
        // then sink below the resting face while pressed — the doc comments'
        // promised ordering, which drives whether a button reads as raised.
        let (face, hovered, pressed) =
            (button_face(), button_face_hovered(), button_face_pressed());
        let window = window_background();
        assert!(face.r > window.r);
        assert!(hovered.r > face.r);
        assert!(pressed.r < face.r);
    }

    // A pack's face, glyph and playlist colors are mapped into the palette,
    // and every chrome shade around them is derived from the face by the
    // documented fractions. The fixture mirrors the acceptance pack: a
    // mostly #101020 main.bmp, a #00cc44 numbers glyph, SelectedBG #204080,
    // and a 24-row viscolor ramp.
    #[test]
    fn from_skin_maps_the_pack_colors_and_derives_the_chrome() {
        let face = [0x10, 0x10, 0x20];
        let glyph = [0x00, 0xcc, 0x44];
        let selected = [0x20, 0x40, 0x80];
        let normal = [0xaa, 0xbb, 0xcc];
        let current = [0xff, 0xee, 0xdd];
        let volume = [0x88, 0x44, 0x00];
        let balance = [0x00, 0x44, 0x88];
        let mut images = BTreeMap::new();
        images.insert(
            "main.bmp".to_string(),
            Image::from_pixels(2, 2, vec![face, face, face, [0x20, 0x20, 0x30]]),
        );
        images.insert(
            "numbers.bmp".to_string(),
            Image::from_pixels(2, 2, vec![[0, 0, 0], [0, 0, 0], [0, 0, 0], glyph]),
        );
        images.insert(
            "volume.bmp".to_string(),
            Image::from_pixels(1, 3, vec![[0, 0, 0], [0, 0, 0], volume]),
        );
        images.insert(
            "balance.bmp".to_string(),
            Image::from_pixels(1, 3, vec![[0, 0, 0], [0, 0, 0], balance]),
        );
        let vis: Vec<[u8; 3]> = (0..24).map(|row| [row, row, row]).collect();
        let skin = Skin {
            images,
            playlist: PlaylistColors {
                normal: Some(normal),
                current: Some(current),
                selected_bg: Some(selected),
                ..PlaylistColors::default()
            },
            vis,
        };
        let base = Colors::base();
        let colors = Colors::from_skin(&skin);

        assert_eq!(colors.window_background, color(face));
        assert_eq!(colors.text, color(normal));
        assert_eq!(colors.row_highlight, color(selected));
        assert_eq!(colors.title_blue, color(selected));
        assert_eq!(colors.playing_row_text, color(current));
        assert_eq!(colors.lcd_green, color(glyph));
        assert_eq!(colors.lcd_green_dim, scale(color(glyph), 0.35));
        assert_eq!(colors.led_on, color(glyph));
        assert_eq!(colors.led_off, darken(color(glyph), 0.80));
        assert_eq!(colors.volume_slider_fill, color(volume));
        assert_eq!(colors.balance_slider_fill, color(balance));
        assert_eq!(colors.panel_edge_light, lighten(color(face), 0.20));
        assert_eq!(colors.panel_edge_dark, darken(color(face), 0.12));
        assert_eq!(colors.window_edge_outline, darken(color(face), 0.25));
        assert_eq!(colors.title_bar_fill, darken(color(face), 0.10));
        assert_eq!(colors.title_text, contrast(darken(color(face), 0.10)));
        assert_eq!(colors.button_face, lighten(color(face), 0.35));
        assert_eq!(colors.button_face_hovered, lighten(color(face), 0.40));
        assert_eq!(colors.button_face_pressed, lighten(color(face), 0.26));
        assert_eq!(colors.button_text, contrast(lighten(color(face), 0.35)));
        assert_eq!(
            colors.button_edge_light,
            lighten(lighten(color(face), 0.35), 0.25)
        );
        assert_eq!(colors.lcd_background, darken(color(face), 0.35));
        assert_eq!(colors.lcd_inset_black, Color::from_rgb8(0, 0, 0));
        assert_eq!(colors.lcd_red, base.lcd_red);

        // The tape is drawn chrome, so every pack keeps the base ribbon.
        assert_eq!(colors.title_tape, base.title_tape);
        assert_eq!(colors.title_tape_shadow, base.title_tape_shadow);
        assert_eq!(colors.title_tape_brushed, base.title_tape_brushed);

        // The ramp takes every even viscolor row and the peak takes the last
        // row; the equalizer gains are steps 3, 8 and 11 of that ramp.
        for (step, swatch) in colors.analyzer_ramp.iter().enumerate() {
            let row = (step * 2) as u8;
            assert_eq!(*swatch, Color::from_rgb8(row, row, row));
        }
        assert_eq!(colors.analyzer_peak, Color::from_rgb8(23, 23, 23));
        assert_eq!(colors.eq_gain_low, colors.analyzer_ramp[3]);
        assert_eq!(colors.eq_gain_mid, colors.analyzer_ramp[8]);
        assert_eq!(colors.eq_gain_high, colors.analyzer_ramp[11]);
    }

    // A pack with only main.bmp still maps to a complete palette: the face
    // and its derived shades come from the image, every missing input keeps
    // its base value, and the tape stays base.
    #[test]
    fn from_skin_with_only_main_bmp_keeps_the_base_fallbacks() {
        let face = [0x10, 0x10, 0x20];
        let mut images = BTreeMap::new();
        images.insert("main.bmp".to_string(), Image::from_pixels(1, 1, vec![face]));
        let skin = Skin {
            images,
            playlist: PlaylistColors::default(),
            vis: Vec::new(),
        };
        let base = Colors::base();
        let colors = Colors::from_skin(&skin);

        assert_eq!(colors.window_background, color(face));
        assert_eq!(colors.text, contrast(color(face)));
        assert_eq!(colors.row_highlight, lighten(color(face), 0.30));
        assert_eq!(
            colors.playing_row_text,
            contrast(lighten(color(face), 0.30))
        );
        assert_eq!(colors.lcd_green, base.lcd_green);
        assert_eq!(colors.led_on, base.led_on);
        assert_eq!(colors.volume_slider_fill, base.volume_slider_fill);
        assert_eq!(colors.balance_slider_fill, base.balance_slider_fill);
        assert_eq!(colors.analyzer_ramp, base.analyzer_ramp);
        assert_eq!(colors.analyzer_peak, base.analyzer_peak);
        assert_eq!(colors.eq_gain_low, base.eq_gain_low);
        assert_eq!(colors.eq_gain_mid, base.eq_gain_mid);
        assert_eq!(colors.eq_gain_high, base.eq_gain_high);
        assert_eq!(colors.title_tape, base.title_tape);
        assert_eq!(colors.title_tape_shadow, base.title_tape_shadow);
        assert_eq!(colors.title_tape_brushed, base.title_tape_brushed);

        // Every field is a real color, not a transparent placeholder.
        let fields = [
            colors.window_background,
            colors.text,
            colors.title_blue,
            colors.title_bar_fill,
            colors.title_text,
            colors.lcd_green,
            colors.lcd_green_dim,
            colors.lcd_red,
            colors.row_highlight,
            colors.playing_row_text,
            colors.panel_edge_light,
            colors.panel_edge_dark,
            colors.window_edge_outline,
            colors.button_face,
            colors.button_face_hovered,
            colors.button_face_pressed,
            colors.button_text,
            colors.button_edge_light,
            colors.led_on,
            colors.led_off,
            colors.lcd_background,
            colors.lcd_inset_black,
            colors.volume_slider_fill,
            colors.balance_slider_fill,
            colors.eq_gain_low,
            colors.eq_gain_mid,
            colors.eq_gain_high,
            colors.analyzer_peak,
        ];
        assert!(fields.iter().all(|color| color.a == 1.0));
        assert!(colors.analyzer_ramp.iter().all(|color| color.a == 1.0));
    }

    #[test]
    fn boot_colors_without_a_path_is_the_base_palette() {
        assert_eq!(boot_colors(None), (Colors::base(), None));
    }

    #[test]
    fn boot_colors_reports_a_missing_pack_and_keeps_the_base_palette() {
        let path = temp_path("missing-skin");
        let _ = std::fs::remove_file(&path);
        let path = path.display().to_string();

        let (colors, report) = boot_colors(Some(&path));

        assert_eq!(colors, Colors::base());
        let report = report.expect("a missing pack must be reported");
        assert!(report.contains(&path), "{report}");
        assert!(report.contains("could not read"), "{report}");
        assert!(report.contains("base skin"), "{report}");
    }

    // The missing-pack test above pins the read failure. A saved path that
    // reads but is not a zip is the other documented reject arm: it must
    // fall back to the base palette with a report naming the reason, not
    // panic or install a partial palette.
    #[test]
    fn boot_colors_reports_an_unparseable_pack_and_keeps_the_base_palette() {
        let path = temp_path("unparseable-skin");
        std::fs::write(&path, b"definitely not a zip archive").unwrap();
        let path = path.display().to_string();

        let (colors, report) = boot_colors(Some(&path));
        let _ = std::fs::remove_file(&path);

        assert_eq!(colors, Colors::base());
        let report = report.expect("an unparseable pack must be reported");
        assert!(report.contains(&path), "{report}");
        assert!(report.contains("could not load skin"), "{report}");
        assert!(report.contains("not a zip archive"), "{report}");
        assert!(report.contains("using the base skin"), "{report}");
    }

    // A readable pack is the launch path's success arm, and the only one
    // that turns a file into the live palette. Build a minimal one-file
    // pack and pin that `boot_colors` maps its dominant color into the
    // window face and derived button face while keeping the base glyph
    // color for the missing `numbers.bmp`, with no report. The expected
    // shades are `Colors::from_skin`'s documented fractions over the face.
    #[test]
    fn boot_colors_maps_a_readable_pack_without_a_report() {
        let face = [0x10, 0x10, 0x20];
        let path = temp_path("readable-skin");
        std::fs::write(&path, pack_with_main(face)).unwrap();
        let path = path.display().to_string();

        let (colors, report) = boot_colors(Some(&path));
        let _ = std::fs::remove_file(&path);

        assert_eq!(report, None);
        assert_eq!(colors.window_background, color(face));
        assert_eq!(colors.button_face, lighten(color(face), 0.35));
        assert_eq!(colors.lcd_green, Colors::base().lcd_green);
    }

    fn temp_path(label: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("nostalgia-{label}-{}-{nanos}", std::process::id()))
    }

    /// A stored zip whose only entry is a 1×1 24-bpp `main.bmp` of `face`.
    fn pack_with_main(face: [u8; 3]) -> Vec<u8> {
        use std::io::Write;

        let mut bmp = vec![0u8; 58];
        bmp[0..2].copy_from_slice(b"BM");
        bmp[2..6].copy_from_slice(&58u32.to_le_bytes());
        bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
        bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
        bmp[18..22].copy_from_slice(&1i32.to_le_bytes());
        bmp[22..26].copy_from_slice(&1i32.to_le_bytes());
        bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
        bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
        bmp[34..38].copy_from_slice(&4u32.to_le_bytes());
        bmp[54] = face[2];
        bmp[55] = face[1];
        bmp[56] = face[0];

        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        writer.start_file("main.bmp", options).unwrap();
        writer.write_all(&bmp).unwrap();
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn theme_reads_as_dark() {
        // The dark face is what makes the light chrome text legible; the
        // generated extended palette classifies the theme accordingly.
        assert!(winamp_theme().extended_palette().is_dark);
    }

    #[test]
    fn theme_is_named_winamp() {
        assert_eq!(winamp_theme().to_string(), "Winamp");
    }

    // `winamp_theme` is cached in a `OnceLock` so the app's per-rebuild theme
    // call clones one shared `Arc` instead of constructing a fresh
    // `Theme::custom` (an allocation plus extended-palette generation) each
    // time. Pointer identity across calls is the observable guarantee of that
    // caching.
    #[test]
    fn winamp_theme_is_cached_as_a_singleton() {
        assert!(std::ptr::eq(cached_theme(), cached_theme()));
    }

    // The singleton test above pins `cached_theme`'s address, which the
    // `OnceLock` guarantees on its own. The public contract is that
    // `winamp_theme` *uses* that cache: iced calls it on every UI rebuild, so
    // it must return a clone of the one cached `Theme::Custom` rather than
    // constructing a fresh one. A regression inlining
    // `Theme::custom("Winamp", palette())` into `winamp_theme` would leave
    // `cached_theme`'s identity intact and pass every existing test while
    // rebuilding the theme (an allocation plus extended-palette generation)
    // on each frame. The inner `Arc` is the shared allocation, so pointer
    // identity across two public calls is the observable guarantee.
    #[test]
    fn winamp_theme_returns_clones_of_the_cached_theme() {
        let first = winamp_theme();
        let second = winamp_theme();
        match (&first, &second) {
            (Theme::Custom(first), Theme::Custom(second)) => {
                assert!(std::sync::Arc::ptr_eq(first, second));
            }
            _ => panic!("the Winamp theme must be a custom theme"),
        }
    }
}
