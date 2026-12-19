use super::*;

use std::collections::BTreeSet;

// The Back button is a browse-navigation control: it must exist only
// where there is a level above to return to, so the visibility predicate
// is pinned alongside the other pure browse helpers. Every view below
// Artists must offer Back, including the flat lists, Playlists, and Genres: the
// update arms route their Back presses, but a hidden button would leave the
// user with no way to press it. Drive the shared view list so a newly added
// level is covered here too.
#[test]
fn back_button_is_available_only_below_the_artist_list() {
    for view in BROWSE_VIEWS {
        assert_eq!(
            can_go_back(&view),
            view != CurrentView::Artists,
            "Back visibility for {view:?}"
        );
    }
}

// Retry exists for Artists and the eight flat root lists, whose fetches are
// issued directly, but not for the album and song levels, whose fetches come
// from a parent row and recover by Back and reopening. The predicate is
// pinned alongside the other pure browse helpers.
#[test]
fn retry_button_is_available_on_a_failed_flat_list_but_not_a_child_level() {
    for view in BROWSE_VIEWS {
        let retryable = !matches!(view, CurrentView::Albums | CurrentView::Songs);
        assert_eq!(
            can_retry_list(&view, Some("boom")),
            retryable,
            "Retry visibility for a failed {view:?}"
        );
        assert!(
            !can_retry_list(&view, None),
            "Retry must stay hidden on a healthy {view:?}"
        );
    }
}

// The Now Playing bar and transport controls are built in this module
// (grouped with the other widget builders), so their pure label logic is
// pinned here alongside the browse-row mappings.

#[test]
fn list_count_summary_uses_the_singular_and_plural() {
    assert_eq!(list_count_summary(1, "artist", "artists"), "1 artist");
    assert_eq!(list_count_summary(3, "artist", "artists"), "3 artists");
    assert_eq!(list_count_summary(1, "playlist", "playlists"), "1 playlist");
    assert_eq!(list_count_summary(0, "album", "albums"), "0 albums");
}

#[test]
fn browse_views_construct_over_the_loaded_library() {
    // The populated branch of `scrollable_list`, built from the real
    // sample library so each row maps actual titles and selection
    // messages into buttons. Rendered both with no current track (no
    // playing row) and with one set (the `▶` prefix and white-text style
    // build).
    let library = sample_library();
    construct_every_browse_view(
        &library.artists,
        &library.albums_by_artist["artist-1"],
        &library.songs_by_album["album-1"],
        &library.playlists,
        1,
        false,
    );
}

#[test]
fn browse_views_construct_over_an_empty_list() {
    // Every browse view renders its pre-load state — an empty buffer —
    // before the first fetch lands, so `scrollable_list` must build a
    // scrollable over zero rows, with or without a current track set.
    construct_every_browse_view(&[], &[], &[], &[], 0, true);
}

