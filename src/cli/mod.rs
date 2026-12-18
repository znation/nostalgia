//! Command-line flags: `--version`, `--help`, `--settings-path`,
//! `--print-lists`, `--print-bookmarks`, `--print-eq`, `--print-eq-presets`,
//! and `--print-visualizers` are answered before the settings load, sign-in, or
//! the window, as are the remote-control flags that send one command to a
//! running player ([`crate::ipc`]). `--print-lists` reads the
//! resolved settings file read-only — no window, sign-in, socket, or settings
//! write — and exits. Any other argument is an error.
//! An argument following a recognized flag is reported as an extra argument,
//! never as an unrecognized one, so the message never calls a flag this
//! program does recognize a typo.

use crate::ipc::Command;

pub use errors::*;
pub use help::HELP_TEXT;
pub use parse::parse;

mod errors;
mod help;
mod parse;

pub(crate) mod inventory;
#[cfg(test)]
mod tests;

/// What the process should do for its command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    /// No arguments: launch the player.
    Run,
    /// `--version` or `-V`: print [`VERSION_TEXT`] and exit.
    PrintVersion,
    /// `--help` or `-h`: print [`HELP_TEXT`] and exit.
    PrintHelp,
    /// `--settings-path`: print the resolved settings file location — or the
    /// no-path report when none resolves — and exit.
    PrintSettingsPath,
    /// `--print-lists`: print each saved playlist's name, one per line in
    /// stored order, and exit — no window, sign-in, socket contact, or
    /// settings write.
    PrintLists,
    /// `--print-list <name>`: print one saved playlist's song ids, one per
    /// line in stored order, and exit — no window, sign-in, socket contact,
    /// or settings write. `name` is the saved list name as typed, with its
    /// surrounding whitespace trimmed.
    PrintList(String),
    /// `--print-bookmarks`: print each saved stream bookmark URL, one per
    /// line in saved order, and exit — no window, sign-in, socket contact,
    /// or settings write.
    PrintBookmarks,
    /// `--print-notes`: print each saved per-song note as
    /// `<song-id>: <note>`, one per line in song-id order, and exit — no
    /// window, sign-in, socket contact, or settings write.
    PrintNotes,
    /// `--print-keys`: print each saved keyboard override as
    /// `<action> <keysym>` — or `<action> unbound` for an override saved with
    /// an empty value — one per line in action-name order, and exit — no
    /// window, sign-in, socket contact, or settings write.
    PrintKeys,
    /// `--print-eq`: print the saved equalizer state — on/off, AUTO, the
    /// preset name, the preamp, and the ten band gains — fourteen lines, and
    /// exit: no window, sign-in, socket contact, or settings write.
    PrintEq,
    /// `--print-eq-presets`: print every equalizer preset name the player
    /// would accept — the built-ins in [`crate::equalizer::PRESETS`] order,
    /// then the saved customs in stored order — one per line, and exit.
    PrintEqPresets,
    /// `--print-preset <name>`: print one saved custom preset's persisted
    /// curve — `preset <name>`, `preamp <g> dB`, then the ten `band <n> <g> dB`
    /// lines — and exit: no window, sign-in, socket contact, or settings
    /// write. `name` is the saved preset name as typed, with its surrounding
    /// whitespace trimmed.
    PrintPreset(String),
    /// `--print-views`: print every word `--view` accepts — the
    /// [`crate::ipc::ViewName`] keys in [`crate::ipc::ViewName::ALL`] order —
    /// one per line, and exit.
    PrintViews,
    /// `--print-sort-fields`: print each word `--sort`/`--sort-desc` accepts
    /// — every [`crate::ipc::SortField`] key in [`crate::ipc::SortField::ALL`]
    /// order — one per line, and exit — no window, sign-in, socket contact,
    /// or settings read.
    PrintSortFields,
    /// `--print-visualizers`: print every mode word `--visualizer` accepts —
    /// [`crate::settings::VisualizerMode::ALL`]'s keys, one per line — and
    /// exit. The vocabulary is a compile-time constant, so the flag reads no
    /// file and contacts nothing.
    PrintVisualizers,
    /// `--print-title-format`: print the saved track-name format — the same
    /// string the Preferences title-format box shows and
    /// `--set-title-format` stores — on one line, and exit. No settings file,
    /// no `title_format=` line, or an empty value prints nothing: no window,
    /// sign-in, socket contact, or settings write.
    PrintTitleFormat,
    /// `--print-skin`: print the saved `.wsz` skin pack path — the path
    /// `--set-skin` stores — on one line, and exit. No settings file, no
    /// `skin=` line, or an empty value prints nothing: no window, sign-in,
    /// socket contact, or settings write.
    PrintSkin,
    /// `--print-devices`: print the host's output device names — the names
    /// `--set-output-device` matches against and the Preferences device row
    /// lists — one per line in enumeration order, and exit. No window, no
    /// settings read, and no socket contact; the host enumeration is the one
    /// the audio worker runs, under its own bound and stalled-helper cap.
    PrintDevices,
    /// `--print-fade-out`: print the saved fade-out length — the whole number
    /// of seconds the Shift+V fade-out takes — and exit. No window, no socket
    /// contact, and no settings write: the read-only settings load, and the
    /// loader guarantees a usable value, so the flag always prints a number —
    /// the default when the file is missing or the line unusable.
    PrintFadeOut,
    /// `--print-output-device`: print the saved output device name — the one
    /// `--set-output-device` picked — and exit. No window, no socket contact,
    /// and no settings write: the read-only settings load, and an unset,
    /// empty, or missing device prints nothing, the family's empty case.
    PrintOutputDevice,
    /// A remote-control flag: connect to the running player's socket, send
    /// the command, and exit with the client's status.
    Remote(Command),
    /// `--volume` without a level, or with one that is not a whole number
    /// from 0 to 100. `value` is the argument as typed, lossily rendered, or
    /// `None` when the flag ended the line.
    VolumeArgument(Option<String>),
    /// `--balance` without a level, or with one that is not a whole number
    /// from 0 to 100. `value` is the argument as typed, lossily rendered, or
    /// `None` when the flag ended the line.
    BalanceArgument(Option<String>),
    /// `--eq-preamp` without a gain, or with one that is not a whole number of
    /// decibels from -12 to 12. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    EqPreampArgument(Option<String>),
    /// `--eq-band` without a usable band number or gain: the problem names
    /// which of the pair is at fault and carries that argument as typed,
    /// lossily rendered, or `None` when it is missing.
    EqBandArgument(EqBandProblem),
    /// `--seek` without a usable position: the problem names whether the
    /// flag ended the line, the argument is not a non-negative whole number
    /// of seconds, or it is a whole number too large for the command's
    /// position.
    SeekArgument(SeekProblem),
    /// `--select-row` without a row number, or with one that is not a whole
    /// number from 1 up. `value` is the argument as typed, lossily rendered,
    /// or `None` when the flag ended the line.
    SelectRowArgument(Option<String>),
    /// `--fade-out` without a length, or with one that is not a whole number
    /// from 1 to 10 seconds. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    FadeOutArgument(Option<String>),
    /// `--play-url` without a value, or with a whitespace-only one. `value` is
    /// the argument as typed, lossily rendered, or `None` when the flag ended
    /// the line.
    PlayUrlArgument(Option<String>),
    /// `--bookmark` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    BookmarkArgument(Option<String>),
    /// `--delete-bookmark` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    DeleteBookmarkArgument(Option<String>),
    /// `--print-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    PrintListArgument(Option<String>),
    /// `--print-preset` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    PrintPresetArgument(Option<String>),
    /// `--open-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    OpenListArgument(Option<String>),
    /// `--play-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    PlayListArgument(Option<String>),
    /// `--set-note` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    SetNoteArgument(Option<String>),
    /// `--set-key` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    SetKeyArgument(Option<String>),
    /// `--set-title-format` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    SetTitleFormatArgument(Option<String>),
    /// `--set-output-device` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    SetOutputDeviceArgument(Option<String>),
    /// `--set-skin` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    SetSkinArgument(Option<String>),
    /// `--save-list-as` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    SaveListAsArgument(Option<String>),
    /// `--delete-preset` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    DeletePresetArgument(Option<String>),
    /// `--save-preset-as` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    SavePresetAsArgument(Option<String>),
    /// `--add-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddToListArgument(Option<String>),
    /// `--add-current-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddCurrentToListArgument(Option<String>),
    /// `--add-all-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    AddAllToListArgument(Option<String>),
    /// `--add-album-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddAlbumToListArgument(Option<String>),
    /// `--add-artist-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddArtistToListArgument(Option<String>),
    /// `--add-list-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddListToListArgument(Option<String>),
    /// `--add-group-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddGroupToListArgument(Option<String>),
    /// `--rename-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    RenameListArgument(Option<String>),
    /// `--eq-preset` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    EqPresetArgument(Option<String>),
    /// `--eq-bands` without a gain, or with one that is not a whole number of
    /// decibels from -12 to 12. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    EqBandsArgument(Option<String>),
    /// `--rename-preset` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    RenamePresetArgument(Option<String>),
    /// `--search` or `--catalog-search` without a usable query: missing,
    /// whitespace-only, or carrying a control character. `flag` is the spelling
    /// as typed, and `value` is the argument as typed, lossily rendered, or
    /// `None` when the flag ended the line.
    SearchArgument {
        /// The flag as typed: `--search` or `--catalog-search`.
        flag: String,
        /// The query as typed, lossily rendered, or `None` when absent.
        value: Option<String>,
    },
    /// `--visualizer` without a mode, or with one that is not one of the three
    /// accepted words. `value` is the argument as typed, lossily rendered, or
    /// `None` when the flag ended the line.
    VisualizerArgument(Option<String>),
    /// `--view` without a name, or with one that is not one of the eight root
    /// view words. `value` is the argument as typed, lossily rendered, or
    /// `None` when the flag ended the line.
    ViewArgument(Option<String>),
    /// `--sort` or `--sort-desc` without a field, or with one that is not one of
    /// the six field words. `flag` is the spelling as typed, and `value` is the
    /// argument as typed, lossily rendered, or `None` when the flag ended the
    /// line.
    SortArgument {
        /// The flag as typed: `--sort` or `--sort-desc`.
        flag: String,
        /// The field as typed, lossily rendered, or `None` when absent.
        value: Option<String>,
    },
    /// An argument that is not a recognized flag.
    Unrecognized(String),
    /// A recognized flag followed by another argument, which this program
    /// takes no positionals for. `main` prints [`extra_argument_text`] for it
    /// and exits with a failure status.
    ExtraArgument {
        /// The recognized flag as typed, lossily rendered: `--help` or `-h`
        /// or `--version` or `-V`.
        flag: String,
        /// The first argument after the flag, rendered lossily.
        extra: String,
    },
}

