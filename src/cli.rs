//! Command-line flags: `--version` and `--help` are answered before the
//! settings load, sign-in, or the window, as are the remote-control flags that
//! send one command to a running player ([`crate::ipc`]). Any other argument is
//! an error.
//! An argument following a recognized flag is reported as an extra argument,
//! never as an unrecognized one, so the message never calls a flag this
//! program does recognize a typo.

use std::ffi::OsString;

use crate::equalizer::{BAND_COUNT, GAIN_MAX_DB, GAIN_MIN_DB};
use crate::ipc::{Command, SortField, ViewName};
use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, VisualizerMode};

/// What the process should do for its command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    /// No arguments: launch the player.
    Run,
    /// `--version` or `-V`: print [`VERSION_TEXT`] and exit.
    PrintVersion,
    /// `--help` or `-h`: print [`HELP_TEXT`] and exit.
    PrintHelp,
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
    /// `--eq-band` without a usable band number and gain, or with one that is
    /// not a whole number from 1 to 10 or from -12 to 12 decibels. `value` is
    /// the offending argument as typed, lossily rendered, or `None` when the
    /// flag or a required value ended the line.
    EqBandArgument(Option<String>),
    /// `--seek` without a position, or with one that is not a non-negative
    /// whole number of seconds. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    SeekArgument(Option<String>),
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
    /// `--open-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    OpenListArgument(Option<String>),
    /// `--save-list-as` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed, lossily
    /// rendered, or `None` when the flag ended the line.
    SaveListAsArgument(Option<String>),
    /// `--delete-preset` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    DeletePresetArgument(Option<String>),
    /// `--add-to-list` without a value, or with a whitespace-only or
    /// control-character-bearing one. `value` is the argument as typed,
    /// lossily rendered, or `None` when the flag ended the line.
    AddToListArgument(Option<String>),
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

/// The line `--version` prints: the package name and version.
pub const VERSION_TEXT: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));

/// The text `--help` prints.
pub const HELP_TEXT: &str = "Usage: nostalgia [--help | --version | <command>]

  -h, --help     Print this help and exit
  -V, --version  Print the version and exit

Remote control (sent to the running player):
  --play, --pause, --stop, --fade-stop, --quit
  --next, --prev, --next-album, --prev-album, --first-track, --last-track
  --back-10, --forward-10, --back, --reload-library
  --shade, --unshade
  --playlist-window, --visualization-window
  --equalizer, --library
  --eq-processing, --eq-auto, --eq-bands <db>
  --eq-preset <name>, --rename-preset <name>, --delete-preset <name>
  --eq-preamp <-12..12>, --eq-band <1-10> <db>
  --options, --sort-menu
  --save-list, --save-list-as <name>, --save-preset
  --remove-selected, --play-next, --remove-all, --remove-duplicates
  --reverse-browse, --randomize-browse
  --move-row-up, --move-row-down, --move-row-to-top, --move-row-to-bottom
  --move-list-up, --move-list-down, --delete-list
  --move-selection-up, --move-selection-down
  --open-selected, --open-browse-context
  --scroll-top, --scroll-bottom, --scroll-page-up, --scroll-page-down
  --view <all-songs|all-albums|recently-added|recently-played|playlists|genres|years|composers>
  --sort <name|artist|album|track|length|year>
  --sort-desc <name|artist|album|track|length|year>
  --file-info, --preferences
  --jump-time, --jump-file, --about, --bookmarks
  --delete-bookmark <url>
  --repeat, --shuffle, --always-on-top
  --stop-after-current, --manual-advance
  --time-display, --autoscroll
  --volume <0-100>, --volume-up, --volume-down
  --balance <0-100>, --balance-left, --balance-right
  --seek <seconds>
  --seek-back, --seek-forward
  --fade-out <seconds>
  --visualizer <spectrum|scope|off>
  --play-url <url>
  --bookmark <url>
  --open-list <name>
  --add-to-list <name>
  --rename-list <name>
  --search <query>, --catalog-search <query>

Environment:
  APPLE_MUSIC_DEVELOPER_TOKEN  Starts MusicKit sign-in when set
  NOSTALGIA_SETTINGS_PATH      Overrides the settings file path

See docs/usage.md for the controls.";

/// Decides the action for `args`, the arguments after the program name.
///
/// A non-UTF-8 argument is converted lossily, so it is reported, never a panic.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> CliAction {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return CliAction::Run;
    };
    let first = first.to_string_lossy().into_owned();
    let action = match first.as_str() {
        "--version" | "-V" => CliAction::PrintVersion,
        "--help" | "-h" => CliAction::PrintHelp,
        "--play" => CliAction::Remote(Command::Play),
        "--pause" => CliAction::Remote(Command::Pause),
        "--stop" => CliAction::Remote(Command::Stop),
        "--fade-stop" => CliAction::Remote(Command::FadeStop),
        "--quit" => CliAction::Remote(Command::Quit),
        "--next" => CliAction::Remote(Command::Next),
        "--prev" => CliAction::Remote(Command::Previous),
        "--next-album" => CliAction::Remote(Command::NextAlbum),
        "--prev-album" => CliAction::Remote(Command::PreviousAlbum),
        "--first-track" => CliAction::Remote(Command::FirstTrack),
        "--last-track" => CliAction::Remote(Command::LastTrack),
        "--back-10" => CliAction::Remote(Command::BackTen),
        "--forward-10" => CliAction::Remote(Command::ForwardTen),
        "--back" => CliAction::Remote(Command::Back),
        "--reload-library" => CliAction::Remote(Command::ReloadLibrary),
        "--shade" => CliAction::Remote(Command::Shade),
        "--unshade" => CliAction::Remote(Command::Unshade),
        "--playlist-window" => CliAction::Remote(Command::PlaylistWindow),
        "--visualization-window" => CliAction::Remote(Command::VisualizationWindow),
        "--equalizer" => CliAction::Remote(Command::EqualizerPanel),
        "--eq-processing" => CliAction::Remote(Command::EqProcessing),
        "--eq-auto" => CliAction::Remote(Command::EqAuto),
        "--eq-preset" => return eq_preset_action(&first, args),
        "--eq-preamp" => return eq_preamp_action(&first, args),
        "--eq-band" => return eq_band_action(&first, args),
        "--eq-bands" => return eq_bands_action(&first, args),
        "--rename-preset" => return rename_preset_action(&first, args),
        "--reverse-browse" => CliAction::Remote(Command::ReverseBrowse),
        "--randomize-browse" => CliAction::Remote(Command::RandomizeBrowse),
        "--move-row-up" => CliAction::Remote(Command::MoveRowUp),
        "--move-row-down" => CliAction::Remote(Command::MoveRowDown),
        "--move-row-to-top" => CliAction::Remote(Command::MoveRowToTop),
        "--move-row-to-bottom" => CliAction::Remote(Command::MoveRowToBottom),
        "--move-list-up" => CliAction::Remote(Command::MoveListUp),
        "--move-list-down" => CliAction::Remote(Command::MoveListDown),
        "--delete-list" => CliAction::Remote(Command::DeleteList),
        "--move-selection-up" => CliAction::Remote(Command::MoveSelectionUp),
        "--move-selection-down" => CliAction::Remote(Command::MoveSelectionDown),
        "--open-selected" => CliAction::Remote(Command::OpenSelected),
        "--open-browse-context" => CliAction::Remote(Command::OpenBrowseContext),
        "--scroll-top" => CliAction::Remote(Command::ScrollTop),
        "--scroll-bottom" => CliAction::Remote(Command::ScrollBottom),
        "--scroll-page-up" => CliAction::Remote(Command::ScrollPageUp),
        "--scroll-page-down" => CliAction::Remote(Command::ScrollPageDown),
        "--library" => CliAction::Remote(Command::LibraryPanel),
        "--options" => CliAction::Remote(Command::OptionsMenu),
        "--sort-menu" => CliAction::Remote(Command::SortMenu),
        "--save-list" => CliAction::Remote(Command::SaveList),
        "--save-list-as" => return save_list_as_action(&first, args),
        "--save-preset" => CliAction::Remote(Command::SavePreset),
        "--delete-preset" => return delete_preset_action(&first, args),
        "--remove-selected" => CliAction::Remote(Command::RemoveSelected),
        "--play-next" => CliAction::Remote(Command::PlayNext),
        "--remove-all" => CliAction::Remote(Command::RemoveAll),
        "--remove-duplicates" => CliAction::Remote(Command::RemoveDuplicates),
        "--file-info" => CliAction::Remote(Command::FileInfo),
        "--preferences" => CliAction::Remote(Command::Preferences),
        "--jump-time" => CliAction::Remote(Command::JumpTime),
        "--jump-file" => CliAction::Remote(Command::JumpFile),
        "--about" => CliAction::Remote(Command::About),
        "--bookmarks" => CliAction::Remote(Command::Bookmarks),
        "--delete-bookmark" => return delete_bookmark_action(&first, args),
        "--repeat" => CliAction::Remote(Command::Repeat),
        "--shuffle" => CliAction::Remote(Command::Shuffle),
        "--stop-after-current" => CliAction::Remote(Command::StopAfterCurrent),
        "--manual-advance" => CliAction::Remote(Command::ManualAdvance),
        "--always-on-top" => CliAction::Remote(Command::AlwaysOnTop),
        "--time-display" => CliAction::Remote(Command::TimeDisplay),
        "--autoscroll" => CliAction::Remote(Command::Autoscroll),
        "--volume-up" => CliAction::Remote(Command::VolumeUp),
        "--volume-down" => CliAction::Remote(Command::VolumeDown),
        "--balance-left" => CliAction::Remote(Command::BalanceLeft),
        "--balance-right" => CliAction::Remote(Command::BalanceRight),
        "--volume" => return volume_action(&first, args),
        "--balance" => return balance_action(&first, args),
        "--seek" => return seek_action(&first, args),
        "--seek-back" => CliAction::Remote(Command::SeekBack),
        "--seek-forward" => CliAction::Remote(Command::SeekForward),
        "--fade-out" => return fade_out_action(&first, args),
        "--visualizer" => return visualizer_action(&first, args),
        "--view" => return view_action(&first, args),
        "--sort" => return sort_action(&first, args, Command::Sort),
        "--sort-desc" => return sort_action(&first, args, Command::SortDescending),
        "--play-url" => return play_url_action(&first, args),
        "--bookmark" => return bookmark_action(&first, args),
        "--open-list" => return open_list_action(&first, args),
        "--add-to-list" => return add_to_list_action(&first, args),
        "--rename-list" => return rename_list_action(&first, args),
        "--search" | "--catalog-search" => return search_action(&first, args),
        _ => return CliAction::Unrecognized(first),
    };
    // A recognized flag takes the rest of the line with it. Naming the second
    // argument unrecognized would contradict the help text, which lists it as
    // a flag, so it is named as an extra argument after the flag instead.
    extra_or(&first, args, action)
}

