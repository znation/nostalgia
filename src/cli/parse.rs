//! Parses the command line: the flag-to-action map and the builders for
//! flags that take an argument.

use std::ffi::OsString;

use crate::equalizer::{BAND_COUNT, GAIN_MAX_DB, GAIN_MIN_DB};
use crate::ipc::{Command, SortField, ViewName};
use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, VisualizerMode};

use super::{CliAction, EqBandProblem, SeekProblem};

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
        "--settings-path" => CliAction::PrintSettingsPath,
        "--print-lists" => CliAction::PrintLists,
        "--print-list" => return print_list_action(&first, args),
        "--print-bookmarks" => CliAction::PrintBookmarks,
        "--print-recently-played" => CliAction::PrintRecentlyPlayed,
        "--print-notes" => CliAction::PrintNotes,
        "--print-list-remotes" => CliAction::PrintListRemotes,
        "--print-resume-positions" => CliAction::PrintResumePositions,
        "--print-keys" => CliAction::PrintKeys,
        "--print-eq" => CliAction::PrintEq,
        "--print-eq-presets" => CliAction::PrintEqPresets,
        "--print-preset" => return print_preset_action(&first, args),
        "--print-views" => CliAction::PrintViews,
        "--print-sort-fields" => CliAction::PrintSortFields,
        "--print-visualizers" => CliAction::PrintVisualizers,
        "--print-title-format" => CliAction::PrintTitleFormat,
        "--print-skin" => CliAction::PrintSkin,
        "--print-devices" => CliAction::PrintDevices,
        "--print-fade-out" => CliAction::PrintFadeOut,
        "--print-output-device" => CliAction::PrintOutputDevice,
        "--print-volume" => CliAction::PrintVolume,
        "--print-balance" => CliAction::PrintBalance,
        "--print-repeat" => CliAction::PrintRepeat,
        "--print-shuffle" => CliAction::PrintShuffle,
        "--print-always-on-top" => CliAction::PrintAlwaysOnTop,
        "--print-manual-advance" => CliAction::PrintManualAdvance,
        "--print-autoscroll" => CliAction::PrintAutoscroll,
        "--print-time-display" => CliAction::PrintTimeDisplay,
        "--print-shade" => CliAction::PrintShade,
        "--print-playlist-window" => CliAction::PrintPlaylistWindow,
        "--print-playlist-window-shade" => CliAction::PrintPlaylistWindowShade,
        "--print-visualization-window" => CliAction::PrintVisualizationWindow,
        "--print-eq-panel" => CliAction::PrintEqPanel,
        "--print-library-panel" => CliAction::PrintLibraryPanel,
        "--print-visualizer-mode" => CliAction::PrintVisualizerMode,
        "--print-library-view" => CliAction::PrintLibraryView,
        "--print-current-track" => CliAction::PrintCurrentTrack,
        "--print-last-play-url" => CliAction::PrintLastPlayUrl,
        "--print-window-position" => CliAction::PrintWindowPosition,
        "--print-playlist-window-position" => CliAction::PrintPlaylistWindowPosition,
        "--print-visualization-window-position" => CliAction::PrintVisualizationWindowPosition,
        "--print-playlist-window-size" => CliAction::PrintPlaylistWindowSize,
        "--print-visualization-window-size" => CliAction::PrintVisualizationWindowSize,
        "--print-actions" => CliAction::PrintActions,
        "--print-signed-in" => CliAction::PrintSignedIn,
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
        "--now-playing" => CliAction::Remote(Command::NowPlaying),
        "--clear-search" => CliAction::Remote(Command::ClearSearch),
        "--reload-library" => CliAction::Remote(Command::ReloadLibrary),
        "--clear-cache" => CliAction::Remote(Command::ClearCache),
        "--shade" => CliAction::Remote(Command::Shade),
        "--unshade" => CliAction::Remote(Command::Unshade),
        "--playlist-window" => CliAction::Remote(Command::PlaylistWindow),
        "--playlist-window-shade" => CliAction::Remote(Command::PlaylistWindowShade),
        "--playlist-window-unshade" => CliAction::Remote(Command::PlaylistWindowUnshade),
        "--visualization-window" => CliAction::Remote(Command::VisualizationWindow),
        "--visualization-fullscreen" => CliAction::Remote(Command::VisualizationFullscreen),
        "--visualization-windowed" => CliAction::Remote(Command::VisualizationWindowed),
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
        "--move-list-to-top" => CliAction::Remote(Command::MoveListToTop),
        "--move-list-to-bottom" => CliAction::Remote(Command::MoveListToBottom),
        "--delete-list" => CliAction::Remote(Command::DeleteList),
        "--move-selection-up" => CliAction::Remote(Command::MoveSelectionUp),
        "--move-selection-down" => CliAction::Remote(Command::MoveSelectionDown),
        "--open-selected" => CliAction::Remote(Command::OpenSelected),
        "--open-browse-context" => CliAction::Remote(Command::OpenBrowseContext),
        "--dismiss" => CliAction::Remote(Command::Dismiss),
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
        "--save-preset-as" => return save_preset_as_action(&first, args),
        "--delete-preset" => return delete_preset_action(&first, args),
        "--remove-selected" => CliAction::Remote(Command::RemoveSelected),
        "--play-album" => CliAction::Remote(Command::PlayAlbum),
        "--play-artist" => CliAction::Remote(Command::PlayArtist),
        "--play-group" => CliAction::Remote(Command::PlayGroup),
        "--play-next" => CliAction::Remote(Command::PlayNext),
        "--remove-all" => CliAction::Remote(Command::RemoveAll),
        "--remove-duplicates" => CliAction::Remote(Command::RemoveDuplicates),
        "--crop" => CliAction::Remote(Command::Crop),
        "--file-info" => CliAction::Remote(Command::FileInfo),
        "--set-note" => return set_note_action(&first, args),
        "--clear-note" => CliAction::Remote(Command::ClearNote),
        "--set-title-format" => return set_title_format_action(&first, args),
        "--clear-title-format" => CliAction::Remote(Command::ClearTitleFormat),
        "--set-output-device" => return set_output_device_action(&first, args),
        "--clear-output-device" => CliAction::Remote(Command::ClearOutputDevice),
        "--set-skin" => return set_skin_action(&first, args),
        "--export-list" => return export_list_action(&first, args),
        "--import-list" => return import_list_action(&first, args),
        "--clear-skin" => CliAction::Remote(Command::ClearSkin),
        "--preferences" => CliAction::Remote(Command::Preferences),
        "--sign-out" => CliAction::Remote(Command::SignOut),
        "--jump-time" => CliAction::Remote(Command::JumpTime),
        "--jump-file" => CliAction::Remote(Command::JumpFile),
        "--about" => CliAction::Remote(Command::About),
        "--bookmarks" => CliAction::Remote(Command::Bookmarks),
        "--clear-bookmarks" => CliAction::Remote(Command::ClearBookmarks),
        "--reset-keys" => CliAction::Remote(Command::ResetKeys),
        "--set-key" => return set_key_action(&first, args),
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
        "--select-row" => return select_row_action(&first, args),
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
        "--play-list" => return play_list_action(&first, args),
        "--add-to-list" => return add_to_list_action(&first, args),
        "--add-current-to-list" => return add_current_to_list_action(&first, args),
        "--add-all-to-list" => return add_all_to_list_action(&first, args),
        "--add-album-to-list" => return add_album_to_list_action(&first, args),
        "--add-artist-to-list" => return add_artist_to_list_action(&first, args),
        "--add-list-to-list" => return add_list_to_list_action(&first, args),
        "--add-group-to-list" => return add_group_to_list_action(&first, args),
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

