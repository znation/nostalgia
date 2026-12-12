//! The parse rule each recognized `key=value` line follows: one method per
//! key or key family, dispatched by [`Settings::from_text_with_reports`].

use std::sync::Arc;

use super::RECENTLY_PLAYED_LIMIT;
use super::SAVED_PLAYLIST_ID_LIMIT;
use super::Settings;
use super::parse_number_into;
use crate::equalizer::{self, CustomPreset};
use crate::settings::SavedPlaylist;
use crate::settings::keymap::KeyBindingProblem;

/// Comma-split `value` into at most `limit` trimmed, non-empty ids, keeping the
/// leading ones. Splitting stops at the cap, so an overlong value costs no work
/// past it. Both id rows are capped because each `key=value` line is unbounded
/// up to the settings file's read cap: `recently_played=` keeps its newest
/// [`RECENTLY_PLAYED_LIMIT`] ids and `user_playlist=` its leading
/// [`SAVED_PLAYLIST_ID_LIMIT`].
fn parse_ids_capped(value: &str, limit: usize) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .take(limit)
        .map(str::to_string)
        .collect()
}

/// Whether `text` carries a control character. A saved list or preset name
/// and a saved list's remote playlist id come from the naming panels or the
/// remote commands, which both refuse control characters, so a hand-edited
/// line carrying one is skipped like any other malformed value instead of
/// smuggling a name or id neither route would create.
fn carries_control(text: &str) -> bool {
    text.chars().any(char::is_control)
}

/// Parses a custom curve's comma-separated gains into its preamp and bands.
/// `None` means a malformed or NaN gain, or a field count other than
/// [`equalizer::BAND_COUNT`] + 1.
///
/// The scan stops as soon as one field past the expected curve proves the
/// count wrong, so a damaged line's long tail is neither split nor collected.
fn parse_eq_custom_curve<'a>(
    fields: impl Iterator<Item = &'a str>,
) -> Option<[f32; equalizer::BAND_COUNT + 1]> {
    let mut fields = fields;
    let mut numbers = [0.0; equalizer::BAND_COUNT + 1];
    for slot in &mut numbers {
        *slot = fields.next()?.parse::<f32>().ok()?;
        if slot.is_nan() {
            return None;
        }
    }
    if fields.next().is_some() {
        return None;
    }
    Some(numbers)
}

