//! The `Save list` button's naming panel and the saved song lists' open path:
//! saving the showing song list's ids under a name, and resolving a saved
//! list's ids back to songs when its Playlists row opens.
//!
//! Saving mirrors the equalizer's Save preset panel (see `handlers::mixer`),
//! because the two are the same naming-panel shape over different payloads:
//! the toggle closes every other transient panel, an empty or colon- or
//! line-break-bearing name is refused inline, and a same-name save replaces
//! in place.

use std::time::Duration;

use iced::Task;

use crate::settings::SavedPlaylist;
use crate::timeout::with_timeout;
use crate::ui::loading::{FETCH_TIMEOUT, RequestGeneration, fetch_timeout_report};
use crate::ui::views::{
    SAVE_LIST_COLON_NAME_NOTE, SAVE_LIST_EMPTY_NAME_NOTE, SAVE_LIST_INPUT_ID,
    SAVE_LIST_LINE_BREAK_NAME_NOTE, SAVE_LIST_NO_SUCH_NOTE,
};
use crate::ui::{CurrentView, Message, SongsOrigin, WinampPlayer};

use super::browse::selection::show_group_songs;
use super::browse::switch_view;
use super::window::toggle_window_shade;

fn saved_playlist_index(player: &WinampPlayer, name: &str) -> Option<usize> {
    player
        .saved_playlists
        .iter()
        .position(|saved| saved.name.eq_ignore_ascii_case(name))
}

/// The browse button row's `Save list` button: flip the naming panel that
/// saves the showing song list. On a view other than the shared songs list,
/// or with it empty, loading, or failed, the press is a no-op like Sort's
/// no-ops — there is no list to save. Opening closes every other transient
/// panel, starts with an empty box, and focuses and selects the name box;
/// while shaded it first restores the window. Closing only clears the flag.
/// The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_save_list(player: &mut WinampPlayer) -> Task<Message> {
    if player.save_list_open {
        player.save_list_open = false;
        return Task::none();
    }
    if !can_save_showing_list(player) {
        return Task::none();
    }
    player.close_transient_panels();
    player.save_list_open = true;
    player.save_list_name.clear();
    player.save_list_note = None;
    let focus = Task::batch([
        iced::widget::operation::focus(SAVE_LIST_INPUT_ID),
        iced::widget::operation::select_all(SAVE_LIST_INPUT_ID),
    ]);
    if player.shaded {
        Task::batch([toggle_window_shade(player), focus])
    } else {
        focus
    }
}

/// Whether the shared songs list is showing something saveable: a loaded,
/// failed-free, non-empty `Songs` view. The flat lists and every parent level
/// are out — the button saves what the rows show, and only the shared songs
/// buffer holds song rows this run assembled.
fn can_save_showing_list(player: &WinampPlayer) -> bool {
    player.current_view == CurrentView::Songs
        && !player.songs.loading
        && player.songs.error.is_none()
        && !player.songs.items.is_empty()
}

/// A keystroke in the Save list box: store the typed name and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn save_list_name_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.save_list_name = text;
    player.save_list_note = None;
    Task::none()
}

