//! The rendered RGBA pixels a laid-out tree paints: the pixel capture the
//! harness hands back and the per-channel and region queries tests read
//! colors and compare renders through.

use iced::{Rectangle, Size};

/// The rendered RGBA pixels a laid-out tree draws and their pixel size.
#[derive(Debug)]
pub(crate) struct PixelCapture {
    pixels: Vec<u8>,
    size: Size<u32>,
}

impl PixelCapture {
    /// A capture of `pixels` laid out at the pixel `size`.
    pub(crate) fn new(pixels: Vec<u8>, size: Size<u32>) -> Self {
        Self { pixels, size }
    }

    /// The image's pixel size.
    pub(crate) fn size(&self) -> Size<u32> {
        self.size
    }

    /// The strongest green channel value drawn inside `bounds`.
    ///
    /// Text is antialiased, so a label's glyph interiors carry its fill color
    /// while its edges blend toward the background. Taking the maximum green
    /// over the label's bounds recovers the fill it was drawn with without
    /// depending on any single glyph pixel.
    pub(crate) fn max_green_in(&self, bounds: Rectangle) -> u8 {
        self.max_channel_in(bounds, 1)
    }

    /// The strongest blue channel value drawn inside `bounds`, for telling the
    /// visualizer's gray peak markers from its blue-poor ramp colors. Like
    /// [`Self::max_red_in`], it returns the maximum over the covered pixels.
    pub(crate) fn max_blue_in(&self, bounds: Rectangle) -> u8 {
        self.max_channel_in(bounds, 2)
    }

    /// The strongest red channel value drawn inside `bounds`.
    ///
    /// Used where a fill's hue rather than its brightness carries the claim,
    /// such as the visualizer's ramp running from dark green to orange. Like
    /// [`Self::max_green_in`], it returns the maximum over the covered pixels
    /// so an antialiased edge cannot hide the fill color.
    pub(crate) fn max_red_in(&self, bounds: Rectangle) -> u8 {
        self.max_channel_in(bounds, 0)
    }

    /// The strongest `channel` (0 = red, 1 = green, 2 = blue) value drawn
    /// inside `bounds`, clipped to the image's edges.
    fn max_channel_in(&self, bounds: Rectangle, channel: usize) -> u8 {
        let width = self.size.width as f32;
        let height = self.size.height as f32;
        let x_start = bounds.x.max(0.0).floor() as u32;
        let y_start = bounds.y.max(0.0).floor() as u32;
        let x_end = (bounds.x + bounds.width).min(width).ceil() as u32;
        let y_end = (bounds.y + bounds.height).min(height).ceil() as u32;
        let mut value = 0;
        for y in y_start..y_end {
            for x in x_start..x_end {
                let index = ((y * self.size.width + x) * 4 + channel as u32) as usize;
                value = value.max(self.pixels[index]);
            }
        }
        value
    }

    /// The RGBA bytes in `bounds`, row by row, clipped to the image's edges.
    ///
    /// Two captures of the same widget can be compared region by region even
    /// when the renderer paints a label directly instead of through a text
    /// operation, as iced's closed `PickList` does.
    pub(crate) fn region(&self, bounds: Rectangle) -> Vec<u8> {
        let width = self.size.width as f32;
        let height = self.size.height as f32;
        let x_start = bounds.x.max(0.0).floor() as u32;
        let y_start = bounds.y.max(0.0).floor() as u32;
        let x_end = (bounds.x + bounds.width).min(width).ceil() as u32;
        let y_end = (bounds.y + bounds.height).min(height).ceil() as u32;
        let mut bytes = Vec::new();
        for y in y_start..y_end {
            for x in x_start..x_end {
                let index = ((y * self.size.width + x) * 4) as usize;
                bytes.extend_from_slice(&self.pixels[index..index + 4]);
            }
        }
        bytes
    }
}

#[cfg(test)]
mod tests {
    use iced::{Point, Rectangle, Size};

    use super::PixelCapture;

    /// A 4x2 image whose green channel is `10 * (y * 4 + x + 1)`.
    fn gradient_pixels() -> PixelCapture {
        let mut pixels = Vec::new();
        for n in 0..8u8 {
            pixels.extend_from_slice(&[255, 10 * (n + 1), 255, 255]);
        }
        PixelCapture {
            pixels,
            size: Size::new(4, 2),
        }
    }

