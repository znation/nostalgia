//! The line-based `key=value` text form of [`Settings`]: parsing a settings
//! file back into a snapshot, key by key, with a bad line skipped so the
//! setting keeps its default or the value an earlier line set. The other
//! direction — rendering a snapshot for the file — lives
//! in `encode`, the rules for the keys whose line carries more than one piece
//! (custom presets, saved lists, recently played, resume positions, presets,
//! band indexes) in `keys`, and the stderr report wording in `reports`.

use super::library_view::LibraryView;
use super::visualizer_mode::VisualizerMode;
use super::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, Settings};

mod encode;
mod keys;
mod reports;

#[cfg(test)]
pub(super) use encode::{
    note_segment_render_count, render_count, saved_playlist_segment_render_count,
};
use reports::Reports;

/// The most ids one `recently_played=` line can contribute to a snapshot.
///
/// The list has no name and no count field, so a corrupted settings file — a
/// bloated line from a half-edited record, a hand-edited file, a tail of
/// repeated ids — would otherwise seed as many ids as the file's 1 MiB read cap
/// allows. The player clones that whole list into the snapshot on every iced
/// message while it holds the seed, and resolves every id one at a time at
/// boot, so the parse drops the rest and stops splitting the line past
/// [`RECENTLY_PLAYED_LIMIT`]; both the clone and the boot walk stay bounded.
///
/// The cap sits well above the 100-row cap the transport's history limit
/// applies while the list is restored, and the save path composes the player's
/// own plays ahead of the seed, so the trim never drops an id the player's
/// playing wrote — pinned by
/// `a_full_recently_played_list_the_player_wrote_survives_the_parse`.
pub(super) const RECENTLY_PLAYED_LIMIT: usize = 512;

