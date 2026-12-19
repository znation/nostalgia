use super::*;

use std::collections::BTreeSet;

// The footer beneath a loaded song list must report the exact count and total
// it was given, including a zero-duration entry as a song with no time, and
// must keep counting minutes past an hour instead of formatting an hour field.
fn summary_song(duration_ms: u64) -> Song {
    let mut song = sample_song();
    song.duration_ms = duration_ms;
    song
}

#[test]
fn song_list_summary_puts_the_selected_length_before_the_total() {
    let songs = [summary_song(210_000), summary_song(45_000)];
    assert_eq!(song_list_summary(&songs, Some(1)), "2 songs - 0:45/4:15");
    assert_eq!(song_list_summary(&songs, Some(0)), "2 songs - 3:30/4:15");
}

#[test]
fn song_list_summary_marks_an_unknown_selected_length() {
    let songs = [summary_song(210_000), summary_song(0)];
    assert_eq!(song_list_summary(&songs, Some(1)), "2 songs - 0:00+/3:30+");
    assert_eq!(song_list_summary(&songs, Some(0)), "2 songs - 3:30/3:30+");
}

#[test]
fn song_list_summary_ignores_a_selection_past_the_list() {
    assert_eq!(
        song_list_summary(&[summary_song(210_000)], Some(1)),
        "1 song - 3:30"
    );
    assert_eq!(song_list_summary(&[], Some(0)), "0 songs - 0:00");
}

#[test]
fn song_list_summary_counts_songs_and_sums_durations() {
    assert_eq!(song_list_summary(&[], None), "0 songs - 0:00");
    let songs = [summary_song(210_000), summary_song(45_000)];
    assert_eq!(song_list_summary(&songs, None), "2 songs - 4:15");
}

#[test]
fn song_list_summary_uses_the_singular_for_one_song() {
    let songs = [summary_song(210_000)];
    assert_eq!(song_list_summary(&songs, None), "1 song - 3:30");
}

#[test]
fn song_list_summary_marks_a_total_that_skips_unknown_durations() {
    let songs = [summary_song(210_000), summary_song(0)];
    assert_eq!(song_list_summary(&songs, None), "2 songs - 3:30+");
    assert_eq!(
        song_list_summary(&[summary_song(0)], None),
        "1 song - 0:00+"
    );
}

#[test]
fn song_list_summary_keeps_counting_minutes_past_an_hour() {
    let songs = [summary_song(3_665_000)];
    assert_eq!(song_list_summary(&songs, None), "1 song - 61:05");
}

// The total is summed with `saturating_add`, so a payload carrying a duration
// near the u64 ceiling pins the total at u64::MAX instead of wrapping back to
// a small time (a plain `+` would wrap in release and panic in debug).
#[test]
fn song_list_summary_saturates_a_total_past_the_u64_ceiling() {
    let songs = [summary_song(u64::MAX), summary_song(1)];
    assert_eq!(
        song_list_summary(&songs, None),
        "2 songs - 307445734561825:51"
    );
}

// The footer's time is whole seconds, so a sub-second total truncates rather
// than rounding: a 999 ms list reads 0:00 and 1_999 ms reads 0:01.
#[test]
fn song_list_summary_truncates_a_sub_second_total() {
    assert_eq!(
        song_list_summary(&[summary_song(999)], None),
        "1 song - 0:00"
    );
    assert_eq!(
        song_list_summary(&[summary_song(1_999)], None),
        "1 song - 0:01"
    );
}

fn summary_album(duration_ms: u64) -> Album {
    let mut album = sample_album();
    album.duration_ms = duration_ms;
    album
}

#[test]
fn album_list_summary_counts_albums_and_sums_their_running_time() {
    assert_eq!(
        album_list_summary(&[summary_album(630_000)], None),
        "1 album - 10:30"
    );
    assert_eq!(
        album_list_summary(&[summary_album(630_000), summary_album(210_000)], None),
        "2 albums - 14:00"
    );
    assert_eq!(
        album_list_summary(&[summary_album(630_000), summary_album(0)], None),
        "2 albums - 10:30+"
    );
    assert_eq!(
        album_list_summary(&[summary_album(0)], None),
        "1 album - 0:00+"
    );
    assert!(
        album_list_summary(&[summary_album(u64::MAX), summary_album(1_000)], None)
            .starts_with("2 albums - ")
    );
}

