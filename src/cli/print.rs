//! The stdout text the `--print-*` read-only diagnostics render: saved
//! settings, saved items, and host enumerations as the lines each flag prints
//! before it exits — no window, sign-in, socket, or settings write. Pure
//! functions of the loaded settings, the typed name, or the enumerated values,
//! so the wording is testable without touching the environment or the
//! filesystem. Each renderer debug-escapes its text through
//! [`crate::report_text::escape_terminal_text`], the guard that keeps a control
//! character in a hand-edited or seam-fed settings file from reaching the
//! terminal raw.

use super::errors::{print_list_unknown_name_text, print_preset_unknown_name_text};
use crate::settings::library_view::LibraryView;

/// The stdout text a read-only diagnostic renders when it prints saved items
/// one per line: each item's own text debug-escaped through
/// [`crate::report_text::escape_terminal_text`] followed by a newline, in
/// iteration order. Empty when there are no items. The saved-list,
/// saved-bookmark, saved-note, saved-key, and `--print-list` renderers differ
/// only in the items they feed it, so the line construction lives here.
///
/// The escape is the renderer's own guard: the settings loader keeps some
/// printed fields verbatim — a `note-` row's id and value, a saved list's id
/// tokens — so a hand-edited or seam-fed file can carry a control character
/// there, and without this escape `--print-notes` or `--print-list` would put
/// it on the terminal raw, where it could rewrite the output. Ordinary
/// printable text (quotes and backslashes included) passes through unchanged.
fn lines_text(items: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let mut text = String::new();
    for item in items {
        text.push_str(&crate::report_text::escape_terminal_text(item.as_ref()));
        text.push('\n');
    }
    text
}

/// The stdout text the saved scalar-setting flags (`--print-title-format`,
/// `--print-skin`) print: the saved value debug-escaped through
/// [`crate::report_text::escape_terminal_text`] followed by one newline, or
/// `""` when no value is saved — no settings file, no such line, or an empty
/// value — the print family's empty case, not a refusal. The escape is the
/// renderer's own guard: the settings loader takes a `skin=` line's text
/// verbatim while `title_format=` refuses control characters at load, so a
/// hand-edited or seam-fed file can carry a control character in a saved
/// value, and without this escape the flag would put it on the terminal raw,
/// where it could rewrite the output. Ordinary printable text (quotes and
/// backslashes included) passes through unchanged. Pure in the value, so the
/// wording is testable without touching the environment or the filesystem.
pub fn saved_setting_value_text(value: Option<&str>) -> String {
    match value {
        Some(value) => format!("{}\n", crate::report_text::escape_terminal_text(value)),
        None => String::new(),
    }
}

/// The stdout text `--print-fade-out` prints: the saved fade-out length as a
/// decimal followed by one newline. The loader guarantees a value inside
/// [`crate::settings::MIN_FADE_OUT_SECS`]..=[`crate::settings::MAX_FADE_OUT_SECS`]
/// — a missing file, a missing line, or an unusable one falls back to the
/// default — so the text is always a number and has no empty case. Pure in the
/// seconds, so the wording is testable without touching the environment.
pub fn saved_fade_out_secs_text(seconds: u8) -> String {
    format!("{seconds}\n")
}

/// The stdout text `--print-output-device` prints: the saved device name
/// debug-escaped through [`crate::report_text::escape_terminal_text`] followed
/// by one newline — the escape the shared `lines_text` renderer applies, the
/// guard that keeps a control character in a hand-edited `audio_device=` line
/// (the loader keeps its text verbatim) from reaching the terminal raw.
/// Pure in the name, so the wording is testable without touching the
/// environment.
pub fn saved_output_device_text(device: &str) -> String {
    format!("{}\n", crate::report_text::escape_terminal_text(device))
}

/// The stdout text `--print-volume` and `--print-balance` print: the saved
/// mixer fraction rendered as the 0–100 whole level the setter commands
/// (`--volume`, `--balance`) accept — the exact inverse of the wire mappings
/// in `src/ipc/protocol/dispatch.rs` (volume stores `level / 100.0`, balance
/// stores `level / 50.0 - 1.0`) — rounded to the nearest level and followed by
/// one newline. `to_level` carries the channel's mapping over the clamped
/// fraction: volume's `clamp_volume` times 100, balance's
/// (`clamp_balance` plus 1.0) times 50 — the same clamps
/// [`crate::state::clamp_volume`] and [`crate::state::clamp_balance`] apply at
/// restore, so a hand-edited out-of-range line prints the level the player
/// would actually hold. The rendered text is decimal digits only, so unlike
/// the string-valued flags no terminal escape is needed. Pure in the loaded
/// fraction and the mapping, so the wording is testable without touching the
/// environment or the filesystem.
pub fn saved_mixer_level_text(fraction: f32, to_level: fn(f32) -> f32) -> String {
    format!("{}\n", to_level(fraction).round() as u8)
}