/// The most ids one `user_playlist=` line can contribute to a snapshot.
///
/// A saved list has a name but no count field, so a corrupted or hand-edited
/// file can carry as many ids on its line as the 1 MiB settings read cap
/// allows — the same unbounded shape the `recently_played=` cap closes. The
/// player itself can only save the showing songs list, and a browse fetch
/// reads at most `MAX_PAGES` × Apple's 100-item page cap (1,000) rows, so no
/// list the player wrote approaches this bound; it only trims a damaged line's
/// dead tail, keeping its leading ids in saved order.
///
/// Pinned by `a_bloated_user_playlist_line_keeps_only_the_leading_ids` and
/// `a_player_sized_user_playlist_survives_the_parse`.
pub(super) const SAVED_PLAYLIST_ID_LIMIT: usize = 4096;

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
    /// most [`reports::MAX_LINE_REPORTS`] individual reports are returned; a file
    /// with more unusable lines ends with one summary line naming how many
    /// further lines were not reported. Visible crate-wide so the file store
    /// can print the reports at load, and the round-trip tests can drive the
    /// file format too.
    pub(crate) fn from_text_with_reports(text: &str) -> (Self, Vec<String>) {
        let (settings, reports) = Self::parse_text(text);
        (settings, reports.finish())
    }

    /// Parse `text` for a save's merge with the file on disk: `Some` when
    /// every recognized line could be applied, `None` when one could not.
    ///
    /// An unknown key does not spoil the snapshot — it names no field this
    /// player has, so every recognized field still parsed — while a line
    /// without an `=`, a recognized key with an unusable value, or a refused
    /// key binding does, because the field it names could read as a default
    /// and overwrite a value this process kept. See [`Settings::merged_with`].
    pub(crate) fn from_text_for_merge(text: &str) -> Option<Self> {
        let (settings, reports) = Self::parse_text(text);
        (!reports.damaged()).then_some(settings)
    }

    /// The one parse behind [`Self::from_text_with_reports`] and
    /// [`Self::from_text_for_merge`], returning the report collector so each
    /// caller decides between the printed reports and the damage flag.
    fn parse_text(text: &str) -> (Self, Reports) {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut settings = Self::default();
        let mut reports = Reports::default();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let Some((key, value)) = line.split_once('=') else {
                if !line.trim().is_empty() {
                    reports.not_a_key_value(number, line);
                }
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "volume" => reports.applied(
                    parse_number_into(&mut settings.volume, value),
                    number,
                    key,
                    value,
                ),
                "balance" => reports.applied(
                    parse_number_into(&mut settings.balance, value),
                    number,
                    key,
                    value,
                ),
                "repeat" => {
                    reports.applied(parse_into(&mut settings.repeat, value), number, key, value)
                }
                "shuffle" => {
                    reports.applied(parse_into(&mut settings.shuffle, value), number, key, value)
                }
                // A malformed value leaves the default advance-along list.
                "manual_advance" => reports.applied(
                    parse_into(&mut settings.manual_advance, value),
                    number,
                    key,
                    value,
                ),
                "eq_enabled" => reports.applied(
                    parse_into(&mut settings.eq_enabled, value),
                    number,
                    key,
                    value,
                ),
                // A malformed value leaves the default AUTO off.
                "eq_auto" => {
                    reports.applied(parse_into(&mut settings.eq_auto, value), number, key, value)
                }
                "eq_preamp" => reports.applied(
                    parse_number_into(&mut settings.eq_preamp, value),
                    number,
                    key,
                    value,
                ),
                "eq_custom_preset" => {
                    reports.applied(settings.parse_eq_custom_preset(value), number, key, value)
                }
                "eq_preset" => reports.applied(settings.parse_eq_preset(value), number, key, value),
                "user_playlist" => {
                    reports.applied(settings.parse_user_playlist(value), number, key, value)
                }
                // The Apple Music playlist id a signed-in save created for a
                // saved list. A value naming no saved list already parsed
                // from a `user_playlist=` line is skipped like a malformed
                // line; the writer emits every `user_playlist=` line first,
                // so a file it wrote reads back.
                "user_playlist_remote" => reports.applied(
                    settings.parse_user_playlist_remote(value),
                    number,
                    key,
                    value,
                ),
                // Ids only, no `:`-split name: blank or all-empty id tokens
                // skip, and any surviving ids are stored verbatim, order
                // kept. An empty or all-empty line leaves the default empty
                // list.
                "recently_played" => settings.parse_recently_played(value),
                // One saved stream URL per line: trimmed, an empty or
                // control-character-bearing value skipped and reported, and
                // every surviving URL kept in file order. The panel refuses
                // a duplicate, so the parse keeps a repeated line as written.
                "bookmark" => reports.applied(settings.parse_bookmark(value), number, key, value),
                // Only the two written words are recognized; any other value
                // leaves the default elapsed mode.
                "time_display" => match value {
                    "remaining" => settings.time_display_remaining = true,
                    "elapsed" => settings.time_display_remaining = false,
                    _ => reports.unusable(number, key, value),
                },
                // A malformed word leaves the default spectrum mode.
                "visualizer_mode" => match VisualizerMode::from_key(value) {
                    Some(mode) => settings.visualizer_mode = mode,
                    None => reports.unusable(number, key, value),
                },
                // The old boolean line, written before the three-state mode
                // replaced it: `true` was the spectrum's bars and `false` was
                // hidden. A file holding both lines takes the later one.
                "visualizer_visible" => match VisualizerMode::from_legacy_visible(value) {
                    Some(mode) => settings.visualizer_mode = mode,
                    None => reports.unusable(number, key, value),
                },
                // A malformed value leaves the default autoscrolling title.
                "autoscroll" => reports.applied(
                    parse_into(&mut settings.autoscroll, value),
                    number,
                    key,
                    value,
                ),
                // A malformed value leaves the default shown panel.
                "eq_panel_visible" => reports.applied(
                    parse_into(&mut settings.eq_panel_visible, value),
                    number,
                    key,
                    value,
                ),
                "library_panel_visible" => reports.applied(
                    parse_into(&mut settings.library_panel_visible, value),
                    number,
                    key,
                    value,
                ),
                // A malformed value leaves the default closed playlist window.
                "playlist_window_visible" => reports.applied(
                    parse_into(&mut settings.playlist_window_visible, value),
                    number,
                    key,
                    value,
                ),
                // A malformed value leaves the default unshaded playlist
                // window.
                "playlist_window_shaded" => reports.applied(
                    parse_into(&mut settings.playlist_window_shaded, value),
                    number,
                    key,
                    value,
                ),
                // A malformed value leaves the default hidden visualization
                // window.
                "visualization_window_visible" => reports.applied(
                    parse_into(&mut settings.visualization_window_visible, value),
                    number,
                    key,
                    value,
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
                "always_on_top" => reports.applied(
                    parse_into(&mut settings.always_on_top, value),
                    number,
                    key,
                    value,
                ),
                // A malformed value leaves the default unshaded window.
                "shade" => {
                    reports.applied(parse_into(&mut settings.shade, value), number, key, value)
                }
                // A malformed pair leaves the position unset.
                "window_position" => reports.applied(
                    parse_window_position(&mut settings.window_position, value),
                    number,
                    key,
                    value,
                ),
                // A malformed pair leaves the playlist position unset.
                "playlist_window_position" => reports.applied(
                    parse_window_position(&mut settings.playlist_window_position, value),
                    number,
                    key,
                    value,
                ),
                // A malformed pair, a zero, or a negative half leaves the
                // saved playlist size unset.
                "playlist_window_size" => reports.applied(
                    parse_window_size(&mut settings.playlist_window_size, value),
                    number,
                    key,
                    value,
                ),
                // A malformed pair leaves the visualization position unset.
                "visualization_window_position" => reports.applied(
                    parse_window_position(&mut settings.visualization_window_position, value),
                    number,
                    key,
                    value,
                ),
                // A malformed pair, a zero, or a negative half leaves the
                // saved visualization size unset.
                "visualization_window_size" => reports.applied(
                    parse_window_size(&mut settings.visualization_window_size, value),
                    number,
                    key,
                    value,
                ),
                // A whole number outside 1..=10 leaves the default fade
                // length, like any other malformed value.
                "fade_out_secs" => reports.applied(
                    parse_fade_out_secs(&mut settings.fade_out_secs, value),
                    number,
                    key,
                    value,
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
                // for the presentation layer to render or ignore. A control
                // character is refused like a saved list or preset name: the
                // Preferences box and the remote commands refuse one too, so
                // a hand-edited line must not seed a format neither route can
                // create.
                "title_format" => {
                    if carries_control(value) {
                        reports.unusable(number, key, value);
                    } else {
                        settings.title_format = non_empty(value);
                    }
                }
                // An empty value leaves the base skin; any other text is the
                // pack path verbatim (`split_once` stops at the first `=`),
                // so a path carrying punctuation survives the round trip for
                // the launch loader to open.
                "skin" => {
                    settings.skin = non_empty(value);
                }
                // An empty value leaves no remembered URL; any other text is
                // the URL verbatim (`split_once` stops at the first `=`), so
                // its query punctuation survives the round trip for the panel
                // to seed.
                "last_play_url" => {
                    settings.last_play_url = non_empty(value);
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
                    None => reports.unusable(number, key, value),
                },
                // A `key-<action>` row: the user's replacement keysym for one
                // configurable keyboard action (an empty value unbinds it). An
                // unknown action, malformed keysym, or a keysym another
                // override already claims is unusable, and its report names
                // which rule it broke; that action keeps its classic binding.
                _ if key.starts_with("key-") => {
                    reports.key_binding(settings.parse_key_binding(key, value), number, key, value)
                }
                // A `note-<id>` row: the user's one-line note for that song.
                // An empty note or an id-less key is unusable and is
                // reported; the id is seam text kept verbatim (empty is
                // kept too, like `resume-`'s, and can never match a real
                // track id). A repeated id is the later row, like the
                // resume rows.
                _ if key.starts_with("note-") => {
                    reports.applied(settings.parse_note(key, value), number, key, value)
                }
                // A `resume-<id>` row: the seconds the song had reached. A
                // non-number (or empty) value is unusable and is reported;
                // the id is seam text kept verbatim (empty is kept too, like
                // `current_track`'s, and can never match a real track id).
                // A repeated id is the later row, like the preset rows.
                _ if key.starts_with("resume-") => reports.applied(
                    settings.parse_resume_position(key, value),
                    number,
                    key,
                    value,
                ),
                // A `eq_band_<index>` line whose index is a number past the
                // last band is a value problem; any other unknown key is the
                // key's own problem, and both report instead of resetting
                // silently.
                _ => {
                    if settings.parse_eq_band(key, value) {
                        continue;
                    }
                    if key
                        .strip_prefix("eq_band_")
                        .is_some_and(|index| index.parse::<usize>().is_ok())
                    {
                        reports.unusable(number, key, value);
                    } else {
                        reports.unknown_key(number, key);
                    }
                }
            }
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

/// Whether `text` carries a control character. A saved list or preset name, a
/// saved list's remote playlist id, and the track-name format come from fields
/// whose other producers refuse control characters, so a hand-edited line
/// carrying one is skipped like any other malformed value instead of smuggling
/// a value neither route would create.
pub(super) fn carries_control(text: &str) -> bool {
    text.chars().any(char::is_control)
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
