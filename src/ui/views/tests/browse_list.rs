//! The shared scrollable browse list's row cache, built-list reuse, and
//! resolved-layout reuse, and the marker changes that invalidate each.
use super::*;

use std::collections::BTreeSet;

// An overlong title must stay inside its own column instead of drawing
// across the spacer into the right-aligned label. The shared list puts the
// title in a clipping container, so lay it out with one very long unbroken
// title, draw it, and read the pixels in the spacer gap: the container clips
// the title there, leaving only the dark well behind.
#[test]
fn scrollable_list_clips_an_overlong_title_to_its_column() {
    let long_title = "W".repeat(400);
    let mut element = scrollable_list(
        [(
            Cow::Borrowed(long_title.as_str()),
            Cow::Borrowed("3:30"),
            false,
        )],
        &CurrentView::Songs,
        0,
        None,
        None,
        "No songs",
    );
    let mut renderer = layout_capture::headless_renderer();
    let (capture, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    let title = capture.find(&long_title);
    let label = capture.find("3:30");
    let gap = Rectangle {
        x: label.x - 9.0,
        y: title.y,
        width: 8.0,
        height: title.height,
    };
    let green = pixels.max_green_in(gap);
    assert!(
        green < 64,
        "the title must be clipped at its column, not drawn into the label's gap: {title:?} vs {label:?} (green {green})"
    );
}

// A playback poll rebuilds the whole view, so an unchanged browse list must
// reuse each row's cached button instead of constructing it again. Build the
// real list twice, diff the second element into the first tree, and count
// `row_button` calls: no new calls on an identical list, exactly the row a
// selection change marks, every row when the list epoch changes, and exactly
// the row whose playing flag changes. A text change rides an epoch bump,
// because `BrowseList` bumps the epoch whenever it stores or reorders the
// cached titles and labels; the key therefore need not rescan the text on
// every refresh.
#[test]
fn scrollable_list_reuses_unchanged_rows_and_rebuilds_only_changed_keys() {
    fn items(
        first_title: &'static str,
        first_label: &'static str,
        first_is_current: bool,
    ) -> [(Cow<'static, str>, Cow<'static, str>, bool); 2] {
        [
            (
                Cow::Borrowed(first_title),
                Cow::Borrowed(first_label),
                first_is_current,
            ),
            (Cow::Borrowed("Second"), Cow::Borrowed("4:00"), true),
        ]
    }

    let before = row_build_count();
    let first = scrollable_list(
        items("First", "3:30", false),
        &CurrentView::Songs,
        7,
        None,
        None,
        "No songs",
    );
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(
        row_build_count() - before,
        2,
        "the first view builds each browse row once"
    );

    let same = scrollable_list(
        items("First", "3:30", false),
        &CurrentView::Songs,
        7,
        None,
        None,
        "No songs",
    );
    tree.diff(same.as_widget());
    assert_eq!(
        row_build_count() - before,
        2,
        "an unchanged list and selection reuses every row"
    );

    let selected = scrollable_list(
        items("First", "3:30", false),
        &CurrentView::Songs,
        7,
        None,
        Some(1),
        "No songs",
    );
    tree.diff(selected.as_widget());
    assert_eq!(
        row_build_count() - before,
        3,
        "changing the selection rebuilds exactly the row it marks"
    );

    let renamed = scrollable_list(
        items("Renamed", "3:31", false),
        &CurrentView::Songs,
        8,
        None,
        Some(1),
        "No songs",
    );
    tree.diff(renamed.as_widget());
    assert_eq!(
        row_build_count() - before,
        5,
        "a new list epoch rebuilds every row, including new cached text"
    );

    let reloaded = scrollable_list(
        items("Renamed", "3:31", false),
        &CurrentView::Songs,
        9,
        None,
        Some(1),
        "No songs",
    );
    tree.diff(reloaded.as_widget());
    assert_eq!(
        row_build_count() - before,
        7,
        "a new list epoch rebuilds every row"
    );

    // The second row was already the playing row, so only the row whose `▶`
    // marker and white text appear rebuilds.
    let playing = scrollable_list(
        items("Renamed", "3:31", true),
        &CurrentView::Songs,
        9,
        None,
        Some(1),
        "No songs",
    );
    tree.diff(playing.as_widget());
    assert_eq!(
        row_build_count() - before,
        8,
        "a changed playing flag rebuilds exactly the row it marks"
    );

    // The queued flag is a key field of its own: marking a row `Next` at the
    // same epoch, selection, and playing flags rebuilds just that row.
    let queued = scrollable_list(
        items("Renamed", "3:31", true),
        &CurrentView::Songs,
        9,
        Some(1),
        Some(1),
        "No songs",
    );
    tree.diff(queued.as_widget());
    assert_eq!(
        row_build_count() - before,
        9,
        "changing the queued row rebuilds exactly the row it marks"
    );
}

// A browse refresh must reuse the list's built scrollable element, not just
// its rows: otherwise every poll still allocates a fresh row wrapper and
// `Element` box per song. The list is rebuilt only when one of its markers
// moves, and then only the moved rows rebuild (the test above pins that).
#[test]
fn scrollable_list_reuses_its_built_list_until_a_marker_moves() {
    fn items() -> [(Cow<'static, str>, Cow<'static, str>, bool); 2] {
        [
            (Cow::Borrowed("First"), Cow::Borrowed("3:30"), false),
            (Cow::Borrowed("Second"), Cow::Borrowed("4:00"), true),
        ]
    }

    let before = list_build_count();
    let first = scrollable_list(items(), &CurrentView::Songs, 7, None, None, "No songs");
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(
        list_build_count() - before,
        1,
        "the first view builds the list once"
    );

    let same = scrollable_list(items(), &CurrentView::Songs, 7, None, None, "No songs");
    tree.diff(same.as_widget());
    assert_eq!(
        list_build_count() - before,
        1,
        "an unchanged refresh reuses the built list"
    );

    let selected = scrollable_list(items(), &CurrentView::Songs, 7, None, Some(1), "No songs");
    tree.diff(selected.as_widget());
    assert_eq!(
        list_build_count() - before,
        2,
        "a marker move rebuilds the list wrapper"
    );
}

// The production list builders take the list's shape up front and collect the
// row tuples only when the cache misses. A playback poll rebuilds the whole
// view, so an unchanged refresh must not walk the entire song list just to
// discover the list it already built is still valid.
#[test]
fn view_songs_skips_collecting_rows_on_an_unchanged_refresh() {
    let songs = crate::test_support::numbered_songs(4);
    let titles: Vec<String> = songs
        .iter()
        .map(|song| song.display_title().into_owned())
        .collect();
    let labels: Vec<String> = songs.iter().map(|_| "3:30".to_string()).collect();
    let before = row_source_build_count();
    let first = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: None,
            selection: None,
            loading: false,
            error: None,
            current_track: Some("song-2"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(
        row_source_build_count() - before,
        1,
        "the first view collects the rows once"
    );

    let same = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: None,
            selection: None,
            loading: false,
            error: None,
            current_track: Some("song-2"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    tree.diff(same.as_widget());
    assert_eq!(
        row_source_build_count() - before,
        1,
        "an unchanged refresh reuses the built list without collecting its rows"
    );
}

// The song rows' drag hover publisher follows the drag state: idle rows carry
// no publisher at all — a cursor move over them publishes no message — and
// starting or ending a drag rebuilds the song rows exactly once each, because
// the drag flag is part of the rows' cache key.
#[test]
fn a_song_row_drag_toggle_rebuilds_the_rows_once_each_and_idle_refreshes_build_nothing() {
    let songs = crate::test_support::numbered_songs(4);
    let titles: Vec<String> = songs
        .iter()
        .map(|song| song.display_title().into_owned())
        .collect();
    let labels: Vec<String> = songs.iter().map(|_| "3:30".to_string()).collect();
    let view = |row_drag_active: bool| {
        view_songs(
            SongListData {
                songs: &songs,
                titles: &titles,
                labels: &labels,
                epoch: 11,
                selected: None,
                selection: None,
                loading: false,
                error: None,
                current_track: Some("song-2"),
                noted: BTreeSet::new(),
                note_revision: 0,
                note: None,
                queued: None,
                row_drag_active,
            },
            false,
        )
    };
    let before = row_build_count();
    let mut tree = Tree::new(view(false).as_widget());
    assert_eq!(
        row_build_count() - before,
        4,
        "the first view builds every row"
    );

    tree.diff(view(false).as_widget());
    assert_eq!(
        row_build_count() - before,
        4,
        "an idle refresh rebuilds nothing"
    );

    tree.diff(view(true).as_widget());
    assert_eq!(
        row_build_count() - before,
        8,
        "starting a drag rebuilds the song rows once"
    );

    tree.diff(view(true).as_widget());
    assert_eq!(
        row_build_count() - before,
        8,
        "a drag-active refresh rebuilds nothing"
    );

    tree.diff(view(false).as_widget());
    assert_eq!(
        row_build_count() - before,
        12,
        "ending a drag rebuilds the song rows once"
    );
}

// A shared selection cell lets the cached rows restyle themselves at draw time,
// so a selection move must not rebuild the list wrapper or collect its rows.
#[test]
fn view_songs_moves_its_shared_selection_without_rebuilding_the_list() {
    let songs = crate::test_support::numbered_songs(4);
    let titles: Vec<String> = songs
        .iter()
        .map(|song| song.display_title().into_owned())
        .collect();
    let labels: Vec<String> = songs.iter().map(|_| "3:30".to_string()).collect();
    let selection = crate::ui::views::SelectionCell::default();
    let before_list = list_build_count();
    let before_rows = row_source_build_count();

    let mut first = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: None,
            selection: Some(&selection),
            loading: false,
            error: None,
            current_track: Some("song-2"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(selection.get(), None);
    assert_eq!(
        list_build_count() - before_list,
        1,
        "the first view builds the list once"
    );
    assert_eq!(
        row_source_build_count() - before_rows,
        1,
        "the first view collects the rows once"
    );
    let mut renderer = layout_capture::headless_renderer();
    let (_, plain_pixels) =
        layout_capture::capture_text_and_pixels(&mut first, &mut renderer, &iced::Theme::Dark);
    let before_move_list = list_build_count();
    let before_move_rows = row_source_build_count();

    let mut selected = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: Some(1),
            selection: Some(&selection),
            loading: false,
            error: None,
            current_track: Some("song-2"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    tree.diff(selected.as_widget());

    assert_eq!(selection.get(), Some(1));
    assert_eq!(
        list_build_count(),
        before_move_list,
        "a selection move restyles the cached list instead of rebuilding it"
    );
    assert_eq!(
        row_source_build_count(),
        before_move_rows,
        "a selection move must not collect the rows again"
    );

    let (selected_text, selected_pixels) =
        layout_capture::capture_text_and_pixels(&mut selected, &mut renderer, &iced::Theme::Dark);
    let title = selected_text.find("The Sample Band - Song 1");
    let row = Rectangle {
        x: title.x - 8.0,
        y: title.y - 4.0,
        width: 4.0,
        height: title.height + 8.0,
    };
    assert!(
        plain_pixels.max_blue_in(row) < 100,
        "the unselected row must not paint the selection bar"
    );
    assert!(
        selected_pixels.max_blue_in(row) > 100,
        "the cached row must paint the selection bar from the shared cell"
    );
}

// The same shared cell restyles every browse level, not just the song lists:
// an album selection move must also reuse the built list and its rows.
#[test]
fn view_albums_moves_its_shared_selection_without_rebuilding_the_list() {
    let albums = [sample_album(), sample_album()];
    let titles = vec!["First".to_string(), "Second".to_string()];
    let labels = vec!["3:30".to_string(), "4:00".to_string()];
    let selection = crate::ui::views::SelectionCell::default();
    let before_list = list_build_count();
    let before_rows = row_source_build_count();

    let first = view_albums(
        &albums,
        &titles,
        &labels,
        5,
        None,
        Some(&selection),
        false,
        None,
        None,
    );
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(selection.get(), None);
    assert_eq!(list_build_count() - before_list, 1);
    assert_eq!(row_source_build_count() - before_rows, 1);

    let before_move_list = list_build_count();
    let before_move_rows = row_source_build_count();
    let selected = view_albums(
        &albums,
        &titles,
        &labels,
        5,
        Some(1),
        Some(&selection),
        false,
        None,
        None,
    );
    tree.diff(selected.as_widget());

    assert_eq!(selection.get(), Some(1));
    assert_eq!(
        list_build_count(),
        before_move_list,
        "an album selection move restyles the cached list instead of rebuilding it"
    );
    assert_eq!(
        row_source_build_count(),
        before_move_rows,
        "an album selection move must not collect the rows again"
    );
}

// The shared cell carries the selection of the view that was built, so a view
// built with no selection must clear a previous one: `scrollable_list_lazy`
// promises to set the cell to `selected`, and a regression that only wrote a `Some` index
// would keep painting the old row after the list dropped its selection. Diff
// a selected view into an unselected one and assert both the cell and the
// painted row clear.
#[test]
fn view_songs_clears_its_shared_selection_when_the_selection_drops() {
    let songs = crate::test_support::numbered_songs(4);
    let titles: Vec<String> = songs
        .iter()
        .map(|song| song.display_title().into_owned())
        .collect();
    let labels: Vec<String> = songs.iter().map(|_| "3:30".to_string()).collect();
    let selection = crate::ui::views::SelectionCell::default();

    let selected = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: Some(1),
            selection: Some(&selection),
            loading: false,
            error: None,
            current_track: Some("song-2"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let mut tree = Tree::new(selected.as_widget());
    assert_eq!(
        selection.get(),
        Some(1),
        "the view must publish its selected row into the shared cell"
    );

    let mut cleared = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: None,
            selection: Some(&selection),
            loading: false,
            error: None,
            current_track: Some("song-2"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    tree.diff(cleared.as_widget());
    assert_eq!(
        selection.get(),
        None,
        "a list with no selection must clear the shared cell"
    );

    let mut renderer = layout_capture::headless_renderer();
    let (cleared_text, cleared_pixels) =
        layout_capture::capture_text_and_pixels(&mut cleared, &mut renderer, &iced::Theme::Dark);
    let title = cleared_text.find("The Sample Band - Song 1");
    let row = Rectangle {
        x: title.x - 8.0,
        y: title.y - 4.0,
        width: 4.0,
        height: title.height + 8.0,
    };
    assert!(
        cleared_pixels.max_blue_in(row) < 100,
        "the row selected in the previous view must not stay painted"
    );
}

// The pending `Play next` queue marks its row in the list itself: only that
// row's right-aligned label gains the `Next` prefix, and it sits on the same
// line as every other row's label. The unknown-length form is the same prefix
// before the list's `--:--` placeholder.
#[test]
fn scrollable_list_marks_the_queued_row() {
    let mut element = scrollable_list(
        [
            (Cow::Borrowed("One"), Cow::Borrowed("3:30"), false),
            (Cow::Borrowed("Two"), Cow::Borrowed("3:30"), false),
            (Cow::Borrowed("Three"), Cow::Borrowed("4:00"), false),
        ],
        &CurrentView::Songs,
        0,
        Some(1),
        None,
        "No songs",
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

    let first_label = capture.find("3:30");
    let second_title = capture.find("Two");
    let queued_label = capture.find("Next  3:30");
    let third_label = capture.find("4:00");
    assert_eq!(
        queued_label.y, second_title.y,
        "the marker must sit on the queued row's line: {queued_label:?} vs {second_title:?}"
    );
    assert!(
        first_label.y < queued_label.y && queued_label.y < third_label.y,
        "only the second row's label may carry the marker: {first_label:?}, {queued_label:?}, {third_label:?}"
    );
    assert!(
        !capture.texts().any(|text| text == "Next  4:00"),
        "an unqueued row must keep its plain label: {:?}",
        capture.texts().collect::<Vec<_>>()
    );

    let mut unknown = scrollable_list(
        [(Cow::Borrowed("One"), Cow::Borrowed("--:--"), false)],
        &CurrentView::Songs,
        0,
        Some(0),
        None,
        "No songs",
    );
    let unknown = layout_capture::capture_text(&mut unknown, &layout_capture::headless_renderer());
    unknown.find("Next  --:--");
}

#[test]
fn switching_lists_at_the_same_epoch_rebuilds_cached_rows() {
    let before = row_build_count();
    let album = sample_album();
    let titles = vec!["Shared title".to_string()];
    let labels = vec!["3:30".to_string()];
    let albums = [album];
    let first = view_albums(&albums, &titles, &labels, 1, None, None, false, None, None);
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(row_build_count() - before, 1);

    // Identical text must still invalidate the old list's cache. This also
    // fails with the original text-hashing key, which lacked list identity.
    let flat = view_all_albums(&albums, &titles, &labels, 1, None, None, false, None, None);
    tree.diff(flat.as_widget());
    assert_eq!(row_build_count() - before, 2);

    let renamed = vec!["Different title".to_string()];
    let relabeled = vec!["4:00".to_string()];
    let back = view_albums(
        &albums, &renamed, &relabeled, 1, None, None, false, None, None,
    );
    tree.diff(back.as_widget());
    assert_eq!(row_build_count() - before, 3);
    tree.diff(back.as_widget());
    assert_eq!(
        row_build_count() - before,
        3,
        "the same list reuses its row"
    );
}

#[test]
fn an_unchanged_row_reuses_its_resolved_layout() {
    fn list(selected: Option<usize>) -> iced::Element<'static, Message> {
        scrollable_list(
            [(Cow::Borrowed("First"), Cow::Borrowed("3:30"), false)],
            &CurrentView::Songs,
            7,
            None,
            selected,
            "No songs",
        )
    }

    let before = layout_computation_count();
    let mut first = list(None);
    let mut tree = Tree::new(first.as_widget());
    let renderer = layout_capture::headless_renderer();
    let node = first
        .as_widget_mut()
        .layout(&mut tree, &renderer, &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        2,
        "the first view lays the list and its row out once each"
    );

    let mut same = list(None);
    tree.diff(same.as_widget());
    let refreshed = same
        .as_widget_mut()
        .layout(&mut tree, &renderer, &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        2,
        "an unchanged list and row reuse their resolved layouts"
    );
    assert_eq!(refreshed.size(), node.size());

    let mut selected = list(Some(0));
    tree.diff(selected.as_widget());
    let changed = selected
        .as_widget_mut()
        .layout(&mut tree, &renderer, &layout_capture::limits());
    assert_eq!(
        layout_computation_count() - before,
        4,
        "a changed selection lays out the list and only the row it marks"
    );
    assert_eq!(changed.size(), node.size());
}

// The noted row's title draws its trailing ` N` marker from the noted-id
// snapshot, and a note save's revision bump rebuilds the cached list: the
// marker follows the save on the next view without navigating away and back.
#[test]
fn view_songs_marks_noted_rows_and_rebuilds_when_the_note_revision_moves() {
    let songs = crate::test_support::numbered_songs(2);
    let titles: Vec<String> = songs
        .iter()
        .map(|song| song.display_title().into_owned())
        .collect();
    let labels: Vec<String> = songs.iter().map(|_| "3:30".to_string()).collect();
    let mut noted = BTreeSet::new();
    noted.insert("song-1".to_string());

    let mut first = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: None,
            selection: None,
            loading: false,
            error: None,
            current_track: None,
            noted: noted.clone(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let mut tree = Tree::new(first.as_widget());
    let capture = layout_capture::capture_text(&mut first, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&"The Sample Band - Song 1 N"),
        "the noted row must draw the marker: {texts:?}"
    );
    assert!(
        texts.contains(&"The Sample Band - Song 0"),
        "the unnoted row must stay unmarked: {texts:?}"
    );

    // The same notes at a bumped revision: the list's key moved, so its rows
    // rebuild — a note save revises the key the same way, and the marker's
    // text is re-resolved from the current snapshot. The count baseline sits
    // after the capture above, which laid the first list out and built its
    // rows once.
    let before = row_source_build_count();
    let same = view_songs(
        SongListData {
            songs: &songs,
            titles: &titles,
            labels: &labels,
            epoch: 11,
            selected: None,
            selection: None,
            loading: false,
            error: None,
            current_track: None,
            noted,
            note_revision: 1,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    tree.diff(same.as_widget());
    assert_eq!(
        row_source_build_count() - before,
        1,
        "a note revision bump must rebuild the cached rows"
    );
}
