//! Pure text resolution for the browse rows: the empty and loading placeholder
//! wording, the playlist number prefix, the artist/album/playlist/song row
//! labels, and the item-count and playing-time footers. Everything here is
//! data in, string (or row tuple) out, so it is testable without an iced
//! renderer; the widgets that draw these values live in [`super`].

use std::borrow::Cow;

use crate::library::{Album, Artist, ContentRating, Playlist, Song};
use crate::ui::CurrentView;
use crate::ui::views::{album_row_label, format_minutes_seconds, format_track_time};

/// The placeholder a browse view shows when its list has no rows: one wording
/// per browse level, so an empty browse panel names the list rather than
/// showing a blank panel. Pure so the per-level wording is testable without
/// an iced renderer, like the button label helpers below.
pub(in crate::ui::views) fn empty_list_label(view: &CurrentView) -> &'static str {
    match view {
        CurrentView::Artists => "No artists",
        CurrentView::Albums => "No albums",
        CurrentView::Songs => "No songs",
        CurrentView::AllSongs => "No songs",
        CurrentView::AllAlbums => "No albums",
        CurrentView::RecentlyAdded => "No recently added albums",
        CurrentView::RecentlyPlayed => "No recently played songs",
        CurrentView::Playlists => "No playlists",
        CurrentView::Genres => "No genres",
        CurrentView::Years => "No years",
        CurrentView::Composers => "No composers",
    }
}

/// The placeholder a browse view shows when its list has no rows, choosing
/// between a fetch failure, "still loading", and "loaded, but empty".
///
/// `error` is the list's most recent fetch-failure report (see
/// `crate::ui::browse::BrowseList::fail`/`crate::ui::browse::BrowseList::clear`):
/// when present it wins, so a backend failure is shown rather than misread as
/// an empty library.
/// Otherwise `loading` is the list's load state: true means the reply the
/// navigation just scheduled is still in flight, so the panel reads as
/// loading rather than as an empty library; false means a reply landed —
/// possibly an empty one — so [`empty_list_label`] names the list.
///
/// `search_active` marks the Songs list as holding a library search's results
/// rather than a browsed album's songs. A search that matched nothing then
/// reads as "no matches" instead of the album-level [`empty_list_label`]
/// wording, which would blame the album the search was issued from. The update
/// loop's `SearchSubmitted` arm is the only arm that sets it true, and it
/// always shows the Songs view, so the flag is only ever true with
/// `view == Songs`. Pure, like
/// [`empty_list_label`], so every wording is testable without an iced
/// renderer.
pub(in crate::ui::views) fn browse_placeholder<'a>(
    view: &CurrentView,
    loading: bool,
    error: Option<&'a str>,
    search_active: bool,
) -> &'a str {
    if let Some(error) = error {
        error
    } else if loading {
        "Loading…"
    } else if search_active {
        "No songs match your search"
    } else {
        empty_list_label(view)
    }
}

/// The prefix the browse list puts before a row's title: its 1-based
/// position and a period, with a `▶ ` marker first when the row is the
/// currently playing track. The playing rows now build from
/// [`ROW_MARKER`] and this function's number half so the marker can draw
/// Tiny5 (see `row.rs`'s `row_prefix_mark`), so this composition pins the
/// marker/number order the widgets must keep reproducing. Pure, so the
/// order is testable without an iced renderer.
#[cfg(test)]
pub(in crate::ui::views) fn row_prefix(position: usize, is_current: bool) -> String {
    let number = row_number_prefix(position);
    if is_current {
        format!("{ROW_MARKER} {number}")
    } else {
        number
    }
}

/// The playing-row marker `row_prefix` (the test-fenced composition pin)
/// composes first. Tiny5 covers `▶` at the
/// on-grid size while Silkscreen does not (see `theme::shape_font`), so a playing
/// row draws it as its own face in `row.rs` rather than inside one string.
pub(in crate::ui::views) const ROW_MARKER: &str = "▶";

/// The prefix's number half — the part the row draws in the letterform face.
/// `row_prefix` composes the same string, adding [`ROW_MARKER`] first when the
/// row is playing; `row.rs` builds a playing row from these pieces so the
/// marker carries the shape face (`theme::shape_font`) and the number the
/// letterform face (`theme::ui_font`).
pub(in crate::ui::views) fn row_number_prefix(position: usize) -> String {
    format!("{}. ", position + 1)
}