impl Settings {
    /// Apply an `eq_custom_preset` line as `<name>:<preamp>,<band>,…,<band>`.
    /// A line without a `:`, a blank name, a name carrying a control
    /// character, a field count other than `BAND_COUNT + 1`, or a
    /// malformed-or-NaN gain is skipped like the other malformed-value lines,
    /// and the return says which: `true` only when a preset was pushed, so the
    /// caller can report the skipped forms. The text before the first `:` is
    /// trimmed before it becomes the name, so a hand-edited padded line stores
    /// the same name the Save preset panel's trimmed name would, and a
    /// whitespace-only one is blank and skipped.
    /// `from_curve` clamps the gains it keeps; the field scan stops one field
    /// past the expected curve, so a damaged line's long tail is neither split
    /// nor collected.
    /// Repeated lines each push one preset in file
    /// order, as `.bak`-free repeated keys behave today: every valid line
    /// loads, and a name equal to an already-loaded one is a later row, not
    /// a replacement (the player's own replace-on-save rule is the naming
    /// panel's, not the file's).
    pub(super) fn parse_eq_custom_preset(&mut self, value: &str) -> bool {
        let Some((name, curve)) = value.split_once(':') else {
            return false;
        };
        let name = name.trim();
        if name.is_empty() || carries_control(name) {
            return false;
        }
        let Some(numbers) = parse_eq_custom_curve(curve.split(',')) else {
            return false;
        };
        // The helper's count check makes the slice pattern and `try_from`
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

    /// Apply a `note-<id>` line: the id between the prefix and the `=` is
    /// the song id (kept verbatim, like `resume-`'s) and `value` is the
    /// note's text. An empty id or an empty value leaves the map alone and
    /// returns `false` so the caller reports the line — an empty value is
    /// unusable here because the file cannot distinguish it from a deleted
    /// note, and deleting goes through the `Edit note` box instead.
    pub(super) fn parse_note(&mut self, key: &str, value: &str) -> bool {
        let Some(id) = key.strip_prefix("note-").filter(|id| !id.is_empty()) else {
            return false;
        };
        if value.is_empty() {
            return false;
        }
        super::encode::invalidate_notes_segment();
        Arc::make_mut(&mut self.notes).insert(id.to_string(), value.to_string());
        true
    }

    /// Apply a `resume-<id>` line: the id between the prefix and the `=` is
    /// the song id (kept verbatim, like `current_track`'s value) and `value`
    /// is the seconds it had reached. An empty id or a non-number value
    /// leaves the map alone and returns `false` so the caller reports the
    /// line; any parsed seconds are stored, including `0`, which a fresh
    /// play seeks past harmlessly.
    pub(super) fn parse_resume_position(&mut self, key: &str, value: &str) -> bool {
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
    /// without a `:`, a blank or control-character-bearing name, or one whose
    /// trimmed, comma-split id tokens are all empty is skipped like the other
    /// malformed-value lines, and the return says which: `true` only when a
    /// list was pushed, so the caller can report the skipped forms. The text
    /// before the first `:` is trimmed before it becomes the name, so a
    /// hand-edited padded line stores the same name the Save list panel's
    /// trimmed name would, and a whitespace-only one is blank and skipped. Repeated lines each push one
    /// saved list in file order, and ids arrived with by the player (an id the
    /// library no longer answers is dropped at open time) are kept verbatim
    /// here, except
    /// that only the leading [`SAVED_PLAYLIST_ID_LIMIT`] survive: the line is
    /// unbounded up to the file's read cap, so a bloated one keeps the saved
    /// order's leading run and drops the dead tail no browse fetch could have
    /// produced.
    pub(super) fn parse_user_playlist(&mut self, value: &str) -> bool {
        let Some((name, ids)) = value.split_once(':') else {
            return false;
        };
        let name = name.trim();
        if name.is_empty() || carries_control(name) {
            return false;
        }
        let song_ids = parse_ids_capped(ids, SAVED_PLAYLIST_ID_LIMIT);
        if song_ids.is_empty() {
            return false;
        }
        super::encode::invalidate_saved_playlists_segment();
        Arc::make_mut(&mut self.saved_playlists).push(SavedPlaylist {
            name: name.to_string(),
            song_ids,
        });
        true
    }

    /// Apply a `user_playlist_remote` line as `<name>:<playlist-id>`: the
    /// Apple Music playlist a signed-in save created for the saved list named
    /// `name`. A line without a `:`, a blank or control-character-bearing name
    /// or id, or a name no saved list already parsed from a `user_playlist=`
    /// line carries is skipped like the other malformed-value lines, and the
    /// return says which: `true` only when the map gained an entry, so the
    /// caller can report the skipped forms. A later line for the same name
    /// replaces an earlier one. The writer emits every `user_playlist=` line
    /// before the remote lines, so a file it wrote reads back in one pass.
    pub(super) fn parse_user_playlist_remote(&mut self, value: &str) -> bool {
        let Some((name, id)) = value.split_once(':') else {
            return false;
        };
        let name = name.trim();
        let id = id.trim();
        if name.is_empty() || id.is_empty() || carries_control(name) || carries_control(id) {
            return false;
        }
        if !self.saved_playlists.iter().any(|saved| saved.name == name) {
            return false;
        }
        self.saved_playlist_remotes
            .insert(name.to_string(), id.to_string());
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
    pub(super) fn parse_recently_played(&mut self, value: &str) {
        let ids = parse_ids_capped(value, RECENTLY_PLAYED_LIMIT);
        if !ids.is_empty() {
            self.recently_played = ids;
        }
    }

    /// Apply a `bookmark` line as one saved stream URL. The value is trimmed;
    /// an empty value, or one carrying a control character, is skipped like
    /// the other malformed-value lines and the return says so: `true` only
    /// when a URL was pushed, so the caller can report the skipped form. The
    /// Play URL panel and the remote `bookmark` command both refuse a URL with
    /// a control character, so a hand-edited line must not smuggle one past
    /// them into the saved list. Repeated lines each push one URL in file
    /// order, and a repeated URL stays as written — the panel refuses a
    /// duplicate bookmark, so a duplicate line is a hand-edited file's.
    pub(super) fn parse_bookmark(&mut self, value: &str) -> bool {
        let url = value.trim();
        if url.is_empty() || url.chars().any(char::is_control) {
            return false;
        }
        self.bookmarks.push(url.to_string());
        true
    }

    /// Apply a `key-<action>` line: the action between the prefix and the `=`
    /// names one of the mapper's configurable actions, and `value` is its
    /// keysym (`j`, `shift+alt+up`, …) or empty to unbind it. An unknown
    /// action, a malformed keysym, or a keysym another override already
    /// claims leaves the map alone and returns that [`KeyBindingProblem`] so
    /// the caller can report both the line and the broken rule; the action
    /// keeps whatever binding it already had.
    pub(super) fn parse_key_binding(
        &mut self,
        key: &str,
        value: &str,
    ) -> Result<(), KeyBindingProblem> {
        let Some(action) = key.strip_prefix("key-") else {
            return Err(KeyBindingProblem::UnknownAction);
        };
        self.keymap.set(action, value)
    }

    /// Apply an `eq_preset` line: empty clears the preset, a known name
    /// selects it, and an unrecognized name leaves the current preset. The
    /// return says which: `true` when the line was applied (cleared or
    /// selected), `false` for an unrecognized name, so the caller can report
    /// it.
    pub(super) fn parse_eq_preset(&mut self, value: &str) -> bool {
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
    pub(super) fn parse_eq_band(&mut self, key: &str, value: &str) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    // A custom curve's line is unbounded up to the settings file's read cap,
    // so a damaged one can carry far more comma-separated fields than the
    // curve. The scan must stop once one field past the expected curve proves
    // the count wrong, instead of splitting or collecting the whole tail.
    #[test]
    fn eq_custom_curve_parse_stops_at_one_field_past_the_curve() {
        let mut examined = 0;
        let fields = std::iter::repeat_n("0", 20).inspect(|_| examined += 1);

        assert_eq!(parse_eq_custom_curve(fields), None);

        assert_eq!(
            examined,
            equalizer::BAND_COUNT + 2,
            "a wrong-count curve must not be scanned past its first extra field"
        );
    }
}