#[test]
fn album_list_summary_puts_the_selected_running_time_before_the_total() {
    assert_eq!(
        album_list_summary(&[summary_album(630_000), summary_album(210_000)], Some(1)),
        "2 albums - 3:30/14:00"
    );
}

#[test]
fn album_list_summary_marks_an_unknown_selected_running_time() {
    assert_eq!(
        album_list_summary(&[summary_album(0), summary_album(210_000)], Some(0)),
        "2 albums - 0:00+/3:30+"
    );
}

#[test]
fn album_list_summary_ignores_a_selection_past_the_list() {
    assert_eq!(
        album_list_summary(&[summary_album(630_000)], Some(5)),
        "1 album - 10:30"
    );
}

fn artists_with_albums(counts: &[usize]) -> Vec<crate::library::Artist> {
    counts
        .iter()
        .map(|&album_count| {
            let mut artist = sample_artist();
            artist.album_count = album_count;
            artist
        })
        .collect()
}

#[test]
fn artist_list_summary_counts_artists_and_totals_their_albums() {
    let summary = |counts: &[usize]| artist_list_summary(&artists_with_albums(counts), None);
    assert_eq!(summary(&[1]), "1 artist - 1 album");
    assert_eq!(summary(&[2, 0, 3]), "3 artists - 5 albums");
    assert_eq!(summary(&[0]), "1 artist");
    assert_eq!(summary(&[0, 0]), "2 artists");
    assert!(summary(&[usize::MAX, 1]).starts_with("2 artists - "));
}

#[test]
fn artist_list_summary_puts_the_selected_album_count_before_the_total() {
    assert_eq!(
        artist_list_summary(&artists_with_albums(&[2, 0, 3]), Some(0)),
        "3 artists - 2/5 albums"
    );
    assert_eq!(
        artist_list_summary(&artists_with_albums(&[1]), Some(0)),
        "1 artist - 1/1 album"
    );
}

#[test]
fn artist_list_summary_keeps_the_plain_form_for_a_selected_artist_without_albums() {
    assert_eq!(
        artist_list_summary(&artists_with_albums(&[2, 0, 3]), Some(1)),
        "3 artists - 5 albums"
    );
    assert_eq!(
        artist_list_summary(&artists_with_albums(&[0, 0]), Some(0)),
        "2 artists"
    );
}

#[test]
fn artist_list_summary_ignores_a_selection_past_the_list() {
    assert_eq!(
        artist_list_summary(&artists_with_albums(&[2, 3]), Some(5)),
        "2 artists - 5 albums"
    );
}

