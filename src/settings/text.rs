//! The line-based `key=value` text form of [`Settings`]: rendering a snapshot
//! for the settings file and parsing one back, key by key, with a bad line
//! falling back to its default.

use super::Settings;
use super::library_view::LibraryView;
use crate::equalizer::{self, CustomPreset};
use crate::settings::SavedPlaylist;

/// The free-text form of a name or a seam id as the writer emits it: every
/// line break flattened to a space.
///
/// The file is line-based, so a value carrying a line break would split its
/// `key=value` row in two and let the value's tail be read as settings lines
/// of its own (`song-7\neq_auto=on` would even flip a visible setting), so
/// the writer flattens every line break and the value keeps one whole row.
/// The naming panels (`save_preset.rs`, `save_list.rs`) refuse a line-broken
/// name outright; this guard covers the producers that have no panel — the
/// play and save seams' ids — and stays as defense in depth over those
/// panels. The writer applies it to every free-text row it emits: the
/// `eq_custom_preset=` and `user_playlist=` names, the `user_playlist=` and
/// `recently_played=` id lists (through [`push_joined_ids`]), and
/// `current_track=`.
fn one_line(value: &str) -> String {
    value.replace(['\r', '\n'], " ")
}

/// Pushes `ids` onto `text` joined with commas, each flattened through
/// [`one_line`]: ids are seam text copied verbatim from the showing list or
/// the play reply, and the seams have no naming panel to refuse a line-broken
/// id at, so the writer flattens each one itself.
fn push_joined_ids(text: &mut String, ids: &[String]) {
    for (position, id) in ids.iter().enumerate() {
        if position > 0 {
            text.push(',');
        }
        text.push_str(&one_line(id));
    }
}

/// Parse a comma-separated id list, trimming each id and dropping empty
/// tokens. Used by the saved-playlist rows; the Recently Played row goes
/// through [`parse_ids_capped`] instead, because its line is unbounded.
fn parse_ids(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect()
}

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

/// Comma-split `value` into at most `limit` trimmed, non-empty ids, keeping the
/// leading ones. Splitting stops at the cap, so an overlong value costs no work
/// past it.
fn parse_ids_capped(value: &str, limit: usize) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .take(limit)
        .map(str::to_string)
        .collect()
}