/// Why `--seek` has no position it can send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeekProblem {
    /// The flag ended the line without an argument.
    Missing,
    /// The argument as typed, lossily rendered, is not a non-negative whole
    /// number of seconds.
    NotWhole(String),
    /// The argument as typed, lossily rendered, is a whole number larger than
    /// the command's [`u64`] position can carry.
    TooLarge(String),
}

/// Which part of `--eq-band`'s band-then-gain pair a usage error reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EqBandProblem {
    /// The band number (the first argument): missing, or not a whole number
    /// from 1 to 10. The string is the argument as typed, lossily rendered,
    /// or `None` when the flag ended the line.
    Band(Option<String>),
    /// The gain after the band (the second argument): missing, or not a whole
    /// number of decibels from -12 to 12. The string is the argument as typed,
    /// lossily rendered, or `None` when the line ended after the band.
    Gain(Option<String>),
}

/// The line `--version` prints: the package name and version.
pub const VERSION_TEXT: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));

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
    text.push_str(if enabled { "eq on\n" } else { "eq off\n" });
    text.push_str(if auto { "auto on\n" } else { "auto off\n" });
    text.push_str(&format!(
        "preset {}\n",
        preset.map_or("none", |preset| preset.name)
    ));
    text.push_str(&format!("preamp {preamp} dB\n"));
    for (index, gain) in bands.iter().enumerate() {
        text.push_str(&format!("band {} {gain} dB\n", index + 1));
    }
    text
}