/// Parses a required number after `flag`, checks it with `in_bounds`, then
/// applies the same extra-argument guard every flag reports. `invalid` names
/// the flag's own argument error and `command` wraps an accepted number. The
/// single-value numeric flags share this skeleton, the number twin of
/// [`free_text_action`].
fn number_action<T>(
    flag: &str,
    mut args: impl Iterator<Item = OsString>,
    invalid: impl FnOnce(Option<String>) -> CliAction,
    in_bounds: impl FnOnce(&T) -> bool,
    command: impl FnOnce(T) -> Command,
) -> CliAction
where
    T: std::str::FromStr,
{
    let Some(value) = args.next() else {
        return invalid(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Ok(number) = value.parse::<T>() else {
        return invalid(Some(value));
    };
    if !in_bounds(&number) {
        return invalid(Some(value));
    }
    extra_or(flag, args, CliAction::Remote(command(number)))
}

/// Parses a required word after `flag`, maps it with `from_key`, then applies
/// the same extra-argument guard every flag reports. `invalid` names the flag's
/// own argument error and `command` wraps an accepted word. The single-value
/// word flags share this skeleton, the word twin of [`number_action`].
fn word_action<T>(
    flag: &str,
    mut args: impl Iterator<Item = OsString>,
    invalid: impl FnOnce(Option<String>) -> CliAction,
    from_key: impl FnOnce(&str) -> Option<T>,
    command: impl FnOnce(T) -> Command,
) -> CliAction {
    let Some(value) = args.next() else {
        return invalid(None);
    };
    let value = value.to_string_lossy().into_owned();
    let Some(word) = from_key(&value) else {
        return invalid(Some(value));
    };
    extra_or(flag, args, CliAction::Remote(command(word)))
}

/// Parses a required whole-number level from 0 to 100 after `flag`, then the
/// same extra-argument guard every flag reports. `invalid` names the flag's
/// own argument error and `command` wraps an accepted level.
fn level_action(
    flag: &str,
    args: impl Iterator<Item = OsString>,
    invalid: fn(Option<String>) -> CliAction,
    command: fn(u8) -> Command,
) -> CliAction {
    number_action(flag, args, invalid, |level: &u8| *level <= 100, command)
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
fn eq_preamp_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    number_action(
        flag,
        args,
        CliAction::EqPreampArgument,
        |gain: &i8| (GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(*gain)),
        Command::EqPreamp,
    )
}

/// Parses `--eq-band` and the two arguments after it: a one-based band number
/// from 1 to [`BAND_COUNT`] followed by a whole number of decibels from -12 to
/// 12 is a [`CliAction::Remote`] band command storing the zero-based slider
/// index, a missing value or an unusable one is
/// [`CliAction::EqBandArgument`] naming which part failed, and an argument
/// after the gain is the same extra-argument error every other flag reports.
fn eq_band_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(band_value) = args.next() else {
        return CliAction::EqBandArgument(EqBandProblem::Band(None));
    };
    let band_value = band_value.to_string_lossy().into_owned();
    let Ok(band) = band_value.parse::<usize>() else {
        return CliAction::EqBandArgument(EqBandProblem::Band(Some(band_value)));
    };
    if !(1..=BAND_COUNT).contains(&band) {
        return CliAction::EqBandArgument(EqBandProblem::Band(Some(band_value)));
    }
    let Some(gain_value) = args.next() else {
        return CliAction::EqBandArgument(EqBandProblem::Gain(None));
    };
    let gain_value = gain_value.to_string_lossy().into_owned();
    let Ok(gain) = gain_value.parse::<i8>() else {
        return CliAction::EqBandArgument(EqBandProblem::Gain(Some(gain_value)));
    };
    if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
        return CliAction::EqBandArgument(EqBandProblem::Gain(Some(gain_value)));
    }
    extra_or(
        flag,
        args,
        CliAction::Remote(Command::EqBand(band - 1, gain)),
    )
}

