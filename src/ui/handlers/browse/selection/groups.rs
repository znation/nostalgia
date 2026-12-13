//! The in-memory group levels' row presses: showing a Genre, Year, or
//! Composer's songs in the shared songs buffer, and the direct play of the
//! selected group.

use iced::Task;

use crate::library::Song;
use crate::ui::handlers::playback;
use crate::ui::{CurrentView, Message, SongsOrigin, WinampPlayer};

use super::super::{fetch, group_songs_at, scroll, selected_group, switch_view};

/// Show an in-memory song group (a genre's or a year's) in the shared songs
/// buffer and record its origin for Back. Starting a songs fetch generation
/// makes an in-flight album or playlist reply stale.
pub(in crate::ui) fn show_group_songs(
    player: &mut WinampPlayer,
    songs: Vec<Song>,
    origin: SongsOrigin,
) -> Task<Message> {
    player.songs.begin_fetch();
    fetch::store_songs(&mut player.songs, songs);
    player.songs_origin = origin;
    switch_view(player, CurrentView::Songs);
    scroll::scroll_browse_to_top()
}

/// The group levels' direct play: play the selected genre's, year's, or
/// composer's songs, already grouped in memory. A non-group view or no selected
/// row schedules nothing. Otherwise it resolves the selected row's songs and
/// origin through [`selected_group`], stores them through the same
/// [`show_group_songs`] transition the open path uses — recording
/// `SongsOrigin::Genre`, `SongsOrigin::Year`, or `SongsOrigin::Composer` for
/// Back — and starts row 0 through the same playback handler a row press goes
/// through when the stored list is non-empty. A group with no songs stores an
/// empty `Songs` list and starts nothing.
pub(in crate::ui) fn play_selected_group(player: &mut WinampPlayer) -> Task<Message> {
    let Some((songs, origin)) = selected_group(player) else {
        return Task::none();
    };
    let scroll = show_group_songs(player, songs, origin);
    if player.songs.items.is_empty() {
        return scroll;
    }
    let epoch = player.songs.epoch;
    Task::batch([scroll, playback::track_selected(player, epoch, 0)])
}

/// A genre's row was opened: show the genre's songs, already grouped in
/// memory, in the shared songs buffer and record the origin for Back. A stale
/// epoch or out-of-range index is rejected like the playlist twin's. Starting
/// a songs fetch generation makes an in-flight album or playlist reply stale.
pub(in crate::ui) fn genre_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some((songs, origin)) = group_songs_at(&player.genres, epoch, index, SongsOrigin::Genre)
    else {
        return Task::none();
    };
    show_group_songs(player, songs, origin)
}

/// A year's row was opened: the Years twin of [`genre_selected`], showing the
/// year's songs in the shared songs buffer with `SongsOrigin::Year` for Back.
pub(in crate::ui) fn year_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some((songs, origin)) = group_songs_at(&player.years, epoch, index, SongsOrigin::Year)
    else {
        return Task::none();
    };
    show_group_songs(player, songs, origin)
}

/// A composer's row was opened: the Composers twin of [`year_selected`],
/// showing the composer's songs in the shared songs buffer with
/// `SongsOrigin::Composer` for Back.
pub(in crate::ui) fn composer_selected(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let Some((songs, origin)) =
        group_songs_at(&player.composers, epoch, index, SongsOrigin::Composer)
    else {
        return Task::none();
    };
    show_group_songs(player, songs, origin)
}