/// Returns `action` when no argument follows, or the extra-argument error
/// naming `flag` when one does. Every flag shares this rule: a recognized flag
/// takes the rest of the line with it.
fn extra_or(flag: &str, mut args: impl Iterator<Item = OsString>, action: CliAction) -> CliAction {
    match args.next() {
        Some(extra) => CliAction::ExtraArgument {
            flag: flag.to_string(),
            extra: extra.to_string_lossy().into_owned(),
        },
        None => action,
    }
}

/// Parses a required whole-number level from 0 to 100 after `flag`, then the
/// same extra-argument guard every flag reports. `invalid` names the flag's
/// own argument error and `command` wraps an accepted level.
fn level_action(
    flag: &str,
    mut args: impl Iterator<Item = OsString>,
    invalid: fn(Option<String>) -> CliAction,
    command: fn(u8) -> Command,
) -> CliAction {
    let Some(value) = args.next() else {
        return invalid(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Ok(level) = value.parse::<u8>() else {
        return invalid(Some(value));
    };
    if level > 100 {
        return invalid(Some(value));
    }
    extra_or(flag, args, CliAction::Remote(command(level)))
}

/// Parses `--volume` and the argument after it: a level from 0 to 100 is a
/// [`CliAction::Remote`] volume command, a missing or unusable level is
/// [`CliAction::VolumeArgument`], and an argument after the level is the same
/// extra-argument error every other flag reports.
fn volume_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    level_action(flag, args, CliAction::VolumeArgument, Command::Volume)
}

/// Parses `--balance` and the argument after it exactly as [`volume_action`]
/// parses `--volume`: a level from 0 to 100 is a [`CliAction::Remote`] balance
/// command, a missing or unusable level is [`CliAction::BalanceArgument`], and
/// an argument after the level is the same extra-argument error every other
/// flag reports.
fn balance_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    level_action(flag, args, CliAction::BalanceArgument, Command::Balance)
}

/// Parses `--eq-preamp` and the argument after it: a whole number of decibels
/// from -12 to 12 is a [`CliAction::Remote`] preamp command, a missing or
/// unusable gain is [`CliAction::EqPreampArgument`], and an argument after the
/// gain is the same extra-argument error every other flag reports.
fn eq_preamp_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::EqPreampArgument(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Ok(gain) = value.parse::<i8>() else {
        return CliAction::EqPreampArgument(Some(value));
    };
    if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
        return CliAction::EqPreampArgument(Some(value));
    }
    extra_or(flag, args, CliAction::Remote(Command::EqPreamp(gain)))
}

/// Parses `--eq-band` and the two arguments after it: a one-based band number
/// from 1 to [`BAND_COUNT`] followed by a whole number of decibels from -12 to
/// 12 is a [`CliAction::Remote`] band command storing the zero-based slider
/// index, a missing value or an unusable one is [`CliAction::EqBandArgument`],
/// and an argument after the gain is the same extra-argument error every other
/// flag reports.
fn eq_band_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(band_value) = args.next() else {
        return CliAction::EqBandArgument(None);
    };
    let band_value = band_value.to_string_lossy().into_owned();
    let Ok(band) = band_value.parse::<usize>() else {
        return CliAction::EqBandArgument(Some(band_value));
    };
    if !(1..=BAND_COUNT).contains(&band) {
        return CliAction::EqBandArgument(Some(band_value));
    }
    let Some(gain_value) = args.next() else {
        return CliAction::EqBandArgument(None);
    };
    let gain_value = gain_value.to_string_lossy().into_owned();
    let Ok(gain) = gain_value.parse::<i8>() else {
        return CliAction::EqBandArgument(Some(gain_value));
    };
    if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
        return CliAction::EqBandArgument(Some(gain_value));
    }
    extra_or(
        flag,
        args,
        CliAction::Remote(Command::EqBand(band - 1, gain)),
    )
}

/// Parses `--seek` and the argument after it: a non-negative whole number of
/// seconds is a [`CliAction::Remote`] seek command, a missing or unusable
/// position is [`CliAction::SeekArgument`], and an argument after the position
/// is the same extra-argument error every other flag reports.
fn seek_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::SeekArgument(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Ok(seconds) = value.parse::<u64>() else {
        return CliAction::SeekArgument(Some(value));
    };
    extra_or(flag, args, CliAction::Remote(Command::Seek(seconds)))
}

/// Parses `--fade-out` and the argument after it: a whole number of seconds
/// from [`MIN_FADE_OUT_SECS`] to [`MAX_FADE_OUT_SECS`] is a
/// [`CliAction::Remote`] fade-out command, a missing or unusable length is
/// [`CliAction::FadeOutArgument`], and an argument after the length is the
/// same extra-argument error every other flag reports.
fn fade_out_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::FadeOutArgument(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Ok(seconds) = value.parse::<u8>() else {
        return CliAction::FadeOutArgument(Some(value));
    };
    if !(MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&seconds) {
        return CliAction::FadeOutArgument(Some(value));
    }
    extra_or(flag, args, CliAction::Remote(Command::FadeOut(seconds)))
}

/// Parses `--visualizer` and the argument after it: one of the three saved
/// mode words is a [`CliAction::Remote`] visualizer command, a missing or
/// unusable word is [`CliAction::VisualizerArgument`], and an argument after
/// the word is the same extra-argument error every other flag reports.
fn visualizer_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::VisualizerArgument(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Some(mode) = VisualizerMode::from_key(&value) else {
        return CliAction::VisualizerArgument(Some(value));
    };
    extra_or(flag, args, CliAction::Remote(Command::Visualizer(mode)))
}

/// Parses `--view` and the argument after it: one of the eight root-view
/// words is a [`CliAction::Remote`] view command, a missing or unusable name
/// is [`CliAction::ViewArgument`], and an argument after the name is the same
/// extra-argument error every other flag reports.
fn view_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::ViewArgument(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Some(name) = ViewName::from_key(&value) else {
        return CliAction::ViewArgument(Some(value));
    };
    extra_or(flag, args, CliAction::Remote(Command::View(name)))
}

/// Parses `--sort` and `--sort-desc` and the argument after each: one of the
/// six field words is a [`CliAction::Remote`] sort command in the direction the
/// flag names, a missing or unusable field is [`CliAction::SortArgument`], and
/// an argument after the field is the same extra-argument error every other
/// flag reports.
fn sort_action(
    flag: &str,
    mut args: impl Iterator<Item = OsString>,
    command: fn(SortField) -> Command,
) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::SortArgument {
            flag: flag.to_string(),
            value: None,
        };
    };
    let value = value.to_string_lossy().into_owned();
    let Some(field) = SortField::from_key(&value) else {
        return CliAction::SortArgument {
            flag: flag.to_string(),
            value: Some(value),
        };
    };
    extra_or(flag, args, CliAction::Remote(command(field)))
}

/// Takes a remote command's free-text argument and applies the rule shared by
/// `--play-url`, `--open-list`, `--delete-preset`, `--add-to-list`,
/// `--rename-list`, `--eq-preset`, `--search`, and `--catalog-search`:
/// lossily render the next argument, trim its surrounding whitespace, and
/// refuse a blank or control-character-bearing value.
///
/// The trim matches the socket parser and the receiving handlers, so a padded
/// value is echoed back as the same text that is acted on, while refusing a
/// control character keeps the one-command-per-line wire from carrying an
/// embedded newline. `Ok` is the trimmed value; `Err(Some(value))` is the
/// argument exactly as typed, for the caller's `Debug`-escaped refusal, and
/// `Err(None)` means the flag ended the line.
fn trimmed_remote_argument(
    args: &mut impl Iterator<Item = OsString>,
) -> Result<String, Option<String>> {
    let Some(value) = args.next() else {
        return Err(None);
    };
    let value = value.to_string_lossy().into_owned();
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return Err(Some(value));
    }
    Ok(trimmed.to_string())
}

/// Parses `--play-url` and the argument after it: a non-blank value is a
/// [`CliAction::Remote`] play-url command carrying the URL with its surrounding
/// whitespace trimmed, a missing, whitespace-only, or control-character-bearing
/// value is [`CliAction::PlayUrlArgument`], and an argument after the URL is the
/// same extra-argument error every other flag reports. The trim matches the
/// socket parser and the Play URL panel, both of which also trim, so the
/// listener's `ok` echo names the same URL the client sent; otherwise a padded
/// URL would play while the client reported it as refused. A control character
/// inside the trimmed value is refused too: the socket protocol carries one
/// command per line, so an embedded newline would play only the part before it
/// while the client called the reply a refusal.
fn play_url_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let url = match trimmed_remote_argument(&mut args) {
        Ok(url) => url,
        Err(value) => return CliAction::PlayUrlArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::PlayUrl(url)))
}

/// Parses `--bookmark` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] bookmark command carrying the
/// URL with its surrounding whitespace trimmed, a missing, whitespace-only, or
/// control-character-bearing value is [`CliAction::BookmarkArgument`], and an
/// argument after the URL is the same extra-argument error every other flag
/// reports. The trim matches the socket parser and the shared save core, both
/// of which trim, so the listener's `ok` echo names the same URL the client
/// sent.
fn bookmark_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let url = match trimmed_remote_argument(&mut args) {
        Ok(url) => url,
        Err(value) => return CliAction::BookmarkArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::Bookmark(url)))
}

/// Parses `--delete-bookmark` and the argument after it: a non-blank value with
/// no control character is a [`CliAction::Remote`] delete-bookmark command
/// carrying the URL with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::DeleteBookmarkArgument`], and an argument after the URL is the
/// same extra-argument error every other flag reports. The trim matches the
/// socket parser and the handler, both of which also trim, so the listener's
/// `ok` echo names the same URL the client sent; a control character inside
/// the trimmed value is refused because the socket protocol carries one
/// command per line.
fn delete_bookmark_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let url = match trimmed_remote_argument(&mut args) {
        Ok(url) => url,
        Err(value) => return CliAction::DeleteBookmarkArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::DeleteBookmark(url)))
}
/// Parses `--open-list` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] open-list command carrying the
/// saved list name with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::OpenListArgument`], and an argument after the name is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser and the saved-list lookup, both of which trim, so the listener's
/// `ok` echo names the same name the client sent.
fn open_list_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::OpenListArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::OpenList(name)))
}

