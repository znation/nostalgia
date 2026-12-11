//! Reading a Winamp `.wsz` skin pack.
//!
//! A `.wsz` is a zip archive of classic-skin bitmaps plus two text color
//! tables. [`Skin::load`] reads the zip and decodes the uncompressed
//! (`BI_RGB`) 8- and 24-bit BMPs a classic skin uses. The launch reads the pack
//! named by the saved `skin=` path and maps its colors into the chrome palette;
//! no view draws the pack's bitmaps yet. A pack is untrusted input from disk, so
//! [`load_file`] reads it without trusting its path or reported length — a
//! nonblocking open of a regular file, capped in bytes — and the loader caps the
//! archive's entry count and declared sizes and rejects any other BMP depth or
//! compression before allocating pixel storage. The file it reads from disk
//! must be a regular file no larger than the read cap, so a FIFO or an oversized
//! path cannot stall the UI thread or be read without bound.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Cursor, Read};
use std::path::Path;

/// The images a classic skin may supply, in canonical lower-case form.
const IMAGE_NAMES: [&str; 15] = [
    "main.bmp",
    "titlebar.bmp",
    "cbuttons.bmp",
    "text.bmp",
    "numbers.bmp",
    "playpaus.bmp",
    "shufrep.bmp",
    "posbar.bmp",
    "volume.bmp",
    "balance.bmp",
    "eqmain.bmp",
    "eq_ex.bmp",
    "pledit.bmp",
    "monoster.bmp",
    "video.bmp",
];

/// The playlist color table.
const PLAYLIST_NAME: &str = "pledit.txt";

/// The visualizer palette.
const VISCOLOR_NAME: &str = "viscolor.txt";

/// The most entries one pack may contain.
const MAX_ENTRIES: usize = 64;

/// The largest declared uncompressed size of one pack entry.
const MAX_ENTRY_BYTES: u64 = 8 * 1024 * 1024;

/// The largest declared uncompressed size of all entries together.
const MAX_TOTAL_BYTES: u64 = 32 * 1024 * 1024;

/// The largest `.wsz` file [`load_file`] will read from disk.
///
/// A classic pack is under a megabyte, and the archive's declared entries are
/// already capped at [`MAX_TOTAL_BYTES`]; this leaves room for the zip's
/// headers and central directory while bounding a path that names an
/// accidental or oversized file before its bytes are read into memory. Both
/// [`load_file`] callers — the launch install in `init_ui` and the Preferences
/// row's check — run on iced's update thread, and the saved path can sit in a
/// settings directory a legacy install left group-writable, so a huge file, a
/// device, or a FIFO there must not be read into memory or waited on.
const MAX_PACK_BYTES: u64 = 64 * 1024 * 1024;

/// The largest width or height of a decoded BMP, in pixels.
const MAX_DIMENSION: u32 = 4096;

/// A loaded skin pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skin {
    /// The decoded images, keyed by their canonical lower-case file name.
    pub images: BTreeMap<String, Image>,
    /// The colors the pack's `pledit.txt` supplies.
    pub playlist: PlaylistColors,
    /// The `r,g,b` rows from `viscolor.txt`, in file order.
    pub vis: Vec<[u8; 3]>,
}

impl Skin {
    /// Reads a pack from its zip bytes.
    ///
    /// Only `main.bmp` is required; any of [`IMAGE_NAMES`], the playlist
    /// table, and the visualizer palette may be absent. Entry names are
    /// matched case-insensitively and stored in canonical lower-case form.
    ///
    /// # Errors
    ///
    /// Returns [`SkinError`] when `bytes` is not a zip, the pack exceeds an
    /// entry or size cap, an image is not a supported uncompressed BMP, or the
    /// pack has no `main.bmp`.
    pub fn load(bytes: &[u8]) -> Result<Skin, SkinError> {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|error| SkinError::new(None, format!("not a zip archive: {error}")))?;
        if archive.len() > MAX_ENTRIES {
            return Err(SkinError::new(
                None,
                format!(
                    "pack has {} entries, more than the {MAX_ENTRIES} allowed",
                    archive.len()
                ),
            ));
        }

