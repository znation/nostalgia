//! Deleting a stored list: the naming panel's `Delete` button and the Playlists
//! context menu's `Delete list` row.
//!
//! The shared stored-list lookups live in the parent [`super`].

use super::super::*;
use super::remove_saved_playlist;

/// The panel's `Delete` button: with the panel open, remove the saved song
/// list matching the trimmed typed name and close the panel, mirroring
/// [`save_list_submitted`]'s refusals and the Save preset panel's delete
/// ([`crate::ui::handlers::save_preset::delete_preset_submitted`]): an empty trimmed
/// name keeps the panel open with `Type a name`, a name containing `:`
/// shows `Use it without a colon` (the settings line's separator), and a
/// name carrying a line break (a multi-line paste can put one in the box)
/// shows `Use one line`, each with
/// no removal; a name case-insensitively matching a saved list removes
/// exactly that entry in stored order from
/// [`WinampPlayer::saved_playlists`], keeping every other list's position;
/// a name matching no saved list shows `No such playlist` and keeps the
/// panel open. When the deleted list's ids are still resolving into the
/// hidden shared songs buffer, that resolution is cancelled like the
/// Playlists row's `Delete list` cancels it, so its late reply cannot switch
/// back to Songs and show the deleted list; deleting a list whose songs are
/// already showing touches only the saved list — the showing rows, the
/// playing track, and the transport are untouched, like a removed preset's
/// applied curve. No dedicated write: the shared persist sweep stores the
/// shortened `user_playlist=` lines.
pub(in crate::ui) fn delete_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_list_open {
        return Task::none();
    }
    // A line break can never match a saved list — the writer flattens line
    // breaks to spaces — but the shared refusal keeps the save flow's
    // `Use one line` note instead of misleadingly reading `No such playlist`.
    let Some(name) =
        naming::checked_name_or_note(&player.save_list_name, &mut player.save_list_note)
    else {
        return Task::none();
    };
    if let Some(index) = saved_playlist_index(player, name) {
        let stored_name = player.saved_playlists[index].name.clone();
        remove_saved_playlist(player, index, &stored_name);
        player.save_list_open = false;
        player.save_list_note = None;
    } else {
        player.save_list_note = Some(SAVE_LIST_NO_SUCH_NOTE);
    }
    Task::none()
}

/// The Playlists context menu's `Delete list` row: remove the saved song list
/// the selected sentinel row names, and that row. A no-op unless the Playlists
/// view is showing, a row is selected, that row is a saved list's sentinel,
/// and a saved list still carries the row's name (a stale row changes
/// nothing). The entry leaves `saved_playlists` and the showing list drops its
/// row — cached title and label and the selection with it, keeping a sorted
/// view's permutation consistent — in place. When the deleted list's ids are
/// still resolving into the hidden shared songs buffer, that resolution is
/// invalidated and the buffer left empty, so its late reply cannot switch back
/// to Songs and show the list whose row is gone; another saved list's pending
/// resolution is left alone. Returns no task: no fetch, no Apple Music
/// request, and no panel open. The shared persist sweep stores the shortened
/// `user_playlist=` lines afterwards, exactly as
/// [`delete_list_submitted`] does. The showing songs, playback, and every
/// other saved list are untouched.
pub(in crate::ui) fn delete_selected_saved_list(player: &mut WinampPlayer) -> Task<Message> {
    let Some((saved_index, row_name)) = selected_saved_list(player) else {
        return Task::none();
    };
    // A resolution for this row may still be in flight after the user backed
    // out to Playlists. Its reply belongs to a saved list that is about to be
    // gone, so cancel it and leave the hidden songs buffer empty; applying it
    // would switch back to Songs and show the deleted list. The saved-list
    // name and generation checks keep a superseded or other list's resolution
    // untouched.
    remove_saved_playlist(player, saved_index, &row_name);
    player.playlists.remove_selected_row();
    Task::none()
}