/// The stdout text `--print-window-position`,
/// `--print-playlist-window-position`, and
/// `--print-visualization-window-position` print: the saved window's `x,y`
/// pair in the f32 `Display` vocabulary the settings writer emits for the
/// `window_position={x},{y}`, `playlist_window_position={x},{y}`, and
/// `visualization_window_position={x},{y}` lines
/// (`src/settings/text/encode.rs`), followed by one newline — or `""` when no
/// position is saved: no settings file, no such line, or a line the loader
/// reports as unusable and leaves the field unset, the family's empty case,
/// not a refusal. The loader only ever assigns finite f32 pairs, so the
/// rendered text is digits, a decimal point where a fraction needs one, and
/// at most one leading minus sign — a monitor left of or above the primary
/// has them — carrying no control character, so unlike the string-valued
/// flags no terminal escape is needed. Pure in the position, so the wording
/// is testable without touching the environment or the filesystem.
pub fn saved_window_position_text(position: Option<(f32, f32)>) -> String {
    match position {
        Some((x, y)) => format!("{x},{y}\n"),
        None => String::new(),
    }
}

/// The stdout text `--print-playlist-window-size` and
/// `--print-visualization-window-size` print: the saved window's
/// `width,height` pair in the f32 `Display` vocabulary the settings writer
/// emits for the `playlist_window_size=` and `visualization_window_size=`
/// lines, followed by one newline. No terminal escape: the loader only
/// assigns positive finite pairs no larger than `MAX_WINDOW_DIMENSION`, so
/// the rendered text is digits, commas, and at most one decimal point —
/// never a minus sign, the rationale `saved_mixer_level_text`'s doc gives.
/// Pure in the loaded pair, so the wording is testable without touching the
/// environment or the filesystem.
pub fn saved_window_size_text(size: Option<(f32, f32)>) -> String {
    let Some((width, height)) = size else {
        return String::new();
    };
    format!("{width},{height}\n")
}

/// The stdout text `--print-lists` prints: every saved playlist's name, one
/// per line, in stored order. Empty when no settings loaded — no path
/// resolves, or the file is missing, unreadable, or timed out — or when the
/// settings hold no saved lists. Pure in the loaded settings, so the wording
/// is testable without touching the environment or the filesystem.
pub fn saved_list_names_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(
        settings
            .saved_playlists()
            .iter()
            .map(|list| list.name.as_str()),
    )
}

/// The outcome `--print-list` renders for a typed saved list name: `Ok` is
/// the matched list's song ids one per line in stored order — the loader
/// guarantees every saved list carries at least one id, so the text is never
/// empty, and the shared line renderer's terminal escape keeps a
/// control-bearing id (kept verbatim by the loader) off the terminal raw — and
/// `Err` is [`print_list_unknown_name_text`]'s two-line refusal.
/// The match is the saved-list handler's own rule, `eq_ignore_ascii_case`,
/// first match wins; the settings file is the only authority on list names
/// for a local diagnostic, so no settings loaded at all refuses with no
/// candidates. Pure in the loaded settings and the typed name, so the
/// outcomes are testable without touching the environment or the filesystem.
///
/// # Errors
///
/// Returns the refusal text when the name matches no saved list — or when no
/// settings loaded at all, where no candidates exist — for the caller to print
/// on stderr and exit 2 with.
pub fn print_list_text(
    settings: Option<&crate::settings::Settings>,
    name: &str,
) -> Result<String, String> {
    let Some(settings) = settings else {
        return Err(print_list_unknown_name_text(name, &[]));
    };
    let saved = settings.saved_playlists();
    match saved
        .iter()
        .find(|list| list.name.eq_ignore_ascii_case(name))
    {
        Some(list) => Ok(lines_text(list.song_ids.iter())),
        None => Err(print_list_unknown_name_text(name, saved)),
    }
}