        let mut entries = BTreeMap::new();
        let mut total = 0u64;
        for index in 0..archive.len() {
            let entry = archive
                .by_index_raw(index)
                .map_err(|error| SkinError::new(None, format!("entry {index}: {error}")))?;
            let name = entry
                .name()
                .map_err(|error| {
                    SkinError::new(None, format!("entry {index}: unusable name: {error}"))
                })?
                .to_ascii_lowercase();
            let size = entry.size();
            if size > MAX_ENTRY_BYTES {
                return Err(SkinError::new(
                    Some(&name),
                    format!(
                        "declared size {size} exceeds the {MAX_ENTRY_BYTES}-byte per-entry cap"
                    ),
                ));
            }
            total = total.saturating_add(size);
            if total > MAX_TOTAL_BYTES {
                return Err(SkinError::new(
                    Some(&name),
                    format!("pack's declared size exceeds the {MAX_TOTAL_BYTES}-byte cap"),
                ));
            }
            if is_known(&name) {
                entries.insert(name, (index, size));
            }
        }

        let mut images = BTreeMap::new();
        let mut playlist = PlaylistColors::default();
        let mut vis = Vec::new();
        for (name, (index, size)) in entries {
            let entry = archive.by_index(index).map_err(|error| {
                SkinError::new(Some(&name), format!("could not open entry: {error}"))
            })?;
            let mut data = Vec::new();
            entry
                .take(size + 1)
                .read_to_end(&mut data)
                .map_err(|error| {
                    SkinError::new(Some(&name), format!("could not read entry: {error}"))
                })?;
            if data.len() as u64 > size {
                return Err(SkinError::new(
                    Some(&name),
                    "entry holds more data than its declared size",
                ));
            }
            match name.as_str() {
                PLAYLIST_NAME => playlist = PlaylistColors::parse(&data),
                VISCOLOR_NAME => vis = parse_viscolor(&data),
                _ => {
                    let image = Image::decode(&name, &data)?;
                    images.insert(name, image);
                }
            }
        }

        if !images.contains_key("main.bmp") {
            return Err(SkinError::new(Some("main.bmp"), "pack has no main.bmp"));
        }
        Ok(Skin {
            images,
            playlist,
            vis,
        })
    }
}

/// Reads a pack from the file at `path`.
///
/// This is the launch path's entry point: it reads the file and hands the
/// bytes to [`Skin::load`], naming the path when the file cannot be read.
///
/// # Errors
///
/// Returns [`SkinError`] when the file cannot be read or [`Skin::load`]
/// rejects its bytes. A path that is not a regular file, or whose file is
/// larger than [`MAX_PACK_BYTES`], is reported as unreadable before its
/// contents are read.
pub fn load_file(path: &Path) -> Result<Skin, SkinError> {
    let bytes = read_pack_file(path).map_err(|error| {
        SkinError::new(
            None,
            format!(
                "could not read {}: {error}",
                escaped_report_text(&path.display().to_string())
            ),
        )
    })?;
    Skin::load(&bytes)
}

/// Text from a saved path or an archive entry name as a report carries it:
/// debug-escaped, so a control character cannot reach the terminal raw. Both
/// are file text another account can choose, and the skin reports go to the
/// user's terminal at launch and from the Preferences row.
pub(crate) fn escaped_report_text(text: &str) -> String {
    text.escape_debug().to_string()
}

/// Reads a pack file without trusting its path or reported length.
///
/// The open is nonblocking on Unix and the metadata comes from the opened
/// handle, so a path swapped between naming and opening still cannot make the
/// read block on a FIFO, and a character device such as `/dev/zero` is refused
/// rather than read forever. The length check and the bounded read both enforce
/// the cap, so a file whose reported length is unreliable (a device may report
/// zero) is still bounded.
fn read_pack_file(path: &Path) -> io::Result<Vec<u8>> {
    let mut options = std::fs::File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the skin pack path is not a regular file",
        ));
    }
    if metadata.len() > MAX_PACK_BYTES {
        return Err(oversized_pack_error());
    }
    let mut bytes = Vec::new();
    file.take(MAX_PACK_BYTES + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_PACK_BYTES {
        return Err(oversized_pack_error());
    }
    Ok(bytes)
}

