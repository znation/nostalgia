//! The line-based `key=value` text form of [`Settings`]: parsing a settings
//! file back into a snapshot, key by key, with a bad line skipped so the
//! setting keeps its default or the value an earlier line set. The other
//! direction — rendering a snapshot for the file — lives
//! in `encode`, each key's parse rule in `keys`, and the stderr report
//! wording in `reports`.

use super::library_view::LibraryView;
use super::visualizer_mode::VisualizerMode;
use super::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, Settings};

mod encode;
mod keys;
mod reports;

use reports::{
    MAX_LINE_REPORTS, line_reports_capped_report, not_a_key_value_line_report, record_report,
    unknown_key_report, unusable_value, unusable_value_report,
};

/// The most ids one `recently_played=` line can contribute to a snapshot.
///
/// The list has no name and no count field, so a corrupted settings file — a
/// bloated line from a half-edited record, a hand-edited file, a tail of
/// repeated ids — would otherwise seed as many ids as the file's 1 MiB read cap
/// allows. The player clones that whole list into the snapshot on every iced
/// message while it holds the seed, and resolves every id one at a time at
/// boot, so the UI crawls forever, and nothing ever rewrites the line shorter:
/// a seed longer than the row cap can never be shown, so it keeps snapshot
/// parity and saves nothing. Only the newest [`RECENTLY_PLAYED_LIMIT`] ids can
/// ever be listed, so the parse drops the rest and stops splitting the line
/// past them.
///
/// The cap sits above the Recently Played row cap the player applies while it
/// restores the list (the transport's own history limit), so no file the player
/// itself wrote is ever cut here — pinned by
/// `a_full_recently_played_list_the_player_wrote_survives_the_parse`.
pub(super) const RECENTLY_PLAYED_LIMIT: usize = 512;