/// The stdout text `--print-bookmarks` prints: every saved stream bookmark
/// URL, one per line, in saved order, oldest first, including URLs never
/// played. Empty when no settings loaded — no path resolves, or the file is
/// missing, unreadable, or timed out — or when the settings hold no saved
/// bookmarks. The loader skips and reports an empty-value line and a
/// control-character line, so the saved list holds only usable URLs; the
/// shared line renderer's debug escape changes nothing here, the loader
/// having already refused every control-bearing line.
/// Pure in the loaded settings, so the wording is testable without touching
/// the environment or the filesystem.
pub fn saved_bookmark_urls_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(settings.bookmarks())
}

/// The stdout text `--print-recently-played` prints: every saved Recently
/// Played song id, one per line, in stored order — newest first, the order the
/// signed-out Recently Played view shows — exactly as the settings file stores
/// them. Empty when no settings loaded — no path resolves, or the file is
/// missing, unreadable, or timed out — or when the `recently_played=` line is
/// missing, empty, or holds all-empty tokens: the family's empty case, not a
/// refusal and not an empty line. The field's loader arm emits no reports —
/// blank id tokens skip silently, and an empty or all-empty line leaves the
/// field at its default empty list — while a file damaged in some other field
/// still carries that field's loader report on stderr. The loader keeps the
/// surviving ids verbatim, capped at the newest `RECENTLY_PLAYED_LIMIT` (512)
/// ids, so the shared line renderer's terminal escape is what keeps a control
/// character in a hand-edited id off the terminal raw, exactly as
/// `--print-list`'s id renderer relies on it. Pure in the loaded settings, so
/// the wording is testable without touching the environment or the filesystem.
#[must_use]
pub fn saved_recently_played_ids_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(settings.recently_played())
}

/// The stdout text `--print-notes` prints: every saved per-song note as
/// `<song-id>: <note>`, one per line, in song-id order — the loaded map's
/// `BTreeMap` order. Empty when no settings loaded — no path resolves, or
/// the file is missing, unreadable, or timed out — or when the settings hold
/// no notes. The loader skips and reports an empty-id and an empty-value row
/// and a repeated id is the later row, so the map holds only usable notes;
/// the id and the note themselves are kept verbatim, so the shared line
/// renderer's terminal escape is what keeps a control character in either from
/// reaching the terminal raw. Pure in the loaded settings, so the wording is
/// testable without touching the environment or the filesystem.
pub fn saved_notes_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(
        settings
            .saved_notes()
            .iter()
            .map(|(id, note)| format!("{id}: {note}")),
    )
}

/// The stdout text `--print-list-remotes` prints: every saved list's Apple
/// Music remote playlist id as `<name>: <id>`, one per line, in name order —
/// the loaded map's `BTreeMap` order. Empty when no settings loaded — no path
/// resolves, or the file is missing, unreadable, or timed out — or when no
/// saved list carries a remote. The loader refuses a blank, colon-less, or
/// control-character-bearing name or id at load and skips a remote line whose
/// name names no saved list, each with the loader's own stderr report, so the
/// map holds only usable remotes and the shared line renderer's debug escape
/// changes nothing here, the loader having already refused every
/// control-bearing line. Pure in the loaded settings, so the wording is
/// testable without touching the environment or the filesystem.
pub fn saved_list_remotes_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(
        settings
            .saved_playlist_remotes()
            .iter()
            .map(|(name, remote)| format!("{name}: {remote}")),
    )
}

/// The stdout text `--print-resume-positions` prints: every saved resume
/// position as `<song-id>: <seconds>`, one per line, in song-id order — the
/// loaded map's `BTreeMap` order — the seconds the stored `u64` decimal. Empty
/// when no settings loaded — no path resolves, or the file is missing,
/// unreadable, or timed out — or when no `resume-` line parsed. The loader
/// keeps the song id verbatim (like the `note-` rows) and reports a line whose
/// value is not a whole number, so the map holds only usable positions; the
/// id itself can carry a control character from a hand-edited line, so the
/// shared line renderer's debug escape is what keeps one off the terminal raw.
/// Pure in the loaded settings, so the wording is testable without touching
/// the environment or the filesystem.
pub fn saved_resume_positions_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(
        settings
            .resume_positions()
            .iter()
            .map(|(id, seconds)| format!("{id}: {seconds}")),
    )
}

