//! Parsing the `pledit.txt` and `viscolor.txt` color tables in a skin pack.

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
    /// Parses a `pledit.txt` color table, reading the keys of its `[Text]`
    /// section; a key that is missing or carries no valid color keeps its
    /// field `None`.
    pub(super) fn parse(bytes: &[u8]) -> PlaylistColors {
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

/// Parses a `viscolor.txt` table into its colors, one per line, skipping a
/// line that is not a color.
pub(super) fn parse_viscolor(bytes: &[u8]) -> Vec<[u8; 3]> {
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