/// Parses `--save-list-as` and the argument after it, with the same shape and
/// rules as [`open_list_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `save-list-as`
/// command's whole remainder, so the listener's `ok` echo names the same name.
fn save_list_as_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::SaveListAsArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::SaveListAs(name)))
}

/// Parses `--delete-preset` and the argument after it: a non-blank value with
/// no control character is a [`CliAction::Remote`] delete-preset command
/// carrying the preset name with its surrounding whitespace trimmed, a
/// missing, whitespace-only, or control-character-bearing value is
/// [`CliAction::DeletePresetArgument`], and an argument after the name is the
/// same extra-argument error every other flag reports. The trim matches the
/// socket parser and the saved-custom lookup, both of which trim, so the
/// listener's `ok` echo names the same preset the client sent.
fn delete_preset_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::DeletePresetArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::DeletePreset(name)))
}

/// Parses `--add-to-list` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] add-to-list command carrying
/// the saved list name with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::AddToListArgument`], and an argument after the name is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser and the saved-list lookup, both of which trim, so the listener's
/// `ok` echo names the same name the client sent.
fn add_to_list_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::AddToListArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::AddToList(name)))
}

/// Parses `--rename-list` and the argument after it, with the same shape and
/// rules as [`open_list_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `rename-list` command's
/// whole remainder, so the listener's `ok` echo names the same name.
fn rename_list_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::RenameListArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::RenameList(name)))
}

/// Parses `--eq-preset` and the argument after it, with the same shape and
/// rules as [`open_list_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `eq-preset` command's
/// whole remainder, so the listener's `ok` echo names the same preset.
fn eq_preset_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::EqPresetArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::EqPreset(name)))
}

/// Parses `--eq-bands` and the argument after it: a whole number of decibels
/// from [`GAIN_MIN_DB`] to [`GAIN_MAX_DB`] is a [`CliAction::Remote`] all-bands
/// command, a missing or unusable gain is [`CliAction::EqBandsArgument`], and
/// an argument after the gain is the same extra-argument error every other
/// flag reports.
fn eq_bands_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::EqBandsArgument(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Ok(gain) = value.parse::<i8>() else {
        return CliAction::EqBandsArgument(Some(value));
    };
    if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
        return CliAction::EqBandsArgument(Some(value));
    }
    extra_or(flag, args, CliAction::Remote(Command::EqBands(gain)))
}