/// Parses `--eq-bands` and the argument after it: a whole number of decibels
/// from [`GAIN_MIN_DB`] to [`GAIN_MAX_DB`] is a [`CliAction::Remote`] all-bands
/// command, a missing or unusable gain is [`CliAction::EqBandsArgument`], and
/// an argument after the gain is the same extra-argument error every other
/// flag reports.
fn eq_bands_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    number_action(
        flag,
        args,
        CliAction::EqBandsArgument,
        |gain: &i8| (GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(*gain)),
        Command::EqBands,
    )
}

/// Parses `--seek` and the argument after it: a non-negative whole number of
/// seconds is a [`CliAction::Remote`] seek command, a missing or unusable
/// position is [`CliAction::SeekArgument`], and an argument after the position
/// is the same extra-argument error every other flag reports.
fn seek_action(flag: &str, mut args: impl Iterator<Item = OsString>) -> CliAction {
    let Some(value) = args.next() else {
        return CliAction::SeekArgument(SeekProblem::Missing);
    };
    let value = value.to_string_lossy().into_owned();
    // Rust's integer parser accepts a leading `+`; keep that accepted form,
    // then separate a value that is not a whole number from a whole number
    // too large for the command's `u64` position. Parsing the digits directly
    // means an arbitrarily long digit string reports "too large" rather than
    // the false "not a whole number".
    let digits = value.strip_prefix('+').unwrap_or(&value);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return CliAction::SeekArgument(SeekProblem::NotWhole(value));
    }
    let Ok(seconds) = digits.parse::<u64>() else {
        return CliAction::SeekArgument(SeekProblem::TooLarge(value));
    };
    extra_or(flag, args, CliAction::Remote(Command::Seek(seconds)))
}

