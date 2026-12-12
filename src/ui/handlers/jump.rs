//! The transient panels' jump handlers: Ctrl+J opens Jump to time, plain J
//! opens Jump to File, each keystroke stores the typed text, Up, Down, Page Up,
//! and Page Down move the Jump to File highlight, and Enter or `Jump` seeks or
//! plays it, while `Enqueue` queues it for the next forward step.

use std::time::Duration;

use iced::Task;

use super::browse::context::queue_play_next;
use super::playback::preview::seek_preview_to;
use super::{focus_input, restore_window_before};
use crate::ui::views;
use crate::ui::{CurrentView, Message, WinampPlayer};

/// Parses a typed jump time: plain ASCII-digit seconds (`95`) or `M:SS` with
/// one or more minute digits and one or two second digits below 60 (`1:35`,
/// `1:5`). Surrounding whitespace is ignored; anything else, including a value
/// that overflows `u64` seconds, gives `None`.
pub(in crate::ui) fn parse_jump_time(text: &str) -> Option<Duration> {
    let text = text.trim();
    let seconds = match text.split_once(':') {
        Some((minutes, seconds)) => colon_seconds(minutes, seconds)?,
        None if all_digits(text) => text.parse::<u64>().ok()?,
        _ => return None,
    };
    Some(Duration::from_secs(seconds))
}

/// Whether `part` is one or more ASCII digits. Non-ASCII digits are rejected.
fn all_digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
}

/// Parses the `M:SS` half of [`parse_jump_time`]'s grammar: both sides ASCII
/// digits, at most two second digits, and a seconds field below 60. Returns
/// the total, or `None` for any other shape, including one that overflows
/// `u64` once the minutes are multiplied by 60.
fn colon_seconds(minutes: &str, seconds: &str) -> Option<u64> {
    if !all_digits(minutes) || !all_digits(seconds) || seconds.len() > 2 {
        return None;
    }
    let seconds: u64 = seconds.parse().ok()?;
    if seconds >= 60 {
        return None;
    }
    minutes
        .parse::<u64>()
        .ok()?
        .checked_mul(60)?
        .checked_add(seconds)
}

/// The cached row titles and epoch of the showing song list: the browsed Songs buffer, the flat All
/// Songs buffer, or the flat Recently Played buffer, and `None` on every other view. The Jump to
/// File panel names rows from this list and plays them through `TrackSelected`, so the titles shown
/// and the epoch/index dispatched agree with the list the view drew.
pub(in crate::ui) fn song_list(player: &WinampPlayer) -> Option<(&[String], u64)> {
    match player.current_view {
        CurrentView::Songs => Some((&player.songs.titles, player.songs.epoch)),
        CurrentView::AllSongs => Some((&player.all_songs.titles, player.all_songs.epoch)),
        CurrentView::RecentlyPlayed => {
            Some((&player.recently_played.titles, player.recently_played.epoch))
        }
        _ => None,
    }
}

/// The showing list's filtered match indices and its epoch, filtering the
/// titles only when the list, its revision, or the typed query changed since
/// the last call, or `None` when no song list is showing. The view reads the
/// same [`views::MatchCache`] through [`views::MatchCache::current`], so the
/// rows drawn and the row Enter plays agree without a highlight move
/// rescanning the whole title list.
fn current_matches(player: &mut WinampPlayer) -> Option<(u64, &[usize])> {
    let (titles, epoch) = match player.current_view {
        CurrentView::Songs => (&player.songs.titles, player.songs.epoch),
        CurrentView::AllSongs => (&player.all_songs.titles, player.all_songs.epoch),
        CurrentView::RecentlyPlayed => {
            (&player.recently_played.titles, player.recently_played.epoch)
        }
        _ => return None,
    };
    let matches = player.jump_file_matches.matches(
        &player.current_view,
        titles,
        epoch,
        &player.jump_file_query,
    );
    Some((epoch, matches))
}

/// The row the Jump to File panel's current highlight names: the showing song
/// list's epoch and the highlighted match's source index, or `None` when the
/// panel is closed, no song list is showing, or nothing matches. The view
/// resolves the same highlight through [`views::jump_file_highlighted`], so
/// Enter, `Enqueue`, and a row press all act on the row drawn.
fn jump_file_target(player: &mut WinampPlayer) -> Option<(u64, usize)> {
    if !player.jump_file_visible {
        return None;
    }
    let selected = player.jump_file_selected;
    current_matches(player).and_then(|(epoch, matches)| {
        views::jump_file_highlighted(matches, selected).map(|index| (epoch, index))
    })
}

/// Refreshes the panel's cached match list after an update that may have
/// changed the showing list or the typed query, so the view draws from it and
/// the next highlight move reuses it instead of filtering again. A closed
/// panel needs no cache, and a view with no song list has nothing to filter.
pub(in crate::ui) fn refresh_jump_file_matches(player: &mut WinampPlayer) {
    if player.jump_file_visible {
        let _ = current_matches(player);
    }
}