/// Parses `--rename-preset` and the argument after it, with the same shape and
/// rules as [`eq_preset_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `rename-preset`
/// command's whole remainder, so the listener's `ok` echo names the same new
/// preset name.
fn rename_preset_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let name = match trimmed_remote_argument(&mut args) {
        Ok(name) => name,
        Err(value) => return CliAction::RenamePresetArgument(value),
    };
    extra_or(flag, args, CliAction::Remote(Command::RenamePreset(name)))
}
/// Parses `--search` and `--catalog-search` and the argument after each: a
/// non-blank value with no control character is a [`CliAction::Remote`]
/// search or catalog-search command carrying the query with its surrounding
/// whitespace trimmed, a missing, whitespace-only, or control-character-bearing
/// value is [`CliAction::SearchArgument`] naming the flag, and an argument
/// after the query is the usual extra-argument error. The trim and control
/// check match the socket parser and the search handlers, both of which trim,
/// so the listener's `ok` echo names the query the client sent.
fn search_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let query = match trimmed_remote_argument(&mut args) {
        Ok(query) => query,
        Err(value) => {
            return CliAction::SearchArgument {
                flag: flag.to_string(),
                value,
            };
        }
    };
    let command = if flag == "--catalog-search" {
        Command::CatalogSearch(query)
    } else {
        Command::Search(query)
    };
    extra_or(flag, args, CliAction::Remote(command))
}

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
pub fn unrecognized_text(arg: &str) -> String {
    error_text(&format!("unrecognized argument {arg:?}"))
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

/// The two-line error printed for `--eq-band` without a usable band number and
/// gain, with its typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn eq_band_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text(
            "--eq-band needs a band number from 1 to 10 and a whole number of decibels from -12 to 12",
        ),
        Some(value) => error_text(&format!(
            "--eq-band takes a band number from 1 to 10 and a whole number of decibels from -12 to 12, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--seek` without a usable position, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn seek_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--seek needs a non-negative whole number of seconds"),
        Some(value) => error_text(&format!(
            "--seek takes a non-negative whole number of seconds, not {value:?}"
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
/// its typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn visualizer_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text("--visualizer needs one of spectrum, scope, or off"),
        Some(value) => error_text(&format!(
            "--visualizer takes spectrum, scope, or off, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--view` without a usable name, with its
/// typed value `Debug`-escaped like `volume_argument_text`'s.
pub fn view_argument_text(value: &Option<String>) -> String {
    match value {
        None => error_text(
            "--view needs one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers",
        ),
        Some(value) => error_text(&format!(
            "--view takes one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers, not {value:?}"
        )),
    }
}

/// The two-line error printed for `--sort` or `--sort-desc` without a usable
/// field, naming the flag as typed and its typed value `Debug`-escaped like
/// `volume_argument_text`'s.
pub fn sort_argument_text(flag: &str, value: &Option<String>) -> String {
    match value {
        None => error_text(&format!(
            "{flag} needs one of name, artist, album, track, length, or year"
        )),
        Some(value) => error_text(&format!(
            "{flag} takes one of name, artist, album, track, length, or year, not {value:?}"
        )),
    }
}

/// The two-line error printed for a free-text remote flag's unusable argument,
/// shared by `--play-url`, `--open-list`, `--delete-preset`, `--add-to-list`,
/// `--rename-list`, `--eq-preset`, and `--search`/`--catalog-search`: the
/// missing form names `noun`, and the refused form names the no-blank,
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

/// The two-line error printed for `--add-to-list` without a usable saved list
/// name, in the shared free-text rule's wording.
pub fn add_to_list_argument_text(value: &Option<String>) -> String {
    free_text_argument_text("--add-to-list", "saved list name", value)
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

#[cfg(test)]
pub(crate) mod inventory {
    //! The accepted `--flag` spellings, read from the parser's own match arms
    //! and the help text, so the help-text and README guards cannot drift
    //! behind `parse`.

    use std::collections::BTreeSet;

    /// Every `--flag` in `text`, once each and sorted.
    ///
    /// A flag is two hyphens followed by one or more ASCII lowercase letters,
    /// digits, or hyphens; the scan stops at the first other character, so
    /// `--volume <0-100>` yields `--volume`. A lone `--` and a short `-h` are
    /// not flags.
    pub(crate) fn flags_in(text: &str) -> BTreeSet<String> {
        let bytes = text.as_bytes();
        let mut flags = BTreeSet::new();
        let mut index = 0;
        while index + 2 <= bytes.len() {
            if &bytes[index..index + 2] == b"--" {
                let mut end = index + 2;
                while end < bytes.len()
                    && (bytes[end].is_ascii_lowercase()
                        || bytes[end].is_ascii_digit()
                        || bytes[end] == b'-')
                {
                    end += 1;
                }
                if end > index + 2 {
                    flags.insert(text[index..end].to_string());
                }
                index = end.max(index + 2);
            } else {
                index += 1;
            }
        }
        flags
    }

    /// The flags [`super::parse`] accepts, read from its match arms' source.
    ///
    /// Only the function body is scanned, from its signature to the next
    /// top-level item, so the doc comment above it, the help text, and the
    /// error-message strings that also mention a flag do not count.
    pub(crate) fn parser_flags(source: &str) -> BTreeSet<String> {
        let Some(start) = source.find("pub fn parse(") else {
            return BTreeSet::new();
        };
        let body = &source[start..];
        let end = body.find("\nfn extra_or(").unwrap_or(body.len());
        flags_in(&body[..end])
    }

    /// The flags [`super::parse`] accepts, read from this file.
    pub(crate) fn accepted() -> BTreeSet<String> {
        parser_flags(include_str!("cli.rs"))
    }

    /// Every wire command name in `text`, read from the two shapes
    /// `ipc::protocol::parse_line` spells one in: a match arm's leading
    /// `"name" =>` literal, and a whole-remainder command's
    /// `remainder_argument(trimmed, "name", …)` literal, including calls that
    /// `rustfmt` wraps across several lines. A wrapped call is scanned through
    /// its closing parenthesis rather than one line at a time.
    ///
    /// The doc comment above the function and its error strings are prose, so
    /// they contribute no matches; a remainder call's argument noun (such as
    /// `"query"`) is not a command, so only its first literal is read.
    pub(crate) fn wire_commands_in(text: &str) -> BTreeSet<String> {
        let mut commands = BTreeSet::new();
        let marker = "remainder_argument(";
        let mut rest = text;
        while let Some(start) = rest.find(marker) {
            rest = &rest[start + marker.len()..];
            let Some(trimmed) = rest.find("trimmed,") else {
                continue;
            };
            let call = &rest[trimmed + "trimmed,".len()..];
            let call = &call[..call.find(')').unwrap_or(call.len())];
            if let Some(name) = first_quoted(call) {
                commands.insert(name);
            }
        }
        for line in text.lines() {
            let line = line.trim_start();
            let Some(rest) = line.strip_prefix('"') else {
                continue;
            };
            if let Some((name, _)) = rest
                .split_once('"')
                .filter(|(_, tail)| tail.trim_start().starts_with("=>"))
            {
                commands.insert(name.to_string());
            }
        }
        commands
    }

    /// The first double-quoted string in `text`, or `None` when it has none.
    fn first_quoted(text: &str) -> Option<String> {
        let start = text.find('"')? + 1;
        let rest = &text[start..];
        let end = rest.find('"')?;
        Some(rest[..end].to_string())
    }

    /// The wire commands `ipc::protocol::parse_line` accepts, read from its
    /// function body in `src/ipc/protocol/parse.rs`.
    pub(crate) fn wire_accepted() -> BTreeSet<String> {
        let source = include_str!("ipc/protocol/parse.rs");
        let Some(start) = source.find("pub fn parse_line(") else {
            return BTreeSet::new();
        };
        wire_commands_in(&source[start..])
    }

    #[test]
    fn flags_in_reads_long_flags_once_each_and_skips_short_spellings() {
        let text = "  --play, --pause\n  -h, -V\n  --volume <0-100>\n  --play\n";
        assert_eq!(
            flags_in(text).into_iter().collect::<Vec<_>>(),
            vec!["--pause", "--play", "--volume"]
        );
    }

    #[test]
    fn parser_flags_reads_the_parse_arms_and_skips_prose_and_errors() {
        let source = concat!(
            "/// `--doc-flag` is only prose.\n",
            "pub fn parse() {\n",
            "    let action = match first.as_str() {\n",
            "        \"--play\" => CliAction::Remote(Command::Play),\n",
            "        \"--search\" | \"--catalog-search\" => return search_action(&first, args),\n",
            "        _ => return CliAction::Unrecognized(first),\n",
            "    };\n",
            "}\n",
            "fn extra_or() {\n",
            "    let message = \"--error-prose takes a value\";\n",
            "}\n",
        );
        assert_eq!(
            parser_flags(source).into_iter().collect::<Vec<_>>(),
            vec!["--catalog-search", "--play", "--search"]
        );
    }

    #[test]
    fn wire_commands_in_reads_command_literals_and_skips_prose() {
        let source = concat!(
            "/// `doc-command` is only prose.\n",
            "pub fn parse_line() {\n",
            "    if let Some(result) = remainder_argument(trimmed, \"open-list\", \"saved list name\", Command::OpenList) {\n",
            "        return result;\n",
            "    }\n",
            "    if let Some(result) = remainder_argument(\n",
            "        trimmed,\n",
            "        \"rename-list\",\n",
            "        \"saved list name\",\n",
            "        Command::RenameList,\n",
            "    ) {\n",
            "        return result;\n",
            "    }\n",
            "    let command = match name {\n",
            "        \"play\" => Command::Play,\n",
            "        \"move-row-up\" => Command::MoveRowUp,\n",
            "        other => return Err(format!(\"unknown command {other:?}\")),\n",
            "    };\n",
            "}\n",
        );
        assert_eq!(
            wire_commands_in(source).into_iter().collect::<Vec<_>>(),
            vec!["move-row-up", "open-list", "play", "rename-list"]
        );
    }

    #[test]
    fn wire_commands_in_reads_a_wrapped_remainder_call_name() {
        let source = concat!(
            "pub fn parse_line() {\n",
            "    if let Some(result) = remainder_argument(\n",
            "        trimmed,\n",
            "        \"rename-list\",\n",
            "        \"saved list name\",\n",
            "        Command::RenameList,\n",
            "    ) {\n",
            "        return result;\n",
            "    }\n",
            "}\n",
        );
        assert_eq!(
            wire_commands_in(source).into_iter().collect::<Vec<_>>(),
            vec!["rename-list"]
        );
    }

    #[test]
    fn wire_commands_in_reads_a_remainder_command_split_across_lines() {
        let source = concat!(
            "pub fn parse_line(line: &str) -> Result<Command, String> {\n",
            "    if let Some(result) = remainder_argument(\n",
            "        trimmed,\n",
            "        \"rename-list\",\n",
            "        \"saved list name\",\n",
            "        Command::RenameList,\n",
            "    ) {\n",
            "        return result;\n",
            "    }\n",
            "}\n",
        );
        assert_eq!(
            wire_commands_in(source).into_iter().collect::<Vec<_>>(),
            vec!["rename-list"]
        );
    }

    #[test]
    fn wire_commands_in_reads_remainder_calls_wrapped_across_lines() {
        let source = concat!(
            "pub fn parse_line(line: &str) {\n",
            "    if let Some(result) = remainder_argument(\n",
            "        trimmed,\n",
            "        \"add-to-list\",\n",
            "        \"saved list name\",\n",
            "        Command::AddToList,\n",
            "    ) {\n",
            "        return result;\n",
            "    }\n",
            "    if let Some(result) = remainder_argument(trimmed,\n",
            "        \"rename-list\",\n",
            "        \"saved list name\",\n",
            "        Command::RenameList,\n",
            "    ) {\n",
            "        return result;\n",
            "    }\n",
            "}\n",
        );
        assert_eq!(
            wire_commands_in(source).into_iter().collect::<Vec<_>>(),
            vec!["add-to-list", "rename-list"]
        );
    }

    #[test]
    fn the_parser_and_wire_protocol_name_the_same_commands() {
        let mut parser = accepted();
        for local_only in ["--help", "--version"] {
            parser.remove(local_only);
        }
        let parser: BTreeSet<String> = parser
            .into_iter()
            .map(|flag| flag.trim_start_matches("--").to_string())
            .collect();
        let wire = wire_accepted();
        assert!(
            !wire.is_empty(),
            "the wire scan found no commands in src/ipc/protocol/parse.rs"
        );
        let flags_without_wire: Vec<String> = parser.difference(&wire).cloned().collect();
        assert!(
            flags_without_wire.is_empty(),
            "src/cli.rs accepts remote flags with no wire command: {flags_without_wire:?}"
        );
        let wire_without_flags: Vec<String> = wire.difference(&parser).cloned().collect();
        assert!(
            wire_without_flags.is_empty(),
            "src/ipc/protocol/parse.rs accepts commands with no CLI flag: {wire_without_flags:?}"
        );
    }

    #[test]
    fn the_parser_and_help_text_name_the_same_flags() {
        let accepted = accepted();
        assert!(
            !accepted.is_empty(),
            "the parser scan found no flags in src/cli.rs"
        );
        let help = flags_in(super::HELP_TEXT);
        let accepted_but_undocumented: Vec<String> = accepted.difference(&help).cloned().collect();
        assert!(
            accepted_but_undocumented.is_empty(),
            "src/cli.rs accepts flags the --help text does not list: {accepted_but_undocumented:?}"
        );
        let documented_but_unaccepted: Vec<String> = help.difference(&accepted).cloned().collect();
        assert!(
            documented_but_unaccepted.is_empty(),
            "the --help text lists flags src/cli.rs does not accept: {documented_but_unaccepted:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> CliAction {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn no_arguments_runs_the_player() {
        assert_eq!(run(&[]), CliAction::Run);
    }

    #[test]
    fn version_flags_print_the_version() {
        assert_eq!(run(&["--version"]), CliAction::PrintVersion);
        assert_eq!(run(&["-V"]), CliAction::PrintVersion);
    }

    #[test]
    fn help_flags_print_the_help() {
        assert_eq!(run(&["--help"]), CliAction::PrintHelp);
        assert_eq!(run(&["-h"]), CliAction::PrintHelp);
    }

    #[test]
    fn an_unknown_argument_is_unrecognized() {
        assert_eq!(run(&["--hlep"]), CliAction::Unrecognized("--hlep".into()));
        assert_eq!(
            run(&["song.mp3"]),
            CliAction::Unrecognized("song.mp3".into())
        );
    }

    #[test]
    fn a_second_argument_is_extra_not_unrecognized() {
        assert_eq!(
            run(&["--help", "--version"]),
            CliAction::ExtraArgument {
                flag: "--help".into(),
                extra: "--version".into(),
            }
        );
        assert_eq!(
            run(&["-V", "extra"]),
            CliAction::ExtraArgument {
                flag: "-V".into(),
                extra: "extra".into(),
            }
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_non_utf8_argument_is_reported_lossily() {
        use std::os::unix::ffi::OsStringExt;
        let arg = OsString::from_vec(vec![0x66, 0xff]);
        assert_eq!(
            parse([arg]),
            CliAction::Unrecognized("f\u{FFFD}".to_string())
        );
    }

    #[test]
    fn version_text_names_the_package_version() {
        assert_eq!(
            VERSION_TEXT,
            format!("nostalgia {}", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn remote_flags_parse_to_their_commands() {
        assert_eq!(run(&["--play"]), CliAction::Remote(Command::Play));
        assert_eq!(run(&["--pause"]), CliAction::Remote(Command::Pause));
        assert_eq!(run(&["--stop"]), CliAction::Remote(Command::Stop));
        assert_eq!(run(&["--fade-stop"]), CliAction::Remote(Command::FadeStop));
        assert_eq!(run(&["--next"]), CliAction::Remote(Command::Next));
        assert_eq!(run(&["--prev"]), CliAction::Remote(Command::Previous));
        assert_eq!(
            run(&["--next-album"]),
            CliAction::Remote(Command::NextAlbum)
        );
        assert_eq!(
            run(&["--prev-album"]),
            CliAction::Remote(Command::PreviousAlbum)
        );
        assert_eq!(
            run(&["--first-track"]),
            CliAction::Remote(Command::FirstTrack)
        );
        assert_eq!(
            run(&["--last-track"]),
            CliAction::Remote(Command::LastTrack)
        );
        assert_eq!(run(&["--back-10"]), CliAction::Remote(Command::BackTen));
        assert_eq!(
            run(&["--forward-10"]),
            CliAction::Remote(Command::ForwardTen)
        );
        assert_eq!(run(&["--back"]), CliAction::Remote(Command::Back));
        assert_eq!(
            run(&["--reload-library"]),
            CliAction::Remote(Command::ReloadLibrary)
        );
        assert_eq!(run(&["--shade"]), CliAction::Remote(Command::Shade));
        assert_eq!(run(&["--unshade"]), CliAction::Remote(Command::Unshade));
        assert_eq!(
            run(&["--playlist-window"]),
            CliAction::Remote(Command::PlaylistWindow)
        );
        assert_eq!(
            run(&["--visualization-window"]),
            CliAction::Remote(Command::VisualizationWindow)
        );
        assert_eq!(
            run(&["--equalizer"]),
            CliAction::Remote(Command::EqualizerPanel)
        );
        assert_eq!(
            run(&["--eq-processing"]),
            CliAction::Remote(Command::EqProcessing)
        );
        assert_eq!(run(&["--eq-auto"]), CliAction::Remote(Command::EqAuto));
        assert_eq!(
            run(&["--eq-preset", "Full Bass & Treble"]),
            CliAction::Remote(Command::EqPreset("Full Bass & Treble".to_string()))
        );
        assert_eq!(
            run(&["--rename-preset", "Fuzz Supreme"]),
            CliAction::Remote(Command::RenamePreset("Fuzz Supreme".to_string()))
        );
        assert_eq!(
            run(&["--reverse-browse"]),
            CliAction::Remote(Command::ReverseBrowse)
        );
        assert_eq!(
            run(&["--randomize-browse"]),
            CliAction::Remote(Command::RandomizeBrowse)
        );
        assert_eq!(
            run(&["--move-row-up"]),
            CliAction::Remote(Command::MoveRowUp)
        );
        assert_eq!(
            run(&["--move-row-down"]),
            CliAction::Remote(Command::MoveRowDown)
        );
        assert_eq!(
            run(&["--move-row-to-top"]),
            CliAction::Remote(Command::MoveRowToTop)
        );
        assert_eq!(
            run(&["--move-row-to-bottom"]),
            CliAction::Remote(Command::MoveRowToBottom)
        );
        assert_eq!(
            run(&["--move-list-up"]),
            CliAction::Remote(Command::MoveListUp)
        );
        assert_eq!(
            run(&["--move-list-down"]),
            CliAction::Remote(Command::MoveListDown)
        );
        assert_eq!(
            run(&["--delete-list"]),
            CliAction::Remote(Command::DeleteList)
        );
        assert_eq!(
            run(&["--rename-list", "Morning Drive"]),
            CliAction::Remote(Command::RenameList("Morning Drive".to_string()))
        );
        assert_eq!(
            run(&["--move-selection-up"]),
            CliAction::Remote(Command::MoveSelectionUp)
        );
        assert_eq!(
            run(&["--move-selection-down"]),
            CliAction::Remote(Command::MoveSelectionDown)
        );
        assert_eq!(
            run(&["--open-selected"]),
            CliAction::Remote(Command::OpenSelected)
        );
        assert_eq!(
            run(&["--open-browse-context"]),
            CliAction::Remote(Command::OpenBrowseContext)
        );
        assert_eq!(
            run(&["--scroll-top"]),
            CliAction::Remote(Command::ScrollTop)
        );
        assert_eq!(
            run(&["--scroll-bottom"]),
            CliAction::Remote(Command::ScrollBottom)
        );
        assert_eq!(
            run(&["--scroll-page-up"]),
            CliAction::Remote(Command::ScrollPageUp)
        );
        assert_eq!(
            run(&["--scroll-page-down"]),
            CliAction::Remote(Command::ScrollPageDown)
        );
        for name in ViewName::ALL {
            assert_eq!(
                run(&["--view", name.key()]),
                CliAction::Remote(Command::View(name)),
                "{}",
                name.key()
            );
        }
        assert_eq!(
            run(&["--library"]),
            CliAction::Remote(Command::LibraryPanel)
        );
        assert_eq!(run(&["--options"]), CliAction::Remote(Command::OptionsMenu));
        assert_eq!(run(&["--sort-menu"]), CliAction::Remote(Command::SortMenu));
        assert_eq!(run(&["--save-list"]), CliAction::Remote(Command::SaveList));
        assert_eq!(
            run(&["--save-list-as", "  Morning Drive  "]),
            CliAction::Remote(Command::SaveListAs("Morning Drive".to_string()))
        );
        assert_eq!(
            run(&["--save-preset"]),
            CliAction::Remote(Command::SavePreset)
        );
        assert_eq!(
            run(&["--delete-preset", "My Studio"]),
            CliAction::Remote(Command::DeletePreset("My Studio".to_string()))
        );
        assert_eq!(
            run(&["--remove-selected"]),
            CliAction::Remote(Command::RemoveSelected)
        );
        assert_eq!(run(&["--play-next"]), CliAction::Remote(Command::PlayNext));
        assert_eq!(
            run(&["--remove-all"]),
            CliAction::Remote(Command::RemoveAll)
        );
        assert_eq!(
            run(&["--remove-duplicates"]),
            CliAction::Remote(Command::RemoveDuplicates)
        );
        assert_eq!(run(&["--file-info"]), CliAction::Remote(Command::FileInfo));
        assert_eq!(
            run(&["--preferences"]),
            CliAction::Remote(Command::Preferences)
        );
        assert_eq!(run(&["--jump-time"]), CliAction::Remote(Command::JumpTime));
        assert_eq!(run(&["--jump-file"]), CliAction::Remote(Command::JumpFile));
        assert_eq!(run(&["--about"]), CliAction::Remote(Command::About));
        assert_eq!(run(&["--bookmarks"]), CliAction::Remote(Command::Bookmarks));
        assert_eq!(
            run(&["--bookmark", "https://radio.example/live"]),
            CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
        );
        assert_eq!(
            run(&["--delete-bookmark", "https://radio.example/live"]),
            CliAction::Remote(Command::DeleteBookmark(
                "https://radio.example/live".to_string()
            ))
        );
        assert_eq!(run(&["--repeat"]), CliAction::Remote(Command::Repeat));
        assert_eq!(run(&["--shuffle"]), CliAction::Remote(Command::Shuffle));
        assert_eq!(
            run(&["--stop-after-current"]),
            CliAction::Remote(Command::StopAfterCurrent)
        );
        assert_eq!(
            run(&["--manual-advance"]),
            CliAction::Remote(Command::ManualAdvance)
        );
        assert_eq!(
            run(&["--always-on-top"]),
            CliAction::Remote(Command::AlwaysOnTop)
        );
        assert_eq!(
            run(&["--time-display"]),
            CliAction::Remote(Command::TimeDisplay)
        );
        assert_eq!(
            run(&["--autoscroll"]),
            CliAction::Remote(Command::Autoscroll)
        );
        assert_eq!(run(&["--volume-up"]), CliAction::Remote(Command::VolumeUp));
        assert_eq!(
            run(&["--volume-down"]),
            CliAction::Remote(Command::VolumeDown)
        );
        assert_eq!(
            run(&["--balance-left"]),
            CliAction::Remote(Command::BalanceLeft)
        );
        assert_eq!(
            run(&["--balance-right"]),
            CliAction::Remote(Command::BalanceRight)
        );
        assert_eq!(run(&["--seek-back"]), CliAction::Remote(Command::SeekBack));
        assert_eq!(
            run(&["--seek-forward"]),
            CliAction::Remote(Command::SeekForward)
        );
        assert_eq!(
            run(&["--search", "echo"]),
            CliAction::Remote(Command::Search("echo".to_string()))
        );
        assert_eq!(
            run(&["--catalog-search", "catalog hit"]),
            CliAction::Remote(Command::CatalogSearch("catalog hit".to_string()))
        );
    }

    #[test]
    fn quit_flag_parses_to_the_quit_command() {
        assert_eq!(run(&["--quit"]), CliAction::Remote(Command::Quit));
    }

    #[test]
    fn volume_takes_a_whole_number_from_zero_to_one_hundred() {
        assert_eq!(
            run(&["--volume", "0"]),
            CliAction::Remote(Command::Volume(0))
        );
        assert_eq!(
            run(&["--volume", "100"]),
            CliAction::Remote(Command::Volume(100))
        );
        for value in ["101", "-1", "loud", "12.5"] {
            assert_eq!(
                run(&["--volume", value]),
                CliAction::VolumeArgument(Some(value.to_string())),
                "{value}"
            );
        }
        assert_eq!(run(&["--volume"]), CliAction::VolumeArgument(None));
    }

    #[test]
    fn balance_takes_a_whole_number_from_zero_to_one_hundred() {
        assert_eq!(
            run(&["--balance", "0"]),
            CliAction::Remote(Command::Balance(0))
        );
        assert_eq!(
            run(&["--balance", "50"]),
            CliAction::Remote(Command::Balance(50))
        );
        assert_eq!(
            run(&["--balance", "100"]),
            CliAction::Remote(Command::Balance(100))
        );
        for value in ["101", "255", "-1", "center", "12.5"] {
            assert_eq!(
                run(&["--balance", value]),
                CliAction::BalanceArgument(Some(value.to_string())),
                "{value}"
            );
        }
        assert_eq!(run(&["--balance"]), CliAction::BalanceArgument(None));
    }

    #[test]
    fn eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve() {
        assert_eq!(
            run(&["--eq-preamp", "-12"]),
            CliAction::Remote(Command::EqPreamp(-12))
        );
        assert_eq!(
            run(&["--eq-preamp", "0"]),
            CliAction::Remote(Command::EqPreamp(0))
        );
        assert_eq!(
            run(&["--eq-preamp", "12"]),
            CliAction::Remote(Command::EqPreamp(12))
        );
        for value in ["13", "-13", "loud", "3.5"] {
            assert_eq!(
                run(&["--eq-preamp", value]),
                CliAction::EqPreampArgument(Some(value.to_string())),
                "{value}"
            );
        }
        assert_eq!(run(&["--eq-preamp"]), CliAction::EqPreampArgument(None));
        assert_eq!(
            run(&["--eq-preamp", "3", "extra"]),
            CliAction::ExtraArgument {
                flag: "--eq-preamp".into(),
                extra: "extra".into(),
            }
        );
    }

    #[test]
    fn eq_band_takes_a_one_based_band_and_a_whole_number_of_decibels() {
        assert_eq!(
            run(&["--eq-band", "1", "-12"]),
            CliAction::Remote(Command::EqBand(0, -12))
        );
        assert_eq!(
            run(&["--eq-band", "4", "3"]),
            CliAction::Remote(Command::EqBand(3, 3))
        );
        assert_eq!(
            run(&["--eq-band", "10", "12"]),
            CliAction::Remote(Command::EqBand(9, 12))
        );
        for band in ["0", "11", "loud"] {
            assert_eq!(
                run(&["--eq-band", band, "3"]),
                CliAction::EqBandArgument(Some(band.to_string())),
                "{band}"
            );
        }
        for gain in ["13", "-13", "loud", "3.5"] {
            assert_eq!(
                run(&["--eq-band", "4", gain]),
                CliAction::EqBandArgument(Some(gain.to_string())),
                "{gain}"
            );
        }
        assert_eq!(run(&["--eq-band"]), CliAction::EqBandArgument(None));
        assert_eq!(run(&["--eq-band", "4"]), CliAction::EqBandArgument(None));
        assert_eq!(
            run(&["--eq-band", "4", "3", "extra"]),
            CliAction::ExtraArgument {
                flag: "--eq-band".into(),
                extra: "extra".into(),
            }
        );
    }

    #[test]
    fn eq_argument_texts_name_the_flag_and_the_range_in_two_lines() {
        let missing = eq_preamp_argument_text(&None);
        assert!(missing.contains("--eq-preamp"), "{missing}");
        assert!(missing.contains("-12 to 12"), "{missing}");
        assert_eq!(missing.lines().count(), 2);
        let refused = eq_preamp_argument_text(&Some("loud".to_string()));
        assert!(refused.contains("--eq-preamp"), "{refused}");
        assert!(refused.contains("-12 to 12"), "{refused}");
        assert!(refused.contains("\"loud\""), "{refused}");
        assert_eq!(refused.lines().count(), 2);

        let missing = eq_band_argument_text(&None);
        assert!(missing.contains("--eq-band"), "{missing}");
        assert!(missing.contains("1 to 10"), "{missing}");
        assert!(missing.contains("-12 to 12"), "{missing}");
        assert_eq!(missing.lines().count(), 2);
        let refused = eq_band_argument_text(&Some("loud".to_string()));
        assert!(refused.contains("--eq-band"), "{refused}");
        assert!(refused.contains("1 to 10"), "{refused}");
        assert!(refused.contains("-12 to 12"), "{refused}");
        assert!(refused.contains("\"loud\""), "{refused}");
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn seek_takes_a_non_negative_whole_number_of_seconds() {
        assert_eq!(run(&["--seek", "0"]), CliAction::Remote(Command::Seek(0)));
        assert_eq!(run(&["--seek", "42"]), CliAction::Remote(Command::Seek(42)));
        assert_eq!(
            run(&["--seek", "18446744073709551615"]),
            CliAction::Remote(Command::Seek(u64::MAX))
        );
        for value in ["1:35", "-1", "loud", "12.5"] {
            assert_eq!(
                run(&["--seek", value]),
                CliAction::SeekArgument(Some(value.to_string())),
                "{value}"
            );
        }
        assert_eq!(run(&["--seek"]), CliAction::SeekArgument(None));
    }

    #[test]
    fn fade_out_takes_a_whole_number_from_one_to_ten() {
        assert_eq!(
            run(&["--fade-out", "1"]),
            CliAction::Remote(Command::FadeOut(1))
        );
        assert_eq!(
            run(&["--fade-out", "5"]),
            CliAction::Remote(Command::FadeOut(5))
        );
        assert_eq!(
            run(&["--fade-out", "10"]),
            CliAction::Remote(Command::FadeOut(10))
        );
        for value in ["0", "11", "1.5", "soon", "256"] {
            assert_eq!(
                run(&["--fade-out", value]),
                CliAction::FadeOutArgument(Some(value.to_string())),
                "{value}"
            );
        }
        assert_eq!(run(&["--fade-out"]), CliAction::FadeOutArgument(None));
    }

    #[test]
    fn visualizer_takes_one_of_the_three_saved_mode_words() {
        assert_eq!(
            run(&["--visualizer", "spectrum"]),
            CliAction::Remote(Command::Visualizer(VisualizerMode::Spectrum))
        );
        assert_eq!(
            run(&["--visualizer", "scope"]),
            CliAction::Remote(Command::Visualizer(VisualizerMode::Scope))
        );
        assert_eq!(
            run(&["--visualizer", "off"]),
            CliAction::Remote(Command::Visualizer(VisualizerMode::Off))
        );
        for value in ["loud", "Spectrum", "spectrum,scope", ""] {
            assert_eq!(
                run(&["--visualizer", value]),
                CliAction::VisualizerArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
        assert_eq!(run(&["--visualizer"]), CliAction::VisualizerArgument(None));
    }

    #[test]
    fn view_takes_one_of_the_eight_root_names() {
        for name in ViewName::ALL {
            assert_eq!(
                run(&["--view", name.key()]),
                CliAction::Remote(Command::View(name)),
                "{}",
                name.key()
            );
        }
        for value in ["songs", "Genres", "all_songs", ""] {
            assert_eq!(
                run(&["--view", value]),
                CliAction::ViewArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
        assert_eq!(run(&["--view"]), CliAction::ViewArgument(None));
    }

    #[test]
    fn sort_flags_carry_the_field_and_direction() {
        for field in SortField::ALL {
            assert_eq!(
                run(&["--sort", field.key()]),
                CliAction::Remote(Command::Sort(field)),
                "{}",
                field.key()
            );
            assert_eq!(
                run(&["--sort-desc", field.key()]),
                CliAction::Remote(Command::SortDescending(field)),
                "{}",
                field.key()
            );
        }
        for flag in ["--sort", "--sort-desc"] {
            assert_eq!(
                run(&[flag]),
                CliAction::SortArgument {
                    flag: flag.to_string(),
                    value: None,
                }
            );
            for value in ["tempo", "Artist", "track-number", ""] {
                assert_eq!(
                    run(&[flag, value]),
                    CliAction::SortArgument {
                        flag: flag.to_string(),
                        value: Some(value.to_string()),
                    },
                    "{flag} {value:?}"
                );
            }
            assert_eq!(
                run(&[flag, "artist", "desc"]),
                CliAction::ExtraArgument {
                    flag: flag.to_string(),
                    extra: "desc".to_string(),
                }
            );
        }
    }

    #[test]
    fn sort_argument_text_names_the_flag_rule_and_the_typed_value() {
        for flag in ["--sort", "--sort-desc"] {
            let missing = sort_argument_text(flag, &None);
            assert!(missing.contains(flag), "{missing}");
            for word in ["name", "artist", "album", "track", "length", "year"] {
                assert!(missing.contains(word), "{missing}");
            }
            assert_eq!(missing.lines().count(), 2, "{missing}");
            let refused = sort_argument_text(flag, &Some("tempo".to_string()));
            assert!(refused.contains(flag), "{refused}");
            assert!(refused.contains("\"tempo\""), "{refused}");
            assert!(refused.contains("year"), "{refused}");
            assert_eq!(refused.lines().count(), 2, "{refused}");
        }
    }

    #[test]
    fn play_url_takes_one_non_empty_url() {
        assert_eq!(
            run(&["--play-url", "https://example.com/live.mp3"]),
            CliAction::Remote(Command::PlayUrl("https://example.com/live.mp3".to_string()))
        );
        assert_eq!(run(&["--play-url"]), CliAction::PlayUrlArgument(None));
        for value in ["", "   ", "\t"] {
            assert_eq!(
                run(&["--play-url", value]),
                CliAction::PlayUrlArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn delete_bookmark_takes_one_non_empty_url() {
        assert_eq!(
            run(&["--delete-bookmark", "  https://radio.example/live  "]),
            CliAction::Remote(Command::DeleteBookmark(
                "https://radio.example/live".to_string()
            ))
        );
        assert_eq!(
            run(&["--delete-bookmark"]),
            CliAction::DeleteBookmarkArgument(None)
        );
        for value in ["", "   ", "\t"] {
            assert_eq!(
                run(&["--delete-bookmark", value]),
                CliAction::DeleteBookmarkArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
        for value in [
            "https://radio.example/a\nb",
            "https://radio.example/a\rb",
            "https://radio.example/a\tb",
            "https://radio.example/a\u{7f}b",
        ] {
            assert_eq!(
                run(&["--delete-bookmark", value]),
                CliAction::DeleteBookmarkArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    // The listener's parser trims the URL off the wire line and echoes the
    // trimmed `ok`, so the client must build the command from the trimmed URL;
    // otherwise a padded URL plays but the client reports it as refused. Inner
    // spaces are part of the URL and survive.
    #[test]
    fn play_url_trims_surrounding_whitespace_from_the_url() {
        assert_eq!(
            run(&["--play-url", "  https://example.com/live.mp3  "]),
            CliAction::Remote(Command::PlayUrl("https://example.com/live.mp3".to_string()))
        );
        assert_eq!(
            run(&["--play-url", "\thttps://example.com/a b\t\n"]),
            CliAction::Remote(Command::PlayUrl("https://example.com/a b".to_string()))
        );
    }

    // The socket protocol carries one command per line, so a URL containing a
    // control character (a newline especially) cannot round-trip: the listener
    // would act on the part before the newline while the client compared the
    // whole URL with the echoed `ok` and reported the command refused.
    #[test]
    fn play_url_refuses_control_characters_inside_the_url() {
        for value in [
            "https://example.com/a\nb",
            "https://example.com/a\rb",
            "https://example.com/a\tb",
            "https://example.com/a\u{7f}b",
        ] {
            assert_eq!(
                run(&["--play-url", value]),
                CliAction::PlayUrlArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn bookmark_takes_one_non_blank_url_with_no_control_characters() {
        assert_eq!(
            run(&["--bookmark", "https://radio.example/live"]),
            CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
        );
        assert_eq!(run(&["--bookmark"]), CliAction::BookmarkArgument(None));
        for value in ["", "   ", "\t"] {
            assert_eq!(
                run(&["--bookmark", value]),
                CliAction::BookmarkArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
        assert_eq!(
            run(&["--bookmark", "  https://radio.example/live  "]),
            CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
        );
        for value in [
            "https://radio.example/a\nb",
            "https://radio.example/a\rb",
            "https://radio.example/a\tb",
            "https://radio.example/a\u{7f}b",
        ] {
            assert_eq!(
                run(&["--bookmark", value]),
                CliAction::BookmarkArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn eq_preset_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--eq-preset", "  Full Bass & Treble  "]),
            CliAction::Remote(Command::EqPreset("Full Bass & Treble".to_string()))
        );
        assert_eq!(
            run(&["--eq-preset", "rock"]),
            CliAction::Remote(Command::EqPreset("rock".to_string()))
        );
        assert_eq!(run(&["--eq-preset"]), CliAction::EqPresetArgument(None));
        for value in ["", "   ", "\t", "Rock\tPop", "Rock\nPop"] {
            assert_eq!(
                run(&["--eq-preset", value]),
                CliAction::EqPresetArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn rename_preset_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--rename-preset", "  Fuzz Supreme  "]),
            CliAction::Remote(Command::RenamePreset("Fuzz Supreme".to_string()))
        );
        assert_eq!(
            run(&["--rename-preset", "fuzz supreme"]),
            CliAction::Remote(Command::RenamePreset("fuzz supreme".to_string()))
        );
        assert_eq!(
            run(&["--rename-preset"]),
            CliAction::RenamePresetArgument(None)
        );
        for value in ["", "   ", "\t", "Fuzz\tSupreme", "Fuzz\nSupreme"] {
            assert_eq!(
                run(&["--rename-preset", value]),
                CliAction::RenamePresetArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn rename_preset_argument_text_names_the_rule_and_the_typed_value() {
        let missing = rename_preset_argument_text(&None);
        assert!(missing.contains("--rename-preset"));
        assert!(missing.contains("preset name"), "{missing}");
        let refused = rename_preset_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--rename-preset"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn eq_preset_argument_text_names_the_rule_and_the_typed_value() {
        let missing = eq_preset_argument_text(&None);
        assert!(missing.contains("--eq-preset"));
        assert!(missing.contains("preset name"), "{missing}");
        let refused = eq_preset_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--eq-preset"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn eq_bands_flag_takes_one_whole_db_value() {
        for gain in [-12, 0, 3, 12] {
            assert_eq!(
                run(&["--eq-bands", &gain.to_string()]),
                CliAction::Remote(Command::EqBands(gain)),
                "{gain}"
            );
        }
        for value in ["13", "-13", "1.5", "loud"] {
            assert_eq!(
                run(&["--eq-bands", value]),
                CliAction::EqBandsArgument(Some(value.to_string())),
                "{value}"
            );
        }
        assert_eq!(run(&["--eq-bands"]), CliAction::EqBandsArgument(None));
        assert_eq!(
            run(&["--eq-bands", "3", "extra"]),
            CliAction::ExtraArgument {
                flag: "--eq-bands".into(),
                extra: "extra".into(),
            }
        );
    }

    #[test]
    fn eq_bands_argument_text_names_the_rule_and_the_typed_value() {
        let missing = eq_bands_argument_text(&None);
        assert!(missing.contains("--eq-bands"));
        assert!(
            missing.contains("-12") && missing.contains("12"),
            "{missing}"
        );
        assert_eq!(missing.lines().count(), 2, "{missing}");
        let refused = eq_bands_argument_text(&Some("13".to_string()));
        assert!(refused.contains("--eq-bands"));
        assert!(refused.contains("\"13\""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn delete_preset_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--delete-preset", "  My Studio  "]),
            CliAction::Remote(Command::DeletePreset("My Studio".to_string()))
        );
        assert_eq!(
            run(&["--delete-preset", "My Studio?"]),
            CliAction::Remote(Command::DeletePreset("My Studio?".to_string()))
        );
        assert_eq!(
            run(&["--delete-preset"]),
            CliAction::DeletePresetArgument(None)
        );
        for value in ["", "   ", "\t", "My\tStudio", "My\nStudio"] {
            assert_eq!(
                run(&["--delete-preset", value]),
                CliAction::DeletePresetArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn delete_preset_argument_text_names_the_rule_and_the_typed_value() {
        let missing = delete_preset_argument_text(&None);
        assert!(missing.contains("--delete-preset"));
        assert!(missing.contains("preset name"), "{missing}");
        let refused = delete_preset_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--delete-preset"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn open_list_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--open-list", "  Morning Drive  "]),
            CliAction::Remote(Command::OpenList("Morning Drive".to_string()))
        );
        assert_eq!(
            run(&["--open-list", "Morning Drive?"]),
            CliAction::Remote(Command::OpenList("Morning Drive?".to_string()))
        );
        assert_eq!(run(&["--open-list"]), CliAction::OpenListArgument(None));
        for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
            assert_eq!(
                run(&["--open-list", value]),
                CliAction::OpenListArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn add_to_list_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--add-to-list", "  Morning Drive  "]),
            CliAction::Remote(Command::AddToList("Morning Drive".to_string()))
        );
        assert_eq!(
            run(&["--add-to-list", "Morning Drive?"]),
            CliAction::Remote(Command::AddToList("Morning Drive?".to_string()))
        );
        assert_eq!(run(&["--add-to-list"]), CliAction::AddToListArgument(None));
        for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
            assert_eq!(
                run(&["--add-to-list", value]),
                CliAction::AddToListArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn add_to_list_argument_text_names_the_rule_and_the_typed_value() {
        let missing = add_to_list_argument_text(&None);
        assert!(missing.contains("--add-to-list"));
        assert!(missing.contains("saved list name"), "{missing}");
        let refused = add_to_list_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--add-to-list"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn rename_list_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--rename-list", "  Commute  "]),
            CliAction::Remote(Command::RenameList("Commute".to_string()))
        );
        assert_eq!(
            run(&["--rename-list", "Evening Drive?"]),
            CliAction::Remote(Command::RenameList("Evening Drive?".to_string()))
        );
        assert_eq!(run(&["--rename-list"]), CliAction::RenameListArgument(None));
        for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
            assert_eq!(
                run(&["--rename-list", value]),
                CliAction::RenameListArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn rename_list_argument_text_names_the_rule_and_the_typed_value() {
        let missing = rename_list_argument_text(&None);
        assert!(missing.contains("--rename-list"));
        assert!(missing.contains("saved list name"), "{missing}");
        let refused = rename_list_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--rename-list"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn open_list_argument_text_names_the_rule_and_the_typed_value() {
        let missing = open_list_argument_text(&None);
        assert!(missing.contains("--open-list"));
        assert!(missing.contains("saved list name"), "{missing}");
        let refused = open_list_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--open-list"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn save_list_as_takes_one_non_blank_name() {
        assert_eq!(
            run(&["--save-list-as", "  Morning Drive  "]),
            CliAction::Remote(Command::SaveListAs("Morning Drive".to_string()))
        );
        assert_eq!(
            run(&["--save-list-as", "Morning Drive?"]),
            CliAction::Remote(Command::SaveListAs("Morning Drive?".to_string()))
        );
        assert_eq!(
            run(&["--save-list-as"]),
            CliAction::SaveListAsArgument(None)
        );
        for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
            assert_eq!(
                run(&["--save-list-as", value]),
                CliAction::SaveListAsArgument(Some(value.to_string())),
                "{value:?}"
            );
        }
    }

    #[test]
    fn save_list_as_argument_text_names_the_rule_and_the_typed_value() {
        let missing = save_list_as_argument_text(&None);
        assert!(missing.contains("--save-list-as"));
        assert!(missing.contains("saved list name"), "{missing}");
        let refused = save_list_as_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--save-list-as"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }

    #[test]
    fn search_flags_take_one_non_blank_query() {
        assert_eq!(
            run(&["--search", "  far away?  "]),
            CliAction::Remote(Command::Search("far away?".to_string()))
        );
        assert_eq!(
            run(&["--catalog-search", "  catalog hit"]),
            CliAction::Remote(Command::CatalogSearch("catalog hit".to_string()))
        );
        for flag in ["--search", "--catalog-search"] {
            assert_eq!(
                run(&[flag]),
                CliAction::SearchArgument {
                    flag: flag.to_string(),
                    value: None,
                }
            );
            for value in ["", "   ", "\t", "echo\tart", "echo\nart", "echo\u{7f}art"] {
                assert_eq!(
                    run(&[flag, value]),
                    CliAction::SearchArgument {
                        flag: flag.to_string(),
                        value: Some(value.to_string()),
                    },
                    "{flag} {value:?}"
                );
            }
        }
    }

    #[test]
    fn search_argument_text_names_the_flag_and_the_typed_value() {
        for flag in ["--search", "--catalog-search"] {
            let missing = search_argument_text(flag, &None);
            assert!(missing.contains(flag), "{missing}");
            assert!(missing.contains("needs a query"), "{missing}");
            let refused = search_argument_text(flag, &Some("   ".to_string()));
            assert!(refused.contains(flag), "{refused}");
            assert!(refused.contains("\"   \""), "{refused}");
            assert_eq!(refused.lines().count(), 2, "{refused}");
        }
    }

    #[test]
    fn view_argument_text_names_the_rule_and_the_typed_value() {
        let missing = view_argument_text(&None);
        assert!(missing.contains("--view"));
        assert!(missing.contains("all-songs"), "{missing}");
        assert!(missing.contains("composers"), "{missing}");
        let refused = view_argument_text(&Some("Genres".to_string()));
        assert!(refused.contains("\"Genres\""), "{refused}");
        assert!(refused.contains("all-songs"), "{refused}");
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn play_url_argument_text_names_the_rule_and_the_typed_value() {
        let missing = play_url_argument_text(&None);
        assert!(missing.contains("--play-url"));
        assert!(missing.contains("URL"));
        let refused = play_url_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--play-url"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn bookmark_argument_text_names_the_rule_and_the_typed_value() {
        let missing = bookmark_argument_text(&None);
        assert!(missing.contains("--bookmark"));
        assert!(missing.contains("URL"));
        let refused = bookmark_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--bookmark"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn delete_bookmark_argument_text_names_the_rule_and_the_typed_value() {
        let missing = delete_bookmark_argument_text(&None);
        assert!(missing.contains("--delete-bookmark"));
        assert!(missing.contains("URL"));
        let refused = delete_bookmark_argument_text(&Some("   ".to_string()));
        assert!(refused.contains("--delete-bookmark"));
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized() {
        assert_eq!(
            run(&["--rename-preset", "Fuzz Supreme", "extra"]),
            CliAction::ExtraArgument {
                flag: "--rename-preset".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--eq-processing", "on"]),
            CliAction::ExtraArgument {
                flag: "--eq-processing".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--eq-auto", "on"]),
            CliAction::ExtraArgument {
                flag: "--eq-auto".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--reverse-browse", "artists"]),
            CliAction::ExtraArgument {
                flag: "--reverse-browse".into(),
                extra: "artists".into(),
            }
        );
        assert_eq!(
            run(&["--randomize-browse", "now"]),
            CliAction::ExtraArgument {
                flag: "--randomize-browse".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-row-up", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-row-up".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-row-down", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-row-down".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-row-to-top", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-row-to-top".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-row-to-bottom", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-row-to-bottom".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-list-up", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-list-up".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-list-down", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-list-down".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--delete-list", "now"]),
            CliAction::ExtraArgument {
                flag: "--delete-list".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-selection-up", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-selection-up".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--move-selection-down", "now"]),
            CliAction::ExtraArgument {
                flag: "--move-selection-down".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--open-selected", "now"]),
            CliAction::ExtraArgument {
                flag: "--open-selected".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--open-browse-context", "now"]),
            CliAction::ExtraArgument {
                flag: "--open-browse-context".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--scroll-top", "now"]),
            CliAction::ExtraArgument {
                flag: "--scroll-top".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--scroll-bottom", "now"]),
            CliAction::ExtraArgument {
                flag: "--scroll-bottom".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--scroll-page-up", "now"]),
            CliAction::ExtraArgument {
                flag: "--scroll-page-up".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--scroll-page-down", "now"]),
            CliAction::ExtraArgument {
                flag: "--scroll-page-down".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--volume-up", "now"]),
            CliAction::ExtraArgument {
                flag: "--volume-up".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--volume-down", "now"]),
            CliAction::ExtraArgument {
                flag: "--volume-down".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--balance-left", "now"]),
            CliAction::ExtraArgument {
                flag: "--balance-left".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--balance-right", "now"]),
            CliAction::ExtraArgument {
                flag: "--balance-right".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--next", "now"]),
            CliAction::ExtraArgument {
                flag: "--next".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--volume", "50", "60"]),
            CliAction::ExtraArgument {
                flag: "--volume".into(),
                extra: "60".into(),
            }
        );
        assert_eq!(
            run(&["--seek", "42", "43"]),
            CliAction::ExtraArgument {
                flag: "--seek".into(),
                extra: "43".into(),
            }
        );
        assert_eq!(
            run(&["--fade-out", "3", "4"]),
            CliAction::ExtraArgument {
                flag: "--fade-out".into(),
                extra: "4".into(),
            }
        );
        assert_eq!(
            run(&["--seek-back", "5"]),
            CliAction::ExtraArgument {
                flag: "--seek-back".into(),
                extra: "5".into(),
            }
        );
        assert_eq!(
            run(&["--seek-forward", "5"]),
            CliAction::ExtraArgument {
                flag: "--seek-forward".into(),
                extra: "5".into(),
            }
        );
        assert_eq!(
            run(&["--back-10", "3"]),
            CliAction::ExtraArgument {
                flag: "--back-10".into(),
                extra: "3".into(),
            }
        );
        assert_eq!(
            run(&["--back", "artists"]),
            CliAction::ExtraArgument {
                flag: "--back".into(),
                extra: "artists".into(),
            }
        );
        assert_eq!(
            run(&["--reload-library", "now"]),
            CliAction::ExtraArgument {
                flag: "--reload-library".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--play-url", "https://example.com/live", "extra"]),
            CliAction::ExtraArgument {
                flag: "--play-url".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--bookmark", "https://radio.example/live", "extra"]),
            CliAction::ExtraArgument {
                flag: "--bookmark".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--open-list", "Morning Drive", "extra"]),
            CliAction::ExtraArgument {
                flag: "--open-list".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--rename-list", "Morning Drive", "extra"]),
            CliAction::ExtraArgument {
                flag: "--rename-list".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--delete-preset", "Rock", "extra"]),
            CliAction::ExtraArgument {
                flag: "--delete-preset".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--eq-preset", "Rock", "extra"]),
            CliAction::ExtraArgument {
                flag: "--eq-preset".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--add-to-list", "Morning Drive", "extra"]),
            CliAction::ExtraArgument {
                flag: "--add-to-list".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--search", "moon", "extra"]),
            CliAction::ExtraArgument {
                flag: "--search".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--catalog-search", "moon", "extra"]),
            CliAction::ExtraArgument {
                flag: "--catalog-search".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--visualizer", "scope", "extra"]),
            CliAction::ExtraArgument {
                flag: "--visualizer".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--view", "genres", "extra"]),
            CliAction::ExtraArgument {
                flag: "--view".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--balance", "50", "60"]),
            CliAction::ExtraArgument {
                flag: "--balance".into(),
                extra: "60".into(),
            }
        );
        assert_eq!(
            run(&["--repeat", "now"]),
            CliAction::ExtraArgument {
                flag: "--repeat".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--fade-stop", "now"]),
            CliAction::ExtraArgument {
                flag: "--fade-stop".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--first-track", "now"]),
            CliAction::ExtraArgument {
                flag: "--first-track".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--last-track", "now"]),
            CliAction::ExtraArgument {
                flag: "--last-track".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--equalizer", "on"]),
            CliAction::ExtraArgument {
                flag: "--equalizer".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--library", "on"]),
            CliAction::ExtraArgument {
                flag: "--library".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--options", "on"]),
            CliAction::ExtraArgument {
                flag: "--options".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--sort-menu", "now"]),
            CliAction::ExtraArgument {
                flag: "--sort-menu".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--save-list", "now"]),
            CliAction::ExtraArgument {
                flag: "--save-list".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--save-list-as", "Morning Drive", "extra"]),
            CliAction::ExtraArgument {
                flag: "--save-list-as".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--save-preset", "now"]),
            CliAction::ExtraArgument {
                flag: "--save-preset".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--remove-selected", "now"]),
            CliAction::ExtraArgument {
                flag: "--remove-selected".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--play-next", "now"]),
            CliAction::ExtraArgument {
                flag: "--play-next".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--remove-all", "now"]),
            CliAction::ExtraArgument {
                flag: "--remove-all".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--remove-duplicates", "now"]),
            CliAction::ExtraArgument {
                flag: "--remove-duplicates".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--file-info", "now"]),
            CliAction::ExtraArgument {
                flag: "--file-info".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--preferences", "now"]),
            CliAction::ExtraArgument {
                flag: "--preferences".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--jump-time", "now"]),
            CliAction::ExtraArgument {
                flag: "--jump-time".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--jump-file", "now"]),
            CliAction::ExtraArgument {
                flag: "--jump-file".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--about", "now"]),
            CliAction::ExtraArgument {
                flag: "--about".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--bookmarks", "now"]),
            CliAction::ExtraArgument {
                flag: "--bookmarks".into(),
                extra: "now".into(),
            }
        );
        assert_eq!(
            run(&["--delete-bookmark", "https://radio.example/live", "extra"]),
            CliAction::ExtraArgument {
                flag: "--delete-bookmark".into(),
                extra: "extra".into(),
            }
        );
        assert_eq!(
            run(&["--stop-after-current", "on"]),
            CliAction::ExtraArgument {
                flag: "--stop-after-current".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--time-display", "remaining"]),
            CliAction::ExtraArgument {
                flag: "--time-display".into(),
                extra: "remaining".into(),
            }
        );
        assert_eq!(
            run(&["--autoscroll", "on"]),
            CliAction::ExtraArgument {
                flag: "--autoscroll".into(),
                extra: "on".into(),
            }
        );
        assert_eq!(
            run(&["--quit", "now"]),
            CliAction::ExtraArgument {
                flag: "--quit".into(),
                extra: "now".into(),
            }
        );
    }

    #[test]
    fn volume_argument_text_names_the_rule_and_the_typed_value() {
        let missing = volume_argument_text(&None);
        assert!(missing.contains("--volume"));
        assert!(missing.contains("0 to 100"));
        let refused = volume_argument_text(&Some("101".to_string()));
        assert!(refused.contains("\"101\""), "{refused}");
        assert!(refused.contains("0 to 100"));
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn balance_argument_text_names_the_rule_and_the_typed_value() {
        let missing = balance_argument_text(&None);
        assert!(missing.contains("--balance"));
        assert!(missing.contains("0 to 100"));
        let refused = balance_argument_text(&Some("101".to_string()));
        assert!(refused.contains("\"101\""), "{refused}");
        assert!(refused.contains("0 to 100"));
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn seek_argument_text_names_the_rule_and_the_typed_value() {
        let missing = seek_argument_text(&None);
        assert!(missing.contains("--seek"));
        assert!(missing.contains("whole number of seconds"));
        let refused = seek_argument_text(&Some("1:35".to_string()));
        assert!(refused.contains("\"1:35\""), "{refused}");
        assert!(refused.contains("whole number of seconds"));
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn fade_out_argument_text_names_the_rule_and_the_typed_value() {
        let missing = fade_out_argument_text(&None);
        assert!(missing.contains("--fade-out"));
        assert!(missing.contains("1 to 10"));
        let refused = fade_out_argument_text(&Some("11".to_string()));
        assert!(refused.contains("\"11\""), "{refused}");
        assert!(refused.contains("1 to 10"));
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn visualizer_argument_text_names_the_rule_and_the_typed_value() {
        let missing = visualizer_argument_text(&None);
        assert!(missing.contains("--visualizer"));
        assert!(missing.contains("spectrum, scope, or off"), "{missing}");
        let refused = visualizer_argument_text(&Some("loud".to_string()));
        assert!(refused.contains("\"loud\""), "{refused}");
        assert!(refused.contains("spectrum, scope, or off"), "{refused}");
        assert_eq!(refused.lines().count(), 2);
    }

    #[test]
    fn help_text_names_every_flag_and_variable() {
        // The long flags are checked against the parser's own match arms by
        // `inventory::the_parser_and_help_text_name_the_same_flags`; this
        // pins the spellings that are not `--long` flags and the environment
        // variables, which that scan does not cover.
        for needle in [
            "-h",
            "-V",
            "--bookmark",
            "APPLE_MUSIC_DEVELOPER_TOKEN",
            "NOSTALGIA_SETTINGS_PATH",
        ] {
            assert!(HELP_TEXT.contains(needle), "{needle}");
        }
    }

    #[test]
    fn unrecognized_text_names_the_argument_and_help() {
        let text = unrecognized_text("--bogus");
        assert!(text.contains("--bogus"));
        assert!(text.contains("nostalgia --help"));
    }

    // The flag the parser recognized must not be called unrecognized: the
    // message names the extra argument as the problem and quotes the flag as
    // typed, so `--versio` after `--help` is the word the reader fixes. The
    // extra argument is escaped by the same `Debug` rule, and the message
    // stays two lines.
    #[test]
    fn extra_argument_text_names_the_extra_argument_and_the_flag() {
        let text = extra_argument_text("--help", "--versio");
        assert!(text.contains("unexpected argument \"--versio\""), "{text}");
        assert!(text.contains("after \"--help\""), "{text}");
        assert!(!text.contains("unrecognized"), "{text}");
        assert!(text.contains("nostalgia --help"));
        let escaped = extra_argument_text("-V", "a\u{1b}b\n");
        assert!(!escaped.contains('\u{1b}'));
        assert_eq!(escaped.lines().count(), 2);
    }

    // An argument echoing to the terminal is escaped like the play path's
    // track id: a control character must not land in the stream raw, so a
    // newline cannot forge a second output line and an escape sequence
    // cannot rewrite the terminal's state. A Unicode format character
    // (`\u{202e}`) is escaped too, as `char::is_control` never fires on the
    // `Cf` category. The message stays two lines, and no raw byte escapes.
    #[test]
    fn unrecognized_text_escapes_control_and_format_characters() {
        let text = unrecognized_text("evil\u{1b}]0;pwnd\u{7}\na \u{202e}b");
        assert!(!text.contains('\u{1b}'));
        assert!(!text.contains('\u{7}'));
        assert!(!text.contains('\u{202e}'));
        // The only newline is the one between the error line and the Try
        // line, so the argument's own newline cannot forge an extra line.
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains("nostalgia --help"));
    }
}