/// Parses `--select-row` and the argument after it: a whole number from 1 up
/// is a [`CliAction::Remote`] select-row command, a missing, zero, or
/// unparsable row is [`CliAction::SelectRowArgument`], and an argument after
/// the row is the same extra-argument error every other flag reports.
fn select_row_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    number_action(
        flag,
        args,
        CliAction::SelectRowArgument,
        |row: &usize| *row != 0,
        Command::SelectRow,
    )
}

/// Parses `--fade-out` and the argument after it: a whole number of seconds
/// from [`MIN_FADE_OUT_SECS`] to [`MAX_FADE_OUT_SECS`] is a
/// [`CliAction::Remote`] fade-out command, a missing or unusable length is
/// [`CliAction::FadeOutArgument`], and an argument after the length is the
/// same extra-argument error every other flag reports.
fn fade_out_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    number_action(
        flag,
        args,
        CliAction::FadeOutArgument,
        |seconds: &u8| (MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(seconds),
        Command::FadeOut,
    )
}

/// Parses `--visualizer` and the argument after it: one of the three saved
/// mode words is a [`CliAction::Remote`] visualizer command, a missing or
/// unusable word is [`CliAction::VisualizerArgument`], and an argument after
/// the word is the same extra-argument error every other flag reports.
fn visualizer_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    word_action(
        flag,
        args,
        CliAction::VisualizerArgument,
        VisualizerMode::from_key,
        Command::Visualizer,
    )
}

/// Parses `--view` and the argument after it: one of the eight root-view
/// words is a [`CliAction::Remote`] view command, a missing or unusable name
/// is [`CliAction::ViewArgument`], and an argument after the name is the same
/// extra-argument error every other flag reports.
fn view_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    word_action(
        flag,
        args,
        CliAction::ViewArgument,
        ViewName::from_key,
        Command::View,
    )
}

/// Parses `--sort` and `--sort-desc` and the argument after each: one of the
/// six field words is a [`CliAction::Remote`] sort command in the direction the
/// flag names, a missing or unusable field is [`CliAction::SortArgument`], and
/// an argument after the field is the same extra-argument error every other
/// flag reports.
fn sort_action(
    flag: &str,
    args: impl Iterator<Item = OsString>,
    command: fn(SortField) -> Command,
) -> CliAction {
    word_action(
        flag,
        args,
        |value| CliAction::SortArgument {
            flag: flag.to_string(),
            value,
        },
        SortField::from_key,
        command,
    )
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

/// Parses a flag's trimmed whole-remainder argument, then the same
/// extra-argument guard every flag reports. `invalid` names the flag's own
/// argument error and `command` wraps the accepted value, the free-text twin
/// of [`level_action`]: [`trimmed_remote_argument`] has already trimmed the
/// value and refused a blank or control-bearing one.
fn free_text_action(
    flag: &str,
    mut args: impl Iterator<Item = OsString>,
    invalid: impl FnOnce(Option<String>) -> CliAction,
    command: impl FnOnce(String) -> Command,
) -> CliAction {
    let value = match trimmed_remote_argument(&mut args) {
        Ok(value) => value,
        Err(value) => return invalid(value),
    };
    extra_or(flag, args, CliAction::Remote(command(value)))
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
fn play_url_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::PlayUrlArgument, Command::PlayUrl)
}

/// Parses `--bookmark` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] bookmark command carrying the
/// URL with its surrounding whitespace trimmed, a missing, whitespace-only, or
/// control-character-bearing value is [`CliAction::BookmarkArgument`], and an
/// argument after the URL is the same extra-argument error every other flag
/// reports. The trim matches the socket parser and the shared save core, both
/// of which trim, so the listener's `ok` echo names the same URL the client
/// sent.
fn bookmark_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::BookmarkArgument, Command::Bookmark)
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
fn delete_bookmark_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::DeleteBookmarkArgument,
        Command::DeleteBookmark,
    )
}