    /// A 4x2 image whose red channel is `10 * (y * 4 + x + 1)`.
    fn red_gradient_pixels() -> PixelCapture {
        let mut pixels = Vec::new();
        for n in 0..8u8 {
            pixels.extend_from_slice(&[10 * (n + 1), 255, 255, 255]);
        }
        PixelCapture {
            pixels,
            size: Size::new(4, 2),
        }
    }

    /// A 4x2 image whose blue channel is `10 * (y * 4 + x + 1)`.
    fn blue_gradient_pixels() -> PixelCapture {
        let mut pixels = Vec::new();
        for n in 0..8u8 {
            pixels.extend_from_slice(&[255, 255, 10 * (n + 1), 255]);
        }
        PixelCapture {
            pixels,
            size: Size::new(4, 2),
        }
    }

    // Only the blue channel inside the bounds counts, clipped to the image.
    #[test]
    fn max_blue_in_reads_only_the_blue_of_pixels_inside_the_bounds() {
        let capture = blue_gradient_pixels();

        assert_eq!(
            capture.max_blue_in(Rectangle::new(Point::new(0.0, 0.0), Size::new(2.0, 1.0))),
            20
        );
        assert_eq!(
            capture.max_blue_in(Rectangle::new(
                Point::new(-5.0, -5.0),
                Size::new(50.0, 50.0)
            )),
            80
        );
    }

    // Only the green channel inside the bounds counts: the maximum of the
    // covered pixels, not of the whole image.
    #[test]
    fn max_green_in_reads_only_the_green_of_pixels_inside_the_bounds() {
        let capture = gradient_pixels();

        assert_eq!(
            capture.max_green_in(Rectangle::new(Point::new(0.0, 0.0), Size::new(2.0, 1.0))),
            20
        );
        assert_eq!(
            capture.max_green_in(Rectangle::new(Point::new(1.0, 1.0), Size::new(2.0, 1.0))),
            70
        );
    }

    // Bounds hanging off any edge of the image are clipped, not indexed out
    // of range.
    #[test]
    fn max_green_in_clips_bounds_that_overhang_the_image() {
        let capture = gradient_pixels();

        let whole = Rectangle::new(Point::new(-5.0, -5.0), Size::new(50.0, 50.0));
        assert_eq!(capture.max_green_in(whole), 80);
    }

    // Bounds wholly outside the image cover no pixels, so there is no green.
    #[test]
    fn max_green_in_is_zero_for_bounds_outside_the_image() {
        let capture = gradient_pixels();

        let right = Rectangle::new(Point::new(10.0, 0.0), Size::new(3.0, 1.0));
        assert_eq!(capture.max_green_in(right), 0);
    }

    // The red channel gets its own maximum so a fill's hue can be told apart
    // from its brightness; the same bounds clipping applies to it.
    #[test]
    fn max_red_in_reads_only_the_red_of_pixels_inside_the_bounds() {
        let capture = red_gradient_pixels();

        assert_eq!(
            capture.max_red_in(Rectangle::new(Point::new(0.0, 0.0), Size::new(2.0, 1.0))),
            20
        );
        assert_eq!(
            capture.max_red_in(Rectangle::new(
                Point::new(-5.0, -5.0),
                Size::new(50.0, 50.0)
            )),
            80
        );
    }

    // A region reads its RGBA bytes row by row and clips bounds that overhang
    // an edge, so two captures can be compared without indexing out of range.
    #[test]
    fn region_reads_the_covered_pixels_in_row_order_and_clips() {
        let capture = gradient_pixels();
        let left = capture.region(Rectangle::new(Point::new(0.0, 0.0), Size::new(2.0, 1.0)));
        assert_eq!(left, vec![255, 10, 255, 255, 255, 20, 255, 255]);

        let whole = capture.region(Rectangle::new(
            Point::new(-5.0, -5.0),
            Size::new(50.0, 50.0),
        ));
        // Row by row over the whole clipped image: the green channel climbs 10
        // per pixel in memory order, so a column-major read would interleave
        // the two rows instead of running 10 through 80.
        let expected: Vec<u8> = (0..8u8)
            .flat_map(|n| [255, 10 * (n + 1), 255, 255])
            .collect();
        assert_eq!(whole, expected);
    }
}