/// The browse row an artist becomes: its name, its album count (``"1 album"``,
/// ``"2 albums"``, or no label when it has none), and the current-track flag.
/// Artists are never the currently playing row, so the flag is always false.
/// The press message is [`crate::ui::Message::SelectRow`], built by
/// [`super::scrollable_list_element`] from the row's position and its list's
/// epoch, so building a row never clones the artist's id — the update loop
/// resolves the index back to an id only when the row is actually opened.
///
/// `cached_label` is the album-count label the loaded list stored for this row
/// (see `BrowseList::store_with_labels`), borrowed so a refresh of a large
/// artist list does not format and allocate the same count again. `None` — a
/// list stored without a cache, as a test may do — falls back to composing the
/// label with [`album_count_label`], so the rendered row is unchanged.
pub(in crate::ui::views) fn artist_row<'a>(
    artist: &'a Artist,
    cached_label: Option<&'a str>,
) -> (Cow<'a, str>, Cow<'a, str>, bool) {
    let label = match cached_label {
        Some(label) => Cow::Borrowed(label),
        None => album_count_label(artist.album_count),
    };
    (Cow::Borrowed(artist.name.as_str()), label, false)
}

/// The secondary label an artist row shows for its album count: no label for
/// `0` (the mockup's artist with no albums shows no count), `"1 album"` for
/// one, and `"N albums"` otherwise. The empty label borrows so the common
/// no-albums row allocates nothing.
pub(in crate::ui::views) fn album_count_label(count: usize) -> Cow<'static, str> {
    match count {
        0 => Cow::Borrowed(""),
        1 => Cow::Borrowed("1 album"),
        count => Cow::Owned(format!("{count} albums")),
    }
}

/// The footer beneath a loaded Artists list: `"<count> artist(s)"`, followed
/// by `" - "` and the artists' summed `album_count` (saturating). While
/// `selected` names an artist with a non-zero `album_count`, the sum is
/// preceded by that artist's count (`3 artists - 2/5 albums`), the noun
/// following the total. Otherwise (no selection, an index past the list, or a
/// selected count of `0`) the plain [`album_count_label`] of the total follows.
/// A sum of `0` leaves the artist part alone, like the row rule that shows no
/// count for `0`: a signed-in artist whose name matched no album has a count
/// of `0`, and `0 albums` or `0/5 albums` would mislead.
pub(in crate::ui::views) fn artist_list_summary(
    artists: &[Artist],
    selected: Option<usize>,
) -> String {
    let summary = list_count_summary(artists.len(), "artist", "artists");
    let total = artists
        .iter()
        .fold(0usize, |sum, artist| sum.saturating_add(artist.album_count));
    if total == 0 {
        return summary;
    }
    match selected
        .and_then(|index| artists.get(index))
        .map(|artist| artist.album_count)
        .filter(|&count| count != 0)
    {
        Some(count) => {
            let noun = if total == 1 { "album" } else { "albums" };
            format!("{summary} - {count}/{total} {noun}")
        }
        None => format!("{summary} - {}", album_count_label(total)),
    }
}

/// The browse row an album becomes: its display title (`<artist> - <title>`,
/// or the title alone when the artist is empty; see [`Album::display_title`]),
/// its release year (when known) and total running time ([`album_row_label`];
/// `--:--` when the source supplied no songs), and the current-track flag.
/// Albums are never the currently playing row, so the flag is always false.
/// [`super::scrollable_list_element`] supplies the press message from the
/// row's position and list epoch.
///
/// `cached_title` and `cached_label` are the title and running time the loaded
/// list stored for this row (see `BrowseList::store_with_row_text`), borrowed
/// so a refresh of a large album library does not re-join every artist and
/// title and reformat every duration. `None` — a list stored without caches,
/// as a test may do — falls back to composing the title and formatting the
/// duration for this row, so the rendered row is unchanged.
pub(in crate::ui::views) fn album_row<'a>(
    album: &'a Album,
    cached_title: Option<&'a str>,
    cached_label: Option<&'a str>,
) -> (Cow<'a, str>, Cow<'a, str>, bool) {
    let title = match cached_title {
        Some(title) => Cow::Borrowed(title),
        None => album.display_title(),
    };
    let label = match cached_label {
        Some(label) => Cow::Borrowed(label),
        None => Cow::Owned(album_row_label(album)),
    };
    (title, label, false)
}

