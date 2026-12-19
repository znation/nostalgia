//! The two-line error messages printed for a bad command-line argument.

use super::{EqBandProblem, SeekProblem};
use crate::equalizer::{CustomPreset, preset_names};
use crate::ipc::{SortField, ViewName};
use crate::settings::{
    SavedPlaylist, Settings, VisualizerMode,
    keymap::{ACTIONS, KeyChord},
};

/// The two-line error printed for an unrecognized argument.
///
/// The argument is the process's own command line, echoed to the terminal
/// raw, so it is formatted with `Debug` — as the play path's `play_log_line`
/// (`src/apple_music/playback/play.rs`) formats a track id —
/// rather than `Display`: a control character (a newline
/// forging a second output line, an escape sequence rewriting the
/// terminal's state) or a Unicode format character (`\u{202e}`) in an
/// argument would otherwise reach the stream as-is, while `Debug` renders
/// it as its `\u{...}` escape.
///
/// A mistyped long flag also names the accepted flag it probably meant,
/// on the same first line, so the message stays two lines. The suggestion
/// comes from the parser's own flag list ([`super::inventory::suggested_flag`]),
/// never from a second vocabulary that could drift.
pub fn unrecognized_text(arg: &str) -> String {
    match super::inventory::suggested_flag(arg) {
        Some(flag) => error_text(&format!(
            "unrecognized argument {arg:?}; did you mean {flag:?}?"
        )),
        None => error_text(&format!("unrecognized argument {arg:?}")),
    }
}

/// The two-line error printed for an argument that follows a recognized flag.
///
/// Only the extra argument is the problem, so the flag before it is named as
/// the flag it is (`nostalgia --help --versio` points at the typo, not at
/// `--help`) and both values are escaped by [`unrecognized_text`]'s `Debug`
/// rule: they come off the process's own command line and echo to the
/// terminal.
pub fn extra_argument_text(flag: &str, extra: &str) -> String {
    error_text(&format!("unexpected argument {extra:?} after {flag:?}"))
}

