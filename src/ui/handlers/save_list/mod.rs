//! The saved song lists: the `Save list` naming panel, the `Export list`
//! naming panel, the `Import list` naming panel, the `ADD TO LIST` panel, the
//! Playlists context menu's rename, delete, and move rows, the saved lists' open path,
//! and the Apple Music writes that mirror them.
//!
//! Each flow lives in its own child module: saving a list and its remote create
//! in [`save`], exporting a list's ids to a text file in [`export`], reading a
//! text file's ids back as a saved list in [`import`], appending
//! one song and its remote add in [`append`], renaming, deleting, moving, and
//! editing a stored list in [`manage`], and resolving a list's ids into songs
//! in [`open`]. The lookups and panel-open path every child shares stay here,
//! next to the re-exports that keep each handler's `save_list::name` path
//! unchanged.
//!
//! Saving mirrors the equalizer's Save preset panel (see [`super::save_preset`]),
//! because the two are the same naming-panel shape over different payloads:
//! the toggle closes every other transient panel, an empty or colon- or
//! line-break-bearing name is refused inline, and a same-name save replaces
//! in place.

use std::time::Duration;

use iced::Task;

use crate::apple_music::AppleMusicError;
use crate::library::{Playlist, Song, song_ids};
use crate::music_error::AppleMusicErrorKind;
use crate::settings::SavedPlaylist;
use crate::timeout::with_timeout;
use crate::ui::loading::{
    FETCH_TIMEOUT, RequestGeneration, fetch_failure_report, fetch_timeout_report,
    session_query_into,
};
use crate::ui::naming;
use crate::ui::views::{
    ADD_TO_LIST_INPUT_ID, SAVE_LIST_INPUT_ID, SAVE_LIST_NO_SUCH_NOTE, SAVE_LIST_SYNC_AUTH_NOTE,
    SAVE_LIST_SYNC_FAILED_NOTE, SAVE_LIST_SYNC_SAVING_NOTE, SAVE_LIST_SYNC_SUCCESS_NOTE,
    SAVE_LIST_SYNC_THROTTLED_NOTE, SAVE_LIST_TAKEN_NAME_NOTE,
};
use crate::ui::{CurrentView, Message, SAVED_PLAYLIST_ROW_ID, SongsOrigin, WinampPlayer};

use super::browse::selection::show_group_songs;
use super::browse::{refresh_saved_playlist_rows, selected_group_ref, switch_view};
use super::{focus_input, restore_window_before};

mod append;
mod export;
mod import;
mod manage;
mod open;
mod save;

pub(in crate::ui) use self::append::*;
pub(in crate::ui) use self::export::*;
pub(in crate::ui) use self::import::*;
pub(in crate::ui) use self::manage::*;
pub(in crate::ui) use self::open::*;
pub(in crate::ui) use self::save::*;

/// The index in `player.saved_playlists` of the saved list named `name`,
/// matched case-insensitively, or `None` when no saved list has that name.
/// The first match wins.
pub(in crate::ui) fn saved_playlist_index(player: &WinampPlayer, name: &str) -> Option<usize> {
    player
        .saved_playlists
        .iter()
        .position(|saved| saved.name.eq_ignore_ascii_case(name))
}

/// Whether a Playlists row is the sentinel row standing for the saved list
/// named `name`: the shared sentinel id plus a case-insensitive name match, so
/// a Sort or reverse of the view cannot misidentify the row.
fn is_saved_list_row(row: &Playlist, name: &str) -> bool {
    row.id == SAVED_PLAYLIST_ROW_ID && row.name.eq_ignore_ascii_case(name)
}

/// Keep a cached Playlists sentinel row's song count current after an append or
/// a removal, without rebuilding the list: find the saved list by name ignoring
/// case and, when the loaded Playlists list holds a sentinel row with that name,
/// write the list's id count into it in place — the same row edit
/// [`rename_list_submitted`] makes for a name. The Playlists selection, list
/// epoch, and cached row order are untouched; a not-yet-loaded list holds no
/// sentinel row and is left to its next fetch, which counts the list itself.
fn sync_saved_playlist_row_count(player: &mut WinampPlayer, name: &str) {
    let Some(index) = saved_playlist_index(player, name) else {
        return;
    };
    let count = player.saved_playlists[index].song_ids.len();
    if let Some(row) = player
        .playlists
        .items
        .iter_mut()
        .find(|row| is_saved_list_row(row, name))
    {
        row.song_count = Some(count);
    }
}

/// The Playlists context menu's selected row when it names a saved list:
/// returns the saved list's index and the row's name. A no-op view, no
/// selection, a row that is not a saved list's sentinel, or a stale sentinel
/// whose saved list is gone all yield `None`.
pub(in crate::ui) fn selected_saved_list(player: &WinampPlayer) -> Option<(usize, String)> {
    if player.current_view != CurrentView::Playlists {
        return None;
    }
    let index = player.playlists.selected()?;
    let row = player.playlists.items.get(index)?;
    if row.id != SAVED_PLAYLIST_ROW_ID {
        return None;
    }
    let saved_index = saved_playlist_index(player, &row.name)?;
    Some((saved_index, row.name.clone()))
}

/// The stored index of the saved list whose sentinel row is the Playlists row
/// at rendered `index`: the same sentinel check and name resolution
/// [`selected_saved_list`] applies to the selected row, applied to `index`
/// instead, through the same [`saved_playlist_index`] seam. The Playlists row
/// drag's drop resolves its source through it. A row that is not a saved
/// list's sentinel, an index past the rows, or a stale sentinel whose saved
/// list is gone all yield `None`.
pub(in crate::ui) fn saved_list_index_at(player: &WinampPlayer, index: usize) -> Option<usize> {
    let row = player.playlists.items.get(index)?;
    if row.id != SAVED_PLAYLIST_ROW_ID {
        return None;
    }
    saved_playlist_index(player, &row.name)
}

/// Cancels the pending saved-list resolution for the saved list named `name`
/// when the shared songs buffer still holds that resolution: bumps the songs
/// request generation, empties the hidden buffer, and forgets the pending
/// record, so a reply that lands later is dropped instead of switching back
/// to Songs and showing a list that is being — or already — removed. A
/// pending resolution for another saved list, a loaded or failed list, and a
/// list that is not resolving are left alone.
fn cancel_pending_resolution(player: &mut WinampPlayer, name: &str) {
    let resolving = player.songs.loading
        && matches!(player.songs_origin, SongsOrigin::UserPlaylist(_))
        && player
            .resolving_saved_list
            .as_ref()
            .is_some_and(|(pending, issued)| pending == name && player.songs.is_current(*issued));
    if resolving {
        player.songs.begin_fetch();
        player.songs.store(Vec::new());
        player.resolving_saved_list = None;
    }
}

/// The shared open path of the panel's Save and Rename modes: close every
/// other transient panel, open this one with `name` in the box and no note,
/// start a fresh sync session so a reply to an earlier open is stale, and
/// focus and select the box in a restored window.
fn open_naming_panel(player: &mut WinampPlayer, name: &str) -> Task<Message> {
    player.close_transient_panels();
    player.save_list_open = true;
    player.save_list_name.clear();
    player.save_list_name.push_str(name);
    player.save_list_note = None;
    // A fresh panel session: a reply to a save issued before this open is stale.
    player.save_list_sync_epoch += 1;
    restore_window_before(player, focus_input(SAVE_LIST_INPUT_ID))
}