/// Close Jump to File and discard its current highlight.
fn close_jump_file(player: &mut WinampPlayer) {
    player.jump_file_visible = false;
    player.jump_file_selected = None;
    // Only an open panel filters; drop the lowercased title copy a large list
    // would otherwise keep for the rest of the run.
    player.jump_file_matches.release_titles();
}

/// Ctrl+J: flip the transient Jump to time panel. Opening needs a loaded
/// preview with a known length; without one the flag stays as it was. Opening
/// fills the query with the current position (`M:SS`, or clears it when there is
/// none), clears the note, closes every other transient panel, focuses and
/// selects the time box, and while shaded first restores the window as
/// `toggle_about` does. Closing only clears the flag. The flag is layout-only
/// and not persisted.
pub(in crate::ui) fn toggle_jump_time(player: &mut WinampPlayer) -> Task<Message> {
    if player.jump_time_visible {
        player.jump_time_visible = false;
        return Task::none();
    }
    if player.playback_duration.is_none() {
        return Task::none();
    }
    player.close_transient_panels();
    player.jump_time_visible = true;
    player.jump_time_note = None;
    match player.playback_position {
        Some(position) => {
            let ms = u64::try_from(position.as_millis()).unwrap_or(u64::MAX);
            player.jump_time_query = views::format_minutes_seconds(ms);
        }
        None => player.jump_time_query.clear(),
    }
    restore_window_before(player, focus_input(views::JUMP_TIME_INPUT_ID))
}

/// A keystroke in the time box: store the typed text and clear the panel's
/// inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn jump_time_changed(player: &mut WinampPlayer, text: String) -> Task<Message> {
    player.jump_time_query = text;
    player.jump_time_note = None;
    Task::none()
}

/// Enter or `Jump`: with the panel open, a parsable query, and a known preview
/// length, seek to the typed time (clamped to the length) and close the panel.
/// An unparsable query leaves the panel open and shows an inline note naming
/// what to type — `Type a time` when the box is empty (it opens empty when no
/// position is known), `Use a time like 95 or 1:35` otherwise — mirroring the
/// Save list and Save preset panels' refused-save notes. With no known length
/// nothing changes, as the panel cannot draw.
pub(in crate::ui) fn jump_time_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.jump_time_visible {
        return Task::none();
    }
    let Some(length) = player.playback_duration else {
        return Task::none();
    };
    let Some(target) = parse_jump_time(&player.jump_time_query) else {
        player.jump_time_note = Some(if player.jump_time_query.trim().is_empty() {
            views::JUMP_TIME_EMPTY_NOTE
        } else {
            views::JUMP_TIME_BAD_TIME_NOTE
        });
        return Task::none();
    };
    seek_preview_to(player, target.min(length));
    player.jump_time_visible = false;
    Task::none()
}

/// Plain J: flip the transient Jump to File panel. Opening needs a showing song
/// list ([`song_list`]); elsewhere the flag stays as it was. Opening clears the
/// filter, closes every other transient panel, focuses the filter box, and
/// while shaded first restores the window as `toggle_about` does. Closing only
/// clears the flag. The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_jump_file(player: &mut WinampPlayer) -> Task<Message> {
    if player.jump_file_visible {
        close_jump_file(player);
        return Task::none();
    }
    if song_list(player).is_none() {
        return Task::none();
    }
    player.close_transient_panels();
    player.jump_file_visible = true;
    player.jump_file_query.clear();
    player.jump_file_selected = None;
    restore_window_before(
        player,
        iced::widget::operation::focus(views::JUMP_FILE_INPUT_ID),
    )
}

/// A keystroke in the Jump to File filter box: store the typed text so the view
/// re-filters live, and put the highlight back on the first match.
pub(in crate::ui) fn jump_file_changed(player: &mut WinampPlayer, text: String) -> Task<Message> {
    player.jump_file_query = text;
    player.jump_file_selected = None;
    Task::none()
}

/// Moves the Jump to File highlight `step` matches from its current position
/// (a `None` selection starts from the first match), clamped to the first or
/// last match without wrapping. No-op unless the panel is open; an empty match
/// list clears the highlight. The highlight stores the match's source index,
/// so a filtered row keeps its source-list number, and the returned task
/// scrolls the match list only as far as needed to show the landed row.
fn move_jump_file_selection(player: &mut WinampPlayer, step: isize) -> Task<Message> {
    if !player.jump_file_visible {
        return Task::none();
    }
    let selected = player.jump_file_selected;
    let Some((_, matches)) = current_matches(player) else {
        return Task::none();
    };
    if matches.is_empty() {
        player.jump_file_selected = None;
        return Task::none();
    }
    let position = views::jump_file_highlighted(matches, selected)
        .and_then(|selected| matches.binary_search(&selected).ok())
        .unwrap_or(0);
    let next = (position as isize + step).clamp(0, matches.len() as isize - 1) as usize;
    let index = matches[next];
    player.jump_file_selected = Some(index);
    reveal_jump_file_row(next)
}