// A playback poll re-renders the whole view tree but leaves the list's rows,
// selection, and cache note alone, so the footer must not re-sum the list for
// it. Build the real song list, diff identical and changed keys into one tree,
// and count summary builds: none for a poll, and one for each selection,
// epoch, note, or browse-level change the footer's wording describes.
#[test]
fn song_list_reuses_its_summary_footer_until_the_key_changes() {
    fn view<'a>(
        songs: &'a [Song],
        list: &CurrentView,
        epoch: u64,
        selected: Option<usize>,
        note: Option<&'a str>,
    ) -> Element<'a, Message> {
        song_list(
            SongListData {
                songs,
                titles: &[],
                labels: &[],
                epoch,
                selected,
                selection: None,
                loading: false,
                error: None,
                current_track: None,
                noted: BTreeSet::new(),
                note_revision: 0,
                note,
                queued: None,
                row_drag_active: false,
            },
            list,
            "No songs",
        )
    }

    let songs = [summary_song(210_000), summary_song(45_000)];
    let before = summary_build_count();

    let mut tree = Tree::new(view(&songs, &CurrentView::Songs, 7, None, None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        1,
        "the first view builds the footer's total once"
    );

    tree.diff(view(&songs, &CurrentView::Songs, 7, None, None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        1,
        "an unchanged list, selection, and note reuses the footer"
    );

    tree.diff(view(&songs, &CurrentView::Songs, 7, Some(0), None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        2,
        "a selection change rebuilds the footer's selected wording"
    );

    tree.diff(view(&songs, &CurrentView::Songs, 8, Some(0), None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        3,
        "a new list epoch rebuilds the footer's rows total"
    );

    tree.diff(
        view(
            &songs,
            &CurrentView::Songs,
            8,
            Some(0),
            Some("cached library - not refreshed"),
        )
        .as_widget(),
    );
    assert_eq!(
        summary_build_count() - before,
        4,
        "a cache note change rebuilds the footer wording"
    );

    tree.diff(
        view(
            &songs,
            &CurrentView::AllSongs,
            8,
            Some(0),
            Some("cached library - not refreshed"),
        )
        .as_widget(),
    );
    assert_eq!(
        summary_build_count() - before,
        5,
        "a browse-level change rebuilds the footer"
    );
}

// The Albums footer sums every album's running time, so it must ride the same
// cached path as the song list: an unchanged rebuild reuses the built footer,
// and a selection, epoch, note, or browse-level change rebuilds it once. The
// count-only pin above proves the song list's key; this proves `album_list`
// reaches `summary_footer` with the same key fields — a switch to the uncached
// `with_footer` path, or a key that drops the note or the browse level, would
// let a poll serve a stale total or rebuild on every refresh unnoticed.
#[test]
fn album_list_reuses_its_summary_footer_until_the_key_changes() {
    fn view<'a>(
        albums: &'a [Album],
        list: &CurrentView,
        epoch: u64,
        selected: Option<usize>,
        note: Option<&'a str>,
    ) -> Element<'a, Message> {
        album_list(
            albums,
            &[],
            &[],
            list,
            epoch,
            selected,
            None,
            "No albums",
            note,
        )
    }

    // 630s + 210s totals 14:00; the second album runs 3:30 when selected.
    let albums = [summary_album(630_000), summary_album(210_000)];
    let before = summary_build_count();

    let mut tree = Tree::new(view(&albums, &CurrentView::Albums, 3, None, None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        1,
        "the first view builds the footer's total once"
    );

    tree.diff(view(&albums, &CurrentView::Albums, 3, None, None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        1,
        "an unchanged list, selection, and note reuses the footer"
    );

    tree.diff(view(&albums, &CurrentView::Albums, 3, Some(1), None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        2,
        "a selection change rebuilds the footer's selected wording"
    );

    tree.diff(view(&albums, &CurrentView::Albums, 4, Some(1), None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        3,
        "a new list epoch rebuilds the footer's rows total"
    );

    tree.diff(
        view(
            &albums,
            &CurrentView::Albums,
            4,
            Some(1),
            Some("cached library - not refreshed"),
        )
        .as_widget(),
    );
    assert_eq!(
        summary_build_count() - before,
        4,
        "a cache note change rebuilds the footer wording"
    );

    tree.diff(
        view(
            &albums,
            &CurrentView::AllAlbums,
            4,
            Some(1),
            Some("cached library - not refreshed"),
        )
        .as_widget(),
    );
    assert_eq!(
        summary_build_count() - before,
        5,
        "a browse-level change rebuilds the footer"
    );
}

// The Artists footer totals every artist's album count, so it must ride the
// same cached path too. `view_artists` always keys its footer as the Artists
// level, so there is no browse-level step here; the selection, epoch, and note
// steps pin that its key carries the fields its wording describes.
#[test]
fn artist_list_reuses_its_summary_footer_until_the_key_changes() {
    fn view<'a>(
        artists: &'a [crate::library::Artist],
        epoch: u64,
        selected: Option<usize>,
        note: Option<&'a str>,
    ) -> Element<'a, Message> {
        view_artists(artists, &[], epoch, selected, None, false, None, note)
    }

    // Album counts 2 and 3 total 5 albums; the first artist holds 2.
    let artists = artists_with_albums(&[2, 3]);
    let before = summary_build_count();

    let mut tree = Tree::new(view(&artists, 3, None, None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        1,
        "the first view builds the footer's total once"
    );

    tree.diff(view(&artists, 3, None, None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        1,
        "an unchanged list, selection, and note reuses the footer"
    );

    tree.diff(view(&artists, 3, Some(0), None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        2,
        "a selection change rebuilds the footer's selected wording"
    );

    tree.diff(view(&artists, 4, Some(0), None).as_widget());
    assert_eq!(
        summary_build_count() - before,
        3,
        "a new list epoch rebuilds the footer's rows total"
    );

    tree.diff(view(&artists, 4, Some(0), Some("cached library - not refreshed")).as_widget());
    assert_eq!(
        summary_build_count() - before,
        4,
        "a cache note change rebuilds the footer wording"
    );
}

// The rebuild half of the caching guarantee, drawn rather than counted: a
// store replaces the rows and bumps the epoch with them, and the footer the
// diff leaves in the tree must draw the new rows' count and total and the new
// selection's length. A diff that runs the build closure but keeps drawing the
// previous element would pass the count-only pin above.
#[test]
fn a_rebuilt_footer_describes_the_current_rows_and_selection() {
    fn view<'a>(
        songs: &'a [Song],
        list: &CurrentView,
        epoch: u64,
        selected: Option<usize>,
    ) -> Element<'a, Message> {
        song_list(
            SongListData {
                songs,
                titles: &[],
                labels: &[],
                epoch,
                selected,
                selection: None,
                loading: false,
                error: None,
                current_track: None,
                noted: BTreeSet::new(),
                note_revision: 0,
                note: None,
                queued: None,
                row_drag_active: false,
            },
            list,
            "No songs",
        )
    }

    // A recording operation: the text fragments the laid-out tree draws.
    #[derive(Default)]
    struct DrawnTexts(Vec<String>);
    impl Operation for DrawnTexts {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, text: &str) {
            self.0.push(text.to_string());
        }
    }

    // The formats come from `song_list_summary`: "N songs - total", or
    // "N songs - selected/total" with a selection. 210s + 45s is 4:15;
    // 60s + 30s + 10s is 1:40 with the second row's 0:30 selected.
    let before = [summary_song(210_000), summary_song(45_000)];
    let after = [
        summary_song(60_000),
        summary_song(30_000),
        summary_song(10_000),
    ];
    let before_total = "2 songs - 4:15";
    let after_line = "3 songs - 0:30/1:40";

    let renderer = layout_capture::headless_renderer();
    let mut element = view(&before, &CurrentView::Songs, 1, None);
    let (mut tree, node) = layout_capture::layout_tree(&mut element, &renderer);
    let mut drawn = DrawnTexts::default();
    layout_capture::apply_operation(&mut element, &renderer, &mut tree, &node, &mut drawn);
    let texts: Vec<&str> = drawn.0.iter().map(String::as_str).collect();
    assert!(
        texts.contains(&before_total),
        "the first view must draw the before rows' footer: {texts:?}"
    );

    // A store replaces the rows and bumps the epoch; the selection moves onto
    // the new list's second row. The diff must rebuild the footer, and the
    // line it draws must describe those rows and that selection.
    let mut next = view(&after, &CurrentView::Songs, 2, Some(1));
    tree.diff(next.as_widget());
    let node = next
        .as_widget_mut()
        .layout(&mut tree, &renderer, &layout_capture::limits());
    let mut drawn = DrawnTexts::default();
    layout_capture::apply_operation(&mut next, &renderer, &mut tree, &node, &mut drawn);
    let texts: Vec<&str> = drawn.0.iter().map(String::as_str).collect();
    assert!(
        texts.contains(&after_line),
        "the rebuilt footer must draw the new rows' count, total, and selected length: {texts:?}"
    );
    assert!(
        !texts.contains(&before_total),
        "the rebuilt footer must not draw the previous rows' total: {texts:?}"
    );
}
