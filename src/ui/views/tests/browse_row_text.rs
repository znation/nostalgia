//! The browse row title, secondary label, and current-track flag mappings for
//! artists, albums, playlists, and songs, and the album and playlist count labels.

use super::*;
use crate::library::ContentRating;

// Each row maps one library entry to the (title, secondary label,
// current-track flag) tuple that `scrollable_list` renders as a button. Wrong
// label text would silently break the browse UI, so the mapping is the
// contract these tests pin down. The press message is the list's, built from
// the row position and list epoch (see `scrollable_list`), and the flag is
// pinned too, since it drives the `▶` prefix and white playing text.

#[test]
fn artist_row_uses_name_and_album_count() {
    let mut artist = sample_artist();
    artist.album_count = 2;
    let (title, label, is_current) = artist_row(&artist, None);
    assert_eq!(title, "The Sample Band");
    assert_eq!(label, "2 albums");
    assert!(!is_current);
}

#[test]
fn artist_row_prefers_the_lists_cached_album_count() {
    // The artists list caches each row's label at store time; a refresh must
    // borrow it instead of formatting the count again. A stale cache would
    // show the wrong count, so the cached text wins over `album_count`.
    let mut artist = sample_artist();
    artist.album_count = 2;
    let (title, label, is_current) = artist_row(&artist, Some("7 albums"));
    assert_eq!(title, "The Sample Band");
    assert_eq!(label, "7 albums");
    assert!(!is_current);
}

#[test]
fn album_count_label_singular_plural_and_none() {
    assert_eq!(album_count_label(0), "");
    assert_eq!(album_count_label(1), "1 album");
    assert_eq!(album_count_label(2), "2 albums");
}