/// The two-line error printed for `--volume` without a usable level.
///
/// The typed value, when there is one, is emitted with `Debug` for the same
/// reason [`unrecognized_text`] does: it is the process's own command line and
/// must not be able to forge an extra line or rewrite the terminal.
pub fn volume_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--volume needs a whole number from 0 to 100"),
        Some(value) => error_text(&format!(
            "--volume takes a whole number from 0 to 100, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--balance` without a usable level, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn balance_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--balance needs a whole number from 0 to 100"),
        Some(value) => error_text(&format!(
            "--balance takes a whole number from 0 to 100, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--eq-preamp` without a usable gain, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn eq_preamp_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--eq-preamp needs a whole number of decibels from -12 to 12"),
        Some(value) => error_text(&format!(
            "--eq-preamp takes a whole number of decibels from -12 to 12, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--eq-band` when its band number or gain is
/// missing or unusable. The message names which of the pair is at fault, so an
/// out-of-range band or gain is reported as a value the flag cannot take rather
/// than as "not a whole number", and echoes the typed value `Debug`-escaped
/// like `volume_argument_text`'s.
pub fn eq_band_argument_text(problem: &EqBandProblem) -> String {
    match problem {
        EqBandProblem::Band(None) => error_text(
            "--eq-band needs a band number from 1 to 10, followed by a whole number of decibels from -12 to 12",
        ),
        EqBandProblem::Band(Some(band)) => error_text(&format!(
            "--eq-band needs a band number from 1 to 10, not {band:?}"
        )),
        EqBandProblem::Gain(None) => error_text(
            "--eq-band needs a gain after the band number: a whole number of decibels from -12 to 12",
        ),
        EqBandProblem::Gain(Some(gain)) => error_text(&format!(
            "--eq-band needs a gain of a whole number of decibels from -12 to 12, not {gain:?}"
        )),
    }
}

/// The two-line error printed for `--seek` without a usable position, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s. A whole number
/// too large for the command's position names the largest accepted value
/// rather than calling it "not a whole number".
pub fn seek_argument_text(problem: &SeekProblem) -> String {
    match problem {
        SeekProblem::Missing => error_text("--seek needs a non-negative whole number of seconds"),
        SeekProblem::NotWhole(value) => error_text(&format!(
            "--seek takes a non-negative whole number of seconds, not {value:?}"
        )),
        SeekProblem::TooLarge(value) => error_text(&format!(
            "--seek takes a non-negative whole number of seconds up to {}, not {value:?}",
            u64::MAX
        )),
    }
}

/// The two-line error printed for `--select-row` without a usable row number,
/// with its typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn select_row_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--select-row needs a row number from 1 up"),
        Some(value) => error_text(&format!(
            "--select-row takes a row number from 1 up, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--fade-out` without a usable length, with
/// its typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn fade_out_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--fade-out needs a whole number from 1 to 10 seconds"),
        Some(value) => error_text(&format!(
            "--fade-out takes a whole number from 1 to 10 seconds, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--visualizer` without a usable mode, with
/// its typed value `Debug`-escaped like `volume_argument_text`'s. A near miss
/// of an accepted mode also names the mode it probably meant.
pub fn visualizer_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--visualizer needs one of spectrum, scope, or off"),
        Some(value) => error_text(&format!(
            "--visualizer takes spectrum, scope, or off, not {value:?}{}",
            suggestion_suffix(
                value,
                [
                    VisualizerMode::Spectrum,
                    VisualizerMode::Scope,
                    VisualizerMode::Off
                ]
                .iter()
                .map(|mode| mode.key())
            )
        )),
    }
}

/// The two-line error printed for `--view` without a usable name, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s. A near miss of
/// an accepted name also names the name it probably meant.
pub fn view_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text(
            "--view needs one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers",
        ),
        Some(value) => error_text(&format!(
            "--view takes one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers, not {value:?}{}",
            suggestion_suffix(value, ViewName::ALL.iter().map(|view| view.key()))
        )),
    }
}

/// The two-line error printed for `--sort` or `--sort-desc` without a usable
/// field, naming the flag as typed and its typed value `Debug`-escaped like
/// `volume_argument_text`'s. A near miss of an accepted field also names the
/// field it probably meant.
pub fn sort_argument_text(flag: &str, value: &Option<String>) -> String {
    match value {
        None => error_text(&format!(
            "{flag} needs one of name, artist, album, track, length, or year"
        )),
        Some(value) => error_text(&format!(
            "{flag} takes one of name, artist, album, track, length, or year, not {value:?}{}",
            suggestion_suffix(value, SortField::ALL.iter().map(|field| field.key()))
        )),
    }
}

/// The `; did you mean "word"?` suffix for a refused flag value, or nothing
/// when no accepted word is a near miss. The value is the process's own
/// command line, so the suggested word is `Debug`-escaped like the value.
fn suggestion_suffix<'a>(value: &str, candidates: impl IntoIterator<Item = &'a str>) -> String {
    match super::inventory::closest(value, candidates) {
        Some(word) => format!("; did you mean {word:?}?"),
        None => String::new(),
    }
}

/// The two-line refusal a name-shaped remote flag value draws when no
/// accepted name carries it: the flag's rule names the accepted `thing`, the
/// typed value is `Debug`-escaped for the same reason [`unrecognized_text`]
/// escapes the command line, and a near miss among `candidates` — in the
/// stored order the caller passes — is named by the shared
/// [`suggestion_suffix`].
fn unknown_name_text<'a>(
    flag: &str,
    thing: &str,
    value: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> String {
    error_text(&format!(
        "{flag} takes {thing}, not {value:?}{}",
        suggestion_suffix(value, candidates)
    ))
}

/// The two-line error printed for a free-text remote flag's unusable argument:
/// the missing form names `noun`, and the refused form names the no-blank,
/// no-control rule and `Debug`-escapes the typed value for the same reason
/// [`unrecognized_text`] does.
fn free_text_argument_text(flag: &str, noun: &str, value: &Option<String>) -> String {
    match value {
        None => error_text(&format!("{flag} needs a {noun}")),
        Some(value) => error_text(&format!(
            "{flag} takes one non-blank {noun} with no control characters, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--play-url` without a usable URL, in the
/// shared free-text rule's wording.
pub fn play_url_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--play-url", "URL", value)
}

/// The two-line error printed for `--bookmark` without a usable URL, in the
/// shared free-text rule's wording.
pub fn bookmark_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--bookmark", "URL", value)
}

/// The two-line error printed for `--delete-bookmark` without a usable URL,
/// in the shared free-text rule's wording.
pub fn delete_bookmark_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--delete-bookmark", "URL", value)
}

/// The two-line error printed for `--open-list` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn open_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--open-list", "saved list name", value)
}

/// The two-line error printed for an `--open-list` name the settings file
/// proves unknown, in the refused shape [`view_argument_text`] builds: the
/// flag's rule, the typed value `Debug`-escaped like [`volume_argument_text`]'s,
/// and the nearest saved list's name when one is within
/// [`suggestion_suffix`]'s distance — the same suffix the fixed-vocabulary
/// flags build, over the user's own saved lists in stored order instead of a
/// built-in word list.
pub fn open_list_unknown_name_text(value: &str, saved: &[SavedPlaylist]) -> String {
    unknown_name_text(
        "--open-list",
        "a saved list name",
        value,
        saved.iter().map(|list| list.name.as_str()),
    )
}

/// The [`open_list_unknown_name_text`] refusal for a name the loaded settings
/// prove unknown, or `None` when the name must ride to the player: a saved
/// list's name in any ASCII case — the handler's own matching rule — or no
/// settings loaded at all, where no path resolves, the file is missing, or the
/// load failed and the running player is the only authority on names the file
/// cannot confirm either way. The settings load is the caller's; the `Remote`
/// arm's pre-send guard in `src/cli/remote.rs` prints the refusal and exits 2.
pub fn open_list_refusal(settings: Option<&Settings>, name: &str) -> Option<String> {
    let saved = settings?.saved_playlists();
    let known = saved
        .iter()
        .any(|list| list.name.eq_ignore_ascii_case(name));
    (!known).then(|| open_list_unknown_name_text(name, saved))
}

/// The two-line error printed for `--print-list` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn print_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--print-list", "saved list name", value)
}

/// The two-line refusal `--print-list` prints for a name the settings file
/// proves unknown — or, with no settings loaded, where no candidates exist:
/// the flag is a local diagnostic, so unlike `--open-list` no running player
/// can confirm the name either way. The same shape as
/// [`open_list_unknown_name_text`]: the flag's rule, the typed value
/// `Debug`-escaped, and the nearest saved list's name when one is within
/// [`suggestion_suffix`]'s distance, over the saved lists in stored order.
pub fn print_list_unknown_name_text(value: &str, saved: &[SavedPlaylist]) -> String {
    unknown_name_text(
        "--print-list",
        "a saved list name",
        value,
        saved.iter().map(|list| list.name.as_str()),
    )
}

/// The two-line error printed for `--play-list` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn play_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--play-list", "saved list name", value)
}

/// Whether a `--play-list` value names a saved list under the server's own
/// rule — `eq_ignore_ascii_case`, the match the player's saved-list lookup
/// (`saved_playlist_index` in `src/ui/handlers/save_list/mod.rs`) applies — so
/// the client's pre-send refusal never fires on a name the running player
/// would play. The candidate set is exactly the user-saved lists in stored
/// order; there is no built-in list-name vocabulary.
pub fn play_list_name_is_known(name: &str, saved: &[SavedPlaylist]) -> bool {
    saved
        .iter()
        .any(|list| list.name.eq_ignore_ascii_case(name))
}

/// The two-line error printed for `--play-list` with a name no saved list
/// carries, in [`view_argument_text`]'s shape: a near miss of a saved list's
/// name also names the name it probably meant, over the saved lists in stored
/// order through the same [`suggestion_suffix`] the `--view`, `--sort`,
/// `--visualizer`, and `--eq-preset` refusals build. The typed value is
/// `Debug`-escaped like [`volume_argument_text`]'s, for the same reason
/// [`unrecognized_text`] does.
pub fn play_list_unknown_name_text(value: &str, saved: &[SavedPlaylist]) -> String {
    unknown_name_text(
        "--play-list",
        "a saved list name",
        value,
        saved.iter().map(|list| list.name.as_str()),
    )
}

/// The two-line error printed for `--set-note` without usable note text, in
/// the shared free-text rule's wording.
pub fn set_note_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--set-note", "note", value)
}