impl Settings {
    /// Parse `text` into a snapshot, starting from [`Settings::default`],
    /// dropping the reports.
    ///
    /// The one-report form of [`Self::from_text_with_reports`]: the same
    /// parse, with the reports dropped, keeping the signature the round-trip
    /// tests drive. Production reads go through
    /// [`Self::from_text_with_reports`] so the file store can print the
    /// reports, so this form only exists for the tests.
    #[cfg(test)]
    pub(crate) fn from_text(text: &str) -> Self {
        Self::from_text_with_reports(text).0
    }
    /// Parse `text` into a snapshot, starting from [`Settings::default`],
    /// and return one stderr-shaped report per line the player cannot use.
    ///
    /// Unknown keys, malformed numbers, booleans other than `true`/`false`,
    /// out-of-range band indexes, and unrecognized preset names are skipped
    /// without failing the load, so such a line loads nothing and the setting
    /// keeps the value it already had: its default, or — when an earlier
    /// line set the same key or field — that earlier value. Each such line —
    /// and each non-blank line without an `=` — is reported, naming the line
    /// number and why, so a hand-edited or damaged file says what was
    /// skipped instead of silently resetting settings. A
    /// whitespace-only line is not a defect (a hand-edited file may carry
    /// blank lines; the player writes none) and prints nothing, and an
    /// all-empty `recently_played` value is a valid empty list, so it stays
    /// silent too. A leading UTF-8 BOM is an encoding marker, not part of
    /// the first key, so it is dropped before the lines are read. A `NaN` is
    /// malformed rather than a number: `f32::from_str` accepts it, but it is
    /// not a value the player can hold, so the line is skipped like any other
    /// malformed value. At
    /// most [`MAX_LINE_REPORTS`] individual reports are returned; a file
    /// with more unusable lines ends with one summary line naming how many
    /// further lines were not reported. Visible crate-wide so the file store
    /// can print the reports at load, and the round-trip tests can drive the
    /// file format too.
    pub(crate) fn from_text_with_reports(text: &str) -> (Self, Vec<String>) {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut settings = Self::default();
        let mut reports = Vec::new();
        let mut beyond_cap = 0usize;
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let Some((key, value)) = line.split_once('=') else {
                if !line.trim().is_empty() {
                    record_report(
                        &mut reports,
                        &mut beyond_cap,
                        Some(not_a_key_value_line_report(number, line)),
                    );
                }
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "volume" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_number_into(&mut settings.volume, value), number, key),
                ),
                "balance" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_number_into(&mut settings.balance, value), number, key),
                ),
                "repeat" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.repeat, value), number, key),
                ),
                "shuffle" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.shuffle, value), number, key),
                ),
                // A malformed value leaves the default advance-along list.
                "manual_advance" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.manual_advance, value), number, key),
                ),
                "eq_enabled" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.eq_enabled, value), number, key),
                ),
                // A malformed value leaves the default AUTO off.
                "eq_auto" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.eq_auto, value), number, key),
                ),
                "eq_preamp" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_number_into(&mut settings.eq_preamp, value),
                        number,
                        key,
                    ),
                ),
                "eq_custom_preset" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(settings.parse_eq_custom_preset(value), number, key),
                ),
                "eq_preset" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(settings.parse_eq_preset(value), number, key),
                ),
                "user_playlist" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(settings.parse_user_playlist(value), number, key),
                ),
                // Ids only, no `:`-split name: blank or all-empty id tokens
                // skip, and any surviving ids are stored verbatim, order
                // kept. An empty or all-empty line leaves the default empty
                // list.
                "recently_played" => settings.parse_recently_played(value),
                // Only the two written words are recognized; any other value
                // leaves the default elapsed mode.
                "time_display" => match value {
                    "remaining" => settings.time_display_remaining = true,
                    "elapsed" => settings.time_display_remaining = false,
                    _ => record_report(
                        &mut reports,
                        &mut beyond_cap,
                        Some(unusable_value_report(number, key)),
                    ),
                },
                // A malformed word leaves the default spectrum mode.
                "visualizer_mode" => match VisualizerMode::from_key(value) {
                    Some(mode) => settings.visualizer_mode = mode,
                    None => record_report(
                        &mut reports,
                        &mut beyond_cap,
                        Some(unusable_value_report(number, key)),
                    ),
                },
                // The old boolean line, written before the three-state mode
                // replaced it: `true` was the spectrum's bars and `false` was
                // hidden. A file holding both lines takes the later one.
                "visualizer_visible" => match VisualizerMode::from_legacy_visible(value) {
                    Some(mode) => settings.visualizer_mode = mode,
                    None => record_report(
                        &mut reports,
                        &mut beyond_cap,
                        Some(unusable_value_report(number, key)),
                    ),
                },
                // A malformed value leaves the default autoscrolling title.
                "autoscroll" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.autoscroll, value), number, key),
                ),
                // A malformed value leaves the default shown panel.
                "eq_panel_visible" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_into(&mut settings.eq_panel_visible, value),
                        number,
                        key,
                    ),
                ),
                "library_panel_visible" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_into(&mut settings.library_panel_visible, value),
                        number,
                        key,
                    ),
                ),
                // A malformed value leaves the default closed playlist window.
                "playlist_window_visible" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_into(&mut settings.playlist_window_visible, value),
                        number,
                        key,
                    ),
                ),
                // A malformed value leaves the default unshaded playlist
                // window.
                "playlist_window_shaded" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_into(&mut settings.playlist_window_shaded, value),
                        number,
                        key,
                    ),
                ),
                // A malformed value leaves the default hidden visualization
                // window.
                "visualization_window_visible" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_into(&mut settings.visualization_window_visible, value),
                        number,
                        key,
                    ),
                ),
                // An empty or missing value leaves no token; any other text is
                // the token verbatim (`split_once` stops at the first `=`).
                // The shape check is `seed_session`'s job at boot, so the
                // codec stays value-blind, like every other string the file
                // carries.
                "music_kit_user_token" => {
                    settings.music_kit_user_token.set(non_empty(value));
                }
                // A malformed value leaves the default unpinned window.
                "always_on_top" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.always_on_top, value), number, key),
                ),
                // A malformed value leaves the default unshaded window.
                "shade" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(parse_into(&mut settings.shade, value), number, key),
                ),
                // A malformed pair leaves the position unset.
                "window_position" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_window_position(&mut settings.window_position, value),
                        number,
                        key,
                    ),
                ),
                // A malformed pair leaves the playlist position unset.
                "playlist_window_position" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_window_position(&mut settings.playlist_window_position, value),
                        number,
                        key,
                    ),
                ),
                // A malformed pair, a zero, or a negative half leaves the
                // saved playlist size unset.
                "playlist_window_size" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_window_size(&mut settings.playlist_window_size, value),
                        number,
                        key,
                    ),
                ),
                // A malformed pair leaves the visualization position unset.
                "visualization_window_position" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_window_position(&mut settings.visualization_window_position, value),
                        number,
                        key,
                    ),
                ),
                // A malformed pair, a zero, or a negative half leaves the
                // saved visualization size unset.
                "visualization_window_size" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_window_size(&mut settings.visualization_window_size, value),
                        number,
                        key,
                    ),
                ),
                // A whole number outside 1..=10 leaves the default fade
                // length, like any other malformed value.
                "fade_out_secs" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_fade_out_secs(&mut settings.fade_out_secs, value),
                        number,
                        key,
                    ),
                ),
                // An empty value leaves the host default; any other text is
                // the device name verbatim (`split_once` stops at the first
                // `=`), so a name carrying punctuation survives the round
                // trip for the worker to match against the host's list.
                "audio_device" => {
                    settings.audio_device = non_empty(value);
                }
                // An empty value leaves no format; any other text is the
                // format verbatim (`split_once` stops at the first `=`), so
                // a literal `%%` or an unknown token survives the round trip
                // for the presentation layer to render or ignore.
                "title_format" => {
                    settings.title_format = non_empty(value);
                }
                // An empty value leaves the base skin; any other text is the
                // pack path verbatim (`split_once` stops at the first `=`),
                // so a path carrying punctuation survives the round trip for
                // the launch loader to open.
                "skin" => {
                    settings.skin = non_empty(value);
                }
                // An empty or missing line leaves no track loaded; a
                // non-empty value is the id verbatim (`split_once` stops at
                // the first `=`), and an unknown or stale id falls back to
                // the view-level id label downstream.
                "current_track" => {
                    settings.current_track = non_empty(value);
                }
                // An unrecognized word leaves the default Artists list.
                "library_view" => match LibraryView::from_key(value) {
                    Some(view) => settings.library_view = view,
                    None => record_report(
                        &mut reports,
                        &mut beyond_cap,
                        Some(unusable_value_report(number, key)),
                    ),
                },
                // A `key-<action>` row: the user's replacement keysym for one
                // configurable keyboard action (an empty value unbinds it). An
                // unknown action, malformed keysym, or a keysym another
                // override already claims is unusable and is reported; that
                // action keeps its classic binding.
                _ if key.starts_with("key-") => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(settings.parse_key_binding(key, value), number, key),
                ),
                // A `note-<id>` row: the user's one-line note for that song.
                // An empty note or an id-less key is unusable and is
                // reported; the id is seam text kept verbatim (empty is
                // kept too, like `resume-`'s, and can never match a real
                // track id). A repeated id is the later row, like the
                // resume rows.
                _ if key.starts_with("note-") => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(settings.parse_note(key, value), number, key),
                ),
                // A `resume-<id>` row: the seconds the song had reached. A
                // non-number (or empty) value is unusable and is reported;
                // the id is seam text kept verbatim (empty is kept too, like
                // `current_track`'s, and can never match a real track id).
                // A repeated id is the later row, like the preset rows.
                _ if key.starts_with("resume-") => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(settings.parse_resume_position(key, value), number, key),
                ),
                // A `eq_band_<index>` line whose index is a number past the
                // last band is a value problem; any other unknown key is the
                // key's own problem, and both report instead of resetting
                // silently.
                _ => {
                    let applied = settings.parse_eq_band(key, value);
                    let report = if applied {
                        None
                    } else if key
                        .strip_prefix("eq_band_")
                        .is_some_and(|index| index.parse::<usize>().is_ok())
                    {
                        Some(unusable_value_report(number, key))
                    } else {
                        Some(unknown_key_report(number, key))
                    };
                    record_report(&mut reports, &mut beyond_cap, report);
                }
            }
        }
        if beyond_cap > MAX_LINE_REPORTS {
            reports.push(line_reports_capped_report(beyond_cap - MAX_LINE_REPORTS));
        }
        (settings, reports)
    }
}