/// Enter or the panel's `Save` button: with the panel open, save the showing
/// song list — its song ids in showing order — under the trimmed typed name
/// and close the panel; an empty name keeps the panel open with the
/// `Type a name` note, a name containing `:` shows `Use it without a
/// colon` (the settings line's separator), and a name carrying a line
/// break (a multi-line paste can put one in the box; typing cannot) shows
/// `Use one line`, mirroring [`crate::ui::handlers::mixer`]'s save-preset
/// refusals. On success an existing save of the
/// same name (case-insensitive) is replaced in place — its ids update and
/// its stored name as first saved stays — otherwise the list pushes onto the
/// end of the saved lists. The showing list is untouched, exactly as
/// Winamp's save clears nothing in the playlist editor. The persist runs
/// through the shared [`WinampPlayer::persist_settings_if_changed`] sweep
/// after the message, so the saved file carries the new `user_playlist=`
/// line with no dedicated write here.
pub(in crate::ui) fn save_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_list_open {
        return Task::none();
    }
    let name = player.save_list_name.trim();
    if name.is_empty() {
        player.save_list_note = Some(SAVE_LIST_EMPTY_NAME_NOTE);
        return Task::none();
    }
    if name.contains(':') {
        player.save_list_note = Some(SAVE_LIST_COLON_NAME_NOTE);
        return Task::none();
    }
    // A `\n` or `\r` in the name would split the row's
    // `user_playlist=<name>:<ids>` line in two in the saved file and let
    // the name's tail be read as settings lines of its own, so the save
    // refuses it like a colon name (the file writer's flatten guard in
    // `settings::text` stays as defense in depth over this seam).
    if name.contains(['\n', '\r']) {
        player.save_list_note = Some(SAVE_LIST_LINE_BREAK_NAME_NOTE);
        return Task::none();
    }
    let song_ids = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    if let Some(index) = saved_playlist_index(player, name) {
        player.saved_playlists[index].song_ids = song_ids;
    } else {
        player.saved_playlists.push(SavedPlaylist {
            name: name.to_string(),
            song_ids,
        });
    }
    player.save_list_open = false;
    player.save_list_note = None;
    Task::none()
}

/// The panel's `Delete` button: with the panel open, remove the saved song
/// list matching the trimmed typed name and close the panel, mirroring
/// [`save_list_submitted`]'s refusals and the Save preset panel's delete
/// ([`crate::ui::handlers::mixer::delete_preset_submitted`]): an empty trimmed
/// name keeps the panel open with `Type a name`, a name containing `:`
/// shows `Use it without a colon` (the settings line's separator), and a
/// name carrying a line break (a multi-line paste can put one in the box)
/// shows `Use one line`, each with
/// no removal; a name case-insensitively matching a saved list removes
/// exactly that entry in stored order from
/// [`WinampPlayer::saved_playlists`], keeping every other list's position;
/// a name matching no saved list shows `No such playlist` and keeps the
/// panel open. No dedicated write: the shared persist sweep stores the
/// shortened `user_playlist=` lines. Deleting a list whose songs are
/// currently showing touches only the saved list — the showing rows, the
/// playing track, and the transport are untouched, like a removed preset's
/// applied curve.
pub(in crate::ui) fn delete_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.save_list_open {
        return Task::none();
    }
    let name = player.save_list_name.trim();
    if name.is_empty() {
        player.save_list_note = Some(SAVE_LIST_EMPTY_NAME_NOTE);
        return Task::none();
    }
    if name.contains(':') {
        player.save_list_note = Some(SAVE_LIST_COLON_NAME_NOTE);
        return Task::none();
    }
    // A `\n` or `\r` in the name can never match a saved list — the writer
    // flattens line breaks to spaces — but the note mirrors the save flow's
    // `Use one line` instead of misleadingly reading `No such playlist`.
    if name.contains(['\n', '\r']) {
        player.save_list_note = Some(SAVE_LIST_LINE_BREAK_NAME_NOTE);
        return Task::none();
    }
    if let Some(index) = saved_playlist_index(player, name) {
        player.saved_playlists.remove(index);
        player.save_list_open = false;
        player.save_list_note = None;
    } else {
        player.save_list_note = Some(SAVE_LIST_NO_SUCH_NOTE);
    }
    Task::none()
}

/// The longest a saved list's whole id resolution may run before the UI
/// gives up on it: the browse fetches' [`FETCH_TIMEOUT`], because a saved
/// list is one browse request even though it resolves its ids one by one.
///
/// Each `resolve_song` is bounded on its own (the REST client's own request
/// timeout), but the loop is not: a saved list of a few hundred ids against a
/// stalled network would keep the songs panel on "Loading…" for the whole
/// list — minutes or more — with no report and no way back. One bound over
/// the loop turns that into the same reported failure a browse fetch shows.
pub(in crate::ui) const SAVED_LIST_RESOLVE_TIMEOUT: Duration = FETCH_TIMEOUT;