/// Parses `--open-list` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] open-list command carrying the
/// saved list name with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::OpenListArgument`], and an argument after the name is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser and the saved-list lookup, both of which trim, so the listener's
/// `ok` echo names the same name the client sent.
fn open_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::OpenListArgument, Command::OpenList)
}

/// Parses `--print-list` and the argument after it: like [`open_list_action`],
/// a non-blank value with no control character is accepted with its surrounding
/// whitespace trimmed — the saved-list lookup's own rule — but the name never
/// rides the wire: [`CliAction::PrintList`] carries it for the read-only
/// settings load in `src/cli/dispatch.rs`, a missing, whitespace-only, or
/// control-character-bearing value is [`CliAction::PrintListArgument`], and an
/// argument after the name is the same extra-argument error every other flag
/// reports.
fn print_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    let mut args = args;
    let value = match trimmed_remote_argument(&mut args) {
        Ok(value) => value,
        Err(value) => return CliAction::PrintListArgument(value),
    };
    extra_or(flag, args, CliAction::PrintList(value))
}

/// Parses `--print-preset` and the argument after it: like [`print_list_action`],
/// a non-blank value with no control character is accepted with its surrounding
/// whitespace trimmed — the saved-custom lookup's own rule — but the name never
/// rides the wire: [`CliAction::PrintPreset`] carries it for the read-only
/// settings load in `src/cli/dispatch.rs`, a missing, whitespace-only, or
/// control-character-bearing value is [`CliAction::PrintPresetArgument`], and an
/// argument after the name is the same extra-argument error every other flag
/// reports.
fn print_preset_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    let mut args = args;
    let value = match trimmed_remote_argument(&mut args) {
        Ok(value) => value,
        Err(value) => return CliAction::PrintPresetArgument(value),
    };
    extra_or(flag, args, CliAction::PrintPreset(value))
}

/// Parses `--play-list` and the argument after it: like [`open_list_action`],
/// the trimmed name must be non-blank and free of control characters and it
/// rides the wire as the `play-list` command's whole remainder, so the
/// listener's `ok` echo names the same name. Unlike `--open-list`, the player
/// starts the list's first song once its ids resolve.
fn play_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::PlayListArgument, Command::PlayList)
}

/// Parses `--set-note` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] set-note command carrying the
/// note text with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::SetNoteArgument`], and an argument after the note is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser and the note write, both of which trim, so the listener's `ok` echo
/// names the same note the client sent.
fn set_note_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::SetNoteArgument, Command::SetNote)
}

/// Parses `--set-key` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] set-key command carrying the
/// `action=keysym` pair with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::SetKeyArgument`], and an argument after the pair is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser and the remote handler, both of which trim the pair's sides, so the
/// listener's `ok` echo names the same pair the client sent; the pair's own
/// rules — no `=`, a blank side, an unknown action, a malformed keysym, a
/// claimed chord — are refused before the socket in `src/cli/remote.rs`.
fn set_key_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::SetKeyArgument, Command::SetKey)
}

/// Parses `--set-title-format` and the argument after it: a non-blank value
/// with no control character is a [`CliAction::Remote`] set-title-format
/// command carrying the format with its surrounding whitespace trimmed, a
/// missing, whitespace-only, or control-character-bearing value is
/// [`CliAction::SetTitleFormatArgument`], and an argument after the format is
/// the same extra-argument error every other flag reports. The trim matches the
/// socket parser and the Preferences title submit, both of which trim, so the
/// listener's `ok` echo names the same format the client sent.
fn set_title_format_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::SetTitleFormatArgument,
        Command::SetTitleFormat,
    )
}

/// Parses `--set-output-device` and the argument after it: a non-blank value
/// with no control character is a [`CliAction::Remote`] set-output-device
/// command carrying the device name with its surrounding whitespace trimmed, a
/// missing, whitespace-only, or control-character-bearing value is
/// [`CliAction::SetOutputDeviceArgument`], and an argument after the name is
/// the same extra-argument error every other flag reports. The trim matches
/// the socket parser and the remote handler, both of which also trim and keep
/// internal spaces, so the listener's `ok` echo names the same device the
/// client sent.
fn set_output_device_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::SetOutputDeviceArgument,
        Command::SetOutputDevice,
    )
}