/// The outcome `--print-preset` renders for a typed saved preset name: `Ok`
/// is the matched custom preset's persisted curve — `preset <name>` in the
/// stored spelling, `preamp <g> dB`, then the ten `band <n> <g> dB` lines
/// numbered 1–10, every gain in the f32 `Display` format the settings writer
/// uses, so the printed values round-trip with the file text — and `Err` is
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
        Some(preset) => {
            let mut text = format!("preset {}\n", preset.name);
            text.push_str(&format!("preamp {} dB\n", preset.preamp));
            for (index, gain) in preset.bands.iter().enumerate() {
                text.push_str(&format!("band {} {gain} dB\n", index + 1));
            }
            Ok(text)
        }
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

/// Whether `name` is a saved custom `--delete-preset` can delete: it matches
/// a saved custom's name ignoring ASCII case, the same rule the server-side
/// `delete_preset_by_name` applies, and the value arrives already trimmed by
/// `delete_preset_action`. Pure in the loaded customs, so the pre-send guard's
/// decision is testable without touching the environment or the filesystem.
pub fn delete_preset_name_is_saved(name: &str, customs: &[crate::equalizer::CustomPreset]) -> bool {
    customs
        .iter()
        .any(|preset| preset.name.eq_ignore_ascii_case(name))
}

