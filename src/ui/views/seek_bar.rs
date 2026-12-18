//! The Now Playing seek slider: the thin groove the base skin keeps inside
//! the LCD's display area, at the bottom of the readout stack, whose thumb
//! follows the loaded preview's playback position and which seeks when the
//! user drags and releases it.

use std::time::Duration;

use iced::{
    Element, Length,
    mouse::ScrollDelta,
    widget::{Container, MouseArea, Slider, Space},
};

use crate::ui::{Message, style};

/// The seek strip's fixed height. The slider and the blank stand-in both fill
/// it, so loading a preview does not jump the layout below. The strip rides at
/// the bottom of the LCD's readout stack, inside the display area.
pub(super) const SEEK_BAR_HEIGHT: f32 = 16.0;

/// The id of the LCD seek strip's outer container. A test finds the
/// strip's laid-out bounds through it, drawn slider or not.
#[cfg(test)]
pub(crate) const SEEK_STRIP_ID: &str = "now-playing-seek-strip";

/// The id of the container around the LCD seek strip's drawn slider.
/// Absent while the strip is blank.
#[cfg(test)]
pub(crate) const SEEK_BAR_ID: &str = "now-playing-seek";

/// Maps a wheel roll over a drawn seek slider to a seek: a positive `y`
/// (iced's wheel-up direction, as in `volume_wheel_message`) seeks forward by
/// [`SEEK_STEP_SECS`], a negative `y` seeks back, and a horizontal-only, zero,
/// or NaN roll is [`Message::Ignored`]; an infinite roll keeps its sign's
/// direction.
///
/// [`SEEK_STEP_SECS`]: super::SEEK_STEP_SECS
pub(super) fn seek_wheel_message(delta: ScrollDelta) -> Message {
    let (ScrollDelta::Lines { y, .. } | ScrollDelta::Pixels { y, .. }) = delta;
    if y > 0.0 {
        Message::SeekForward
    } else if y < 0.0 {
        Message::SeekBackward
    } else {
        Message::Ignored
    }
}

/// Resolves the seek bar's `(thumb seconds, length seconds)` from the
/// backend-reported position and preview length.
///
/// A missing position answers `None` even when the length is known: the bar
/// only appears once the backend reports a position to place its thumb. The
/// thumb is clamped into `0..=length`, and a missing or zero preview length
/// also answers `None` because there is no scale to seek along. The view
/// draws either case as a blank strip.
pub fn seek_bar_value(
    position: Option<Duration>,
    duration: Option<Duration>,
) -> Option<(f32, f32)> {
    let position = position?;
    let length = duration
        .filter(|duration| !duration.is_zero())?
        .as_secs_f32();
    let thumb = position.as_secs_f32().clamp(0.0, length);
    Some((thumb, length))
}

/// Builds the chrome seek slider over the preview's own length, or `None`
/// when [`seek_bar_value`] cannot place a thumb (see its rules).
///
/// Both seek controls build from this one constructor, so the Now Playing
/// strip and the rolled-up shade strip share a scale, step, and message pair:
/// dragging emits [`Message::SeekPreviewChanged`] and releasing emits
/// [`Message::SeekPreviewReleased`], so only the release reaches the backend.
pub(super) fn seek_slider(
    position: Option<Duration>,
    duration: Option<Duration>,
) -> Option<Slider<'static, f32, Message>> {
    let (thumb, length) = seek_bar_value(position, duration)?;
    Some(
        Slider::new(0.0..=length, thumb, Message::SeekPreviewChanged)
            .step(1.0_f32)
            .on_release(Message::SeekPreviewReleased)
            .width(Length::Fill)
            .style(|_theme, status| style::chrome_slider_style(status)),
    )
}

/// Builds the seek strip at the bottom of the LCD's readout stack: a
/// full-width chrome slider over the
/// preview's own length while one is reported, or an empty fixed-height strip
/// otherwise.
///
/// Dragging emits [`Message::SeekPreviewChanged`] and releasing emits
/// [`Message::SeekPreviewReleased`], so only the release reaches the backend.
/// A wheel roll over the drawn slider seeks (see [`seek_wheel_message`]); the
/// blank strip leaves the wheel to the volume area around it. Generic over the
/// renderer, like the other LCD builders, so the tests can lay it out with
/// iced's null renderer.
pub fn view_seek_bar<Renderer>(
    position: Option<Duration>,
    duration: Option<Duration>,
) -> Element<'static, Message, iced::Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + 'static,
{
    let content: Element<'static, Message, iced::Theme, Renderer> =
        match seek_slider(position, duration) {
            Some(slider) => {
                let bar = Container::new(MouseArea::new(slider).on_scroll(seek_wheel_message))
                    .width(Length::Fill);
                #[cfg(test)]
                let bar = bar.id(SEEK_BAR_ID);
                bar.into()
            }
            None => Space::new().into(),
        };
    let strip = Container::new(content).height(Length::Fixed(SEEK_BAR_HEIGHT));
    #[cfg(test)]
    let strip = strip.id(SEEK_STRIP_ID);
    strip.into()
}