/// The stdout text `--print-keys` prints: every saved keyboard override as
/// `<action> <keysym>`, or `<action> unbound` for an override saved with an
/// empty value — the explicit unbind the Preferences panel's `Clear` button
/// writes — one per line, in action-name order, the keymap's `BTreeMap`
/// order. The keysym is `KeyChord`'s canonical `Display` form — modifiers
/// in the fixed `ctrl+`, `shift+`, `alt+`, `logo+` order, then the lowercase
/// character or named key — the same form the settings writer stores and
/// `KeyChord::parse` accepts, so a file saved with `key-play=CTRL+alt+p`
/// prints `play ctrl+alt+p`. Empty when no settings loaded — no path
/// resolves, or the file is missing, unreadable, or timed out — or when the
/// keymap holds no overrides: the default table is never listed. The loader
/// refuses an unknown action, a malformed keysym, and a chord another
/// override already claims with its own stderr report and leaves the
/// action's default alone, so the keymap holds only usable overrides; the
/// shared line renderer's debug escape changes nothing here either, every
/// keysym it prints being the keymap's canonical, control-free `Display` form.
/// Pure in the loaded settings, so the wording is testable without touching
/// the environment or the filesystem.
pub fn saved_key_overrides_text(settings: Option<&crate::settings::Settings>) -> String {
    let Some(settings) = settings else {
        return String::new();
    };
    lines_text(
        settings
            .keymap()
            .overrides()
            .map(|(action, binding)| match binding {
                Some(chord) => format!("{action} {chord}"),
                None => format!("{action} unbound"),
            }),
    )
}

/// The `preset`, `preamp`, and ten `band` lines a saved equalizer curve
/// prints, in that order: the curve's name, its preamp, then `band <n> <g> dB`
/// numbered 1–10, every gain in the f32 `Display` format the settings writer
/// uses so the values round-trip with the file text. Shared by `--print-eq`
/// (`eq_state_text`) and `--print-preset` (`print_preset_text`), which render
/// the same three parts; the callers differ only in where the name, preamp,
/// and bands come from. The name is debug-escaped through
/// [`crate::report_text::escape_terminal_text`], the escape the shared
/// `lines_text` renderer applies: the loader's `carries_control` gate rejects
/// only `char::is_control`, so a hand-edited `eq_custom_preset=` line can save
/// a name carrying a Unicode format character (a direction override included),
/// and without this escape the flags would put it on the terminal raw. For
/// `eq_state_text` the name is always a built-in's constant, so the escape is a
/// no-op there; for `print_preset_text` it is a saved custom's name, the file's
/// own. Pure, so the wording is testable without touching the environment.
fn preset_curve_text(name: &str, preamp: f32, bands: &[f32]) -> String {
    let mut text = format!(
        "preset {}\n",
        crate::report_text::escape_terminal_text(name)
    );
    text.push_str(&format!("preamp {preamp} dB\n"));
    for (index, gain) in bands.iter().enumerate() {
        text.push_str(&format!("band {} {gain} dB\n", index + 1));
    }
    text
}

/// The stdout text `--print-eq` prints: the saved equalizer state, in the
/// fixed order `eq`, `auto`, `preset`, `preamp`, then the ten `band` lines
/// numbered 1–10 to match `--eq-band <1-10>` and the GUI — the file's
/// `eq_band_0`..`eq_band_9` lines are 0-based, so band *n* prints the file's
/// `eq_band_{n-1}` gain. Each gain uses the same f32 `Display` format the
/// settings writer's `eq_preamp=`/`eq_band_*` lines use, so the printed
/// values round-trip with the file text. `preset none` when no built-in
/// preset name is persisted — a saved custom curve stores an empty
/// `eq_preset=` value, and the bands still show that curve's gains. With no
/// settings loaded — no path resolves, or the file is missing, unreadable, or
/// timed out — or with the eq keys missing or malformed, the defaults the
/// next launch resumes with print: `eq off`, `auto off`, `preset none`,
/// `preamp 0 dB`, and every band `0 dB`. Pure in the loaded settings, so the
/// wording is testable without touching the environment or the filesystem.
pub fn eq_state_text(settings: Option<&crate::settings::Settings>) -> String {
    let mut text = String::new();
    let (enabled, auto, preamp, bands, preset) = match settings {
        Some(settings) => (
            settings.eq_enabled(),
            settings.eq_auto(),
            settings.eq_preamp(),
            settings.eq_bands(),
            settings.eq_preset(),
        ),
        None => (
            false,
            false,
            0.0,
            &[0.0; crate::equalizer::BAND_COUNT],
            None,
        ),
    };
    text.push_str(&toggle_state_text("eq", enabled));
    text.push_str(&toggle_state_text("auto", auto));
    text.push_str(&preset_curve_text(
        preset.map_or("none", |preset| preset.name),
        preamp,
        bands,
    ));
    text
}