/// Parses `--set-skin` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] set-skin command carrying the
/// pack path with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::SetSkinArgument`], and an argument after the path is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser, so the listener's `ok` echo names the same path the client sent;
/// `main` reads and decodes the pack and canonicalizes the path before it
/// connects.
fn set_skin_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::SetSkinArgument, Command::SetSkin)
}

/// Parses `--export-list` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] export-list command carrying
/// the list file path with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::ExportListArgument`], and an argument after the path is the
/// same extra-argument error every other flag reports. The trim matches the
/// socket parser, so the listener's `ok` echo names the same path the client
/// sent; the player writes the file, so nothing is canonicalized here.
fn export_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::ExportListArgument,
        Command::ExportList,
    )
}

/// Parses `--import-list` and the argument after it: the same rule as
/// [`export_list_action`]'s, with a missing, whitespace-only, or
/// control-character-bearing value as [`CliAction::ImportListArgument`]; the
/// player reads the file, so nothing is canonicalized here.
fn import_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::ImportListArgument,
        Command::ImportList,
    )
}

/// Parses `--save-list-as` and the argument after it, with the same shape and
/// rules as [`open_list_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `save-list-as`
/// command's whole remainder, so the listener's `ok` echo names the same name.
fn save_list_as_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::SaveListAsArgument,
        Command::SaveListAs,
    )
}

/// Parses `--delete-preset` and the argument after it: a non-blank value with
/// no control character is a [`CliAction::Remote`] delete-preset command
/// carrying the preset name with its surrounding whitespace trimmed, a
/// missing, whitespace-only, or control-character-bearing value is
/// [`CliAction::DeletePresetArgument`], and an argument after the name is the
/// same extra-argument error every other flag reports. The trim matches the
/// socket parser and the saved-custom lookup, both of which trim, so the
/// listener's `ok` echo names the same preset the client sent.
fn delete_preset_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::DeletePresetArgument,
        Command::DeletePreset,
    )
}

/// Parses `--save-preset-as` and the argument after it. The free-text rules
/// are [`delete_preset_action`]'s — one non-blank preset name, surrounding
/// whitespace trimmed, no control character — but an unusable value is
/// [`CliAction::SavePresetAsArgument`] and the accepted value rides the wire
/// as the `save-preset-as` command's whole remainder, so the listener's `ok`
/// echo names the same preset the client sent.
fn save_preset_as_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::SavePresetAsArgument,
        Command::SavePresetAs,
    )
}

/// Parses `--add-to-list` and the argument after it: a non-blank value with no
/// control character is a [`CliAction::Remote`] add-to-list command carrying
/// the saved list name with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::AddToListArgument`], and an argument after the name is the same
/// extra-argument error every other flag reports. The trim matches the socket
/// parser and the saved-list lookup, both of which trim, so the listener's
/// `ok` echo names the same name the client sent.
fn add_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::AddToListArgument, Command::AddToList)
}

/// Parses `--add-current-to-list` and the argument after it, with the same
/// shape and rules as [`add_to_list_action`]: a non-blank value with no
/// control character is a [`CliAction::Remote`] add-current-to-list command
/// carrying the saved list name with its surrounding whitespace trimmed, a
/// missing, whitespace-only, or control-character-bearing value is
/// [`CliAction::AddCurrentToListArgument`], and an argument after the name is
/// the same extra-argument error every other flag reports. The trim matches
/// the socket parser and the saved-list lookup, both of which trim, so the
/// listener's `ok` echo names the same name the client sent.
fn add_current_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::AddCurrentToListArgument,
        Command::AddCurrentToList,
    )
}

/// Parses `--add-all-to-list` and the argument after it, with the same shape
/// and rules as [`add_to_list_action`]: a non-blank value with no control
/// character is a [`CliAction::Remote`] add-all-to-list command carrying the
/// saved list name with its surrounding whitespace trimmed, a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::AddAllToListArgument`], and an argument after the name is the
/// same extra-argument error every other flag reports. The trim matches the
/// socket parser and the saved-list lookup, both of which trim, so the
/// listener's `ok` echo names the same name the client sent.
fn add_all_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::AddAllToListArgument,
        Command::AddAllToList,
    )
}