/// The error for a pack file larger than [`MAX_PACK_BYTES`], naming the cap so
/// the launch and Preferences reports explain why the file was not read.
fn oversized_pack_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "the skin pack is larger than the {} MiB cap",
            MAX_PACK_BYTES / (1024 * 1024)
        ),
    )
}
fn is_known(name: &str) -> bool {
    IMAGE_NAMES.contains(&name) || name == PLAYLIST_NAME || name == VISCOLOR_NAME
}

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
    /// Ties are broken by the colors' ascending red, green, blue order.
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
    fn decode(name: &str, bytes: &[u8]) -> Result<Image, SkinError> {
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
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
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

/// The colors a pack's `pledit.txt` supplies; an absent key stays `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlaylistColors {
    /// `[Text] Normal`.
    pub normal: Option<[u8; 3]>,
    /// `[Text] Current`.
    pub current: Option<[u8; 3]>,
    /// `[Text] NormalBG`.
    pub normal_bg: Option<[u8; 3]>,
    /// `[Text] SelectedBG`.
    pub selected_bg: Option<[u8; 3]>,
    /// `[Text] MbFG`.
    pub mb_fg: Option<[u8; 3]>,
    /// `[Text] MbBG`.
    pub mb_bg: Option<[u8; 3]>,
}

impl PlaylistColors {
    fn parse(bytes: &[u8]) -> PlaylistColors {
        let text = String::from_utf8_lossy(bytes);
        let mut colors = PlaylistColors::default();
        let mut in_text_section = true;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_text_section = line.eq_ignore_ascii_case("[Text]");
                continue;
            }
            if !in_text_section {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some(color) = parse_color(value) else {
                continue;
            };
            match key.trim().to_ascii_lowercase().as_str() {
                "normal" => colors.normal = Some(color),
                "current" => colors.current = Some(color),
                "normalbg" => colors.normal_bg = Some(color),
                "selectedbg" => colors.selected_bg = Some(color),
                "mbfg" => colors.mb_fg = Some(color),
                "mbbg" => colors.mb_bg = Some(color),
                _ => {}
            }
        }
        colors
    }
}

fn parse_viscolor(bytes: &[u8]) -> Vec<[u8; 3]> {
    String::from_utf8_lossy(bytes)
        .lines()
        .filter_map(parse_color)
        .collect()
}

/// Parses a `#RRGGBB` or decimal `r,g,b` color.
fn parse_color(value: &str) -> Option<[u8; 3]> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
        return Some([red, green, blue]);
    }
    let mut parts = value.split(',');
    let red = parts.next()?.trim().parse::<u8>().ok()?;
    let green = parts.next()?.trim().parse::<u8>().ok()?;
    let blue = parts.next()?.trim().parse::<u8>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some([red, green, blue])
}

/// A pack could not be loaded.
///
/// The message names the offending entry when the problem belongs to one;
/// both that entry name and a path the reason quotes are debug-escaped,
/// since both are file text that reaches the terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkinError {
    entry: Option<String>,
    reason: String,
}

impl SkinError {
    fn new(entry: Option<&str>, reason: impl Into<String>) -> Self {
        Self {
            entry: entry.map(str::to_string),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for SkinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.entry {
            Some(entry) => write!(
                formatter,
                "skin entry {}: {}",
                escaped_report_text(entry),
                self.reason
            ),
            None => write!(formatter, "skin pack: {}", self.reason),
        }
    }
}

impl std::error::Error for SkinError {}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    const FACE: [u8; 3] = [0x10, 0x10, 0x20];
    const OTHER: [u8; 3] = [0x40, 0x50, 0x60];
    const GLYPH: [u8; 3] = [0x00, 0xcc, 0x44];