/// A Playlists row whose id is the sentinel pressed once: open the saved
/// list the row names. The row carries the saved list's name, so a
/// Sort/reverse of the Playlists view cannot mis-route the press; the saved
/// list with that name — or none, when a stale press outlived its row —
/// decides. The songs level is cleared and marked in flight while the ids
/// resolve, so a press during the resolution cannot act on stale rows, and
/// the task reports one message the ordinary browse-reply path delivers,
/// with the ids resolved in saved order and the ones the library no longer
/// answers dropped. The whole resolution is bounded by
/// [`SAVED_LIST_RESOLVE_TIMEOUT`], so a network that never answers reports a
/// failed songs list rather than leaving it loading forever.
pub(in crate::ui) fn user_playlist_selected(
    player: &mut WinampPlayer,
    row_name: &str,
) -> Task<Message> {
    let Some(song_ids) = player
        .saved_playlists
        .iter()
        .find(|saved| saved.name == row_name)
        .map(|saved| saved.song_ids.clone())
    else {
        return Task::none();
    };
    let service = player.apple_music_service.clone();
    // The twin of every browse navigation's clear-then-issue step: drop the
    // stale rows first, then issue the request's generation, so a genre or
    // album fetch in flight is superseded and stale rows cannot be pressed.
    player.songs.clear();
    let generation = player.songs.begin_fetch();
    player.songs_origin = SongsOrigin::UserPlaylist;
    switch_view(player, CurrentView::Songs);
    resolve_into(
        &service,
        song_ids,
        generation,
        SAVED_LIST_RESOLVE_TIMEOUT,
        row_name.to_string(),
    )
}

/// One saved list's resolution as a task: resolve `song_ids` through
/// `resolve_song` in saved order under `timeout`, and map the outcome to the
/// stamped browse reply — the songs on success, a `SongsLoadFailed` report
/// naming `row_name` when the bound expires (after the report is echoed to
/// stderr, as every fetch timeout's is). A resolution a newer songs request
/// superseded maps to `Message::Ignored`, exactly as
/// [`crate::ui::loading::fetch_into`] does for a browse fetch.
///
/// `timeout` is a parameter, not a use of [`SAVED_LIST_RESOLVE_TIMEOUT`], for
/// the same reason `fetch_into`'s is: a test drives the expired-bound path
/// with a short bound instead of waiting out the production one.
pub(in crate::ui) fn resolve_into(
    service: &crate::apple_music::AppleMusicService,
    song_ids: Vec<String>,
    generation: RequestGeneration,
    timeout: Duration,
    row_name: String,
) -> Task<Message> {
    let service = service.clone();
    Task::perform(
        async move {
            with_timeout(timeout, async move {
                let mut songs = Vec::with_capacity(song_ids.len());
                for id in song_ids {
                    if let Some(song) = service.resolve_song(&id).await {
                        songs.push(song);
                    }
                }
                songs
            })
            .await
        },
        move |resolution| {
            if !generation.is_current() {
                // A newer songs request for the same level supersedes this
                // resolution, exactly as a browse fetch does.
                return Message::Ignored;
            }
            let reply = match resolution {
                Some(songs) => Message::UserPlaylistLoaded(songs),
                None => {
                    let context = format!("opening saved song list {row_name:?}");
                    let report = fetch_timeout_report(&context, timeout);
                    eprintln!("{report}");
                    // The shared songs buffer is the one this resolution
                    // cleared, so its failure message is the one that clears
                    // the loading flag and shows the report in the panel.
                    Message::SongsLoadFailed(report)
                }
            };
            Message::BrowseReply {
                issued: generation.issued(),
                reply: Box::new(reply),
            }
        },
    )
}

/// A resolved saved song list is showing: store the songs in the shared
/// songs buffer under `SongsOrigin::UserPlaylist`, exactly as a genre's or a
/// year's group stores. The rows play, sort, reverse, shuffle, and report
/// through the ordinary song-list paths from here.
pub(in crate::ui) fn user_playlist_loaded(
    player: &mut WinampPlayer,
    songs: Vec<crate::library::Song>,
) -> Task<Message> {
    show_group_songs(player, songs, SongsOrigin::UserPlaylist)
}