/// Parses `--add-album-to-list`, the CLI route to the browse context menu's
/// `Add album to list`: it reads one non-blank saved list name with no control
/// character, trims its surrounding whitespace, and builds the album append
/// command. The argument rules are [`add_all_to_list_action`]'s; only the
/// command differs, so a missing, whitespace-only, or control-character-bearing
/// value is [`CliAction::AddAlbumToListArgument`] and an argument after the name
/// is the same extra-argument error every flag reports.
fn add_album_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::AddAlbumToListArgument,
        Command::AddAlbumToList,
    )
}

/// Parses `--add-artist-to-list`, the CLI route to the browse context menu's
/// `Add artist to list`: it reads one non-blank saved list name with no control
/// character, trims its surrounding whitespace, and builds the artist append
/// command. The argument rules are [`add_album_to_list_action`]'s; only the
/// command differs, so a missing, whitespace-only, or control-character-bearing
/// value is [`CliAction::AddArtistToListArgument`] and an argument after the
/// name is the same extra-argument error every flag reports.
fn add_artist_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::AddArtistToListArgument,
        Command::AddArtistToList,
    )
}

/// Parses `--add-group-to-list`, the CLI route to the browse context menu's
/// `Add genre to list`, `Add year to list`, and `Add composer to list` rows: it
/// reads one non-blank saved list name with no control character, trims its
/// surrounding whitespace, and builds the group append command. The argument
/// rules are [`add_artist_to_list_action`]'s; only the command differs, so a
/// missing, whitespace-only, or control-character-bearing value is
/// [`CliAction::AddGroupToListArgument`] and an argument after the name is the
/// same extra-argument error every flag reports.
fn add_group_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::AddGroupToListArgument,
        Command::AddGroupToList,
    )
}

/// Parses `--add-list-to-list`, the CLI route to the browse context menu's
/// `Add list to list` row: it reads one non-blank saved list name with no
/// control character, trims its surrounding whitespace, and builds the
/// selected-list append command. The argument rules are
/// [`add_artist_to_list_action`]'s; only the command differs, so a missing,
/// whitespace-only, or control-character-bearing value is
/// [`CliAction::AddListToListArgument`] and an argument after the name is the
/// same extra-argument error every flag reports.
fn add_list_to_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::AddListToListArgument,
        Command::AddListToList,
    )
}

/// Parses `--rename-list` and the argument after it, with the same shape and
/// rules as [`open_list_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `rename-list` command's
/// whole remainder, so the listener's `ok` echo names the same name.
fn rename_list_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::RenameListArgument,
        Command::RenameList,
    )
}

/// Parses `--eq-preset` and the argument after it, with the same shape and
/// rules as [`open_list_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `eq-preset` command's
/// whole remainder, so the listener's `ok` echo names the same preset.
fn eq_preset_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(flag, args, CliAction::EqPresetArgument, Command::EqPreset)
}

/// Parses `--rename-preset` and the argument after it, with the same shape and
/// rules as [`eq_preset_action`]: the trimmed name must be non-blank and free
/// of control characters, and it rides the wire as the `rename-preset`
/// command's whole remainder, so the listener's `ok` echo names the same new
/// preset name.
fn rename_preset_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        CliAction::RenamePresetArgument,
        Command::RenamePreset,
    )
}

/// Parses `--search` and `--catalog-search` and the argument after each: a
/// non-blank value with no control character is a [`CliAction::Remote`]
/// search or catalog-search command carrying the query with its surrounding
/// whitespace trimmed, a missing, whitespace-only, or control-character-bearing
/// value is [`CliAction::SearchArgument`] naming the flag, and an argument
/// after the query is the usual extra-argument error. The trim and control
/// check match the socket parser and the search handlers, both of which trim,
/// so the listener's `ok` echo names the query the client sent.
fn search_action(flag: &str, args: impl Iterator<Item = OsString>) -> CliAction {
    free_text_action(
        flag,
        args,
        |value| CliAction::SearchArgument {
            flag: flag.to_string(),
            value,
        },
        |query| {
            if flag == "--catalog-search" {
                Command::CatalogSearch(query)
            } else {
                Command::Search(query)
            }
        },
    )
}