/// The outcome `--print-repeat` renders: `repeat on` or `repeat off` — the
/// exact wording `eq_state_text` uses for `eq on`/`eq off` and
/// `auto on`/`auto off` — for the saved repeat toggle, with no settings
/// loaded printing `off`, the default the next launch resumes with:
/// `eq_state_text`'s no-file shape rather than `--print-title-format`'s
/// empty case, because repeat is a `bool` the loaded snapshot always
/// restores. Words only, so no terminal-escape step is needed. Pure in the
/// loaded settings, so the wording is testable without touching the
/// environment or the filesystem.
pub fn repeat_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text("repeat", settings.is_some_and(|settings| settings.repeat()))
}

/// The outcome `--print-signed-in` renders: `signed in` or `not signed in` —
/// the two fixed lines are the whole contract, and the family's `<word>
/// on/off` wording, which reads wrong for a sign-in, is not it. With no
/// settings loaded — no path resolves, or the file is missing, unreadable, or
/// carries no `music_kit_user_token=` line — the default snapshot holds no
/// token, so `not signed in` prints, `repeat_state_text`'s no-file shape
/// rather than the family's empty case. The token is read only through the
/// public `Settings::music_kit_user_token` accessor as a presence check, never
/// as text, so no part of it can reach stdout. Words only, so no
/// terminal-escape step is needed.
pub fn sign_in_state_text(settings: Option<&crate::settings::Settings>) -> String {
    let signed_in = settings.is_some_and(|settings| settings.music_kit_user_token().is_some());
    format!(
        "{}\n",
        if signed_in {
            "signed in"
        } else {
            "not signed in"
        }
    )
}

/// The outcome `--print-shuffle` renders: `shuffle on` or `shuffle off` —
/// the same wording and the same no-file `off` default `repeat_state_text`
/// documents — for the saved shuffle toggle. Words only, so no
/// terminal-escape step is needed. Pure in the loaded settings, so the
/// wording is testable without touching the environment or the filesystem.
pub fn shuffle_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "shuffle",
        settings.is_some_and(|settings| settings.shuffle()),
    )
}

/// The outcome `--print-always-on-top` renders: `always on top on` or
/// `always on top off` — the same wording and the same no-file `off`
/// default `repeat_state_text` documents — for the saved always-on-top
/// toggle, the subject spelled out from the `--always-on-top` wire
/// command's own name the way `manual_advance_state_text` spells `manual
/// advance` from `--manual-advance`. The awkward doubled word is the
/// family shape applied to a three-word subject, settled by the plan.
/// Words only, so no terminal-escape step is needed. Pure in the loaded
/// settings, so the wording is testable without touching the environment
/// or the filesystem.
pub fn always_on_top_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "always on top",
        settings.is_some_and(|settings| settings.always_on_top()),
    )
}

/// The one-line `<word> on`/`<word> off` rendering every on/off printer in
/// this file shares: `eq_state_text`'s `eq on`/`eq off` and
/// `auto on`/`auto off` lines, and the whole-line outcomes of
/// [`repeat_state_text`], [`shuffle_state_text`],
/// [`always_on_top_state_text`], [`manual_advance_state_text`],
/// [`playlist_window_state_text`], [`eq_panel_state_text`],
/// [`library_panel_state_text`], [`autoscroll_state_text`],
/// [`visualization_window_state_text`],
/// [`playlist_window_shade_state_text`], and [`shade_state_text`].
fn toggle_state_text(word: &str, enabled: bool) -> String {
    format!("{word} {}\n", if enabled { "on" } else { "off" })
}

/// The stdout text `--print-manual-advance` prints: `manual advance on` or
/// `manual advance off` — the file's `manual_advance=true`/`manual_advance=
/// false` boolean in the `on`/`off` words `eq_state_text` uses, the phrase
/// the `--manual-advance` wire command's own name carries. With no settings
/// loaded — no path resolves, or the file is missing, unreadable, or timed
/// out — or with the `manual_advance=` line missing or malformed, the
/// default the next launch restores prints: `manual advance off`, the
/// `manual_advance: false` default. That is the `eq_state_text` no-settings
/// shape rather than the family's empty case, because `manual_advance` is a
/// `bool` the boot restore always applies. Pure in the loaded settings, so
/// the wording is testable without touching the environment or the
/// filesystem; words only, so no terminal-escape step.
pub fn manual_advance_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "manual advance",
        settings.is_some_and(|settings| settings.manual_advance()),
    )
}