/// The secondary label a playlist row shows for a stored song count: a saved
/// list's own id count (`1 song`, `N songs`, including `0 songs`), or the
/// `View Songs` hint when the source reports no count (every library
/// playlist). Pure so the singular and plural wording is testable without an
/// iced renderer.
pub(in crate::ui::views) fn playlist_count_label(count: Option<usize>) -> Cow<'static, str> {
    match count {
        None => Cow::Borrowed("View Songs"),
        Some(1) => Cow::Borrowed("1 song"),
        Some(count) => Cow::Owned(format!("{count} songs")),
    }
}

/// The browse row a playlist becomes: its name, its stored song count (or the
/// "View Songs" hint for a library playlist, see [`playlist_count_label`]),
/// and the current-track flag. Playlists are never the currently playing row,
/// so the flag is always false. [`super::scrollable_list_element`] supplies the press
/// message from the row's position and list epoch.
pub(in crate::ui::views) fn playlist_row<'a>(
    playlist: &'a Playlist,
) -> (Cow<'a, str>, Cow<'a, str>, bool) {
    (
        Cow::Borrowed(playlist.name.as_str()),
        playlist_count_label(playlist.song_count),
        false,
    )
}

/// The browse row a song becomes: its display title (`<artist> - <title>`,
/// or the title alone when the artist is empty; see [`Song::display_title`]),
/// with a trailing ` E` content-rating marker appended when Apple Music
/// reports the track as explicit (`Song::content_rating` is
/// `Some(ContentRating::Explicit)`; see [`ContentRating::Explicit`]); Clean
/// and unrated tracks stay unmarked, so the rating is visible at a glance
/// where the user picks the track. `has_note` appends a trailing ` N` marker
/// after the rating marker — an explicit noted song reads `Title E N` — when
/// the song carries a saved note, so the user's own annotations are visible
/// at a glance too.
/// The track's formatted length ([`format_track_time`]) is the secondary
/// label, and the third tuple item is whether it is the currently playing
/// track (true only when `current_track` names this song). The flag feeds
/// [`super::scrollable_list_element`]'s `▶`
/// prefix and white text, so the song list reads as a playlist; the press message
/// is that builder's [`crate::ui::Message::SelectRow`], not this row's.
///
/// `cached_title` and `cached_label` are the title and length the loaded list
/// stored for this row (see `BrowseList::store_with_row_text`), borrowed so a
/// refresh of a large library does not compose and allocate a fresh `String`
/// per track. `None` — a list stored without caches, as a test may do — falls
/// back to composing the title and formatting the duration for this row, so
/// the rendered row is unchanged. The markers are appended to whichever title
/// the row renders — the cached one included — so the list's cached `titles`
/// (built by `store_songs` in `crate::ui::handlers::browse::fetch`) keep the
/// unmarked display title and Jump to File matching is unaffected; only a
/// marked row's extra allocation turns the borrowed title into an owned one.
pub(in crate::ui::views) fn song_row<'a>(
    song: &'a Song,
    cached_title: Option<&'a str>,
    cached_label: Option<&'a str>,
    current_track: Option<&str>,
    has_note: bool,
) -> (Cow<'a, str>, Cow<'a, str>, bool) {
    let title = match cached_title {
        Some(title) => Cow::Borrowed(title),
        None => song.display_title(),
    };
    let title = if matches!(song.content_rating, Some(ContentRating::Explicit)) {
        Cow::Owned(format!("{title} E"))
    } else {
        title
    };
    let title = if has_note {
        Cow::Owned(format!("{title} N"))
    } else {
        title
    };
    let label = match cached_label {
        Some(label) => Cow::Borrowed(label),
        None => Cow::Owned(format_track_time(song.duration_ms)),
    };
    (title, label, Some(song.id.as_str()) == current_track)
}

