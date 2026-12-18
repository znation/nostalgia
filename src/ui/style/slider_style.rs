//! Slider chrome styles: the base groove-and-thumb style plus its tinted variants.
//!
//! [`chrome_slider_style`] is the sunken-groove / raised-thumb base; [`level_slider_style`]
//! repaints only its rail fill (the transport level sliders' tint comes from the `level_tint`
//! submodule). The bevel faces and 1px border helper they share live in the parent `style`
//! module.

use iced::{Background, Color, widget::slider};

use super::super::theme;
use super::{ChromeFace, chrome_face, square_border};

/// The sunken-groove / raised-thumb chrome style for a slider.
///
/// The base skin's slider is a dark recess with a blocky chrome thumb. iced's [`slider::Rail`]
/// paints a single-color [`Border`](iced::Border) and no shadow, so the sunken edge is the dark 1px
/// outline around a near-black groove; the [`slider::Handle`] carries the light 1px border that
/// reads as raised chrome, the same light-border trick
/// [`chrome_button_style`](super::chrome_button_style) uses. The rail is uniform
/// (`theme::lcd_background()` on both sides of the handle) because the thumb, not a fill color,
/// marks the value. The handle face comes from [`chrome_face`], the same ladder
/// [`chrome_button_style`](super::chrome_button_style) uses. Pure, so the color rule is testable
/// without building a widget.
pub fn chrome_slider_style(status: slider::Status) -> slider::Style {
    let face = chrome_face(match status {
        slider::Status::Dragged => ChromeFace::Pressed,
        slider::Status::Hovered => ChromeFace::Hovered,
        _ => ChromeFace::Rest,
    });

    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(theme::lcd_background()),
                Background::Color(theme::lcd_background()),
            ),
            width: 4.0,
            border: square_border(theme::panel_edge_dark()),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Rectangle {
                width: 8,
                border_radius: 0.0.into(),
            },
            background: Background::Color(face),
            border_width: 1.0,
            border_color: theme::button_edge_light(),
        },
    }
}

/// The chrome slider style with both rail halves painted `fill`.
///
/// This is the level sliders' style (the shade-mode volume slider, the one
/// level slider that keeps its groove tint): iced paints
/// `backgrounds.0` from the range start to the thumb and `backgrounds.1` from the thumb to the
/// range end, so both halves carry the fill and no gray segment remains on either side. The rail
/// width and border and the whole handle stay exactly [`chrome_slider_style`]'s, so the fill
/// changes only the groove's color while hover and drag still swap only the handle face. Pure, so
/// the rule is testable without building a widget.
pub fn level_slider_style(fill: Color, status: slider::Status) -> slider::Style {
    let mut style = chrome_slider_style(status);
    let fill = Background::Color(fill);
    style.rail.backgrounds = (fill, fill);
    style
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asserts `status`'s chrome slider handle keeps `active`'s shape and 1px
    /// border.
    ///
    /// Interaction statuses change the handle face; they must not change the thumb's geometry or
    /// border. The Hovered and Dragged assertions in
    /// `chrome_slider_style_hovered_and_dragged_only_swap_the_handle_face` each pin that, so the
    /// contract lives here once.
    fn assert_same_handle_geometry(active: &slider::Style, status: &slider::Style) {
        assert_eq!(status.handle.shape, active.handle.shape);
        assert_eq!(status.handle.border_width, active.handle.border_width);
        assert_eq!(status.handle.border_color, active.handle.border_color);
    }

    #[test]
    fn chrome_slider_style_active_is_a_sunken_groove_with_a_raised_thumb() {
        let style = chrome_slider_style(slider::Status::Active);
        assert_eq!(
            style.rail.backgrounds,
            (
                Background::Color(theme::lcd_background()),
                Background::Color(theme::lcd_background())
            )
        );
        assert_eq!(style.rail.width, 4.0);
        assert_eq!(style.rail.border.color, theme::panel_edge_dark());
        assert_eq!(style.rail.border.width, 1.0);
        // The rail's blocky 1px outline: a Winamp sunken groove reads as chrome
        // only with square corners. The whole-`Rail` equality in the
        // hovered/dragged test pins only that the radius is status-independent,
        // not its literal value, so a shared-code change to a rounded groove
        // would clear every other test while the rail lost its chrome shape.
        assert_eq!(style.rail.border.radius, 0.0.into());
        assert_eq!(
            style.handle.shape,
            slider::HandleShape::Rectangle {
                width: 8,
                border_radius: 0.0.into()
            }
        );
        assert_eq!(
            style.handle.background,
            Background::Color(theme::button_face())
        );
        assert_eq!(style.handle.border_width, 1.0);
        assert_eq!(style.handle.border_color, theme::button_edge_light());
    }

    #[test]
    fn chrome_slider_style_hovered_and_dragged_only_swap_the_handle_face() {
        let active = chrome_slider_style(slider::Status::Active);
        let hovered = chrome_slider_style(slider::Status::Hovered);
        let dragged = chrome_slider_style(slider::Status::Dragged);

        assert_eq!(
            hovered.handle.background,
            Background::Color(theme::button_face_hovered())
        );
        assert_eq!(
            dragged.handle.background,
            Background::Color(theme::button_face_pressed())
        );
        assert_eq!(hovered.rail, active.rail);
        assert_eq!(dragged.rail, active.rail);
        // The name's "only" is the contract: hovering and dragging swap the
        // handle face and nothing else. The Active test above pins the handle's
        // shape and border for the shared fields; assert the two non-resting
        // statuses keep them unchanged too, or a change that made (say) the
        // dragged thumb's border a status-dependent color would clear every
        // other test while the thumb gained a color no test read.
        assert_same_handle_geometry(&active, &hovered);
        assert_same_handle_geometry(&active, &dragged);
    }

    /// Asserts `style_for` paints both rail halves `fill` at every slider status while keeping the
    /// chrome slider's rail geometry and thumb.
    fn assert_fills_rail_and_keeps_chrome_thumb(
        fill: Color,
        style_for: impl Fn(slider::Status) -> slider::Style,
    ) {
        let fill = Background::Color(fill);
        for status in [
            slider::Status::Active,
            slider::Status::Hovered,
            slider::Status::Dragged,
        ] {
            let style = style_for(status);
            let chrome = chrome_slider_style(status);
            assert_eq!(style.rail.backgrounds, (fill, fill));
            assert_eq!(style.rail.width, chrome.rail.width);
            assert_eq!(style.rail.border, chrome.rail.border);
            assert_eq!(style.handle, chrome.handle);
        }
    }

    #[test]
    fn level_slider_style_paints_both_rail_halves_and_keeps_the_chrome_thumb() {
        // The shade-mode volume slider's fill: the one level tint that stays.
        let fill = theme::volume_slider_fill();
        assert_fills_rail_and_keeps_chrome_thumb(fill, |status| level_slider_style(fill, status));
    }
}
