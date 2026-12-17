//! The image-form check a fetched artwork body passes before the panel draws
//! it: the dimensions the body's own header declares, read straight from a
//! PNG IHDR chunk or a JPEG frame-header marker without decoding the image.
//!
//! Kept apart from the fetch and the cache in `super` so the byte-parsing
//! rules — which signatures are accepted, which markers carry a frame header,
//! and how a refused body's leading bytes are named for the failure report —
//! are readable on their own. `super::accept_artwork_body` calls
//! `artwork_dimensions` and enforces the per-side cap; this module only
//! answers what the header declares.

/// The dimensions an encoded artwork's own header declares, or why the body is
/// not one of the accepted image forms.
pub(super) fn artwork_dimensions(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.starts_with(PNG_SIGNATURE) {
        return png_dimensions(bytes)
            .ok_or_else(|| "is a PNG with a malformed IHDR header".to_string());
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        return jpeg_dimensions(bytes)
            .ok_or_else(|| "is a JPEG with a malformed frame header".to_string());
    }
    Err(format!(
        "is not a JPEG or PNG (body starts with {})",
        leading_bytes_hex(bytes)
    ))
}

/// The first up-to-eight bytes of `bytes` as uppercase hex pairs, separated by
/// spaces, with a trailing ellipsis when more bytes follow; an empty body is
/// named as such. A refused artwork body's own header is not a JPEG or PNG
/// signature this program knows, and naming its leading bytes makes a server
/// that answered with another image format (a GIF or WebP, say) diagnosable
/// from the one-line failure report.
fn leading_bytes_hex(bytes: &[u8]) -> String {
    const SHOWN_BYTES: usize = 8;
    if bytes.is_empty() {
        return "an empty body".to_string();
    }
    let mut text = bytes
        .iter()
        .take(SHOWN_BYTES)
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ");
    if bytes.len() > SHOWN_BYTES {
        text.push('…');
    }
    text
}

/// The PNG signature every PNG body starts with.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// The width and height from a PNG's IHDR chunk, or `None` when the signature,
/// chunk length, chunk type, or dimensions are malformed or zero.
fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || !bytes.starts_with(PNG_SIGNATURE) {
        return None;
    }
    let chunk_length = u32::from_be_bytes(bytes[8..12].try_into().ok()?);
    if chunk_length != 13 || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    (width != 0 && height != 0).then_some((width, height))
}

/// The width and height from a JPEG's first start-of-frame segment, or `None`
/// when the markers, segment lengths, or dimensions are malformed or zero.
///
/// The scan walks the marker segments before the entropy-coded data, skipping
/// each by its own length so a marker-like byte inside an APP payload is not
/// mistaken for the frame header. Only the SOF markers that carry a frame
/// header are considered; DHT, JPG, and DAC use the same marker range but are
/// not frame headers.
fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut offset = 2;
    while offset + 1 < bytes.len() {
        if bytes[offset] != 0xFF {
            return None;
        }
        let mut marker = bytes[offset + 1];
        offset += 2;
        // A marker may be preceded by any number of 0xFF fill bytes.
        while marker == 0xFF {
            marker = *bytes.get(offset)?;
            offset += 1;
        }
        match marker {
            // Stand-alone markers carry no length: TEM and the restart markers.
            0x01 | 0xD0..=0xD7 => continue,
            // End of image before any frame header means no dimensions.
            0xD9 => return None,
            _ => {}
        }
        let length = usize::from(u16::from_be_bytes([
            *bytes.get(offset)?,
            *bytes.get(offset + 1)?,
        ]));
        if length < 2 || offset.checked_add(length)? > bytes.len() {
            return None;
        }
        // SOF0 through SOF15 carry a frame header except DHT (C4), JPG (C8),
        // and DAC (CC). Precision is the first payload byte, then the 16-bit
        // height and width.
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            if length < 7 {
                return None;
            }
            let height = u32::from(u16::from_be_bytes([
                *bytes.get(offset + 3)?,
                *bytes.get(offset + 4)?,
            ]));
            let width = u32::from(u16::from_be_bytes([
                *bytes.get(offset + 5)?,
                *bytes.get(offset + 6)?,
            ]));
            return (width != 0 && height != 0).then_some((width, height));
        }
        offset += length;
    }
    None
}