/// The stdout text `--print-playlist-window` prints: `playlist window on` or
/// `playlist window off` — the file's `playlist_window_visible=true`/`false`
/// boolean in the `on`/`off` words `eq_state_text` uses, through the family's
/// shared `toggle_state_text` helper. With no settings loaded — no path
/// resolves, or the file is missing, unreadable, or timed out — or with the
/// `playlist_window_visible=` line missing or malformed, the default the next
/// launch resumes with prints: `playlist window off`, the
/// `playlist_window_visible: false` default. That is the `eq_state_text`
/// no-settings shape rather than the family's empty case, because
/// `playlist_window_visible` is a `bool` the boot restore always applies.
/// Pure in the loaded settings, so the wording is testable without touching
/// the environment or the filesystem; words only, so no terminal escape step.
pub fn playlist_window_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "playlist window",
        settings.is_some_and(|settings| settings.playlist_window_visible()),
    )
}

/// The stdout text `--print-eq-panel` prints: `eq panel on` or
/// `eq panel off` — the file's `eq_panel_visible=true`/`false` boolean in
/// the `on`/`off` words `eq_state_text` uses, through the family's shared
/// `toggle_state_text` helper, the subject spelled out from the flag's own
/// name the way `manual_advance_state_text` spells `manual advance`. With no
/// settings loaded — no path resolves, or the file is missing, unreadable, or
/// timed out — or with the `eq_panel_visible=` line missing or malformed, the
/// default the next launch resumes with prints: `eq panel on`, the
/// `eq_panel_visible: true` default. That is the `eq_state_text` no-settings
/// shape rather than the family's empty case, because `eq_panel_visible` is a
/// `bool` the boot restore always applies — and, unlike the transport
/// toggles, the field defaults to true, so the no-value case prints `on`,
/// the `autoscroll_state_text` direction. Pure in the loaded settings, so
/// the wording is testable without touching the environment or the
/// filesystem; words only, so no terminal escape step.
pub fn eq_panel_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "eq panel",
        settings.is_none_or(|settings| settings.eq_panel_visible()),
    )
}

/// The stdout text `--print-library-panel` prints: `library panel on` or
/// `library panel off` — the file's `library_panel_visible=true`/`false`
/// boolean in the `on`/`off` words `eq_state_text` uses, through the family's
/// shared `toggle_state_text` helper, the panel twin of
/// `eq_panel_state_text`. With no settings loaded — no path resolves, or the
/// file is missing, unreadable, or timed out — or with the
/// `library_panel_visible=` line missing or malformed, the default the next
/// launch resumes with prints: `library panel on`, the
/// `library_panel_visible: true` default. That is the `eq_state_text`
/// no-settings shape rather than the family's empty case, because
/// `library_panel_visible` is a `bool` the boot restore always applies — and,
/// like `eq_panel_visible`, the field defaults to true, so the no-value case
/// prints `on`, the `autoscroll_state_text` direction. Pure in the loaded
/// settings, so the wording is testable without touching the environment or
/// the filesystem; words only, so no terminal escape step.
pub fn library_panel_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "library panel",
        settings.is_none_or(|settings| settings.library_panel_visible()),
    )
}

/// The stdout text `--print-autoscroll` prints: the saved autoscroll choice —
/// whether the Now Playing title autoscrolls — as `autoscroll on` or
/// `autoscroll off`, the same `on`/`off` words `eq_state_text` uses for the
/// eq AUTO line. The flag defaults to on, so with no settings loaded — no
/// path resolves, or the file is missing, unreadable, or timed out — or with
/// the `autoscroll=` line missing or malformed, the default the next launch
/// resumes with prints: `autoscroll on`. Pure in the loaded settings, so the
/// wording is testable without touching the environment or the filesystem;
/// the text is words only, so no terminal escape is needed.
pub fn autoscroll_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "autoscroll",
        settings.is_none_or(|settings| settings.autoscroll()),
    )
}