/// The two-line error printed for `--set-key` without a usable
/// `action=keysym` value. The shape is [`free_text_argument_text`]'s — the
/// missing form names what the flag needs, the refused form names the
/// no-blank, no-control rule and `Debug`-escapes the typed value — but the
/// wording is the flag's own: the shared helper's "needs a {noun}" article
/// cannot precede this flag's noun, which is the `action=keysym` pair
/// itself, so the renderer states the shape directly, like
/// [`volume_argument_text`] states its range.
pub fn set_key_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--set-key needs one action=keysym value"),
        Some(value) => error_text(&format!(
            "--set-key takes one action=keysym value with no control characters, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--set-key` with a value that is not an
/// `action=keysym` pair: no `=` at all, or a blank action or keysym side
/// around the first `=` after trimming. The typed value is `Debug`-escaped
/// like [`unrecognized_text`] does.
pub fn set_key_pair_text(value: &str) -> String {
    error_text(&format!(
        "--set-key takes one action=keysym value, not {value:?}"
    ))
}

/// The two-line error printed for `--set-key` with an action outside
/// [`ACTIONS`]: the flag's rule names the accepted thing, the typed action
/// side is `Debug`-escaped, and the nearest accepted action's name rides
/// [`suggestion_suffix`]. The candidates are the keymap's own action names in
/// table order, the vocabulary the flag exposes and the settings loader
/// accepts, so a near miss of an action is named from the one table and
/// cannot drift from it.
pub fn set_key_unknown_action_text(action: &str) -> String {
    unknown_name_text(
        "--set-key",
        "an action name",
        action,
        ACTIONS.iter().map(|definition| definition.name),
    )
}

/// The two-line error printed for `--set-key` with a keysym
/// [`KeyChord::parse`] rejects: the flag's rule names the keysym grammar in
/// the panel note's wording — one key with optional `ctrl+`, `shift+`,
/// `alt+`, or `logo+` — and both typed sides are `Debug`-escaped, the action
/// so the refusal names which half of the pair is whole.
pub fn set_key_malformed_keysym_text(action: &str, keysym: &str) -> String {
    error_text(&format!(
        "--set-key takes a keysym for {action:?} (one key with optional ctrl+, shift+, alt+, or logo+), not {keysym:?}"
    ))
}

/// The two-line error printed for `--set-key` with a chord another action's
/// saved override already claims — refused before the socket only when the
/// settings file loads and proves the claim, so the claimer is a saved
/// override's own action name: the panel's claimed note and the settings
/// loader's already-claimed report name it the same way, and the typed pair
/// is `Debug`-escaped side by side like [`unrecognized_text`] does.
pub fn set_key_claimed_text(action: &str, keysym: &str, holder: &str) -> String {
    error_text(&format!(
        "--set-key takes a keysym no saved override claims; {action:?}={keysym:?} is already claimed by the {holder:?} override"
    ))
}

/// [`set_key_pair_text`], [`set_key_unknown_action_text`],
/// [`set_key_malformed_keysym_text`], or [`set_key_claimed_text`] refusal a
/// `--set-key` value draws, or `None` when the value may ride the wire: the
/// pair must carry a non-blank action and keysym side around its first `=`,
/// the action must be one of [`ACTIONS`], the keysym must be one
/// [`KeyChord::parse`] accepts, and — only when the settings file loads — no
/// other action's saved override may already claim that chord, the same claim
/// rule `crate::settings::keymap::Keymap::set` applies. When no settings file
/// loads, the claim has nothing to check against and the command rides the
/// wire exactly as before: the running instance's handler answers with its own
/// stderr refusal. The settings load is the caller's; the `Remote` arm's
/// pre-send guard in `src/cli/remote.rs` prints the refusal and exits 2.
pub fn set_key_refusal(value: &str, settings: Option<&Settings>) -> Option<String> {
    let Some((action, keysym)) = value.split_once('=') else {
        return Some(set_key_pair_text(value));
    };
    let (action, keysym) = (action.trim(), keysym.trim());
    if action.is_empty() || keysym.is_empty() {
        return Some(set_key_pair_text(value));
    }
    if !ACTIONS.iter().any(|definition| definition.name == action) {
        return Some(set_key_unknown_action_text(action));
    }
    let Some(chord) = KeyChord::parse(keysym) else {
        return Some(set_key_malformed_keysym_text(action, keysym));
    };
    let holder = settings?
        .keymap()
        .overrides()
        .find_map(|(other, saved)| (*other != action && *saved == Some(chord)).then_some(*other))?;
    Some(set_key_claimed_text(action, keysym, holder))
}

/// The two-line error printed for `--set-title-format` without a usable
/// format, in the shared free-text rule's wording.
pub fn set_title_format_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--set-title-format", "format", value)
}

/// The two-line error printed for `--set-output-device` without a usable
/// device name, in the shared free-text rule's wording.
pub fn set_output_device_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--set-output-device", "device name", value)
}