/// `Some(value)` for a non-empty line, `None` for an empty one: the shape the
/// optional string fields — the saved user token and the current track id —
/// store, so a missing or empty value clears the setting instead of loading an
/// empty string.
#[must_use]
fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

/// Assign `value`'s parsed form to `slot`, or leave `slot` unchanged when the
/// value is malformed, and return whether the line was applied. The scalar
/// fields of [`Settings::from_text_with_reports`] follow this rule, so a bad
/// line falls back to that field's default without failing the load, and the
/// `false` return lets the caller report it; the float fields,
/// `eq_band_*`, and `eq_preset` need their own handling for the NaN, index,
/// and preset lookup.
fn parse_into<T: std::str::FromStr>(slot: &mut T, value: &str) -> bool {
    match value.parse() {
        Ok(parsed) => {
            *slot = parsed;
            true
        }
        Err(_) => false,
    }
}

/// Assign `value`'s parsed whole number to `slot` when it is inside
/// [`MIN_FADE_OUT_SECS`]..=[`MAX_FADE_OUT_SECS`], leaving `slot` unchanged
/// otherwise. The range is part of the format: a saved `0`, `11`, or `abc`
/// falls back to the default like any other unusable scalar value.
fn parse_fade_out_secs(slot: &mut u8, value: &str) -> bool {
    match value.parse::<u8>() {
        Ok(parsed) if (MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&parsed) => {
            *slot = parsed;
            true
        }
        _ => false,
    }
}

