//! The parser that turns one socket line back into a [`Command`].

use super::{Command, SortField, ViewName};
use crate::equalizer::{BAND_COUNT, GAIN_MAX_DB, GAIN_MIN_DB};
use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, VisualizerMode};

/// Parses one command whose value is the whole remainder of the line after
/// `name`, trimmed: `play-url`'s, `bookmark`'s, and `delete-bookmark`'s URL,
/// `search`'s and `catalog-search`'s query, `open-list`'s, `add-to-list`'s,
/// `rename-list`'s, and `save-list-as`'s saved-list names, and `eq-preset`'s,
/// `delete-preset`'s, and `rename-preset`'s preset names all carry spaces and
/// punctuation, so they
/// cannot use the one-word grammar [`parse_line`] applies to the other
/// commands.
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
/// The grammar is one command per line: a lower-case command name, for
/// [`Command::Volume`] and [`Command::Balance`] one whole-number level from 0
/// to 100, for [`Command::Seek`] one non-negative whole number of seconds, for
/// [`Command::FadeOut`] one whole number of seconds from
/// [`MIN_FADE_OUT_SECS`] to [`MAX_FADE_OUT_SECS`], for
/// [`Command::EqPreamp`] one signed whole number of decibels from
/// [`GAIN_MIN_DB`] to [`GAIN_MAX_DB`], for [`Command::EqBand`] a one-based
/// band number from 1 to [`BAND_COUNT`] followed by a signed whole gain in
/// that same decibel range, for
/// [`Command::Visualizer`] one of the three mode words, for [`Command::View`]
/// one of the eight root-view words, for [`Command::Sort`] and
/// [`Command::SortDescending`] one of the six field words, and for
/// [`Command::PlayUrl`], [`Command::Bookmark`], [`Command::DeleteBookmark`],
/// [`Command::Search`], [`Command::CatalogSearch`], [`Command::OpenList`],
/// [`Command::RenameList`], [`Command::SaveListAs`], [`Command::DeletePreset`],
/// [`Command::EqPreset`], [`Command::RenamePreset`], and [`Command::AddToList`]
/// the whole remainder of
/// the line after the name,
/// trimmed, so a URL's, query's, saved-list name's, or preset name's own spaces
/// and punctuation survive. The panel commands
/// [`Command::EqualizerPanel`] and [`Command::LibraryPanel`],
/// [`Command::OptionsMenu`], [`Command::SortMenu`], the naming panels
/// [`Command::SaveList`] and [`Command::SavePreset`], the transient
/// panels [`Command::FileInfo`], [`Command::Preferences`], [`Command::JumpTime`],
/// [`Command::JumpFile`], [`Command::About`], [`Command::Bookmarks`], and
/// [`Command::ClearBookmarks`],
/// [`Command::EqProcessing`],
/// [`Command::EqAuto`], [`Command::ReverseBrowse`],
/// [`Command::RandomizeBrowse`], [`Command::MoveRowUp`],
/// [`Command::MoveRowDown`], [`Command::MoveRowToTop`],
/// [`Command::MoveRowToBottom`], [`Command::MoveListUp`],
/// [`Command::MoveListDown`], [`Command::DeleteList`], [`Command::MoveSelectionUp`],
/// [`Command::MoveSelectionDown`], [`Command::OpenSelected`],
/// [`Command::OpenBrowseContext`], [`Command::ScrollTop`],
/// [`Command::ScrollBottom`], [`Command::ScrollPageUp`],
/// [`Command::ScrollPageDown`], [`Command::VolumeUp`],
/// [`Command::VolumeDown`], [`Command::BalanceLeft`],
/// [`Command::BalanceRight`], [`Command::FadeStop`],
/// [`Command::FirstTrack`], [`Command::LastTrack`],
/// [`Command::RemoveSelected`], [`Command::PlayAlbum`], [`Command::PlayNext`], [`Command::RemoveAll`], and
/// [`Command::RemoveDuplicates`], the relative seeks
/// [`Command::SeekBack`] and [`Command::SeekForward`], the ten-song jumps
/// [`Command::BackTen`] and [`Command::ForwardTen`], and the browse-navigation
/// commands [`Command::Back`] and [`Command::ReloadLibrary`], take no
/// argument, like the other toggles. Surrounding
/// whitespace (including the client's trailing newline) is ignored, but a
/// missing or extra argument is refused rather than guessed at, so a garbled
/// line cannot act as a different command.
///
/// # Errors
///
/// Returns the reason the line is not a command, ready to send back to the
/// client: an empty line, an unknown command name, a `play-url`, `bookmark`, or
/// `delete-bookmark` with no URL or a URL containing a control character, an
/// `open-list`, `rename-list`, `add-to-list`, `save-list-as`, or `delete-preset`
/// with no name or a name containing a control character, an `eq-preset` or `rename-preset`
/// with no preset name or a name containing a control character, a `search` or
/// `catalog-search` with no query or a query containing a control character, a
/// volume or balance level that is not
/// a whole number from 0 to 100, a seek position that is not a non-negative
/// whole number of seconds, a fade-out length that is not a whole number from
/// 1 to 10 seconds, an eq-preamp gain that is not a whole number from -12 to
/// 12, an eq-band band number that is not a whole number from 1 to 10 or a
/// band gain that is not a whole number from -12 to 12, an `eq-bands` gain
/// that is not a whole number of decibels from -12 to 12, a visualizer mode that
/// is not one of the three accepted
/// words, a view name that is not one of the eight accepted words, a sort
/// field that is not one of the six accepted words or a token after it, or an
/// argument after a command that takes none.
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
        "add-all-to-list",
        "saved list name",
        Command::AddAllToList,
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
        "reload-library" => Command::ReloadLibrary,
        "shade" => Command::Shade,
        "unshade" => Command::Unshade,
        "playlist-window" => Command::PlaylistWindow,
        "visualization-window" => Command::VisualizationWindow,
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
        "play-next" => Command::PlayNext,
        "remove-all" => Command::RemoveAll,
        "remove-duplicates" => Command::RemoveDuplicates,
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
            let gain: i8 = value.parse().map_err(|_| {
                format!("eq-preamp gain {value:?} is not a whole number from -12 to 12")
            })?;
            if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
                return Err(format!(
                    "eq-preamp gain {value:?} is not a whole number from -12 to 12"
                ));
            }
            Command::EqPreamp(gain)
        }
        "eq-band" => {
            const NEEDS: &str =
                "eq-band needs a band number from 1 to 10 and a gain from -12 to 12";
            let Some(band_value) = parts.next() else {
                return Err(NEEDS.to_string());
            };
            let band: usize = band_value.parse().map_err(|_| {
                format!("eq-band band {band_value:?} is not a whole number from 1 to 10")
            })?;
            if !(1..=BAND_COUNT).contains(&band) {
                return Err(format!(
                    "eq-band band {band_value:?} is not a whole number from 1 to 10"
                ));
            }
            let Some(gain_value) = parts.next() else {
                return Err(NEEDS.to_string());
            };
            let gain: i8 = gain_value.parse().map_err(|_| {
                format!("eq-band gain {gain_value:?} is not a whole number from -12 to 12")
            })?;
            if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
                return Err(format!(
                    "eq-band gain {gain_value:?} is not a whole number from -12 to 12"
                ));
            }
            // The wire spelling is one-based; the command stores the
            // zero-based slider index `AppState::set_eq_band` takes.
            Command::EqBand(band - 1, gain)
        }
        "eq-bands" => {
            let Some(value) = parts.next() else {
                return Err("eq-bands needs a whole number of decibels from -12 to 12".to_string());
            };
            let gain: i8 = value.parse().map_err(|_| {
                format!("eq-bands gain {value:?} is not a whole number of decibels from -12 to 12")
            })?;
            if !(GAIN_MIN_DB..=GAIN_MAX_DB).contains(&f32::from(gain)) {
                return Err(format!(
                    "eq-bands gain {value:?} is not a whole number of decibels from -12 to 12"
                ));
            }
            Command::EqBands(gain)
        }
        "reverse-browse" => Command::ReverseBrowse,
        "randomize-browse" => Command::RandomizeBrowse,
        "move-row-up" => Command::MoveRowUp,
        "move-row-down" => Command::MoveRowDown,
        "move-row-to-top" => Command::MoveRowToTop,
        "move-row-to-bottom" => Command::MoveRowToBottom,
        "move-list-up" => Command::MoveListUp,
        "move-list-down" => Command::MoveListDown,
        "delete-list" => Command::DeleteList,
        "move-selection-up" => Command::MoveSelectionUp,
        "move-selection-down" => Command::MoveSelectionDown,
        "open-selected" => Command::OpenSelected,
        "open-browse-context" => Command::OpenBrowseContext,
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
            let level: u8 = value.parse().map_err(|_| {
                format!("volume level {value:?} is not a whole number from 0 to 100")
            })?;
            if level > 100 {
                return Err(format!(
                    "volume level {value:?} is above 100; the volume range is 0 to 100"
                ));
            }
            Command::Volume(level)
        }
        "balance" => {
            let Some(value) = parts.next() else {
                return Err("balance needs a level from 0 to 100".to_string());
            };
            let level: u8 = value.parse().map_err(|_| {
                format!("balance level {value:?} is not a whole number from 0 to 100")
            })?;
            if level > 100 {
                return Err(format!(
                    "balance level {value:?} is above 100; the balance range is 0 to 100"
                ));
            }
            Command::Balance(level)
        }
        "seek" => {
            let Some(value) = parts.next() else {
                return Err("seek needs a position in whole seconds".to_string());
            };
            let seconds: u64 = value.parse().map_err(|_| {
                format!("seek position {value:?} is not a non-negative whole number of seconds")
            })?;
            Command::Seek(seconds)
        }
        "seek-back" => Command::SeekBack,
        "seek-forward" => Command::SeekForward,
        "fade-out" => {
            let Some(value) = parts.next() else {
                return Err("fade-out needs a length from 1 to 10 seconds".to_string());
            };
            let seconds: u8 = value.parse().map_err(|_| {
                format!("fade-out length {value:?} is not a whole number from 1 to 10 seconds")
            })?;
            if !(MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&seconds) {
                return Err(format!(
                    "fade-out length {value:?} is not a whole number from 1 to 10 seconds"
                ));
            }
            Command::FadeOut(seconds)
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