    #[test]
    fn loads_a_pack_with_bmp_images_and_color_tables() {
        let main = bmp_8(2, 2, &[FACE, OTHER], &[0, 0, 0, 1]);
        let numbers = bmp_24(2, -2, &[[0, 0, 0], GLYPH, GLYPH, GLYPH]);
        let text = bmp_8(2, 1, &[GLYPH], &[0, 0]);
        let pledit = b"[Text]\r\nNormal=#aabbcc\r\nCurrent=32, 64, 128\r\n\
            NormalBG=#000010\r\nSelectedBG=#204080\r\nMbFG=1,2,3\r\n\
            MbBG=#112233\r\nBogus=not-a-color\r\n";
        let vis: String = (0..24).map(|row| format!("{row},0,0\n")).collect();
        let vis = format!("not a row\n{vis}");
        let pack = zip_of(&[
            ("MAIN.BMP", &main),
            ("numbers.bmp", &numbers),
            ("Text.BMP", &text),
            ("Pledit.TXT", pledit),
            ("viscolor.txt", vis.as_bytes()),
        ]);

        let skin = Skin::load(&pack).expect("pack should load");

        let main = &skin.images["main.bmp"];
        assert_eq!((main.width, main.height), (2, 2));
        assert_eq!(main.pixel(0, 0), Some(FACE));
        assert_eq!(main.pixel(1, 1), Some(OTHER));
        assert_eq!(main.pixel(2, 0), None);
        assert_eq!(main.pixel(0, 2), None);
        assert_eq!(main.dominant_color(), Some(FACE));

        let numbers = &skin.images["numbers.bmp"];
        assert_eq!(numbers.pixel(0, 0), Some([0, 0, 0]));
        assert_eq!(numbers.pixel(1, 0), Some(GLYPH));
        assert_eq!(numbers.pixel(0, 1), Some(GLYPH));
        assert_eq!(numbers.dominant_color_except([0, 0, 0]), Some(GLYPH));

        assert_eq!(skin.images["text.bmp"].pixel(1, 0), Some(GLYPH));
        assert_eq!(skin.playlist.normal, Some([0xaa, 0xbb, 0xcc]));
        assert_eq!(skin.playlist.current, Some([32, 64, 128]));
        assert_eq!(skin.playlist.normal_bg, Some([0x00, 0x00, 0x10]));
        assert_eq!(skin.playlist.selected_bg, Some([0x20, 0x40, 0x80]));
        assert_eq!(skin.playlist.mb_fg, Some([1, 2, 3]));
        assert_eq!(skin.playlist.mb_bg, Some([0x11, 0x22, 0x33]));
        assert_eq!(skin.vis.len(), 24);
        assert_eq!(skin.vis[0], [0, 0, 0]);
        assert_eq!(skin.vis[23], [23, 0, 0]);
    }

    #[test]
    fn a_pack_with_only_main_bmp_has_empty_optional_tables() {
        let main = bmp_8(1, 1, &[FACE], &[0]);
        let pack = zip_of(&[("main.bmp", &main)]);
        let skin = Skin::load(&pack).expect("main.bmp alone is enough");
        assert_eq!(skin.images.len(), 1);
        assert_eq!(skin.playlist, PlaylistColors::default());
        assert!(skin.vis.is_empty());
    }