/// The two-line error printed for a `--set-output-device` name no enumerated
/// output device carries exactly: the flag's rule names the accepted
/// `thing`, the typed value is `Debug`-escaped for the same reason
/// [`unrecognized_text`] escapes the command line, and a device name within
/// [`suggestion_suffix`]'s distance is named by the shared suffix — the
/// candidates are the host's device names in enumeration order, the same
/// order the Preferences device row lists them in.
pub fn output_device_unknown_name_text(value: &str, devices: &[String]) -> String {
    unknown_name_text(
        "--set-output-device",
        "an output device name",
        value,
        devices.iter().map(String::as_str),
    )
}

/// The two-line error printed for `--set-skin` without a usable pack path, in
/// the shared free-text rule's wording.
pub fn set_skin_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--set-skin", "skin pack path", value)
}

/// The two-line error printed for `--export-list` without a usable list file
/// path, in the shared free-text rule's wording.
pub fn export_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--export-list", "list file path", value)
}

/// The two-line error printed for `--import-list` without a usable list file
/// path, in the shared free-text rule's wording.
pub fn import_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--import-list", "list file path", value)
}

/// The two-line error printed for `--set-skin` when the named pack cannot be
/// read or decoded. The typed path and the loader's reason both come from the
/// disk, so the path is `Debug`-escaped like [`unrecognized_text`] escapes the
/// command line; the reason is already escaped by [`crate::skin::SkinError`].
pub fn set_skin_pack_text(path: &str, reason: &str) -> String {
    error_text(&format!("--set-skin cannot use {path:?}: {reason}"))
}