/// The stdout text `--print-time-display` prints: `time display remaining`
/// or `time display elapsed` — the file's own `time_display=remaining`/
/// `time_display=elapsed` words, in the family's `<setting> <value word>`
/// shape `eq_state_text` uses, for the saved Now Playing readout mode the
/// `--time-display` wire command toggles. With no settings loaded — no path
/// resolves, or the file is missing, unreadable, or timed out — or with the
/// `time_display=` line missing or malformed, the default the next launch
/// resumes with prints: `time display elapsed`, the
/// `time_display_remaining: false` default the player's boot restore
/// applies. That is the `eq_state_text` no-file shape rather than the
/// family's empty case, because the mode is a `bool` the boot restore
/// always applies. Pure in the loaded settings, so the wording is testable
/// without touching the environment or the filesystem; words only, so no
/// terminal-escape step is needed.
pub fn time_display_state_text(settings: Option<&crate::settings::Settings>) -> String {
    match settings {
        Some(settings) if settings.time_display_remaining() => "time display remaining\n",
        _ => "time display elapsed\n",
    }
    .to_string()
}

/// The stdout text `--print-library-view` prints: `library view <word>` —
/// the file's own `library_view=` word naming the top-level browse list the
/// library reopens on at the next launch, in the family's `<setting> <value
/// word>` shape `eq_state_text` uses. With no settings loaded — no path
/// resolves, or the file is missing, unreadable, or timed out — or with the
/// `library_view=` line missing or holding an unusable word, the default the
/// next launch resumes with prints: `library view artists`, the
/// `LibraryView::default()` word, because the loader's `from_key` arm keeps
/// the default and reports the line. Pure in the loaded settings, so the
/// wording is testable without touching the environment or the filesystem;
/// words only, so no terminal-escape step is needed.
#[must_use]
pub fn library_view_state_text(settings: Option<&crate::settings::Settings>) -> String {
    let view = settings.map_or(LibraryView::default(), |settings| settings.library_view());
    format!("library view {}\n", view.key())
}

/// The stdout text `--print-shade` prints: the saved window-shade flag —
/// whether the main window is rolled up into shade mode — as `shade on` or
/// `shade off`, the phrase matching the `--shade` wire command's own name,
/// de-hyphenated exactly as `--print-manual-advance` renders `manual advance
/// on`/`manual advance off` from `--manual-advance`, and the `on`/`off` words
/// `eq_state_text` uses for the eq AUTO line. The flag is a `bool` that
/// defaults to false, so with no settings loaded — no path resolves, or the
/// file is missing, unreadable, or timed out — or with the `shade=` line
/// missing or malformed, the default the next launch restores prints:
/// `shade off`, the `shade: false` default. Pure in the loaded settings, so
/// the wording is testable without touching the environment or the
/// filesystem; words only, so no terminal-escape step.
pub fn shade_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text("shade", settings.is_some_and(|settings| settings.shaded()))
}

/// The stdout text `--print-visualization-window` prints: `visualization window on` or
/// `visualization window off` — the saved visualization-window open flag the
/// `--visualization-window` wire command flips, in the `on`/`off` words
/// `toggle_state_text` uses for the transport and window toggles, the subject
/// spelled out from the wire command's own name the way `manual_advance_state_text`
/// spells `manual advance` from `--manual-advance`. With no settings loaded — no
/// path resolves, or the file is missing, unreadable, or timed out — or with the
/// `visualization_window_visible=` line missing or malformed, the default the
/// next launch resumes with prints: `visualization window off`, the
/// `visualization_window_visible: false` default the player's boot restore
/// applies when it reopens the window. That is the `eq_state_text` no-file shape
/// rather than the family's empty case, because the flag is a `bool` the boot
/// restore always applies. Pure in the loaded settings, so the wording is testable
/// without touching the environment or the filesystem; words only, so no
/// terminal-escape step is needed.
pub fn visualization_window_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "visualization window",
        settings.is_some_and(|settings| settings.visualization_window_visible()),
    )
}