// The mockup puts the album count at the artist row's right edge, not
// directly after the name. Lay the real list out and require the count to
// reach the right of the row while the name stays on the left.
#[test]
fn artist_row_puts_its_album_count_at_the_right_edge() {
    let mut artist = sample_artist();
    artist.album_count = 2;
    let mut element = scrollable_list(
        [artist_row(&artist, None)],
        &CurrentView::Artists,
        0,
        None,
        None,
        "No artists",
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

    let title = capture.find("The Sample Band");
    let count = capture.find("2 albums");
    assert!(
        count.x > title.x + title.width,
        "the count must follow the name: {title:?}, {count:?}"
    );
    assert!(
        capture.size().width - (count.x + count.width) < 40.0,
        "the count must sit at the right edge: {count:?} in {:?}",
        capture.size()
    );
}

#[test]
fn album_row_uses_title_and_duration() {
    let mut album = sample_album();
    album.duration_ms = 630_000;
    let (title, label, is_current) = album_row(&album, None, None);
    assert_eq!(title, "The Sample Band - First Record");
    assert_eq!(label, "10:30");
    assert!(!is_current);
}

#[test]
fn album_row_shows_the_release_year_before_the_running_time() {
    let mut album = sample_album();
    album.year = Some(2001);
    album.duration_ms = 630_000;
    assert_eq!(album_row(&album, None, None).1, "2001  10:30");
    album.duration_ms = 0;
    assert_eq!(album_row(&album, None, None).1, "2001  --:--");
}

#[test]
fn album_row_prefers_the_lists_cached_title_and_running_time() {
    // The loaded album list caches each row's display title and formatted
    // running time, and the row builder must borrow them rather than joining
    // the artist and title and formatting the duration again. Cached values
    // that differ from the album's fields prove the row uses the cache; the
    // `None` tests pin the fallback.
    let album = sample_album();
    let (title, label, _) = album_row(&album, Some("Cached - Title"), Some("1:23"));
    assert_eq!(title, "Cached - Title");
    assert_eq!(label, "1:23");
}

// An album with no artist has nothing to join, so the row must not render a
// dangling `" - "` prefix; it shows the bare title and borrows it.
#[test]
fn album_row_shows_the_title_alone_when_the_artist_is_empty() {
    let mut album = sample_album();
    album.artist = String::new();
    album.duration_ms = 95_000;
    let (title, label, is_current) = album_row(&album, None, None);
    assert_eq!(title, "First Record");
    assert!(matches!(title, std::borrow::Cow::Borrowed(_)));
    assert_eq!(label, "1:35");
    assert!(!is_current);
}

// An album the source reported no songs for has no known running time, so the
// row must show the same `--:--` placeholder a song with no duration does
// rather than a misleading `0:00`.
#[test]
fn album_row_shows_a_placeholder_when_the_duration_is_unknown() {
    let album = sample_album();
    let (_, label, is_current) = album_row(&album, None, None);
    assert_eq!(label, "--:--");
    assert!(!is_current);
}

#[test]
fn playlist_row_uses_name_and_its_song_count() {
    // A library playlist reports no count, so its row keeps the hint.
    let playlist = sample_playlist();
    let (title, label, is_current) = playlist_row(&playlist);
    assert_eq!(title, "Morning Drive");
    assert_eq!(label, "View Songs");
    assert!(!is_current);

    // A counted playlist (a saved list's row) shows the count instead.
    let mut counted = sample_playlist();
    counted.song_count = Some(3);
    let (title, label, is_current) = playlist_row(&counted);
    assert_eq!(title, "Morning Drive");
    assert_eq!(label, "3 songs");
    assert!(!is_current);
}

#[test]
fn playlist_count_label_singular_plural_and_none() {
    assert_eq!(playlist_count_label(None), "View Songs");
    assert_eq!(playlist_count_label(Some(0)), "0 songs");
    assert_eq!(playlist_count_label(Some(1)), "1 song");
    assert_eq!(playlist_count_label(Some(3)), "3 songs");
}

#[test]
fn song_row_uses_title_and_length() {
    // Without a cached title the row composes the display title itself, so a
    // list stored without caches still reads `<artist> - <title>`.
    let song = sample_song();
    let (title, label, is_current) = song_row(&song, None, None, None, false);
    assert_eq!(title, "The Sample Band - Opening");
    // `sample_song` is 210_000 ms long, so the secondary label is its
    // `m:ss` length rather than the old static "Play" hint.
    assert_eq!(label, "3:30");
    assert!(!is_current);
}

#[test]
fn song_row_prefers_the_lists_cached_title() {
    // The loaded song list caches each row's display title, and the row
    // builder must use it rather than composing the artist and title again.
    // A cached value that differs from the song's fields proves the row
    // borrows the cache; the `None` tests pin the fallback.
    let song = sample_song();
    let (title, _, _) = song_row(&song, Some("Cached - Title"), None, None, false);
    assert_eq!(title, "Cached - Title");
}

#[test]
fn song_row_uses_the_title_alone_when_the_artist_is_empty() {
    // An artist-less song has nothing to join, so the row must not render a
    // dangling `" - "` prefix.
    let mut song = sample_song();
    song.artist = String::new();
    let (title, _, _) = song_row(&song, None, None, None, false);
    assert_eq!(title, "Opening");
}

#[test]
fn song_row_prefers_the_lists_cached_length_label() {
    // The loaded song list caches each row's formatted length, and the row
    // builder must use it rather than formatting the duration again. A
    // cached label that differs from the duration's formatting proves the
    // row borrows the cache; the `None` tests above pin the fallback.
    let song = sample_song();
    let (_, label, _) = song_row(&song, None, Some("1:23"), None, false);
    assert_eq!(label, "1:23");
}

#[test]
fn song_row_shows_an_unknown_duration_as_blank_time() {
    // A song whose source supplied no duration (`0`) renders the same
    // `--:--` placeholder as the Now Playing bar, not `0:00`.
    let mut song = sample_song();
    song.duration_ms = 0;
    let (_, label, _) = song_row(&song, None, None, None, false);
    assert_eq!(label, "--:--");
}

#[test]
fn song_row_marks_the_current_track() {
    // The flag is true only when `current_track` names exactly this
    // song; a different id — or no track at all — leaves the row
    // unmarked, so the `▶` prefix and white text follow the playback state.
    let (_, _, is_current) = song_row(&sample_song(), None, None, Some("song-1"), false);
    assert!(is_current);

    let (_, _, is_current) = song_row(&sample_song(), None, None, Some("other-song"), false);
    assert!(!is_current);

    let (_, _, is_current) = song_row(&sample_song(), None, None, None, false);
    assert!(!is_current);
}

#[test]
fn song_row_marks_an_explicit_track_with_a_trailing_e() {
    // An explicit track's row title carries the trailing ` E` marker so the
    // rating is visible where the user picks the track; the length label and
    // the current-track flag are unchanged.
    let mut song = sample_song();
    song.content_rating = Some(ContentRating::Explicit);
    let (title, label, is_current) = song_row(&song, None, None, None, false);
    assert_eq!(title, "The Sample Band - Opening E");
    assert_eq!(label, "3:30");
    assert!(!is_current);
}

#[test]
fn song_row_marks_an_explicit_track_with_no_artist() {
    // With no artist to join, the marker still rides on the title alone.
    let mut song = sample_song();
    song.artist = String::new();
    song.content_rating = Some(ContentRating::Explicit);
    let (title, _, _) = song_row(&song, None, None, None, false);
    assert_eq!(title, "Opening E");
}

#[test]
fn song_row_leaves_clean_and_unrated_tracks_unmarked() {
    // Only Explicit is flagged: a Clean track and an unrated track (the
    // `sample_song` fixture's `None` rating) render exactly as before.
    let mut clean = sample_song();
    clean.content_rating = Some(ContentRating::Clean);
    let (title, _, _) = song_row(&clean, None, None, None, false);
    assert_eq!(title, "The Sample Band - Opening");

    let unrated = sample_song();
    let (title, _, _) = song_row(&unrated, None, None, None, false);
    assert_eq!(title, "The Sample Band - Opening");
}

#[test]
fn song_row_appends_the_marker_to_a_cached_title_for_an_explicit_track() {
    // The marker rides on top of the list's cached title: the rendered row
    // is the cached value plus ` E`. The cache itself stays unmarked —
    // `store_songs` still stores `display_title` — so Jump to File matching,
    // which reads the cached titles, is unaffected.
    let mut song = sample_song();
    song.content_rating = Some(ContentRating::Explicit);
    let (title, _, _) = song_row(&song, Some("Cached - Title"), None, None, false);
    assert_eq!(title, "Cached - Title E");
}

#[test]
fn song_row_marks_a_noted_track_with_a_trailing_n() {
    // A song carrying a saved note's row title carries the trailing ` N`
    // marker so the user's own annotations are visible at a glance the way
    // the explicit rating is; the length label and the current-track flag
    // are unchanged.
    let song = sample_song();
    let (title, label, is_current) = song_row(&song, None, None, None, true);
    assert_eq!(title, "The Sample Band - Opening N");
    assert_eq!(label, "3:30");
    assert!(!is_current);
}

#[test]
fn song_row_marks_a_noted_clean_track_with_n_alone() {
    // The note marker rides on any rating: a noted Clean track reads
    // `Title N`, the rating marker's slot staying empty.
    let mut clean = sample_song();
    clean.content_rating = Some(ContentRating::Clean);
    let (title, _, _) = song_row(&clean, None, None, None, true);
    assert_eq!(title, "The Sample Band - Opening N");
}

#[test]
fn song_row_marks_an_explicit_noted_track_with_e_before_n() {
    // Both markers together read `Title E N` — the rating marker before the
    // note marker — so the two are distinguishable in either order.
    let mut song = sample_song();
    song.content_rating = Some(ContentRating::Explicit);
    let (title, _, _) = song_row(&song, None, None, None, true);
    assert_eq!(title, "The Sample Band - Opening E N");
}

#[test]
fn song_row_appends_the_note_marker_to_a_cached_title() {
    // The note marker rides on top of the list's cached title like ` E`
    // does: the rendered row is the cached value plus ` N`. The cache
    // itself stays unmarked — `store_songs` still stores `display_title` —
    // so Jump to File matching, which reads the cached titles, is
    // unaffected.
    let song = sample_song();
    let (title, _, _) = song_row(&song, Some("Cached - Title"), None, None, true);
    assert_eq!(title, "Cached - Title N");
}