/// The two-line error printed for `--save-list-as` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn save_list_as_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--save-list-as", "saved list name", value)
}

/// The two-line error printed for `--delete-preset` without a usable preset
/// name, in the shared free-text rule's wording.
pub fn delete_preset_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--delete-preset", "preset name", value)
}

/// The two-line error printed for a `--delete-preset` name no saved custom
/// carries. The client refuses it before the socket is resolved, because the
/// player would match it against nothing and delete nothing while the client
/// exited 0. A near miss of a saved custom's name also names that name, on
/// the same first line, so the message stays two lines; the typed value is
/// `Debug`-escaped like [`unrecognized_text`] does, and the candidates are
/// the saved customs in stored order — a built-in's name is never suggested,
/// since the player would ignore it.
pub fn delete_preset_unknown_name_text(value: &str, customs: &[CustomPreset]) -> String {
    unknown_name_text(
        "--delete-preset",
        "a saved preset name",
        value,
        customs.iter().map(|preset| preset.name.as_str()),
    )
}

/// The two-line error printed for `--print-preset` without a usable preset
/// name, in the shared free-text rule's wording.
pub fn print_preset_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--print-preset", "preset name", value)
}

/// The two-line refusal `--print-preset` prints for a name the settings file
/// proves unknown — or, with no settings loaded, where no candidates exist:
/// the flag is a local diagnostic, so no running player can confirm the name
/// either way. The same shape as [`delete_preset_unknown_name_text`]: the
/// flag's rule, the typed value `Debug`-escaped, and the nearest saved
/// custom's name when one is within [`suggestion_suffix`]'s distance, over
/// the saved customs in stored order.
pub fn print_preset_unknown_name_text(value: &str, customs: &[CustomPreset]) -> String {
    unknown_name_text(
        "--print-preset",
        "a saved preset name",
        value,
        customs.iter().map(|preset| preset.name.as_str()),
    )
}

/// The two-line error printed for `--save-preset-as` without a usable preset
/// name, in the shared free-text rule's wording.
pub fn save_preset_as_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--save-preset-as", "preset name", value)
}

/// The two-line error printed for `--add-to-list` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn add_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-to-list", "saved list name", value)
}

/// The two-line error printed for `--add-current-to-list` without a usable
/// saved list name, in the shared free-text rule's wording.
pub fn add_current_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-current-to-list", "saved list name", value)
}

/// The two-line error printed for `--add-all-to-list` without a usable saved
/// list name, in the shared free-text rule's wording.
pub fn add_all_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-all-to-list", "saved list name", value)
}

