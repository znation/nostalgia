//! Decoding the BMPs a classic skin pack supplies.

use std::collections::BTreeMap;

use super::{MAX_DIMENSION, SkinError};

/// A decoded BMP with its pixels in top-down, row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    pixels: Vec<[u8; 3]>,
}

impl Image {
    /// Builds an image from top-down, row-major pixels for tests.
    #[cfg(test)]
    pub(crate) fn from_pixels(width: u32, height: u32, pixels: Vec<[u8; 3]>) -> Self {
        assert_eq!(pixels.len(), (width * height) as usize);
        Self {
            width,
            height,
            pixels,
        }
    }

    /// The color at `(x, y)`, or `None` outside the image.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.pixels
            .get(y as usize * self.width as usize + x as usize)
            .copied()
    }

    /// The most frequent decoded color, or `None` for an empty image.
    ///
    /// Ties are broken by the colors' ascending red, green, blue order, so the
    /// smallest tied color wins.
    pub fn dominant_color(&self) -> Option<[u8; 3]> {
        dominant_color_of(self.pixels.iter().copied())
    }

    /// The most frequent decoded color other than `excluded`.
    ///
    /// Used to find a skin bitmap's glyph color when its background fills
    /// most of the image. Ties are broken as in [`Self::dominant_color`].
    pub fn dominant_color_except(&self, excluded: [u8; 3]) -> Option<[u8; 3]> {
        dominant_color_of(
            self.pixels
                .iter()
                .copied()
                .filter(|color| *color != excluded),
        )
    }

    /// Decodes an uncompressed 8-bpp indexed or 24-bpp BMP.
    pub(super) fn decode(name: &str, bytes: &[u8]) -> Result<Image, SkinError> {
        if bytes.len() < 54 {
            return Err(SkinError::new(
                Some(name),
                format!("BMP header truncated at {} bytes", bytes.len()),
            ));
        }
        if &bytes[0..2] != b"BM" {
            return Err(SkinError::new(
                Some(name),
                "not a BMP (missing BM signature)",
            ));
        }
        let pixel_offset = read_u32(bytes, 10)
            .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?
            as usize;
        let header_len = read_u32(bytes, 14)
            .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?
            as usize;
        if header_len < 40 {
            return Err(SkinError::new(
                Some(name),
                format!("unsupported BMP header size {header_len}, need at least 40"),
            ));
        }
        let width = read_i32(bytes, 18)
            .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?;
        let signed_height = read_i32(bytes, 22)
            .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?;
        let bottom_up = signed_height > 0;
        let bpp = read_u16(bytes, 28)
            .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?;
        let compression = read_u32(bytes, 30)
            .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?;
        if compression != 0 {
            return Err(SkinError::new(
                Some(name),
                format!("unsupported BMP compression {compression}; only BI_RGB is supported"),
            ));
        }
        if bpp != 8 && bpp != 24 {
            return Err(SkinError::new(
                Some(name),
                format!("unsupported BMP depth {bpp}; only 8 and 24 bpp are supported"),
            ));
        }
        if width <= 0 {
            return Err(SkinError::new(
                Some(name),
                format!("BMP width {width} is not positive"),
            ));
        }
        let width = width as u32;
        if !(1..=MAX_DIMENSION).contains(&width) {
            return Err(SkinError::new(
                Some(name),
                format!("BMP width {width} is outside 1..={MAX_DIMENSION}"),
            ));
        }
        let height = signed_height.unsigned_abs();
        if !(1..=MAX_DIMENSION).contains(&height) {
            return Err(SkinError::new(
                Some(name),
                format!("BMP height {height} is outside 1..={MAX_DIMENSION}"),
            ));
        }

        let palette = if bpp == 8 {
            Some(read_palette(name, bytes, header_len, pixel_offset)?)
        } else {
            None
        };
        let stride = (width as usize * bpp as usize).div_ceil(32) * 4;
        let pixel_bytes = stride
            .checked_mul(height as usize)
            .ok_or_else(|| SkinError::new(Some(name), "BMP pixel data size overflows"))?;
        let end = pixel_offset
            .checked_add(pixel_bytes)
            .ok_or_else(|| SkinError::new(Some(name), "BMP pixel data offset overflows"))?;
        if end > bytes.len() {
            return Err(SkinError::new(
                Some(name),
                format!(
                    "BMP pixel data needs {end} bytes but the entry has {}",
                    bytes.len()
                ),
            ));
        }

        let mut pixels = Vec::with_capacity(width as usize * height as usize);
        for y in 0..height as usize {
            let file_row = if bottom_up {
                height as usize - 1 - y
            } else {
                y
            };
            let row = pixel_offset + file_row * stride;
            for x in 0..width as usize {
                let color = match bpp {
                    8 => {
                        let index = bytes[row + x] as usize;
                        *palette.as_ref().and_then(|p| p.get(index)).ok_or_else(|| {
                            SkinError::new(
                                Some(name),
                                format!("BMP palette index {index} has no color"),
                            )
                        })?
                    }
                    24 => {
                        let offset = row + x * 3;
                        [bytes[offset + 2], bytes[offset + 1], bytes[offset]]
                    }
                    _ => unreachable!("depth was checked above"),
                };
                pixels.push(color);
            }
        }
        Ok(Image {
            width,
            height,
            pixels,
        })
    }
}

fn read_palette(
    name: &str,
    bytes: &[u8],
    header_len: usize,
    pixel_offset: usize,
) -> Result<Vec<[u8; 3]>, SkinError> {
    let colors = read_u32(bytes, 46)
        .ok_or_else(|| SkinError::new(Some(name), "BMP header is truncated"))?
        as usize;
    let count = if colors == 0 { 256 } else { colors };
    if count > 256 {
        return Err(SkinError::new(
            Some(name),
            format!("BMP palette declares {count} colors, more than 256"),
        ));
    }
    let start = 14 + header_len;
    let end = start
        .checked_add(count * 4)
        .ok_or_else(|| SkinError::new(Some(name), "BMP palette offset overflows"))?;
    if end > pixel_offset || end > bytes.len() {
        return Err(SkinError::new(
            Some(name),
            "BMP palette extends past the pixel data or the entry",
        ));
    }
    let mut palette = Vec::with_capacity(count);
    for index in 0..count {
        let offset = start + index * 4;
        palette.push([bytes[offset + 2], bytes[offset + 1], bytes[offset]]);
    }
    Ok(palette)
}

fn dominant_color_of(colors: impl Iterator<Item = [u8; 3]>) -> Option<[u8; 3]> {
    let mut counts: BTreeMap<[u8; 3], usize> = BTreeMap::new();
    for color in colors {
        *counts.entry(color).or_insert(0) += 1;
    }
    // `BTreeMap` visits colors in ascending order, but `max_by_key` returns the
    // *last* of several equal maxima, which would pick the largest tied color.
    // Fold instead and keep the current best on a tie, so the smallest wins.
    counts
        .into_iter()
        .fold(
            None::<([u8; 3], usize)>,
            |best, (color, count)| match best {
                Some((_, best_count)) if count <= best_count => best,
                _ => Some((color, count)),
            },
        )
        .map(|(color, _)| color)
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn read_i32(bytes: &[u8], offset: usize) -> Option<i32> {
    Some(i32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}