/// A JPEG whose SOI is followed directly by a minimal SOF0 carrying
/// `width` and `height`, which is all the dimension guard reads.
#[cfg(test)]
pub(super) fn jpeg_header(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x07, 0x08];
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes
}

/// A PNG signature and IHDR chunk carrying `width` and `height`; the
/// dimension guard needs no later chunk or CRC.
#[cfg(test)]
pub(super) fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = PNG_SIGNATURE.to_vec();
    bytes.extend_from_slice(&13_u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A JPEG start-of-image, then `segment`, then a SOF0 frame header naming
    /// `width` and `height`, so a test can put a segment ahead of the frame
    /// header the scanner must find. [`jpeg_header`] builds a whole minimal
    /// JPEG, so only its SOI and its frame header are kept around `segment`.
    fn jpeg_with_leading_segment(segment: &[u8], width: u16, height: u16) -> Vec<u8> {
        let frame = jpeg_header(width, height);
        let mut bytes = frame[..2].to_vec();
        bytes.extend_from_slice(segment);
        bytes.extend_from_slice(&frame[2..]);
        bytes
    }

    // `png_dimensions` reads the width and height straight from the IHDR
    // chunk. Every condition its doc names — a full header, the PNG signature,
    // the 13-byte IHDR length, the IHDR type, and non-zero sides — must refuse
    // a body the decoder cannot trust.
    #[test]
    fn png_dimensions_refuses_every_malformed_ihdr_condition() {
        let mut wrong_signature = png_header(640, 480);
        wrong_signature[0] = b'X';

        let mut short_chunk = png_header(640, 480);
        short_chunk[8..12].copy_from_slice(&12_u32.to_be_bytes());

        let mut wrong_type = png_header(640, 480);
        wrong_type[12..16].copy_from_slice(b"IDAT");

        for (label, bytes) in [
            ("a header shorter than 24 bytes", PNG_SIGNATURE.to_vec()),
            ("a wrong PNG signature", wrong_signature),
            ("a 12-byte IHDR chunk", short_chunk),
            ("a non-IHDR first chunk", wrong_type),
            ("a zero width", png_header(0, 480)),
            ("a zero height", png_header(640, 0)),
        ] {
            assert!(
                png_dimensions(&bytes).is_none(),
                "{label} must not yield dimensions"
            );
        }
    }

    #[test]
    fn png_dimensions_reads_a_valid_ihdr() {
        assert_eq!(png_dimensions(&png_header(640, 480)), Some((640, 480)));
    }

    #[test]
    fn leading_bytes_hex_names_empty_bodies_and_caps_the_echo_at_eight_bytes() {
        assert_eq!(leading_bytes_hex(b""), "an empty body");
        assert_eq!(leading_bytes_hex(&[0x00, 0xAB, 0xFF]), "00 AB FF");
        assert_eq!(leading_bytes_hex(b"123456789"), "31 32 33 34 35 36 37 38…");
    }

    // Real JPEGs carry an APP0/JFIF segment before the frame header. The
    // scanner skips each earlier segment by its own length, so it must find
    // the SOF0 after that segment instead of refusing the body as malformed.
    #[test]
    fn jpeg_dimensions_finds_the_frame_header_after_an_app_segment() {
        let mut segment = vec![0xFF, 0xE0, 0x00, 0x10];
        segment.extend_from_slice(b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
        assert_eq!(segment.len(), 18, "APP0 carries its 16-byte length worth");

        let bytes = jpeg_with_leading_segment(&segment, 640, 480);
        assert_eq!(jpeg_dimensions(&bytes), Some((640, 480)));
    }

    // A marker may be preceded by any number of 0xFF fill bytes, and TEM
    // (0x01) carries no length. The walk must step over both without
    // misreading the fill byte as the frame header.
    #[test]
    fn jpeg_dimensions_skips_fill_bytes_and_a_standalone_marker() {
        // One fill 0xFF, then TEM (0xFF 0x01), then the SOF0 the helper adds.
        let segment = [0xFF, 0xFF, 0x01];
        let bytes = jpeg_with_leading_segment(&segment, 320, 200);
        assert_eq!(jpeg_dimensions(&bytes), Some((320, 200)));
    }

    // DHT (0xC4) shares the SOF marker range but is not a frame header. The
    // scanner must skip its segment by its declared length and read the
    // dimensions from the real SOF0 after it; mistaking DHT for a frame header
    // would return the payload bytes as 256x256 instead.
    #[test]
    fn jpeg_dimensions_ignores_a_non_frame_marker_in_the_sof_range() {
        // Marker 0xFFC4, length 8 (2 length bytes + 6 payload bytes). The
        // payload is chosen so a mistaken SOF read would find 256x256.
        let segment = [0xFF, 0xC4, 0x00, 0x08, 0x00, 0x01, 0x00, 0x01, 0x00, 0x01];
        let bytes = jpeg_with_leading_segment(&segment, 640, 480);
        assert_eq!(jpeg_dimensions(&bytes), Some((640, 480)));
    }

    // `jpeg_dimensions` walks the marker segments before the frame header.
    // Every condition its doc names — a short header, a wrong SOI, a byte that
    // does not start a marker, a cut-off length or fill-byte run, a segment
    // length below two or past the end, an EOI before any frame header, an SOF
    // shorter than seven bytes, and a zero side — must refuse a body whose
    // dimensions cannot be trusted.
    #[test]
    fn jpeg_dimensions_refuses_every_malformed_header_condition() {
        let mut wrong_soi = jpeg_header(640, 480);
        wrong_soi[1] = 0xD9;

        // A well-formed SOF0 to place after a malformed stretch; a scanner
        // that keeps walking past the defect would read 32x16 from it.
        const SOF: [u8; 9] = [0xFF, 0xC0, 0x00, 0x07, 0x08, 0x00, 0x10, 0x00, 0x20];

        let mut sub_two_length = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x01];
        sub_two_length.extend_from_slice(&SOF);

        let mut after_eoi = vec![0xFF, 0xD8, 0xFF, 0xD9, 0x00, 0x04, 0x00, 0x00];
        after_eoi.extend_from_slice(&SOF);

        // Declared length 6, shorter than the 7 a frame header needs. The
        // payload is long enough that a scanner ignoring the guard reads 2x1.
        let short_sof = vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x06, 0x08, 0x00, 0x01, 0x00, 0x02,
        ];

        for (label, bytes) in [
            ("a header shorter than four bytes", vec![0xFF, 0xD8, 0xFF]),
            ("a wrong start-of-image marker", wrong_soi),
            (
                "a byte that does not start a marker",
                vec![0xFF, 0xD8, 0x00, 0x00],
            ),
            (
                "a marker with no length field",
                vec![0xFF, 0xD8, 0xFF, 0xE0],
            ),
            (
                "a fill-byte run the header ends inside",
                vec![0xFF, 0xD8, 0xFF, 0xFF],
            ),
            ("a segment length below two", sub_two_length),
            (
                "a segment running past the end",
                vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10],
            ),
            ("an end-of-image before any frame header", after_eoi),
            ("a frame header shorter than seven bytes", short_sof),
            ("a zero width", jpeg_header(0, 480)),
            ("a zero height", jpeg_header(640, 0)),
        ] {
            assert!(
                jpeg_dimensions(&bytes).is_none(),
                "{label} must not yield dimensions"
            );
        }
    }
}
