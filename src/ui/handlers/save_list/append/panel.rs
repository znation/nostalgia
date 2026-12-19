//! The `ADD TO LIST` panel's open, name-change, pick-list row navigation,
//! submit, and close handlers: the
//! browse context menu's `Add to list`, `Add all to list`, `Add list to list`,
//! and `Add genre/year/composer to list` rows, the OPTIONS menu's `Add to list`
//! row for the current track, and the panel's own keystroke, `Save`, `Close`,
//! and backdrop handlers.

use super::*;

/// The browse context menu's `Add to list` row: open the `ADD TO LIST` panel
/// for the showing song level's selected row. It is a no-op unless the showing
/// view is `Songs`, `All Songs`, or `Recently Played` and its selected row
/// yields a `Song::id` — never the playing track. Opening closes every other
/// transient panel, captures that id as the append target, clears the box and
/// note, and focuses and selects the name box. A right press cannot happen
/// while shaded, so the caller needs no window restore. Returns only the
/// focus/select task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(id) = selected_song_id(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, vec![id])
}

/// The OPTIONS menu's `Add to list` row: open the `ADD TO LIST` panel for the
/// current track (`AppState::current_track`, whether it is playing, paused, or
/// restored stopped), not the browse selection. It is a no-op with no saved
/// list, with no current track, or when the current track is a synthetic
/// `url:` stream; otherwise opening captures that one id exactly as the
/// context menu's row does, closing every other transient panel, clearing the
/// box and note, and focusing and selecting the name box.
pub(in crate::ui) fn open_current_track_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    if player.saved_playlists.is_empty() {
        return Task::none();
    }
    let Some(id) = player.state.blocking_lock().current_track.clone() else {
        return Task::none();
    };
    if id.starts_with("url:") {
        return Task::none();
    }
    open_add_to_list_for(player, vec![id])
}

/// The panel-opening core every `Add to list` route shares: close every other
/// transient panel, open `ADD TO LIST`, capture `song_ids`, clear the typed name,
/// note, and pick highlight, and return the focus/select task for the empty name
/// box.
fn open_add_to_list_for(player: &mut WinampPlayer, song_ids: Vec<String>) -> Task<Message> {
    player.close_transient_panels();
    player.add_to_list_open = true;
    player.add_to_list_songs = song_ids;
    player.add_to_list_name.clear();
    player.add_to_list_note = None;
    player.add_to_list_selected = None;
    Task::batch([
        iced::widget::operation::focus(ADD_TO_LIST_INPUT_ID),
        iced::widget::operation::select_all(ADD_TO_LIST_INPUT_ID),
    ])
}

/// The browse context menu's `Add all to list` row: open the `ADD TO LIST`
/// panel carrying every song id the showing song level draws, in showing
/// order, so one named list receives the whole album or list. It is a no-op
/// unless the showing view is `Songs`, `All Songs`, or `Recently Played` and
/// its list is loaded, failed-free, and non-empty — a loading, failed, or
/// empty list has nothing to append. Opening closes every other transient
/// panel, captures the ids, clears the box and note, and focuses and selects
/// the name box exactly like the single-row opener. Returns only the
/// focus/select task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_all_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(song_ids) = appendable_song_ids(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, song_ids)
}

/// The browse context menu's `Add list to list` row: open the `ADD TO LIST`
/// panel carrying the selected saved list's stored song ids in stored order.
/// It resolves the selected row through [`selected_saved_list_song_ids`], so it
/// is a no-op off `Playlists`, on a library playlist row, with no selected row,
/// or for a saved list storing no ids. Opening closes every other transient
/// panel, captures the ids, clears the box and note, and focuses and selects the
/// name box exactly like the other openers; it opens no list, switches no view,
/// changes no selection or playback, and returns only the focus/select task:
/// no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_list_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(song_ids) = selected_saved_list_song_ids(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, song_ids)
}