/// The stdout text `--print-playlist-window-shade` prints: `playlist window
/// shade on` or `playlist window shade off` — the saved playlist-window shade
/// flag in the `on`/`off` words `eq_state_text` uses, the phrase the
/// `--playlist-window-shade` wire command's own name carries, de-hyphenated
/// exactly as `--print-manual-advance` renders `manual advance` from its own.
/// With no settings loaded — no path resolves, or the file is missing,
/// unreadable, or timed out — or with the `playlist_window_shaded=` line
/// missing or malformed, the default the next launch resumes with prints:
/// `playlist window shade off`, the `manual_advance_state_text` no-settings
/// shape rather than the family's empty case, because the flag is a `bool`
/// the boot restore always applies. Pure in the loaded settings, so the
/// wording is testable without touching the environment or the filesystem;
/// words only, so no terminal-escape step.
pub fn playlist_window_shade_state_text(settings: Option<&crate::settings::Settings>) -> String {
    toggle_state_text(
        "playlist window shade",
        settings.is_some_and(|settings| settings.playlist_window_shaded()),
    )
}

/// The stdout text `--print-visualizer-mode` prints: the saved visualizer
/// mode — the LCD visualizer row's drawing choice the `--visualizer` wire
/// command sets — as `visualizer <word>`, where `<word>` is the saved mode's
/// own [`crate::settings::VisualizerMode::key`] word, the file's
/// `visualizer_mode=` word, following the `<setting> <value word>` shape
/// `time_display_state_text` uses; the subject is spelled from the
/// `--visualizer` wire command's own name, and the mode word is always the
/// line's last word, so `visualizer off` is the saved mode word (the mode
/// that hides the visualizer), not a toggle state. With no settings loaded —
/// no path resolves, or the file is missing, unreadable, or timed out — or
/// with the `visualizer_mode=` line missing or malformed, the default the
/// next launch resumes with prints: `visualizer spectrum`, the
/// `VisualizerMode::Spectrum` `#[default]` the boot restore applies. That is
/// the `eq_state_text` no-file shape rather than the family's empty case,
/// because the mode is a value the boot restore always applies. Pure in the
/// loaded settings, so the wording is testable without touching the
/// environment or the filesystem; words only, so no terminal-escape step is
/// needed.
#[must_use]
pub fn visualizer_mode_state_text(settings: Option<&crate::settings::Settings>) -> String {
    match settings {
        Some(settings) => format!("visualizer {}\n", settings.visualizer_mode().key()),
        None => "visualizer spectrum\n".to_string(),
    }
}

/// The outcome `--print-preset` renders for a typed saved preset name: `Ok`
/// is the matched custom preset's persisted curve — `preset <name>` in the
/// stored spelling, the name debug-escaped through
/// [`crate::report_text::escape_terminal_text`], `preamp <g> dB`, then the ten
/// `band <n> <g> dB` lines numbered 1–10, every gain in the f32 `Display` format the settings
/// writer uses, so the printed values round-trip with the file text — and `Err` is
/// [`print_preset_unknown_name_text`]'s two-line refusal. The match is the
/// `--delete-preset` guard's own rule, `eq_ignore_ascii_case`, first match
/// wins; the settings file is the only authority on saved custom names for a
/// local diagnostic, so no settings loaded at all refuses with no candidates.
/// Pure in the loaded settings and the typed name, so the outcomes are
/// testable without touching the environment or the filesystem.
///
/// # Errors
///
/// Returns the refusal text when the name matches no saved custom — or when
/// no settings loaded at all, where no candidates exist — for the caller to
/// print on stderr and exit 2 with.
pub fn print_preset_text(
    settings: Option<&crate::settings::Settings>,
    name: &str,
) -> Result<String, String> {
    let Some(settings) = settings else {
        return Err(print_preset_unknown_name_text(name, &[]));
    };
    let customs = settings.eq_custom_presets();
    match customs
        .iter()
        .find(|preset| preset.name.eq_ignore_ascii_case(name))
    {
        Some(preset) => Ok(preset_curve_text(
            &preset.name,
            preset.preamp,
            &preset.bands,
        )),
        None => Err(print_preset_unknown_name_text(name, customs)),
    }
}

/// The stdout text `--print-devices` prints: the host's output device names,
/// one per line in the host's enumeration order — the same names
/// `--set-output-device` matches against and the Preferences device row
/// lists. Empty when the host reports no devices. The names come from the
/// platform audio daemon and are kept verbatim, so the shared `lines_text`
/// renderer debug-escapes each through `report_text::escape_terminal_text`,
/// the guard that keeps a control character in a device name from reaching
/// the terminal raw via `--print-devices`. Pure in the enumerated names, so
/// the wording is testable without touching the environment or the audio
/// backend.
pub fn output_device_names_text(names: &[String]) -> String {
    lines_text(names)
}