/// The `--add-…-to-list` command a remote argument maps to for the pre-send
/// refusal guard: the flag string and the typed name the refusal names, or
/// `None` for every other command. The guard covers exactly the seven append
/// flags; a new one missing from this match would ride the wire unguarded,
/// and a wrong flag string would name the wrong flag in the refusal. Pure
/// over the parsed command, so the guard's target is testable without the
/// environment or the filesystem.
pub fn add_to_list_target(command: &Command) -> Option<(&'static str, &str)> {
    match command {
        Command::AddToList(name) => Some(("--add-to-list", name.as_str())),
        Command::AddCurrentToList(name) => Some(("--add-current-to-list", name.as_str())),
        Command::AddAllToList(name) => Some(("--add-all-to-list", name.as_str())),
        Command::AddAlbumToList(name) => Some(("--add-album-to-list", name.as_str())),
        Command::AddArtistToList(name) => Some(("--add-artist-to-list", name.as_str())),
        Command::AddListToList(name) => Some(("--add-list-to-list", name.as_str())),
        Command::AddGroupToList(name) => Some(("--add-group-to-list", name.as_str())),
        _ => None,
    }
}

/// The `--set-output-device` pre-send refusal: `Some` with the refusal text
/// when no enumerated output device carries `name` exactly, `None` when the
/// name must ride to the player — an exact match, or an enumeration that
/// failed or returned no names, where the running host is the only authority
/// either way.
///
/// The match is the player's own `open_named_device_now` rule — the device
/// description equals the name exactly, case-sensitive, no folding — so the
/// client refuses exactly the names the player's device open would refuse and
/// never one it would apply. Unlike the saved-list and preset family, whose
/// servers match with `eq_ignore_ascii_case`, the device open is exact, so a
/// case-differing name is refused here too. The name arrives already trimmed
/// by `free_text_action`, matching the worker's comparison.
pub fn output_device_refusal(devices: &[String], name: &str) -> Option<String> {
    if devices.is_empty() || devices.iter().any(|device| device == name) {
        return None;
    }
    Some(output_device_unknown_name_text(name, devices))
}