/// The browse context menu's `Add genre to list`, `Add year to list`, or
/// `Add composer to list` row: open the `ADD TO LIST` panel carrying the
/// selected group's already-loaded songs in their stored order. It is a no-op
/// off `Genres`, `Years`, and `Composers`, with no selected row, on a stale
/// epoch, or when the group has no songs. Opening closes every other transient
/// panel, captures the ids, clears the box and note, and focuses and selects
/// the name box exactly like the other openers. Returns only the focus/select
/// task: no fetch and no Apple Music request is scheduled.
pub(in crate::ui) fn open_add_group_to_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some(song_ids) = selected_group_song_ids(player) else {
        return Task::none();
    };
    open_add_to_list_for(player, song_ids)
}

/// A keystroke in the `ADD TO LIST` box: store the typed name and clear the
/// panel's inline note and pick highlight, so the next submit re-asks from a
/// clean slate and the next pick move starts from the first stored list.
pub(in crate::ui) fn add_to_list_name_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.add_to_list_name = text;
    player.add_to_list_note = None;
    player.add_to_list_selected = None;
    Task::none()
}

/// The top of the pick row at `index`, measured from the top of the pick
/// list's scrollable: the list's padding plus `index` row pitches of the row's
/// fixed height plus the gap between rows.
fn add_to_list_row_top(index: usize) -> f32 {
    crate::ui::views::ADD_TO_LIST_LIST_PADDING
        + index as f32
            * (crate::ui::views::ADD_TO_LIST_ROW_HEIGHT + crate::ui::views::ADD_TO_LIST_ROW_SPACING)
}

/// Scrolls the pick list only as far as needed to show the row at `index`
/// fully, and not at all when it is already visible, through the browse list's
/// shared [`crate::ui::handlers::browse::scroll::reveal_row`] operation with
/// this list's widget id and row geometry.
fn reveal_add_to_list_row(index: usize) -> Task<Message> {
    crate::ui::handlers::browse::scroll::reveal_row(
        crate::ui::views::ADD_TO_LIST_PICK_LIST_ID,
        add_to_list_row_top(index),
        crate::ui::views::ADD_TO_LIST_ROW_HEIGHT,
    )
}

/// The ADD TO LIST panel's keyboard Up: move the pick-list highlight toward
/// the first stored list — from no highlight, highlight the last — and fill
/// the box with the highlighted list's full stored name, clearing the note,
/// exactly as clicking the row does. It appends nothing; a closed panel or an
/// empty saved-list set is a no-op that schedules nothing.
pub(in crate::ui) fn add_to_list_selection_up(player: &mut WinampPlayer) -> Task<Message> {
    add_to_list_selection_move(player, false)
}

/// The ADD TO LIST panel's keyboard Down: the mirror of
/// [`add_to_list_selection_up`] toward the last stored list — from no
/// highlight, highlight the first.
pub(in crate::ui) fn add_to_list_selection_down(player: &mut WinampPlayer) -> Task<Message> {
    add_to_list_selection_move(player, true)
}

/// One pick-list highlight move: re-clamp the current highlight against the
/// stored lists' count — so a stale index names no missing row — step one row,
/// and clamp at both ends (the Sort panel's `saturating_sub`/`min` rule);
/// from no highlight, Down takes the first row and Up the last. Each move
/// sets the box to the highlighted list's full stored name and clears the
/// note — the same box effect a click has — and schedules the row's reveal.
/// A closed panel or an empty saved-list set is a no-op that touches nothing
/// and schedules nothing.
fn add_to_list_selection_move(player: &mut WinampPlayer, down: bool) -> Task<Message> {
    if !player.add_to_list_open || player.saved_playlists.is_empty() {
        return Task::none();
    }
    let last = player.saved_playlists.len() - 1;
    let index = match player.add_to_list_selected.map(|index| index.min(last)) {
        None => {
            if down {
                0
            } else {
                last
            }
        }
        Some(index) => {
            if down {
                index.saturating_add(1).min(last)
            } else {
                index.saturating_sub(1)
            }
        }
    };
    player.add_to_list_name = player.saved_playlists[index].name.clone();
    player.add_to_list_note = None;
    player.add_to_list_selected = Some(index);
    reveal_add_to_list_row(index)
}