    #[test]
    fn reads_a_pack_from_the_path_it_is_given() {
        let path = temp_path("skin-present");
        let main = bmp_8(1, 1, &[FACE], &[0]);
        std::fs::write(&path, zip_of(&[("main.bmp", &main)])).unwrap();

        let skin = load_file(&path).expect("the written pack should load");

        assert_eq!(skin.images["main.bmp"].dominant_color(), Some(FACE));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_file_names_a_missing_path() {
        let path = temp_path("skin-missing");
        let _ = std::fs::remove_file(&path);
        let error = load_file(&path).unwrap_err();
        let message = error.to_string();
        assert!(message.contains(&path.display().to_string()), "{message}");
        assert!(message.contains("could not read"), "{message}");
    }

    // An entry name is archive text, and the launch and Preferences reports
    // quote it: a name carrying terminal controls must read as text rather
    // than drive the terminal.
    #[test]
    fn a_skin_error_escapes_terminal_controls_in_an_entry_name() {
        let error = SkinError::new(Some("evil\u{1b}[31m.bmp"), "unusable");

        let message = error.to_string();

        assert!(!message.contains('\u{1b}'), "{message}");
        assert!(message.contains("evil\\u{1b}[31m.bmp"), "{message}");
    }

    // `load_file` runs at launch and from the Preferences row on iced's update
    // thread, and the saved path can sit in a settings directory a legacy
    // install left group-writable. Before the cap it read the whole file into
    // memory before discovering it was not a zip; a sparse file reports the
    // oversize without writing it to disk.
    #[test]
    fn load_file_refuses_a_pack_file_larger_than_the_cap() {
        let path = temp_path("skin-oversized");
        let file = std::fs::File::create(&path).unwrap();
        file.set_len(MAX_PACK_BYTES + 1).unwrap();
        drop(file);

        let error = load_file(&path).unwrap_err();
        let message = error.to_string();
        let _ = std::fs::remove_file(&path);

        assert!(message.contains(&path.display().to_string()), "{message}");
        assert!(message.contains("larger than the 64 MiB cap"), "{message}");
    }

    // A FIFO planted at the saved pack path used to make `std::fs::read` wait
    // for a writer forever, freezing iced's update thread at launch; a symlink
    // to `/dev/zero` would have been read until memory ran out. The read must
    // refuse the non-regular file on the opened handle instead.
    #[cfg(unix)]
    #[test]
    fn load_file_refuses_a_non_regular_pack_file_without_blocking() {
        let path = temp_path("skin-fifo");
        rustix::fs::mkfifoat(
            rustix::fs::CWD,
            &path,
            rustix::fs::Mode::from_raw_mode(0o600),
        )
        .unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        let thread_path = path.clone();
        std::thread::spawn(move || {
            let message = match load_file(&thread_path) {
                Ok(_) => String::new(),
                Err(error) => error.to_string(),
            };
            let _ = sender.send(message);
        });

        let message = receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("a non-regular pack path must be refused without waiting for a writer");
        let _ = std::fs::remove_file(&path);
        assert!(message.contains("not a regular file"), "{message}");
    }

    #[test]
    fn rejects_bytes_that_are_not_a_zip() {
        let error = Skin::load(b"not a zip archive").unwrap_err();
        assert!(error.to_string().contains("zip"), "{error}");
    }

    #[test]
    fn rejects_a_pack_without_main_bmp() {
        let numbers = bmp_24(2, 1, &[GLYPH, GLYPH]);
        let pack = zip_of(&[("numbers.bmp", &numbers)]);
        let error = Skin::load(&pack).unwrap_err();
        assert!(error.to_string().contains("main.bmp"), "{error}");
    }

    #[test]
    fn rejects_an_unsupported_bmp_depth_naming_the_entry() {
        let main = bmp_32(2, 2);
        let pack = zip_of(&[("main.bmp", &main)]);
        let error = Skin::load(&pack).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("main.bmp"), "{message}");
        assert!(message.contains("32"), "{message}");
    }