/// Assign `value`'s parsed number to `slot` unless it is malformed or `NaN`,
/// leaving `slot` unchanged.
///
/// `f32::from_str` accepts `NaN` and the infinities. An infinity is a value
/// outside every documented range, so [`Settings::apply_to`]'s state setters
/// clamp it like any other out-of-range number. `NaN` is not a number at all,
/// and passing it on would make each field's fallback depend on its state
/// setter's neutral value — volume's is silence, not its default — so it is
/// treated as malformed and the line is skipped like any other bad value.
fn parse_number_into(slot: &mut f32, value: &str) -> bool {
    if let Ok(parsed) = value.parse::<f32>()
        && !parsed.is_nan()
    {
        *slot = parsed;
        true
    } else {
        false
    }
}

/// The largest saved window dimension the player accepts, in logical pixels:
/// 65,535, the widest or tallest window a 16-bit X11 protocol request can
/// carry. A larger value is a damaged or hand-edited file — no display needs
/// it, and some window systems cannot create the window — so it is malformed
/// like a zero or negative size.
const MAX_WINDOW_DIMENSION: f32 = 65_535.0;

/// Assign a `width,height` pair to `slot` when both halves parse as positive
/// finite numbers no larger than [`MAX_WINDOW_DIMENSION`], leaving `slot`
/// unchanged otherwise. Unlike a position, a size cannot be zero, negative, or
/// beyond what a window system can open.
fn parse_window_size(slot: &mut Option<(f32, f32)>, value: &str) -> bool {
    let Some((width, height)) = value.split_once(',') else {
        return false;
    };
    if let (Ok(width), Ok(height)) = (width.trim().parse::<f32>(), height.trim().parse::<f32>())
        && width.is_finite()
        && height.is_finite()
        && width > 0.0
        && height > 0.0
        && width <= MAX_WINDOW_DIMENSION
        && height <= MAX_WINDOW_DIMENSION
    {
        *slot = Some((width, height));
        true
    } else {
        false
    }
}

/// Assign an `x,y` pair to `slot` when both halves parse as finite numbers,
/// leaving `slot` unchanged otherwise. Negative coordinates are valid: a
/// monitor left of or above the primary has them.
fn parse_window_position(slot: &mut Option<(f32, f32)>, value: &str) -> bool {
    let Some((x, y)) = value.split_once(',') else {
        return false;
    };
    if let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>())
        && x.is_finite()
        && y.is_finite()
    {
        *slot = Some((x, y));
        true
    } else {
        false
    }
}