impl Settings {
    /// Render the snapshot as the line-based `key=value` text the settings
    /// file holds. Floats use their shortest round-tripping `Display` form,
    /// and a custom curve stores an empty `eq_preset` value. Visible crate-
    /// wide so the UI-level round-trip tests can drive the file format too.
    pub(crate) fn to_text(&self) -> String {
        let mut text = String::new();
        text.push_str(&format!("volume={}\n", self.volume));
        text.push_str(&format!("balance={}\n", self.balance));
        text.push_str(&format!("repeat={}\n", self.repeat));
        text.push_str(&format!("shuffle={}\n", self.shuffle));
        text.push_str(&format!("manual_advance={}\n", self.manual_advance));
        text.push_str(&format!("eq_enabled={}\n", self.eq_enabled));
        text.push_str(&format!("eq_auto={}\n", self.eq_auto));
        text.push_str(&format!("eq_preamp={}\n", self.eq_preamp));
        for (band, gain) in self.eq_bands.iter().enumerate() {
            text.push_str(&format!("eq_band_{band}={gain}\n"));
        }
        // One line per saved custom curve, written before `eq_preset=` like
        // the equalizer values it repeats. The gains use the same float
        // format the `eq_preamp`/`eq_band_*` lines use.
        for preset in &self.eq_custom_presets {
            text.push_str("eq_custom_preset=");
            // A preset name is free text; `one_line` keeps it on one whole
            // row. The naming panel refuses a line-broken name outright;
            // this guard covers any other producer of a saved curve.
            text.push_str(&one_line(&preset.name));
            text.push(':');
            text.push_str(&format!("{}", preset.preamp));
            for gain in preset.bands {
                text.push(',');
                text.push_str(&format!("{gain}"));
            }
            text.push('\n');
        }
        text.push_str(&format!(
            "eq_preset={}\n",
            self.eq_preset.map_or("", |preset| preset.name)
        ));
        // One line per saved song list, after `eq_preset=` like the
        // equalizer values before it. A name is file text and a song id is
        // a catalog id or a `song-N`-shaped sample id, so the comma-split
        // after the first `:` is safe; `parse_user_playlist` skips its
        // malformed forms.
        for saved in &self.saved_playlists {
            text.push_str("user_playlist=");
            // A list's name is free text; `one_line` keeps it on one whole
            // row. The naming panel refuses a line-broken name outright;
            // this guard covers any other producer of a saved list.
            text.push_str(&one_line(&saved.name));
            text.push(':');
            // A list's ids are seam text, copied verbatim from the showing
            // list by the save flow: `push_joined_ids` flattens each one,
            // like the `recently_played=`/`current_track=` id rows below.
            push_joined_ids(&mut text, &saved.song_ids);
            text.push('\n');
        }
        // One line per saved resume position, beside the id rows above: the
        // key is `resume-` plus the song id, so a later play of that song
        // starts where the last one stopped. The map holds at most the
        // current track's entry, so the file carries one such line at a
        // time; a `BTreeMap` keeps the lines in id order so a rewritten file
        // is stable. A conditional line, like `window_position=`: an empty
        // map writes none, so its absence is the no-resume-position
        // documentation.
        for (id, seconds) in &self.resume_positions {
            text.push_str("resume-");
            text.push_str(&one_line(id));
            text.push_str(&format!("={seconds}\n"));
        }
        // One line for the signed-out Recently Played list, beside the saved
        // lists it shares the id-list shape with: ids only (an id is a
        // catalog id or a `song-N`-shaped sample id), no name, so no `:`
        // split, newest first — the order the view shows and the newest-first
        // reply restores. A conditional line, like `window_position=` and
        // unlike `current_track=`: an empty list writes no line, so its
        // absence is the empty-list documentation.
        if !self.recently_played.is_empty() {
            text.push_str("recently_played=");
            // A played id is seam text: `push_joined_ids` flattens each one,
            // like the `user_playlist=`/`current_track=` id rows around it
            // (the play seams have no naming panel to refuse at).
            push_joined_ids(&mut text, &self.recently_played);
            text.push('\n');
        }
        text.push_str(&format!(
            "time_display={}\n",
            if self.time_display_remaining {
                "remaining"
            } else {
                "elapsed"
            }
        ));
        text.push_str(&format!("visualizer_visible={}\n", self.visualizer_visible));
        text.push_str(&format!("autoscroll={}\n", self.autoscroll));
        text.push_str(&format!("eq_panel_visible={}\n", self.eq_panel_visible));
        text.push_str(&format!(
            "library_panel_visible={}\n",
            self.library_panel_visible
        ));
        text.push_str(&format!("always_on_top={}\n", self.always_on_top));
        text.push_str(&format!("shade={}\n", self.shade));
        if let Some((x, y)) = self.window_position {
            text.push_str(&format!("window_position={x},{y}\n"));
        }
        // The same line-based guard over the last-played id, from the same
        // seams: `one_line` keeps the `current_track=` row whole like the
        // `recently_played=` row above.
        text.push_str("current_track=");
        text.push_str(&one_line(self.current_track.as_deref().unwrap_or("")));
        text.push('\n');
        text.push_str(&format!("library_view={}\n", self.library_view.key()));
        // A conditional line, like `window_position` and
        // `music_kit_user_token=` below: an unset format writes none, so its
        // absence is the built-in naming's documentation. A format is free
        // text; `one_line` keeps it on one whole row, like the id rows
        // around it.
        if let Some(format) = self.title_format.as_deref() {
            text.push_str("title_format=");
            text.push_str(&one_line(format));
            text.push('\n');
        }
        // A conditional line, like `window_position` and unlike
        // `current_track`'s always-line: an absent token's absence is itself
        // the clear-the-line documentation, and a token that was never stored
        // must not put an empty line into the file.
        if let Some(token) = self.music_kit_user_token.as_ref() {
            text.push_str(&format!("music_kit_user_token={token}\n"));
        }
        text
    }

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
    /// out-of-range band indexes, and unrecognized preset names are ignored,
    /// so one bad line falls back to its default without failing the load;
    /// instead of resetting silently, each such line — and each non-blank
    /// line without an `=` — is reported, naming the line number and why, so
    /// a hand-edited or damaged file says what was ignored. A
    /// whitespace-only line is not a defect (a hand-edited file may carry
    /// blank lines; the player writes none) and prints nothing, and an
    /// all-empty `recently_played` value is a valid empty list, so it stays
    /// silent too. A leading UTF-8 BOM is an encoding marker, not part of
    /// the first key, so it is dropped before the lines are read. A `NaN` is
    /// malformed rather than a number: `f32::from_str` accepts it, but it is
    /// not a value the player can hold, so the field keeps its default. At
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
                // A malformed value leaves the default shown visualizer.
                "visualizer_visible" => record_report(
                    &mut reports,
                    &mut beyond_cap,
                    unusable_value(
                        parse_into(&mut settings.visualizer_visible, value),
                        number,
                        key,
                    ),
                ),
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
                // An empty value leaves no format; any other text is the
                // format verbatim (`split_once` stops at the first `=`), so
                // a literal `%%` or an unknown token survives the round trip
                // for the presentation layer to render or ignore.
                "title_format" => {
                    settings.title_format = non_empty(value);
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

    /// Apply an `eq_custom_preset` line as `<name>:<preamp>,<band>,…,<band>`.
    /// A line without a `:`, a blank name, a field count other than
    /// `BAND_COUNT + 1`, or a malformed-or-NaN gain is skipped like the other
    /// malformed-value lines, and the return says which: `true` only when a
    /// preset was pushed, so the caller can report the skipped forms. The
    /// text before the first `:` becomes the name and `from_curve` clamps
    /// the gains it keeps. Repeated lines each push one preset in file
    /// order, as `.bak`-free repeated keys behave today: every valid line
    /// loads, and a name equal to an already-loaded one is a later row, not
    /// a replacement (the player's own replace-on-save rule is the naming
    /// panel's, not the file's).
    fn parse_eq_custom_preset(&mut self, value: &str) -> bool {
        let Some((name, curve)) = value.split_once(':') else {
            return false;
        };
        if name.is_empty() {
            return false;
        }
        let fields: Vec<&str> = curve.split(',').collect();
        if fields.len() != equalizer::BAND_COUNT + 1 {
            return false;
        }
        let mut numbers = Vec::with_capacity(fields.len());
        for field in &fields {
            let Ok(number) = field.parse::<f32>() else {
                return false;
            };
            if number.is_nan() {
                return false;
            }
            numbers.push(number);
        }
        // The count check above makes the slice pattern and `try_from`
        // below succeed; the `else` arm is only the borrow checker's proof
        // of that.
        if let [gain, rest @ ..] = numbers.as_slice()
            && let Ok(bands) = <[f32; equalizer::BAND_COUNT]>::try_from(rest)
        {
            self.eq_custom_presets
                .push(CustomPreset::from_curve(name.to_string(), *gain, bands));
            true
        } else {
            false
        }
    }

    /// Apply a `resume-<id>` line: the id between the prefix and the `=` is
    /// the song id (kept verbatim, like `current_track`'s value) and `value`
    /// is the seconds it had reached. An empty id or a non-number value
    /// leaves the map alone and returns `false` so the caller reports the
    /// line; any parsed seconds are stored, including `0`, which a fresh
    /// play seeks past harmlessly.
    fn parse_resume_position(&mut self, key: &str, value: &str) -> bool {
        let Some(id) = key.strip_prefix("resume-").filter(|id| !id.is_empty()) else {
            return false;
        };
        match value.parse::<u64>() {
            Ok(seconds) => {
                self.resume_positions.insert(id.to_string(), seconds);
                true
            }
            Err(_) => false,
        }
    }

    /// Apply a `user_playlist` line as `<name>:<id>,<id>,…,<id>`. A line
    /// without a `:`, a blank name, or one whose trimmed, comma-split id
    /// tokens are all empty is skipped like the other malformed-value lines,
    /// and the return says which: `true` only when a list was pushed, so the
    /// caller can report the skipped forms. The text before the first `:`
    /// becomes the name. Repeated lines each push one saved list in file
    /// order, and ids arrived with by the player (an id the library no
    /// longer answers is dropped at open time) are kept verbatim here.
    fn parse_user_playlist(&mut self, value: &str) -> bool {
        let Some((name, ids)) = value.split_once(':') else {
            return false;
        };
        if name.is_empty() {
            return false;
        }
        let song_ids = parse_ids(ids);
        if song_ids.is_empty() {
            return false;
        }
        self.saved_playlists.push(SavedPlaylist {
            name: name.to_string(),
            song_ids,
        });
        true
    }

    /// Apply a `recently_played` line as `<id>,<id>,…,<id>` — the signed-out
    /// Recently Played list, newest first. There is no name, so no `:`
    /// parsing: the value is comma-split like a saved list's ids, trimmed
    /// tokens' empty ones dropped, and the field keeps only what yet
    /// survived when at least one id survives. A line whose tokens are all
    /// empty is skipped like the other malformed-value lines, leaving the
    /// field (and the other lines) alone. Ids the player wrote (an id the
    /// library no longer answers is dropped at restore time) are kept
    /// verbatim here, except that only the newest [`RECENTLY_PLAYED_LIMIT`]
    /// survive: the file's ids are newest first, so a bloated line keeps its
    /// leading run and drops the dead tail no view could ever list.
    fn parse_recently_played(&mut self, value: &str) {
        let ids = parse_ids_capped(value, RECENTLY_PLAYED_LIMIT);
        if !ids.is_empty() {
            self.recently_played = ids;
        }
    }

    /// Apply an `eq_preset` line: empty clears the preset, a known name
    /// selects it, and an unrecognized name leaves the current preset. The
    /// return says which: `true` when the line was applied (cleared or
    /// selected), `false` for an unrecognized name, so the caller can report
    /// it.
    fn parse_eq_preset(&mut self, value: &str) -> bool {
        if value.is_empty() {
            self.eq_preset = None;
            return true;
        }
        if let Some(preset) = equalizer::PRESETS
            .iter()
            .find(|preset| preset.name == value)
        {
            self.eq_preset = Some(*preset);
            return true;
        }
        false
    }

    /// Apply an `eq_band_<index>` line; the return says whether it was
    /// applied: `false` for any other key, an index past the last band, or a
    /// malformed number, so the caller can report those and treat a
    /// non-`eq_band_` key as an unknown key instead.
    fn parse_eq_band(&mut self, key: &str, value: &str) -> bool {
        let Some(index) = key
            .strip_prefix("eq_band_")
            .and_then(|index| index.parse::<usize>().ok())
        else {
            return false;
        };
        if let Some(slot) = self.eq_bands.get_mut(index) {
            parse_number_into(slot, value)
        } else {
            false
        }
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

/// Assign `value`'s parsed number to `slot` unless it is malformed or `NaN`,
/// leaving `slot` unchanged.
///
/// `f32::from_str` accepts `NaN` and the infinities. An infinity is a value
/// outside every documented range, so [`Settings::apply_to`]'s state setters
/// clamp it like any other out-of-range number. `NaN` is not a number at all,
/// and passing it on would make each field's fallback depend on its state
/// setter's neutral value — volume's is silence, not its default — so it is
/// treated as malformed and the field keeps its default.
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

/// The most unusable lines one [`Settings::from_text_with_reports`] call
/// reports individually. A file gone truly bad — a truncated save, a
/// hand-mangled one — could otherwise flood stderr with thousands of lines
/// at startup, so the rest are summed into one closing line.
const MAX_LINE_REPORTS: usize = 20;

/// The longest echoed line a report carries, before a truncation marker.
/// The line number already locates the line, so the echo only has to be
/// recognizable; a bloated id-list line must not fill a report with its tail.
const REPORT_ECHO_LIMIT: usize = 80;

/// `Some(report)` when the line was not applied, `None` when it was: the
/// shape [`record_report`] collects, so an applied line costs no report.
fn unusable_value(applied: bool, number: usize, key: &str) -> Option<String> {
    (!applied).then(|| unusable_value_report(number, key))
}

/// Collect one report unless the per-file cap is reached, counting every
/// unusable line either way so the closing summary names the rest.
fn record_report(reports: &mut Vec<String>, beyond_cap: &mut usize, report: Option<String>) {
    if let Some(report) = report {
        *beyond_cap += 1;
        if reports.len() < MAX_LINE_REPORTS {
            reports.push(report);
        }
    }
}

/// The report for a non-blank line with no `=`: names the line number and an
/// echo truncated to [`REPORT_ECHO_LIMIT`], and says the other lines still
/// load, so a hand-edited stray line is located instead of silently ignored.
fn not_a_key_value_line_report(number: usize, line: &str) -> String {
    format!(
        "ignoring settings line {number} ({}): it is not a key=value line, so \
         nothing is loaded from it; the other settings lines still load",
        echo_line(line),
    )
}

/// The report for a key the player does not recognize (a misspelled one,
/// say): names the line number and the key, and says nothing was loaded from
/// it, so a typo'd key is explained instead of silently ignored.
fn unknown_key_report(number: usize, key: &str) -> String {
    format!(
        "ignoring settings line {number}: unknown key '{key}', so no setting \
         is loaded from it; the other settings lines still load"
    )
}

/// The report for a recognized key whose value cannot be used (a malformed
/// number, boolean, word, position, band index, preset name, or line shape):
/// names the line number and the key, and says the setting keeps its
/// default, so a value that resets a control is explained instead of silent.
fn unusable_value_report(number: usize, key: &str) -> String {
    format!(
        "ignoring settings line {number}: the '{key}' value cannot be used, \
         so that setting keeps its default; the other settings lines still load"
    )
}

/// The closing report for a file with more unusable lines than
/// [`MAX_LINE_REPORTS`]: names how many further lines were not reported, so
/// the count is not silently lost to the cap.
fn line_reports_capped_report(hidden: usize) -> String {
    format!(
        "…and {hidden} further unusable settings lines are not reported; \
         the other settings lines still load"
    )
}

/// The line as a report echoes it: whole when it fits
/// [`REPORT_ECHO_LIMIT`], else the leading characters and a truncation
/// marker, so a bloated id-list line does not fill the report.
fn echo_line(line: &str) -> String {
    if line.chars().count() <= REPORT_ECHO_LIMIT {
        line.to_owned()
    } else {
        let mut echo: String = line.chars().take(REPORT_ECHO_LIMIT).collect();
        echo.push('…');
        echo
    }
}
