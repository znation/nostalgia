//! Level-dependent groove tint for the shade-mode volume slider.

use iced::Color;

use super::{mix_channel, theme};

fn mix(start: Color, end: Color, t: f32) -> Color {
    Color::from_rgba(
        mix_channel(start.r, end.r, t),
        mix_channel(start.g, end.g, t),
        mix_channel(start.b, end.b, t),
        1.0,
    )
}

/// The volume groove tint for `volume`: green ([`theme::eq_gain_low()`]) when
/// silent, the mockup's orange ([`theme::volume_slider_fill()`]) at half volume,
/// and red ([`theme::eq_gain_high()`]) at full volume, interpolated in between.
///
/// The shade-mode volume slider is the one level slider that keeps the tint:
/// the transport row's volume and balance sliders draw the neutral chrome
/// groove like the base skin's row. `volume` passes through
/// [`crate::state::clamp_volume`] first, so an out-of-range value lands on an
/// end stop and a NaN maps to silence. Alpha is `1.0`.
pub fn volume_level_color(volume: f32) -> Color {
    let v = crate::state::clamp_volume(volume);
    if v <= 0.5 {
        mix(theme::eq_gain_low(), theme::volume_slider_fill(), v / 0.5)
    } else {
        mix(
            theme::volume_slider_fill(),
            theme::eq_gain_high(),
            (v - 0.5) / 0.5,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn between(c: f32, a: f32, b: f32) -> bool {
        c >= a.min(b) && c <= a.max(b)
    }

    #[test]
    fn volume_color_hits_its_three_stops_exactly() {
        assert_eq!(volume_level_color(0.0), theme::eq_gain_low());
        assert_eq!(volume_level_color(0.5), theme::volume_slider_fill());
        assert_eq!(volume_level_color(1.0), theme::eq_gain_high());
    }

    #[test]
    fn volume_color_clamps_and_maps_nan_to_silence() {
        assert_eq!(volume_level_color(f32::NAN), theme::eq_gain_low());
        assert_eq!(volume_level_color(-1.0), theme::eq_gain_low());
        assert_eq!(volume_level_color(2.0), theme::eq_gain_high());
    }

    #[test]
    fn volume_color_between_stops_lies_between_neighbours() {
        let q = volume_level_color(0.25);
        let (lo, mid) = (theme::eq_gain_low(), theme::volume_slider_fill());
        assert!(
            between(q.r, lo.r, mid.r) && between(q.g, lo.g, mid.g) && between(q.b, lo.b, mid.b)
        );
        let q = volume_level_color(0.75);
        let hi = theme::eq_gain_high();
        assert!(
            between(q.r, mid.r, hi.r) && between(q.g, mid.g, hi.g) && between(q.b, mid.b, hi.b)
        );
    }

    #[test]
    fn level_colors_are_opaque() {
        for v in [0.0, 0.1, 0.5, 0.9, 1.0] {
            assert_eq!(volume_level_color(v).a, 1.0);
        }
    }
}