/// Up while the Jump to File panel is open: highlight the previous match,
/// stopping at the first.
pub(in crate::ui) fn jump_file_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    move_jump_file_selection(player, -1)
}

/// Down while the Jump to File panel is open: highlight the next match,
/// stopping at the last.
pub(in crate::ui) fn jump_file_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    move_jump_file_selection(player, 1)
}

/// Page Up while the Jump to File panel is open: highlight the match one page
/// of visible rows above, stopping at the first.
pub(in crate::ui) fn jump_file_selection_page_up(player: &mut WinampPlayer) -> Task<Message> {
    move_jump_file_selection(player, -views::JUMP_FILE_PAGE_ROWS)
}

/// Page Down while the Jump to File panel is open: highlight the match one
/// page of visible rows below, stopping at the last.
pub(in crate::ui) fn jump_file_selection_page_down(player: &mut WinampPlayer) -> Task<Message> {
    move_jump_file_selection(player, views::JUMP_FILE_PAGE_ROWS)
}

/// The top edge of the Jump to File row at `position`, measured from the top
/// of the match list's scrollable. It counts the list padding and each row's
/// drawn height plus the gap before it.
pub(in crate::ui) fn jump_file_row_top(position: usize) -> f32 {
    views::JUMP_FILE_LIST_PADDING
        + position as f32 * (views::JUMP_FILE_ROW_HEIGHT + views::JUMP_FILE_ROW_SPACING)
}

/// Scrolls the Jump to File match list only as far as needed to show the row
/// at `position` fully, and not at all when it is already visible, through the
/// browse list's shared [`super::browse::scroll::reveal_row`] operation with
/// this list's widget id and row geometry.
fn reveal_jump_file_row(position: usize) -> Task<Message> {
    super::browse::scroll::reveal_row(
        views::JUMP_FILE_LIST_ID,
        jump_file_row_top(position),
        views::JUMP_FILE_ROW_HEIGHT,
    )
}

/// Enter or `Jump`: with the panel open, play the highlighted row from the
/// showing list through `TrackSelected` and close the panel. The highlight
/// defaults to the first match, so a submit before any Up or Down behaves as
/// before. No match leaves the panel and the query alone, so a typo does not
/// dismiss it.
pub(in crate::ui) fn jump_file_submitted(player: &mut WinampPlayer) -> Task<Message> {
    let Some((epoch, index)) = jump_file_target(player) else {
        return Task::none();
    };
    close_jump_file(player);
    Task::done(Message::TrackSelected { epoch, index })
}

/// The `Enqueue` button: queue the highlighted row to play on the next forward
/// step, through the same [`queue_play_next`] the browse menu's `Play next`
/// row uses, and close the panel. The highlight resolves exactly as
/// [`jump_file_submitted`]'s does, so no match leaves the panel, the query, and
/// any prior queue alone. It plays nothing now, changes no selection or view,
/// and schedules no work.
pub(in crate::ui) fn jump_file_enqueued(player: &mut WinampPlayer) -> Task<Message> {
    let Some((epoch, index)) = jump_file_target(player) else {
        return Task::none();
    };
    if queue_play_next(player, epoch, index) {
        close_jump_file(player);
    }
    Task::none()
}

/// A press on a Jump to File row: play that source index through
/// `TrackSelected` and close the panel. `TrackSelected`'s existing epoch/index
/// checks reject a press that outlived its list.
pub(in crate::ui) fn jump_file_row_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    if !player.jump_file_visible {
        return Task::none();
    }
    player.jump_file_visible = false;
    Task::done(Message::TrackSelected { epoch, index })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_seconds_and_minutes_seconds() {
        let secs = Duration::from_secs;
        assert_eq!(parse_jump_time("95"), Some(secs(95)));
        assert_eq!(parse_jump_time(" 1:35 "), Some(secs(95)));
        assert_eq!(parse_jump_time("01:05"), Some(secs(65)));
        assert_eq!(parse_jump_time("1:5"), Some(secs(65)));
        assert_eq!(parse_jump_time("0:00"), Some(secs(0)));
        // The largest minutes count whose seconds still fit u64.
        assert_eq!(
            parse_jump_time("307445734561825860:15"),
            Some(secs(307_445_734_561_825_860 * 60 + 15))
        );
    }

    #[test]
    fn rejects_malformed_times() {
        for text in [
            "",
            "1:60",
            "1:",
            ":30",
            "1:2:3",
            "-5",
            "+5",
            "1m",
            "1:005",
            "99999999999999999999999",
            // Minutes that fit u64 but overflow once multiplied by 60.
            "18446744073709551615:00",
            // Non-ASCII digits are not accepted.
            "٣٠",
            "1:٣٠",
        ] {
            assert_eq!(parse_jump_time(text), None, "{text:?}");
        }
    }
}
