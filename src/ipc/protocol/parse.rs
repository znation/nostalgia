//! The parser that turns one socket line back into a [`Command`].

use super::{Command, SortField, ViewName};
use crate::equalizer::{BAND_COUNT, GAIN_MAX_DB, GAIN_MIN_DB};
use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, VisualizerMode};

/// Whether `value` is written as a whole number: an optional `+` or `-` then
/// one or more ASCII digits.
///
/// `i64::from_str` reports a fraction and a digit string outside its range with
/// the same error, so the parser checks this shape first. A parse failure after
/// the shape check therefore means the whole number is too large for the
/// destination, which is reported as out of range instead of "not a whole
/// number". `+` is accepted because Rust's integer parser accepts it.
fn is_whole_number(value: &str) -> bool {
    let digits = value
        .strip_prefix('+')
        .or_else(|| value.strip_prefix('-'))
        .unwrap_or(value);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

/// Parses one command whose value is the whole remainder of the line after
/// `name`, trimmed. A URL, query, saved-list name, or preset name carries its
/// own spaces and punctuation, so it cannot use the one-word grammar
/// [`parse_line`] applies to the other commands.
///
/// Returns `None` when `trimmed` does not start with `name`, or when the text
/// after it does not start with whitespace, so a longer word is not mistaken
/// for the command. For the command itself, a bare name or a value carrying a
/// control character is `Some(Err(reason))`; otherwise `Some(Ok(command))`
/// wraps the trimmed value. The control character is refused because the line
/// carries one command: a newline would split it, and any other control would
/// reach the UI and the reply echo raw.
fn remainder_argument(
    trimmed: &str,
    name: &str,
    noun: &str,
    command: fn(String) -> Command,
) -> Option<Result<Command, String>> {
    let rest = trimmed.strip_prefix(name)?;
    if rest.is_empty() {
        return Some(Err(format!("{name} needs a {noun}")));
    }
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let value = rest.trim();
    if value.chars().any(char::is_control) {
        return Some(Err(format!(
            "{name} takes a {noun} with no control characters"
        )));
    }
    Some(Ok(command(value.to_string())))
}

/// Parses the field word after a `sort` or `sort-desc` command: one of
/// [`SortField::ALL`]'s words, or a one-line error naming all six when the
/// word is missing or unknown.
fn sort_field_argument(
    parts: &mut std::str::SplitWhitespace<'_>,
    name: &str,
) -> Result<SortField, String> {
    let Some(value) = parts.next() else {
        return Err(format!(
            "{name} needs one of name, artist, album, track, length, or year"
        ));
    };
    SortField::from_key(value).ok_or_else(|| {
        format!("{name} {value:?} is not one of name, artist, album, track, length, or year")
    })
}

/// Refuses a token after a `sort` or `sort-desc` command's field, naming the
/// accepted words as well as the extra token so the refusal still tells the
/// client what the command takes.
fn reject_extra_sort_argument(
    parts: &mut std::str::SplitWhitespace<'_>,
    name: &str,
) -> Result<(), String> {
    let Some(extra) = parts.next() else {
        return Ok(());
    };
    Err(format!(
        "{name} takes one of name, artist, album, track, length, or year; unexpected argument {extra:?} after {name:?}"
    ))
}

/// Parses one socket line into a [`Command`].
///
/// The grammar is one command per line: a lower-case command name, then no
/// argument, a choice word (a sort field, a visualizer mode, or a view name),
/// or the numeric arguments the command's variant doc states. A command whose
/// value carries spaces and punctuation takes the whole remainder of the line
/// after its name, trimmed, so a URL's, query's, saved-list name's, or preset
/// name's own spaces survive; [`remainder_argument`] documents that shape.
/// Surrounding whitespace (including the client's trailing newline) is ignored,
/// but a missing or extra argument is refused rather than guessed at, so a
/// garbled line cannot act as a different command.
///
/// # Errors
///
/// Returns the reason the line is not a command, ready to send back to the
/// client: an empty line, an unknown command name, a missing or malformed
/// argument (a URL, query, saved-list name, preset name, number, or choice
/// word), or an extra argument after a command that takes none.
pub fn parse_line(line: &str) -> Result<Command, String> {
    let trimmed = line.trim();
    // A URL, a search query, a saved list's name, and a preset name all carry
    // their own spaces and punctuation, so the commands below take the whole
    // remainder rather than the next whitespace-delimited word. Any other name
    // still falls through to the one-word grammar below.
    if let Some(result) = remainder_argument(trimmed, "play-url", "URL", Command::PlayUrl) {
        return result;
    }
    // `remainder_argument` needs whitespace after the name, so the one-word
    // `bookmarks` toggle still falls through to the grammar below while
    // `bookmark <url>` takes the whole remainder.
    if let Some(result) = remainder_argument(trimmed, "bookmark", "URL", Command::Bookmark) {
        return result;
    }
    if let Some(result) = remainder_argument(trimmed, "search", "query", Command::Search) {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "catalog-search", "query", Command::CatalogSearch)
    {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "open-list", "saved list name", Command::OpenList)
    {
        return result;
    }
    if let Some(result) = remainder_argument(trimmed, "set-note", "note", Command::SetNote) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "set-title-format",
        "format",
        Command::SetTitleFormat,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "set-output-device",
        "device name",
        Command::SetOutputDevice,
    ) {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "set-skin", "skin pack path", Command::SetSkin)
    {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "play-list", "saved list name", Command::PlayList)
    {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "delete-bookmark", "URL", Command::DeleteBookmark)
    {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "rename-list",
        "saved list name",
        Command::RenameList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "delete-preset",
        "preset name",
        Command::DeletePreset,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(trimmed, "eq-preset", "preset name", Command::EqPreset)
    {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "rename-preset",
        "preset name",
        Command::RenamePreset,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-to-list",
        "saved list name",
        Command::AddToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-current-to-list",
        "saved list name",
        Command::AddCurrentToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-all-to-list",
        "saved list name",
        Command::AddAllToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-album-to-list",
        "saved list name",
        Command::AddAlbumToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-artist-to-list",
        "saved list name",
        Command::AddArtistToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-list-to-list",
        "saved list name",
        Command::AddListToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-group-to-list",
        "saved list name",
        Command::AddGroupToList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "save-list-as",
        "saved list name",
        Command::SaveListAs,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "save-preset-as",
        "preset name",
        Command::SavePresetAs,
    ) {
        return result;
    }
    let mut parts = line.split_whitespace();
    let Some(name) = parts.next() else {
        return Err("empty command".to_string());
    };
    let command = match name {
        "play" => Command::Play,
        "pause" => Command::Pause,
        "stop" => Command::Stop,
        "fade-stop" => Command::FadeStop,
        "quit" => Command::Quit,
        "next" => Command::Next,
        "prev" => Command::Previous,
        "next-album" => Command::NextAlbum,
        "prev-album" => Command::PreviousAlbum,
        "first-track" => Command::FirstTrack,
        "last-track" => Command::LastTrack,
        "back-10" => Command::BackTen,
        "forward-10" => Command::ForwardTen,
        "back" => Command::Back,
        "clear-search" => Command::ClearSearch,
        "reload-library" => Command::ReloadLibrary,
        "shade" => Command::Shade,
        "unshade" => Command::Unshade,
        "playlist-window" => Command::PlaylistWindow,
        "playlist-window-shade" => Command::PlaylistWindowShade,
        "playlist-window-unshade" => Command::PlaylistWindowUnshade,
        "visualization-window" => Command::VisualizationWindow,
        "visualization-fullscreen" => Command::VisualizationFullscreen,
        "visualization-windowed" => Command::VisualizationWindowed,
        "equalizer" => Command::EqualizerPanel,
        "library" => Command::LibraryPanel,
        "options" => Command::OptionsMenu,
        "sort-menu" => Command::SortMenu,
        "sort" => {
            let field = sort_field_argument(&mut parts, name)?;
            reject_extra_sort_argument(&mut parts, name)?;
            Command::Sort(field)
        }
        "sort-desc" => {
            let field = sort_field_argument(&mut parts, name)?;
            reject_extra_sort_argument(&mut parts, name)?;
            Command::SortDescending(field)
        }
        "file-info" => Command::FileInfo,
        "clear-note" => Command::ClearNote,
        "clear-title-format" => Command::ClearTitleFormat,
        "clear-output-device" => Command::ClearOutputDevice,
        "clear-skin" => Command::ClearSkin,
        "preferences" => Command::Preferences,
        "jump-time" => Command::JumpTime,
        "jump-file" => Command::JumpFile,
        "about" => Command::About,
        "bookmarks" => Command::Bookmarks,
        "clear-bookmarks" => Command::ClearBookmarks,
        "save-list" => Command::SaveList,
        "save-preset" => Command::SavePreset,
        "remove-selected" => Command::RemoveSelected,
        "play-album" => Command::PlayAlbum,
        "play-artist" => Command::PlayArtist,
        "play-group" => Command::PlayGroup,
        "play-next" => Command::PlayNext,
        "remove-all" => Command::RemoveAll,
        "remove-duplicates" => Command::RemoveDuplicates,
        "crop" => Command::Crop,
        "repeat" => Command::Repeat,
        "shuffle" => Command::Shuffle,
        "stop-after-current" => Command::StopAfterCurrent,
        "manual-advance" => Command::ManualAdvance,
        "always-on-top" => Command::AlwaysOnTop,
        "time-display" => Command::TimeDisplay,
        "autoscroll" => Command::Autoscroll,
        "eq-processing" => Command::EqProcessing,
        "eq-auto" => Command::EqAuto,
        "eq-preamp" => {
            let Some(value) = parts.next() else {
                return Err("eq-preamp needs a gain in whole decibels from -12 to 12".to_string());
            };
            let gain: i64 = value.parse().map_err(|_| {
                if is_whole_number(value) {
                    format!("eq-preamp gain {value:?} is out of range; it must be a whole number from -12 to 12")
                } else {
                    format!("eq-preamp gain {value:?} is not a whole number from -12 to 12")
                }
            })?;
            if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&(gain as f32)) {
                return Err(format!(
                    "eq-preamp gain {value:?} is out of range; it must be a whole number from -12 to 12"
                ));
            }
            Command::EqPreamp(gain as i8)
        }
        "eq-band" => {
            const NEEDS: &str =
                "eq-band needs a band number from 1 to 10 and a gain from -12 to 12";
            let Some(band_value) = parts.next() else {
                return Err(NEEDS.to_string());
            };
            let band: i64 = band_value.parse().map_err(|_| {
                if is_whole_number(band_value) {
                    format!("eq-band band {band_value:?} is out of range; it must be a whole number from 1 to 10")
                } else {
                    format!("eq-band band {band_value:?} is not a whole number from 1 to 10")
                }
            })?;
            if !(1..=BAND_COUNT as i64).contains(&band) {
                return Err(format!(
                    "eq-band band {band_value:?} is out of range; it must be a whole number from 1 to 10"
                ));
            }
            let Some(gain_value) = parts.next() else {
                return Err(NEEDS.to_string());
            };
            let gain: i64 = gain_value.parse().map_err(|_| {
                if is_whole_number(gain_value) {
                    format!("eq-band gain {gain_value:?} is out of range; it must be a whole number from -12 to 12")
                } else {
                    format!("eq-band gain {gain_value:?} is not a whole number from -12 to 12")
                }
            })?;
            if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&(gain as f32)) {
                return Err(format!(
                    "eq-band gain {gain_value:?} is out of range; it must be a whole number from -12 to 12"
                ));
            }
            // The wire spelling is one-based; the command stores the
            // zero-based slider index `AppState::set_eq_band` takes.
            Command::EqBand(band as usize - 1, gain as i8)
        }
        "eq-bands" => {
            let Some(value) = parts.next() else {
                return Err("eq-bands needs a whole number of decibels from -12 to 12".to_string());
            };
            let gain: i64 = value.parse().map_err(|_| {
                if is_whole_number(value) {
                    format!("eq-bands gain {value:?} is out of range; it must be a whole number of decibels from -12 to 12")
                } else {
                    format!("eq-bands gain {value:?} is not a whole number of decibels from -12 to 12")
                }
            })?;
            if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&(gain as f32)) {
                return Err(format!(
                    "eq-bands gain {value:?} is out of range; it must be a whole number of decibels from -12 to 12"
                ));
            }
            Command::EqBands(gain as i8)
        }
        "reverse-browse" => Command::ReverseBrowse,
        "randomize-browse" => Command::RandomizeBrowse,
        "move-row-up" => Command::MoveRowUp,
        "move-row-down" => Command::MoveRowDown,
        "move-row-to-top" => Command::MoveRowToTop,
        "move-row-to-bottom" => Command::MoveRowToBottom,
        "move-list-up" => Command::MoveListUp,
        "move-list-down" => Command::MoveListDown,
        "move-list-to-top" => Command::MoveListToTop,
        "move-list-to-bottom" => Command::MoveListToBottom,
        "delete-list" => Command::DeleteList,
        "move-selection-up" => Command::MoveSelectionUp,
        "move-selection-down" => Command::MoveSelectionDown,
        "select-row" => {
            let Some(value) = parts.next() else {
                return Err("select-row needs a row number from 1 up".to_string());
            };
            let row: i64 = value.parse().map_err(|_| {
                if is_whole_number(value) {
                    format!("select-row row {value:?} is out of range; it must be a whole number from 1 up")
                } else {
                    format!("select-row row {value:?} is not a whole number from 1 up")
                }
            })?;
            let row = usize::try_from(row)
                .ok()
                .filter(|&row| row >= 1)
                .ok_or_else(|| {
                    format!(
                        "select-row row {value:?} is out of range; it must be a whole number from 1 up"
                    )
                })?;
            Command::SelectRow(row)
        }
        "open-selected" => Command::OpenSelected,
        "open-browse-context" => Command::OpenBrowseContext,
        "dismiss" => Command::Dismiss,
        "scroll-top" => Command::ScrollTop,
        "scroll-bottom" => Command::ScrollBottom,
        "scroll-page-up" => Command::ScrollPageUp,
        "scroll-page-down" => Command::ScrollPageDown,
        "volume-up" => Command::VolumeUp,
        "volume-down" => Command::VolumeDown,
        "balance-left" => Command::BalanceLeft,
        "balance-right" => Command::BalanceRight,
        "view" => {
            let Some(value) = parts.next() else {
                return Err(
                    "view needs one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers"
                        .to_string(),
                );
            };
            let Some(name) = ViewName::from_key(value) else {
                return Err(format!(
                    "view {value:?} is not one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers"
                ));
            };
            Command::View(name)
        }
        "volume" => {
            let Some(value) = parts.next() else {
                return Err("volume needs a level from 0 to 100".to_string());
            };
            let level: i64 = value.parse().map_err(|_| {
                if is_whole_number(value) {
                    format!("volume level {value:?} is out of range; it must be a whole number from 0 to 100")
                } else {
                    format!("volume level {value:?} is not a whole number from 0 to 100")
                }
            })?;
            let level = u8::try_from(level)
                .ok()
                .filter(|&level| level <= 100)
                .ok_or_else(|| {
                    format!(
                        "volume level {value:?} is out of range; it must be a whole number from 0 to 100"
                    )
                })?;
            Command::Volume(level)
        }
        "balance" => {
            let Some(value) = parts.next() else {
                return Err("balance needs a level from 0 to 100".to_string());
            };
            let level: i64 = value.parse().map_err(|_| {
                if is_whole_number(value) {
                    format!("balance level {value:?} is out of range; it must be a whole number from 0 to 100")
                } else {
                    format!("balance level {value:?} is not a whole number from 0 to 100")
                }
            })?;
            let level = u8::try_from(level)
                .ok()
                .filter(|&level| level <= 100)
                .ok_or_else(|| {
                    format!(
                        "balance level {value:?} is out of range; it must be a whole number from 0 to 100"
                    )
                })?;
            Command::Balance(level)
        }
        "seek" => {
            let Some(value) = parts.next() else {
                return Err("seek needs a position in whole seconds".to_string());
            };
            // Keep the accepted leading `+` but parse the digits directly, so a
            // value that is a whole number too large for the command's `u64`
            // position is reported as out of range instead of "not a whole
            // number". An arbitrarily long digit string still says too large.
            let digits = value.strip_prefix('+').unwrap_or(value);
            if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(format!(
                    "seek position {value:?} is not a non-negative whole number of seconds"
                ));
            }
            let seconds: u64 = digits.parse().map_err(|_| {
                format!(
                    "seek position {value:?} is out of range; it must be a non-negative whole number of seconds up to {}",
                    u64::MAX
                )
            })?;
            Command::Seek(seconds)
        }
        "seek-back" => Command::SeekBack,
        "seek-forward" => Command::SeekForward,
        "fade-out" => {
            let Some(value) = parts.next() else {
                return Err("fade-out needs a length from 1 to 10 seconds".to_string());
            };
            let seconds: i64 = value.parse().map_err(|_| {
                if is_whole_number(value) {
                    format!("fade-out length {value:?} is out of range; it must be a whole number from 1 to 10 seconds")
                } else {
                    format!("fade-out length {value:?} is not a whole number from 1 to 10 seconds")
                }
            })?;
            if !(i64::from(MIN_FADE_OUT_SECS)..=i64::from(MAX_FADE_OUT_SECS)).contains(&seconds) {
                return Err(format!(
                    "fade-out length {value:?} is out of range; it must be a whole number from 1 to 10 seconds"
                ));
            }
            Command::FadeOut(seconds as u8)
        }
        "visualizer" => {
            let Some(value) = parts.next() else {
                return Err("visualizer needs one of spectrum, scope, or off".to_string());
            };
            let Some(mode) = VisualizerMode::from_key(value) else {
                return Err(format!(
                    "visualizer mode {value:?} is not one of spectrum, scope, or off"
                ));
            };
            Command::Visualizer(mode)
        }
        other => return Err(format!("unknown command {other:?}")),
    };
    if let Some(extra) = parts.next() {
        return Err(format!("unexpected argument {extra:?} after {name:?}"));
    }
    Ok(command)
}
