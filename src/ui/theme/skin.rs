//! Mapping a loaded `.wsz` skin pack onto the runtime palette: the pack's
//! images and playlist colors become a complete [`Colors`] value, with every
//! missing input keeping its base-skin color.

use iced::Color;

use crate::skin::{Image, Skin};

use super::Colors;

impl Colors {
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
    /// `pledit.txt`'s `NormalBG` becomes the playlist well; an absent key
    /// keeps the base black. The absent `MbFG`/`MbBG` rows stay unmapped
    /// because no view draws a minibrowser.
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
            playlist_background: skin
                .playlist
                .normal_bg
                .map(color)
                .unwrap_or(base.playlist_background),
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
pub(super) fn color(rgb: [u8; 3]) -> Color {
    Color::from_rgb8(rgb[0], rgb[1], rgb[2])
}

/// Multiply each channel by `fraction`, clamped to the color's range.
///
/// The alpha channel is kept, so a derived palette color is as opaque as the
/// color it came from.
pub(super) fn scale(color: Color, fraction: f32) -> Color {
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
pub(super) fn lighten(color: Color, fraction: f32) -> Color {
    scale(color, 1.0 + fraction)
}

/// Scale each channel by `1 - fraction`: `darken(face, 0.20)` removes 20%
/// from every channel, so a face at half intensity becomes 40%.
pub(super) fn darken(color: Color, fraction: f32) -> Color {
    scale(color, 1.0 - fraction)
}

/// White or black, whichever contrasts with `color` by its luminance.
///
/// A color brighter than the midpoint gets black; a darker one gets white.
pub(super) fn contrast(color: Color) -> Color {
    let luminance = 0.299 * color.r + 0.587 * color.g + 0.114 * color.b;
    if luminance > 0.5 {
        Color::from_rgb8(0, 0, 0)
    } else {
        Color::from_rgb8(255, 255, 255)
    }
}

/// The most frequent color other than the image's own most frequent color,
/// or `None` when the image is empty or draws one color only.
pub(super) fn glyph_color(image: &Image) -> Option<Color> {
    let background = image.dominant_color()?;
    image.dominant_color_except(background).map(color)
}