/// The two-line error printed for `--add-album-to-list` without a usable saved
/// list name, in the shared free-text rule's wording.
pub fn add_album_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-album-to-list", "saved list name", value)
}

/// The two-line error printed for `--add-artist-to-list` without a usable
/// saved list name, in the shared free-text rule's wording.
pub fn add_artist_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-artist-to-list", "saved list name", value)
}

/// The two-line error printed for `--add-list-to-list` without a usable saved
/// list name, in the shared free-text rule's wording.
pub fn add_list_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-list-to-list", "saved list name", value)
}

/// The two-line error printed for `--add-group-to-list` without a usable saved
/// list name, in the shared free-text rule's wording.
pub fn add_group_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-group-to-list", "saved list name", value)
}

/// The two-line error printed for an `--add-…-to-list` name no saved list
/// carries. The client refuses it before the socket is resolved, because the
/// player's append handlers would resolve the target through
/// `saved_playlist_index`, match it against nothing, and append nothing while
/// the client exited 0. A near miss of a saved list's name also names that
/// name, on the same first line, so the message stays two lines; the typed
/// value is `Debug`-escaped like [`unrecognized_text`] does, and the
/// candidates are the saved lists in stored order — there is no built-in
/// list name table, so every refusal names a saved list or none. The flag is
/// the one typed, from the seven `--add-…-to-list` flags, which share this
/// wording through [`unknown_name_text`].
pub fn add_to_list_unknown_name_text(flag: &str, value: &str, saved: &[SavedPlaylist]) -> String {
    unknown_name_text(
        flag,
        "a saved list name",
        value,
        saved.iter().map(|list| list.name.as_str()),
    )
}

/// The [`add_to_list_unknown_name_text`] refusal for a name the loaded
/// settings prove unknown, or `None` when the name must ride to the player:
/// a saved list's name in any ASCII case — the server's own
/// `saved_playlist_index` rule — or no settings loaded at all, where no path
/// resolves, the file is missing, or the load failed and the running player
/// is the only authority on names the file cannot confirm either way. The
/// settings load is the caller's; the `Remote` arm's pre-send guard in
/// `src/cli/remote.rs` prints the refusal and exits 2.
pub fn add_to_list_refusal(flag: &str, settings: Option<&Settings>, name: &str) -> Option<String> {
    let saved = settings?.saved_playlists();
    let known = saved
        .iter()
        .any(|list| list.name.eq_ignore_ascii_case(name));
    (!known).then(|| add_to_list_unknown_name_text(flag, name, saved))
}

/// The two-line error printed for `--rename-list` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn rename_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--rename-list", "saved list name", value)
}

/// The two-line error printed for `--eq-preset` without a usable preset name,
/// in the shared free-text rule's wording.
pub fn eq_preset_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--eq-preset", "preset name", value)
}

/// The two-line error printed for an `--eq-preset` name the player would
/// apply nothing to — neither a built-in nor a saved custom. A near miss of
/// an accepted name also names the name it probably meant, over the same
/// candidate list `--print-eq-presets` prints ([`preset_names`]: the
/// built-ins in table order, then the saved customs in stored order), and
/// the typed value is `Debug`-escaped for the same reason
/// [`unrecognized_text`] does.
pub fn eq_preset_unknown_name_text(value: &str, customs: &[CustomPreset]) -> String {
    unknown_name_text(
        "--eq-preset",
        "a built-in or saved preset name",
        value,
        preset_names(customs).iter().map(String::as_str),
    )
}

/// The two-line error printed for `--eq-bands` without a usable gain, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn eq_bands_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--eq-bands needs a whole number of decibels from -12 to 12"),
        Some(value) => error_text(&format!(
            "--eq-bands takes a whole number of decibels from -12 to 12, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--rename-preset` without a usable preset
/// name, in the shared free-text rule's wording.
pub fn rename_preset_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--rename-preset", "preset name", value)
}

/// The two-line error printed for `--search` or `--catalog-search` without a
/// usable query, in the shared free-text rule's wording with the offending
/// flag named as typed.
pub fn search_argument_text(flag: &str, value: &Option<String>) -> String {
    free_text_argument_text(flag, "query", value)
}

/// The shared shape of both argument errors: the offending text on the first
/// line, the way to see what is accepted on the second.
fn error_text(problem: &str) -> String {
    format!("nostalgia: {problem}\nTry 'nostalgia --help' for more information.")
}