/// The item-count footer for a loaded playlist or grouped list:
/// `"<count> <noun>"`, with `singular` chosen exactly when `count == 1` and
/// `plural` otherwise. Unlike [`song_list_summary`] it has no time total and
/// formats any count, including `0`, so the wording is testable without an
/// iced renderer.
pub(in crate::ui::views) fn list_count_summary(
    count: usize,
    singular: &str,
    plural: &str,
) -> String {
    let noun = if count == 1 { singular } else { plural };
    format!("{count} {noun}")
}

/// Appends the offline-cache note to a loaded list's footer summary, so a
/// list served from the offline browse cache reads as stale beside its rows
/// (see `crate::settings::cache::CACHED_LIBRARY_NOTE`, which the failure
/// handlers set into the list). `None` — a live list — returns the summary
/// unchanged. Pure, like the summaries it appends to.
pub(in crate::ui::views) fn with_cache_note(summary: String, note: Option<&str>) -> String {
    match note {
        Some(note) => format!("{summary} ({note})"),
        None => summary,
    }
}

/// The count-and-time footer beneath a loaded album list: `"<count> album(s) -
/// <total>"`, or `"<count> album(s) - <selected>/<total>"` while `selected`
/// indexes an album in the list (an index past the list falls back to the plain
/// form), with the singular `album` for a count of one and the total, the
/// sum of the albums' `duration_ms` from [`format_minutes_seconds`], followed by
/// a `+` when any album has `duration_ms == 0` (no reported songs), like
/// [`song_list_summary`]'s unknown-length rule; an unknown-length selection gets
/// the same `+`. The sum uses `u64::saturating_add` so a large list cannot
/// overflow. Pure so the wording is testable without an iced renderer.
pub(in crate::ui::views) fn album_list_summary(
    albums: &[Album],
    selected: Option<usize>,
) -> String {
    let total_ms = albums
        .iter()
        .fold(0u64, |total, album| total.saturating_add(album.duration_ms));
    let noun = if albums.len() == 1 { "album" } else { "albums" };
    let mark = |known: bool, ms: u64| {
        let time = format_minutes_seconds(ms);
        if known { time } else { format!("{time}+") }
    };
    let total = mark(albums.iter().all(|album| album.duration_ms != 0), total_ms);
    match selected.and_then(|index| albums.get(index)) {
        Some(album) => format!(
            "{} {} - {}/{}",
            albums.len(),
            noun,
            mark(album.duration_ms != 0, album.duration_ms),
            total
        ),
        None => format!("{} {} - {}", albums.len(), noun, total),
    }
}

/// The count-and-time footer beneath a loaded song list: `"<count> song(s) -
/// <total>"`, or `"<count> song(s) - <selected>/<total>"` while `selected`
/// indexes a song in the list (an index past the list falls back to the plain
/// form), with the singular `song` for a
/// count of one and the total from [`format_minutes_seconds`] (whose zero total
/// is a real `"0:00"`, not the per-track `"--:--"` placeholder). Every entry
/// counts, including one whose `duration_ms` is `0` (no known length): a total
/// covering such an entry, and an unknown-length selection, get a trailing `+`
/// like Winamp's (`3:30+`, `0:00+`). The durations are summed
/// with `u64::saturating_add` so a large list cannot overflow the total. Pure so
/// the wording and arithmetic are testable without an iced renderer.
pub(in crate::ui::views) fn song_list_summary(songs: &[Song], selected: Option<usize>) -> String {
    let total_ms = songs
        .iter()
        .fold(0u64, |total, song| total.saturating_add(song.duration_ms));
    let noun = if songs.len() == 1 { "song" } else { "songs" };
    let mark = |known: bool, ms: u64| {
        let time = format_minutes_seconds(ms);
        if known { time } else { format!("{time}+") }
    };
    let total = mark(songs.iter().all(|song| song.duration_ms != 0), total_ms);
    match selected.and_then(|index| songs.get(index)) {
        Some(song) => format!(
            "{} {} - {}/{}",
            songs.len(),
            noun,
            mark(song.duration_ms != 0, song.duration_ms),
            total
        ),
        None => format!("{} {} - {}", songs.len(), noun, total),
    }
}
