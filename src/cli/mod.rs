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
//!
//! This module holds the action model ([`CliAction`] and the problem enums),
//! the small pre-send guards, the dispatch of a parsed action that is not
//! the plain launch ([`mod@dispatch`]), and the remote-command path its
//! `Remote` arm delegates to ([`mod@remote`]); the stdout text the `--print-*`
//! diagnostics render lives in [`mod@print`], and the refusal wording in
//! [`errors`].

use crate::ipc::Command;

pub use dispatch::dispatch;
pub use errors::*;
pub use help::HELP_TEXT;
pub use parse::parse;
pub use print::*;

mod dispatch;
mod errors;
mod help;
mod parse;
mod print;
mod remote;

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
    /// `--print-recently-played`: print each saved Recently Played song id,
    /// one per line in stored order — newest first — and exit: no window,
    /// sign-in, socket contact, or settings write.
    PrintRecentlyPlayed,
    /// `--print-notes`: print each saved per-song note as
    /// `<song-id>: <note>`, one per line in song-id order, and exit — no
    /// window, sign-in, socket contact, or settings write.
    PrintNotes,
    /// `--print-list-remotes`: print each saved list's Apple Music remote
    /// playlist id as `<name>: <id>`, one per line in name order, and exit —
    /// no window, sign-in, socket contact, or settings write.
    PrintListRemotes,
    /// `--print-resume-positions`: print each saved resume position as
    /// `<song-id>: <seconds>`, one per line in song-id order, and exit — no
    /// window, sign-in, socket contact, or settings write.
    PrintResumePositions,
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
    /// `--print-volume`: print the saved mixer volume — the 0–100 level
    /// `--volume` sets — on one line, and exit. No window, no socket contact,
    /// and no settings write: the read-only settings load, and no settings
    /// file prints nothing, the family's empty case.
    PrintVolume,
    /// `--print-balance`: print the saved stereo balance — the 0–100 level
    /// `--balance` sets, 50 at center — on one line, and exit. No window, no
    /// socket contact, and no settings write: the read-only settings load,
    /// and no settings file prints nothing, the family's empty case.
    PrintBalance,
    /// `--print-repeat`: print the saved repeat toggle — `repeat on` or
    /// `repeat off` — on one line, and exit. No window, no socket contact,
    /// and no settings write: the read-only settings load, and no settings
    /// file prints `off`, the default the next launch restores.
    PrintRepeat,
    /// `--print-shuffle`: print the saved shuffle toggle — `shuffle on` or
    /// `shuffle off` — on one line, and exit. No window, no socket contact,
    /// and no settings write: the read-only settings load, and no settings
    /// file prints `off`, the default the next launch restores.
    PrintShuffle,
    /// `--print-always-on-top`: print the saved always-on-top toggle —
    /// `always on top on` or `always on top off` — on one line, and exit.
    /// No window, no socket contact, and no settings write: the read-only
    /// settings load, and no settings file prints `off`, the default the
    /// next launch restores.
    PrintAlwaysOnTop,
    /// `--print-manual-advance`: print the saved Manual playlist advance
    /// flag — `manual advance on` or `manual advance off` — on one line, and
    /// exit. No window, no socket contact, and no settings write: the
    /// read-only settings load, and no settings file — or an unusable
    /// `manual_advance=` line — prints the default `off` the next launch
    /// restores, the `--print-eq` no-file shape rather than the family's
    /// empty case, because the flag is a `bool` the boot restore always
    /// applies.
    PrintManualAdvance,
    /// `--print-autoscroll`: print the saved autoscroll choice — whether the
    /// Now Playing title autoscrolls — as `autoscroll on` or `autoscroll
    /// off`, and exit. No window, no socket contact, and no settings write:
    /// the read-only settings load, and the flag defaults to on, so a missing
    /// file or line prints `autoscroll on`, the default the next launch
    /// resumes with.
    PrintAutoscroll,
    /// `--print-time-display`: print the saved time-display mode —
    /// `time display remaining` or `time display elapsed` — on one line, and
    /// exit. No window, no socket contact, and no settings write: the
    /// read-only settings load, and no settings file — or an unusable
    /// `time_display=` line — prints the default `elapsed` the next launch
    /// restores, the `--print-eq` no-file shape rather than the family's
    /// empty case, because the mode is a `bool` the boot restore always
    /// applies.
    PrintTimeDisplay,
    /// `--print-shade`: print the saved window-shade flag — whether the main
    /// window is rolled up into shade mode — as `shade on` or `shade off` on
    /// one line, and exit. No window, no socket contact, and no settings
    /// write: the read-only settings load, and no settings file — or an
    /// unusable `shade=` line — prints the default `off` the next launch
    /// restores, the `--print-manual-advance` no-file shape, because the flag
    /// is a `bool` the boot restore always applies.
    PrintShade,
    /// `--print-playlist-window`: print the saved playlist editor window
    /// open state — `playlist window on` or `playlist window off` — on one
    /// line, and exit. No window, no socket contact, and no settings write:
    /// the read-only settings load, and no settings file — or an unusable
    /// `playlist_window_visible=` line — prints the default `off` the next
    /// launch restores, the `--print-eq` no-file shape rather than the
    /// family's empty case, because the flag is a `bool` the boot restore
    /// always applies.
    PrintPlaylistWindow,
    /// `--print-playlist-window-shade`: print the saved playlist-window shade
    /// flag — whether the playlist editor window is rolled up into shade mode
    /// — as `playlist window shade on` or `playlist window shade off` on one
    /// line, and exit. No window, no socket contact, and no settings write:
    /// the read-only settings load, and no settings file — or an unusable
    /// `playlist_window_shaded=` line — prints the default `off` the next
    /// launch restores, the `--print-manual-advance` no-file shape, because
    /// the flag is a `bool` the boot restore always applies.
    PrintPlaylistWindowShade,
    /// `--print-visualization-window`: print the saved visualization-window
    /// open flag — `visualization window on` or `visualization window off` —
    /// on one line, and exit. No window, no socket contact, and no settings
    /// write: the read-only settings load, and no settings file — or an
    /// unusable `visualization_window_visible=` line — prints the default
    /// `off` the next launch resumes with, the `--print-eq` no-file shape
    /// rather than the family's empty case, because the flag is a `bool` the
    /// boot restore always applies.
    PrintVisualizationWindow,
    /// `--print-eq-panel`: print the saved equalizer-panel visibility —
    /// `eq panel on` or `eq panel off` — on one line, and exit. No window,
    /// no socket contact, and no settings write: the read-only settings
    /// load, and no settings file — or an unusable `eq_panel_visible=` line —
    /// prints the default `on` the next launch resumes with, because the
    /// field defaults to true, the `--print-autoscroll` no-file direction.
    PrintEqPanel,
    /// `--print-library-panel`: print the saved library-panel visibility —
    /// `library panel on` or `library panel off` — on one line, and exit. No
    /// window, no socket contact, and no settings write: the read-only
    /// settings load, and no settings file — or an unusable
    /// `library_panel_visible=` line — prints the default `on` the next
    /// launch resumes with, because the field defaults to true, the
    /// `--print-autoscroll` no-file direction.
    PrintLibraryPanel,
    /// `--print-visualizer-mode`: print the saved visualizer mode — the LCD
    /// visualizer row's drawing choice the `--visualizer` wire command sets —
    /// as `visualizer <word>` on one line, and exit. No window, no socket
    /// contact, and no settings write: the read-only settings load, and no
    /// settings file — or an unusable `visualizer_mode=` line — prints the
    /// default `visualizer spectrum` the next launch resumes with, the
    /// `--print-eq` no-file shape rather than the family's empty case,
    /// because the mode is a value the boot restore always applies.
    PrintVisualizerMode,
    /// `--print-library-view`: print the saved library view — the top-level
    /// browse list the library reopens on at the next launch — as `library
    /// view <word>` on one line, and exit. No window, no socket contact, and
    /// no settings write: the read-only settings load, and no settings file —
    /// or an unusable `library_view=` line — prints the default `artists` the
    /// next launch resumes with, the `--print-eq` no-file shape rather than
    /// the family's empty case, because the loader keeps the default when the
    /// stored word is unusable.
    PrintLibraryView,
    /// `--print-current-track`: print the saved last-played track id — the id
    /// every save writes and the next launch resumes from — on one line, and
    /// exit. No settings file, no `current_track=` line, or an empty value
    /// prints nothing: no window, sign-in, socket contact, or settings write.
    /// Distinct from the live `--now-playing` remote query, which answers from
    /// a running player's state.
    PrintCurrentTrack,
    /// `--print-last-play-url`: print the saved last-played stream URL — the
    /// `last_play_url=` line a successful `--play-url <url>` play records — on
    /// one line, and exit. No settings file, no `last_play_url=` line, or an
    /// empty value prints nothing: no window, sign-in, socket contact, or
    /// settings write. Distinct from the live `--now-playing` remote query,
    /// which answers from a running player's state.
    PrintLastPlayUrl,
    /// `--print-window-position`: print the saved main-window position — the
    /// `window_position=` line the player writes when the window moves and
    /// boot's `launch_position` restores — as `x,y` on one line, and exit.
    /// No settings file, no `window_position=` line, or a line the loader
    /// leaves unusable prints nothing: no window, sign-in, socket contact, or
    /// settings write.
    PrintWindowPosition,
    /// `--print-playlist-window-position`: print the saved playlist-window
    /// position — the `playlist_window_position=` line the playlist window's
    /// boot restore applies — as `x,y` on one line, and exit. No settings
    /// file, no `playlist_window_position=` line, or a line the loader leaves
    /// unusable prints nothing: no window, sign-in, socket contact, or
    /// settings write.
    PrintPlaylistWindowPosition,
    /// `--print-visualization-window-position`: print the saved
    /// visualization-window position — the `visualization_window_position=`
    /// pair the boot's launch restore hands the visualization window — as
    /// `x,y` on one line, and exit. No settings file, no such line, or a
    /// malformed value the loader skips prints nothing: no window, sign-in,
    /// socket contact, or settings write.
    PrintVisualizationWindowPosition,
    /// `--print-playlist-window-size`: print the saved playlist-window size
    /// — the `width,height` pair the playlist editor resumes at — on one
    /// line, and exit. No settings file, no `playlist_window_size=` line, or
    /// an unusable one prints nothing: no window, sign-in, socket contact,
    /// or settings write.
    PrintPlaylistWindowSize,
    /// `--print-visualization-window-size`: print the saved
    /// visualization-window size — the `width,height` pair the visualization
    /// window resumes at — on one line, and exit. No settings file, no
    /// `visualization_window_size=` line, or an unusable one prints nothing:
    /// no window, sign-in, socket contact, or settings write.
    PrintVisualizationWindowSize,
    /// `--print-actions`: print every action name `--set-key` accepts —
    /// the keymap's `ACTIONS` table, one name per line in table order —
    /// and exit. The vocabulary is a compile-time constant, so the flag
    /// reads no file and contacts nothing; the saved overrides stay
    /// `--print-keys`'s output.
    PrintActions,
    /// `--print-signed-in`: print whether a `MusicKit` sign-in is saved —
    /// `signed in` or `not signed in` — on one line, and exit. No window, no
    /// socket contact, and no settings write: the read-only settings load,
    /// and the saved token is seen only as a presence check, so no part of it
    /// ever reaches stdout; no settings file prints `not signed in`, the
    /// default the next launch resumes with.
    PrintSignedIn,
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
    /// `--export-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    ExportListArgument(Option<String>),
    /// `--import-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    ImportListArgument(Option<String>),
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