/// Enter or the `ADD TO LIST` panel's `Save` button: with the panel open and at
/// least one captured song id, append those ids to the saved list matching the
/// trimmed typed name. The shared [`naming::checked_name`] refusals keep the
/// panel open with their note, and a name no saved list carries shows
/// `No such playlist`. On success the target keeps its name and stored
/// position, its earlier ids keep their order, the appended ids follow in the
/// order they were captured (a duplicate id adds another copy, as Winamp's
/// playlist editor does), every other saved list is untouched, and the panel
/// closes with its state cleared. When the player is signed in and the list
/// has a recorded Apple Music id, the same append also adds the songs to that
/// remote playlist — one request carrying every id for a bulk append, the
/// existing one-id request for a single row — and returns that task; a
/// signed-out player or an unmirrored list schedules no request. The shared
/// persist sweep stores the changed `user_playlist=` line, and the local append
/// and panel close are never rolled back by a failed request.
pub(in crate::ui) fn add_to_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.add_to_list_open {
        return Task::none();
    }
    if player.add_to_list_songs.is_empty() {
        return Task::none();
    }
    let song_ids = player.add_to_list_songs.clone();
    let Some(name) =
        naming::checked_name_or_note(&player.add_to_list_name, &mut player.add_to_list_note)
    else {
        return Task::none();
    };
    let name = name.to_string();
    let Some(index) = saved_playlist_index(player, &name) else {
        player.add_to_list_note = Some(SAVE_LIST_NO_SUCH_NOTE);
        return Task::none();
    };
    let task = append_songs_at(player, index, song_ids);
    let _ = close_add_to_list(player);
    task
}

/// The `ADD TO LIST` panel's `Close` button and its backdrop: close the panel
/// and clear its captured song ids, typed name, note, and pick highlight, so a
/// later open starts empty.
pub(in crate::ui) fn close_add_to_list(player: &mut WinampPlayer) -> Task<Message> {
    player.add_to_list_open = false;
    player.add_to_list_songs.clear();
    player.add_to_list_name.clear();
    player.add_to_list_note = None;
    player.add_to_list_selected = None;
    Task::none()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: f32 = crate::ui::views::ADD_TO_LIST_ROW_HEIGHT;
    const PAD: f32 = crate::ui::views::ADD_TO_LIST_LIST_PADDING;

    /// The scroll offset that shows pick row `index` fully in a viewport of
    /// `viewport_height` currently scrolled to `scroll_top`, or `None` when
    /// the row is already fully visible: the shared reveal rule applied to
    /// the pick row geometry that [`reveal_add_to_list_row`] passes on.
    fn reveal_row_offset(index: usize, scroll_top: f32, viewport_height: f32) -> Option<f32> {
        crate::ui::handlers::browse::scroll::reveal_offset(
            add_to_list_row_top(index),
            ROW,
            scroll_top,
            viewport_height,
        )
    }

    // The pick row's top starts at the list's padding and steps by one row
    // pitch — the row's fixed height plus the gap between rows — per row.
    #[test]
    fn pick_row_top_starts_at_the_padding_and_steps_by_one_row_and_gap() {
        let pitch = ROW + crate::ui::views::ADD_TO_LIST_ROW_SPACING;
        assert_eq!(add_to_list_row_top(0), PAD);
        assert_eq!(add_to_list_row_top(3), PAD + 3.0 * pitch);
    }

    #[test]
    fn a_pick_row_above_the_viewport_reveals_at_its_top() {
        assert_eq!(
            reveal_row_offset(2, 500.0, 180.0),
            Some(PAD + 2.0 * (ROW + crate::ui::views::ADD_TO_LIST_ROW_SPACING))
        );
    }

    #[test]
    fn a_pick_row_below_the_viewport_reveals_at_its_bottom() {
        let pitch = ROW + crate::ui::views::ADD_TO_LIST_ROW_SPACING;
        let bottom = PAD + 10.0 * pitch + ROW;
        assert_eq!(reveal_row_offset(10, 0.0, 180.0), Some(bottom - 180.0));
    }

    #[test]
    fn a_visible_pick_row_needs_no_scroll() {
        assert_eq!(reveal_row_offset(1, 0.0, 1000.0), None);
        let pitch = ROW + crate::ui::views::ADD_TO_LIST_ROW_SPACING;
        let viewport = PAD + 3.0 * pitch + ROW;
        assert_eq!(reveal_row_offset(3, 0.0, viewport), None);
    }
}