    #[test]
    fn rejects_a_compressed_bmp_naming_the_entry() {
        let mut main = bmp_8(1, 1, &[FACE], &[0]);
        main[30..34].copy_from_slice(&1u32.to_le_bytes());
        let pack = zip_of(&[("main.bmp", &main)]);
        let error = Skin::load(&pack).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("main.bmp"), "{message}");
        assert!(message.contains("compression"), "{message}");
    }

    // An 8-bit pixel indexes the palette it declares, and a pack can name an
    // index the palette does not have. That must be a load error naming the
    // entry, not a panic while the palette is looked up on the update thread.
    #[test]
    fn rejects_an_8bit_pixel_index_outside_its_palette() {
        let main = bmp_8(1, 1, &[FACE], &[1]);
        let pack = zip_of(&[("main.bmp", &main)]);
        let error = Skin::load(&pack).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("main.bmp"), "{message}");
        assert!(message.contains("palette index 1"), "{message}");
    }

    // The declared palette count sizes the palette read, so a count past the
    // 8-bit ceiling must be refused before any color is read from the entry.
    #[test]
    fn rejects_a_palette_declaring_more_than_256_colors() {
        let mut main = bmp_8(1, 1, &[FACE], &[0]);
        main[46..50].copy_from_slice(&257u32.to_le_bytes());
        let pack = zip_of(&[("main.bmp", &main)]);
        let error = Skin::load(&pack).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("main.bmp"), "{message}");
        assert!(message.contains("257"), "{message}");
    }

    #[test]
    fn rejects_a_pack_over_the_entry_cap() {
        let names: Vec<String> = (0..=MAX_ENTRIES).map(|i| format!("{i}.bin")).collect();
        let pack = zip_of_names(&names);
        let error = Skin::load(&pack).unwrap_err();
        assert!(error.to_string().contains("entries"), "{error}");
    }

    #[test]
    fn rejects_an_entry_over_the_size_cap_naming_it() {
        let oversized = vec![0u8; MAX_ENTRY_BYTES as usize + 1];
        let pack = zip_of(&[("main.bmp", &oversized)]);
        let error = Skin::load(&pack).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("main.bmp"), "{message}");
        assert!(message.contains("size"), "{message}");
    }

    fn temp_path(label: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("nostalgia-{label}-{}-{nanos}", std::process::id()))
    }

    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, data) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn zip_of_names(names: &[String]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for name in names {
            writer.start_file(name, options).unwrap();
            writer.write_all(b"x").unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    /// A 40-byte BITMAPINFOHEADER plus file header, sized for `stride` rows.
    fn bmp_file(width: i32, height: i32, bpp: u16, stride: usize, pixel_offset: usize) -> Vec<u8> {
        let rows = height.unsigned_abs() as usize;
        let file_len = pixel_offset + stride * rows;
        let mut bytes = vec![0u8; file_len];
        bytes[0..2].copy_from_slice(b"BM");
        bytes[2..6].copy_from_slice(&(file_len as u32).to_le_bytes());
        bytes[10..14].copy_from_slice(&(pixel_offset as u32).to_le_bytes());
        bytes[14..18].copy_from_slice(&40u32.to_le_bytes());
        bytes[18..22].copy_from_slice(&width.to_le_bytes());
        bytes[22..26].copy_from_slice(&height.to_le_bytes());
        bytes[26..28].copy_from_slice(&1u16.to_le_bytes());
        bytes[28..30].copy_from_slice(&bpp.to_le_bytes());
        bytes[34..38].copy_from_slice(&((stride * rows) as u32).to_le_bytes());
        bytes
    }

    fn bmp_8(width: i32, height: i32, palette: &[[u8; 3]], indices: &[u8]) -> Vec<u8> {
        let width_u = width.unsigned_abs() as usize;
        let rows = height.unsigned_abs() as usize;
        let stride = width_u.div_ceil(4) * 4;
        let pixel_offset = 54 + palette.len() * 4;
        let mut bytes = bmp_file(width, height, 8, stride, pixel_offset);
        bytes[46..50].copy_from_slice(&(palette.len() as u32).to_le_bytes());
        for (index, color) in palette.iter().enumerate() {
            let offset = 54 + index * 4;
            bytes[offset] = color[2];
            bytes[offset + 1] = color[1];
            bytes[offset + 2] = color[0];
        }
        for y in 0..rows {
            let file_row = if height > 0 { rows - 1 - y } else { y };
            for x in 0..width_u {
                bytes[pixel_offset + file_row * stride + x] = indices[y * width_u + x];
            }
        }
        bytes
    }

    fn bmp_24(width: i32, height: i32, pixels: &[[u8; 3]]) -> Vec<u8> {
        let width_u = width.unsigned_abs() as usize;
        let rows = height.unsigned_abs() as usize;
        let stride = (width_u * 3).div_ceil(4) * 4;
        let mut bytes = bmp_file(width, height, 24, stride, 54);
        for y in 0..rows {
            let file_row = if height > 0 { rows - 1 - y } else { y };
            for x in 0..width_u {
                let color = pixels[y * width_u + x];
                let offset = 54 + file_row * stride + x * 3;
                bytes[offset] = color[2];
                bytes[offset + 1] = color[1];
                bytes[offset + 2] = color[0];
            }
        }
        bytes
    }

    fn bmp_32(width: i32, height: i32) -> Vec<u8> {
        let width_u = width.unsigned_abs() as usize;
        let stride = width_u * 4;
        bmp_file(width, height, 32, stride, 54)
    }
}