/// Builds every browse view over `artists`, `albums`, `songs`, and
/// `playlists`, each with the given `epoch`, `loading`, and no error: the
/// Artists, Albums, All Albums, and Playlists views, and the Songs and All
/// Songs views with no current track, with `song-1` marked as playing, and
/// (for Songs) with `search_active` set. iced `Element`s
/// expose no tree introspection, so the only observable contract is that each
/// builder constructs without panicking; the two tests above call this over
/// the loaded sample library and over the pre-load empty buffers.
fn construct_every_browse_view(
    artists: &[Artist],
    albums: &[Album],
    songs: &[Song],
    playlists: &[Playlist],
    epoch: u64,
    loading: bool,
) {
    let _artists = view_artists(artists, &[], epoch, None, None, loading, None, None);
    let _albums = view_albums(albums, &[], &[], epoch, None, None, loading, None, None);
    let _songs = view_songs(
        SongListData {
            songs,
            titles: &[],
            labels: &[],
            epoch,
            selected: None,
            selection: None,
            loading,
            error: None,
            current_track: None,
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let _songs_marked = view_songs(
        SongListData {
            songs,
            titles: &[],
            labels: &[],
            epoch,
            selected: None,
            selection: None,
            loading,
            error: None,
            current_track: Some("song-1"),
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let _songs_selected = view_songs(
        SongListData {
            songs,
            titles: &[],
            labels: &[],
            epoch,
            selected: Some(0),
            selection: None,
            loading,
            error: None,
            current_track: None,
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        false,
    );
    let _songs_searched = view_songs(
        SongListData {
            songs,
            titles: &[],
            labels: &[],
            epoch,
            selected: None,
            selection: None,
            loading,
            error: None,
            current_track: None,
            noted: BTreeSet::new(),
            note_revision: 0,
            note: None,
            queued: None,
            row_drag_active: false,
        },
        true,
    );
    let _all_songs = view_all_songs(SongListData {
        songs,
        titles: &[],
        labels: &[],
        epoch,
        selected: None,
        selection: None,
        loading,
        error: None,
        current_track: None,
        noted: BTreeSet::new(),
        note_revision: 0,
        note: None,
        queued: None,
        row_drag_active: false,
    });
    let _all_songs_marked = view_all_songs(SongListData {
        songs,
        titles: &[],
        labels: &[],
        epoch,
        selected: None,
        selection: None,
        loading,
        error: None,
        current_track: Some("song-1"),
        noted: BTreeSet::new(),
        note_revision: 0,
        note: None,
        queued: None,
        row_drag_active: false,
    });
    let _all_albums = view_all_albums(albums, &[], &[], epoch, None, None, loading, None, None);
    let _recently_added =
        view_recently_added(albums, &[], &[], epoch, None, None, loading, None, None);
    let _playlists = view_playlists(playlists, epoch, None, None, loading, None, None, false);
}

// The playing row is marked by its white text, not a selection bar; the
// selected row draws the row highlight. iced's `Element` API exposes no way
// to read a built `Button`'s style, and the row-style closure only runs at
// render time, so building the row never executes the override.
// `browse_row_style` is the pure seam that pins it: every hover/press state
// keeps the unmarked row's face ladder, so a resting playing row has no bar
// and the cursor still lifts and sinks it, while the selected row keeps the
// highlight background instead.
#[test]
fn browse_row_style_keeps_playing_rows_unbarred_with_white_text() {
    use iced::widget::button::Status;

    for status in [
        Status::Active,
        Status::Hovered,
        Status::Pressed,
        Status::Disabled,
    ] {
        let playing = browse_row_style(status, true, false);
        assert_eq!(
            playing.background,
            style::playlist_row_style(status).background
        );
        assert_eq!(playing.text_color, theme::playing_row_text());
        assert_ne!(
            playing.text_color,
            style::playlist_row_style(status).text_color
        );
    }
}

// Only the selected row gets the blue bar, in every hover/press state and
// whether or not it is also playing; its text is white. An ordinary row keeps
// the base background and green text, so the bar cannot bleed onto its
// neighbors.
#[test]
fn browse_row_style_paints_only_the_selected_row_blue() {
    use iced::widget::button::Status;

    for status in [
        Status::Active,
        Status::Hovered,
        Status::Pressed,
        Status::Disabled,
    ] {
        for is_current in [false, true] {
            let selected = browse_row_style(status, is_current, true);
            assert_eq!(
                selected.background,
                Some(iced::Background::Color(theme::row_highlight()))
            );
            assert_eq!(selected.text_color, theme::playing_row_text());
        }

        let plain = browse_row_style(status, false, false);
        assert_eq!(
            plain.background,
            style::playlist_row_style(status).background
        );
        assert_eq!(plain.text_color, theme::lcd_green());
    }

    // The bar must differ from the unmarked resting row, or the marker would
    // be invisible against the well.
    assert_ne!(
        browse_row_style(Status::Active, false, true).background,
        browse_row_style(Status::Active, false, false).background
    );
}

// Each browse level's loaded-but-empty buffer must render a label naming
// that list, not a blank panel, so the user has a clue what is missing.
// `browse_placeholder` chooses between this wording and "Loading…"; this
// pins the per-level empty wording `empty_list_label` hands back.
#[test]
fn empty_list_label_names_the_empty_browse_level() {
    assert_eq!(empty_list_label(&CurrentView::Artists), "No artists");
    assert_eq!(empty_list_label(&CurrentView::Albums), "No albums");
    assert_eq!(empty_list_label(&CurrentView::Songs), "No songs");
    assert_eq!(empty_list_label(&CurrentView::AllSongs), "No songs");
    assert_eq!(empty_list_label(&CurrentView::AllAlbums), "No albums");
    assert_eq!(
        empty_list_label(&CurrentView::RecentlyAdded),
        "No recently added albums"
    );
    assert_eq!(
        empty_list_label(&CurrentView::RecentlyPlayed),
        "No recently played songs"
    );
    assert_eq!(empty_list_label(&CurrentView::Playlists), "No playlists");
    assert_eq!(empty_list_label(&CurrentView::Genres), "No genres");
}

// The placeholder distinguishes a list whose first reply has not landed
// yet from one that loaded empty: while `loading` is true the panel says
// it is loading instead of claiming the library is empty; once a reply
// lands (possibly an empty one) the per-level wording applies. The exact
// wording is pinned by `empty_list_label_names_the_empty_browse_level`,
// so here the loaded branch only pins that `browse_placeholder` delegates
// to `empty_list_label`.
#[test]
fn browse_placeholder_distinguishes_loading_from_an_empty_list() {
    for view in BROWSE_VIEWS {
        assert_eq!(browse_placeholder(&view, true, None, false), "Loading…");
        assert_eq!(
            browse_placeholder(&view, false, None, false),
            empty_list_label(&view)
        );
    }
}

// A loaded-empty Songs list that is showing a library search must not use
// the album-level "No songs" wording: that reads as "this album has no
// songs", blaming the album rather than reporting that the query matched
// nothing. The search wording applies only once the reply has landed, so a
// still-loading or failed search keeps its own message.
#[test]
fn browse_placeholder_names_an_empty_search() {
    assert_eq!(
        browse_placeholder(&CurrentView::Songs, false, None, true),
        "No songs match your search"
    );
    assert_eq!(
        browse_placeholder(&CurrentView::Songs, true, None, true),
        "Loading…"
    );
    let report = "music-library fetch failed (searching the library for \"zzz\"): boom";
    assert_eq!(
        browse_placeholder(&CurrentView::Songs, false, Some(report), true),
        report
    );
}

// A failed fetch must read as a failure, not as an empty library: when an
// error report is present it wins over both "Loading…" and the per-level
// empty wording, and the exact report (not a generic label) is shown so
// the panel names the failed query and the backend's cause.
#[test]
fn browse_placeholder_shows_the_fetch_error_instead_of_the_empty_wording() {
    let report = "music-library fetch failed (loading favorite artists): boom";

    // The error must win at every browse level, over both "Loading…"
    // (a fetch still in flight) and the per-level empty wording (a fetch
    // that already replied), so drive each view through both states.
    for view in BROWSE_VIEWS {
        for loading in [true, false] {
            assert_eq!(
                browse_placeholder(&view, loading, Some(report), false),
                report
            );
        }
    }
}

#[test]
fn now_playing_bar_and_browse_action_buttons_construct() {
    let _bar = view_now_playing(
        "00:00".into(),
        "Opening".into(),
        "The Sample Band".into(),
        "".into(),
        0,
        None,
        None,
        None,
        VisualizerMode::Spectrum,
        TransportMode::Stopped,
        true,
        None,
        IndicatorModes::default(),
        None,
        None,
    );
    let _bar = view_now_playing(
        "00:53".into(),
        "Opening".into(),
        "".into(),
        "".into(),
        4,
        Some(PlaybackFormat {
            sample_rate_hz: 44_100,
            channels: 2,
            bitrate_kbps: Some(256),
        }),
        Some(Spectrum {
            bands: [0.5; BAND_COUNT],
            ..Spectrum::default()
        }),
        None,
        VisualizerMode::Spectrum,
        TransportMode::Paused,
        true,
        None,
        IndicatorModes::default(),
        None,
        None,
    );
    let _overlong = view_now_playing(
        "03:12".into(),
        "A Title Much Longer Than The Display".into(),
        "The Sample Band".into(),
        "".into(),
        7,
        None,
        None,
        None,
        VisualizerMode::Spectrum,
        TransportMode::Playing,
        true,
        None,
        IndicatorModes::default(),
        None,
        None,
    );
    let _back = view_back_button();
    let _retry = view_retry_button();
    let _open = view_open_button();
    let _nav = view_browse_nav_buttons();
    let _reload = view_reload_button();
    let _clear = view_clear_search_button();
    let _search_row = view_search_row("Opening");
    let _all_songs = view_all_songs_button();
    let _all_albums = view_all_albums_button();
    let _playlists = view_playlists_button();
}

#[test]
fn browse_open_button_constructs() {
    let _open = view_open_button();
}

// The search box is an iced `TextInput`, whose placeholder and callbacks
// are opaque once built; like the other view-construction tests, this pins
// that the builder accepts a borrowed query — empty or filled — and
// returns an element without panicking.
#[test]
fn view_search_box_constructs() {
    let _empty = view_search_box("");
    let _filled = view_search_box("Opening");
}

#[test]
fn view_clear_search_button_constructs() {
    let _clear = view_clear_search_button();
}

// The Clear button must render beside the search box on every normal-mode
// browse level, so lay the row out and compare the input's real bounds with
// the Clear label's: Clear starts at or after the box's right edge and the two
// overlap vertically.
#[test]
fn view_search_row_draws_clear_after_the_search_box() {
    use iced::advanced::widget::operation::TextInput;

    #[derive(Default)]
    struct CapturedInput(Option<Rectangle>);
    impl Operation for CapturedInput {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, _state: &mut dyn TextInput) {
            if id == Some(&Id::new(BROWSE_SEARCH_ID)) {
                self.0 = Some(bounds);
            }
        }
    }

    let renderer = layout_capture::headless_renderer();
    let mut element = view_search_row("Opening");
    let mut captured = CapturedInput::default();
    layout_capture::operate(&mut element, &renderer, &mut captured);
    let input = captured
        .0
        .expect("the search row must contain the search box");

    let mut element = view_search_row("Opening");
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let clear = capture.find("Clear");

    assert!(
        clear.x >= input.x + input.width,
        "Clear must follow the search box: {input:?}, {clear:?}"
    );
    assert!(
        clear.y < input.y + input.height && input.y < clear.y + clear.height,
        "Clear and the search box must share the row vertically: {input:?}, {clear:?}"
    );
}

// The catalog button must render beside the Clear button on every
// normal-mode browse level, so lay the row out and compare the Clear label's
// real bounds with the `Search catalog` label's: the catalog button starts at
// or after Clear's right edge and the two overlap vertically.
#[test]
fn view_search_row_draws_the_catalog_button_after_the_clear_button() {
    let renderer = layout_capture::headless_renderer();
    let mut element = view_search_row("Opening");
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let clear = capture.find("Clear");
    let catalog = capture.find("Search catalog");

    assert!(
        catalog.x >= clear.x + clear.width,
        "Search catalog must follow Clear: {clear:?}, {catalog:?}"
    );
    assert!(
        catalog.y < clear.y + clear.height && clear.y < catalog.y + catalog.height,
        "Search catalog and Clear must share the row vertically: {clear:?}, {catalog:?}"
    );
}

#[test]
fn view_catalog_search_button_constructs() {
    let _catalog = view_catalog_search_button();
}

// Ctrl+F targets the search box by widget id, so the laid-out text input must
// register `BROWSE_SEARCH_ID` as a focusable; without it the key would do
// nothing.
#[test]
fn view_search_box_registers_its_focus_id() {
    use iced::advanced::widget::operation::Focusable;

    #[derive(Default)]
    struct CapturedIds(Vec<Option<Id>>);
    impl Operation for CapturedIds {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn Focusable) {
            self.0.push(id.cloned());
        }
    }

    let renderer = layout_capture::headless_renderer();
    let mut element = view_search_box("Opening");
    let mut captured = CapturedIds::default();
    layout_capture::operate(&mut element, &renderer, &mut captured);

    assert!(
        captured
            .0
            .iter()
            .any(|id| id.as_ref() == Some(&Id::new(BROWSE_SEARCH_ID))),
        "the search box must register {BROWSE_SEARCH_ID} as a focusable"
    );
}

#[test]
fn row_prefix_numbers_rows_and_puts_the_play_marker_first() {
    assert_eq!(row_prefix(0, false), "1. ");
    assert_eq!(row_prefix(9, false), "10. ");
    assert_eq!(row_prefix(99, false), "100. ");
    assert_eq!(row_prefix(0, true), "▶ 1. ");
}

// The pixel-font split's part 3/4 draws the browse rows in the vendored
// pixel faces: the row text in Silkscreen (the letterform face,
// `theme::ui_font`) and the playing row's `▶` marker in Tiny5 (the shape
// face — Silkscreen's `▶` falls back to an anti-aliased shape). Serve
// both faces through `headless_renderer`, lay out a playing row, and pin
// the probed advances, so losing either face or its size fails here rather
// than in a screenshot. Sizes are f32-noisy, so each compares within 0.01.
#[test]
fn a_playing_browse_row_draws_the_vendored_pixel_faces() {
    let mut element = scrollable_list(
        [(Cow::Borrowed("H"), Cow::Borrowed("3:30"), true)],
        &CurrentView::Songs,
        0,
        None,
        None,
        "No songs",
    );
    let renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut element, &renderer);

    let marker = capture.find("▶");
    assert!(
        (marker.width - 8.0).abs() < 0.01,
        "the playing marker must draw Tiny5's ▶ at size 16 ({marker:?})"
    );
    let number = capture.find("1. ");
    assert!(
        (number.width - 24.0).abs() < 0.01,
        "the row number must draw Silkscreen's advance at size 16 ({number:?})"
    );
    let title = capture.find("H");
    assert!(
        (title.width - 12.0).abs() < 0.01,
        "the row title must draw Silkscreen's H advance at size 16 ({title:?})"
    );
    // The composed `row_prefix` reads `▶ 1. ` — one Tiny5 space (probed
    // 4.0 at size 16) between the marker and the number.
    assert!(
        (number.x - marker.x - marker.width - 4.0).abs() < 0.01,
        "the marker and number must sit one Tiny5 space apart: {marker:?} vs {number:?}"
    );
}

// An auth-kind failure's report ends with the auth recovery hint (see
// `loading::report_names_auth_failure`) — the one failure the browse panel
// can fix in place, so the placeholder gains a `Sign in again` button under
// it that re-runs the `MusicKit` sign-in flow. Pin the presence...
#[test]
fn an_auth_failure_placeholder_draws_the_sign_in_again_button_under_it() {
    use crate::ui::loading::AUTH_RECOVERY_HINT;

    let report = format!(
        "music-library fetch failed (loading favorite artists): \
         HTTP 401 Unauthorized{AUTH_RECOVERY_HINT}"
    );
    let mut element = scrollable_list(
        std::iter::empty(),
        &CurrentView::Artists,
        0,
        None,
        None,
        &report,
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

    capture.find("Sign in again");
    // The report itself must stay drawn above the button.
    capture.find(&report);
}

// ...and the absence: a plain failure's report is text-only, so no
// off-hint wording (a throttle's Retry hint, a timeout, a bare failure) can
// conjure the button.
#[test]
fn a_failure_without_the_auth_hint_draws_no_sign_in_again_button() {
    for report in [
        "music-library fetch failed (loading favorite artists): boom".to_string(),
        "music-library fetch failed (loading favorite artists); timed out after 30s".to_string(),
        // A throttled report carries its own hint and never the auth hint,
        // so it must not conjure the button either.
        "music-library fetch failed (loading favorite artists): HTTP 429 Too Many Requests; \
         Apple Music is rate-limiting these requests — wait a bit, then use the panel's \
         Retry button"
            .to_string(),
    ] {
        let mut element = scrollable_list(
            std::iter::empty(),
            &CurrentView::Songs,
            0,
            None,
            None,
            &report,
        );
        let capture =
            layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

        let drawn = capture.texts().any(|text| text == "Sign in again");
        assert!(
            !drawn,
            "a non-auth failure must not draw the button: {report}"
        );
    }
}

// The playlist rows' drag hover publisher follows the drag state the same way
// the song rows': idle rows carry no publisher at all — a cursor move over
// them publishes no message — and starting or ending a drag rebuilds the
// playlist rows exactly once each, because the drag flag is part of the rows'
// cache key. Every row carries the publisher while a drag is active, library
// playlist rows included, so the drag's hover can move the selection over
// them; the drop is what tells a library row apart.
#[test]
fn a_playlist_row_drag_toggle_rebuilds_the_rows_once_each_and_idle_refreshes_build_nothing() {
    let playlists = [
        sample_playlist(),
        Playlist {
            id: crate::ui::SAVED_PLAYLIST_ROW_ID.to_string(),
            name: "Alpha".to_string(),
            song_count: Some(1),
        },
        Playlist {
            id: crate::ui::SAVED_PLAYLIST_ROW_ID.to_string(),
            name: "Beta".to_string(),
            song_count: Some(1),
        },
    ];
    let view = |row_drag_active: bool| {
        view_playlists(
            &playlists,
            11,
            None,
            None,
            false,
            None,
            None,
            row_drag_active,
        )
    };
    let before = row_build_count();
    let mut tree = Tree::new(view(false).as_widget());
    assert_eq!(
        row_build_count() - before,
        3,
        "the first view builds every row"
    );

    tree.diff(view(false).as_widget());
    assert_eq!(
        row_build_count() - before,
        3,
        "an idle refresh rebuilds nothing"
    );

    tree.diff(view(true).as_widget());
    assert_eq!(
        row_build_count() - before,
        6,
        "starting a drag rebuilds the playlist rows once"
    );

    tree.diff(view(true).as_widget());
    assert_eq!(
        row_build_count() - before,
        6,
        "a drag-active refresh rebuilds nothing"
    );

    tree.diff(view(false).as_widget());
    assert_eq!(
        row_build_count() - before,
        9,
        "ending a drag rebuilds the playlist rows once"
    );
}
