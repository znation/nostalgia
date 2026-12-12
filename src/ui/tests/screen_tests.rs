use super::*;

#[test]
fn about_panel_names_the_active_library_source() {
    let (mut player, _state) = test_player();
    player.about_visible = true;

    let unsigned = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = unsigned.texts().collect();
    assert!(
        texts.contains(&"Library: Sample library"),
        "the unsigned About panel must name the sample library: {texts:?}"
    );
    assert!(
        !texts.contains(&"Library: Apple Music"),
        "the unsigned About panel must not claim Apple Music: {texts:?}"
    );

    player
        .apple_music_service
        .authenticate_with("dev", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let signed = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = signed.texts().collect();
    assert!(
        texts.contains(&"Library: Apple Music"),
        "the signed-in About panel must name Apple Music: {texts:?}"
    );
    assert!(
        !texts.contains(&"Library: Sample library"),
        "the signed-in About panel must not claim the sample library: {texts:?}"
    );
}

#[test]
fn new_player_starts_at_artists_with_nothing_selected() {
    let (player, _state) = test_player();

    assert_view(&player, CurrentView::Artists);
    assert_browse_lists_empty(&player);
    // The artists fetch `boot` schedules is in flight, so the panel shows
    // "Loading…" rather than claiming an empty library (see
    // `views::browse::rows::text::browse_placeholder`); the lists below Artists are not
    // loading, including the two flat lists.
    assert!(player.artists.loading);
    assert!(!player.albums.loading);
    assert!(!player.songs.loading);
    assert!(!player.all_songs.loading);
    assert!(!player.all_albums.loading);
    assert!(!player.playlists.loading);
}

// `view` is the per-frame assembly: it locks the shared state, resolves
// the now-playing label, matches the current browse view onto its list
// buffer, and stacks the title bar, the Now Playing bar, the seek strip, the
// transport row, the equalizer panel, and the browse controls (Back, Retry,
// Open, Top, Sort, Reload, the flat-list buttons, and the search box with its
// Clear button) above the browse list. No other
// test reaches this assembly — the shade test stops at `view`'s title-bar
// early return, the `views` tests stop at the individual builders, and
// the `update` tests stop before the view layer — so a regression
// that made this assembly panic (a bad slider range, a `view_*` builder
// failing over the input the app produces) would take the window down on
// every refresh with no test catching it. iced `Element`s expose no tree
// introspection, so the observable contract — as with the `views`
// builder tests — is that `view` builds its widget tree without panicking
// over the space the app actually produces: every browse view (including
// the pre-load empty buffers), both play states, both repeat states, both
// shuffle states, the
// volume endpoints the update arm can store, and each now-playing
// resolution. `view` uses `blocking_lock`, which panics inside an async
// runtime, so this stays a plain test.
#[test]
fn view_constructs_over_the_apps_full_input_space() {
    let (mut player, state) = test_player();

    // The pre-load shape: nothing fetched, no current track. This is what
    // the window shows before the first `LoadArtists` fetch lands, in
    // every browse view.
    construct_view_in_every_browse_view(&mut player);

    // The loaded shape: every browse buffer populated, rendered for every
    // now-playing resolution a session can reach, including with the About
    // panel open over the otherwise unchanged base.
    seed_browse_lists(&mut player);

    let now_playing_options = [None, Some("song-1"), Some("no-such-song")];
    let play_states = [false, true];
    let repeats = [false, true];
    let shuffles = [false, true];
    let volumes = [0.0, 0.5, 1.0];

    for current_view in BROWSE_VIEWS {
        player.current_view = current_view;
        for current_track in now_playing_options {
            for is_playing in play_states {
                for repeat in repeats {
                    for shuffle in shuffles {
                        for volume in volumes {
                            {
                                let mut state = state.blocking_lock();
                                state.current_track = current_track.map(str::to_string);
                                state.is_playing = is_playing;
                                state.repeat = repeat;
                                state.shuffle = shuffle;
                                state.set_volume(volume);
                            }
                            let _screen = view(&player);
                        }
                    }
                }
            }
        }
    }

    // The fetch-failure shape: a list that failed to load is empty and
    // carries an error report, and `view` must render the report rather than
    // an empty-list label. Clearing the buffers matters: `scrollable_list`
    // only shows the placeholder when there are no rows, so with the loaded
    // rows still present the error branch would never render.
    player.artists.items.clear();
    player.albums.items.clear();
    player.songs.items.clear();
    player.all_songs.items.clear();
    player.all_albums.items.clear();
    player.playlists.items.clear();
    player.artists.error = Some("music-library fetch failed: boom".to_string());
    player.albums.error = Some("music-library fetch failed: boom".to_string());
    player.songs.error = Some("music-library fetch failed: boom".to_string());
    player.all_songs.error = Some("music-library fetch failed: boom".to_string());
    player.all_albums.error = Some("music-library fetch failed: boom".to_string());
    player.playlists.error = Some("music-library fetch failed: boom".to_string());
    construct_view_in_every_browse_view(&mut player);

    // The About panel over the loaded normal-mode tree must build without
    // panicking too.
    player.about_visible = true;
    construct_view_in_every_browse_view(&mut player);
}

#[test]
fn title_bar_constructs_for_both_about_states() {
    // iced `Element`s expose no tree introspection, so the observable
    // contract is that the title bar builds for both About states — the
    // sunken M slot and the raised one — without panicking.
    let _ = views::view_title_bar(false);
    let _ = views::view_title_bar(true);
}

// The base skin draws every window's outer edge as a dark near-black ring
// *outside* a light bevel (the reference capture's left edge reads
// (0,0,8) then the blue-tinted highlight), and the repo's own mockups draw
// the same two-part border. The root view wraps the whole scene in those
// two rings, so the laid-out and painted window must start with the dark
// ring at its outermost pixel row and the light bevel one pixel inside —
// sampled from a real paint, not a constant-to-constant assertion, so a
// border that drops off the tree, inverts its edges, or insets the wrong
// way fails.
#[test]
fn root_view_keeps_the_dark_outline_outside_the_light_bevel() {
    use iced::{Point, Rectangle, Size};

    let (player, _state) = test_player();
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view(&player);
    let (_text, pixels) = layout_capture::capture_text_and_pixels(
        &mut element,
        &mut renderer,
        &theme::winamp_theme(),
    );
    let x = _text.size().width / 2.0;
    let pixel =
        |x: f32, y: f32| pixels.region(Rectangle::new(Point::new(x, y), Size::new(1.0, 1.0)));
    // The outermost pixel is the dark outline the mockup draws outside the
    // light bevel; the next pixel inside is the bevel's light edge. Both are
    // sampled from `docs/screenshots/player.png`'s window edge. The samples
    // sit at the top edge's midpoint because the rings' corner pixels blend
    // under antialiasing.
    assert_eq!(pixel(x, 0.0), [20, 20, 31, 255]);
    assert_eq!(pixel(x, 1.0), [98, 98, 118, 255]);
}

// In normal mode the library footer sits beneath the browse list, with the
// same five glyphs, time readout, and right-edge volume slider as the shade
// strip. A builder-only test cannot catch the root dropping the footer, so
// lay out the whole window and measure it.
#[test]
fn normal_root_view_draws_the_library_strip_beneath_the_browse_list() {
    let (player, _state) = test_player();
    let capture = captured_root_view_text_bounds(&player);

    let previous: Vec<iced::Rectangle> = capture
        .fragments()
        .iter()
        .filter(|(text, _)| text == "◀◀")
        .map(|(_, bounds)| *bounds)
        .collect();
    assert_eq!(
        previous.len(),
        2,
        "normal mode must draw the full transport row and the library footer: {:?}",
        capture.fragments()
    );
    let footer = previous[1];
    let top = capture.find("Top");
    assert!(
        footer.y > top.y,
        "the library footer must sit below the browse list's Top button: footer {footer:?}, Top {top:?}"
    );
    assert!(
        footer.y + footer.height <= capture.size().height,
        "the library footer must stay inside the window: footer {footer:?} in {:?}",
        capture.size()
    );

    let elapsed = player.now_playing_elapsed(None);
    assert!(
        capture
            .fragments()
            .iter()
            .any(|(text, bounds)| text == elapsed.as_ref() && (bounds.y - footer.y).abs() < 5.0),
        "missing the footer's {elapsed:?} time readout: {:?}",
        capture.fragments()
    );
    assert!(
        captured_root_view_volume_slider(&player).is_some(),
        "the library footer's volume slider must be laid out: {:?}",
        capture.fragments()
    );
}

// Both strips pin the two `view` call sites, not just the builders: after a
// song with a cached total is playing, the normal footer and the shade strip
// must draw the elapsed time over that total, and never the double placeholder.
#[test]
fn root_view_footer_shows_elapsed_over_total() {
    let (mut player, _state) = play_song_1_then_browse_to_album_2();

    for shaded in [false, true] {
        player.shaded = shaded;
        let capture = captured_root_view_text_bounds(&player);
        let expected = "00:00/3:30";
        assert!(
            capture.fragments().iter().any(|(text, _)| text == expected),
            "the shaded={shaded} strip must draw {expected}: {:?}",
            capture.fragments()
        );
        assert!(
            !capture
                .fragments()
                .iter()
                .any(|(text, _)| text == "--:--/--:--"),
            "the shaded={shaded} strip must not double the placeholder: {:?}",
            capture.fragments()
        );
    }
}

// docs/usage.md and the Browse row order invariant both say Sort renders beside
// Top. This lays out the whole root `view` — the same column whose separate
// `.push()` calls once stacked the buttons — and reads the text bounds it
// would draw: Top and Sort must share a row, with Sort at or after Top's
// right edge. A unit test of the nav row alone would not catch the root
// pushing the two buttons itself.
#[test]
fn browse_nav_buttons_place_sort_beside_top() {
    let (player, _state) = test_player();
    let capture = captured_root_view_text_bounds(&player);
    let top = capture.find("Top");
    let sort = capture.find("Sort");

    assert_eq!(
        top.y,
        sort.y,
        "Sort must share Top's row: {:?}",
        capture.fragments()
    );
    assert!(
        sort.x >= top.x + top.width,
        "Sort must render to the right of Top: {:?}",
        capture.fragments()
    );
}

// The first launch defaults open the equalizer and the docked library on the
// Artists view. Lay the real root view out at the window's actual 1024×768
// bounds: the three sample artists, their footer, and the library transport
// strip must all sit fully inside it. A unit test of the library column alone
// lays out in a taller square and cannot catch the root's overflow.
#[test]
fn first_launch_artists_view_fits_its_rows_footer_and_transport_in_the_window() {
    let (mut player, _state) = test_player();
    player.artists.items = sample_library().artists.clone();
    player.artists.loading = false;
    player.current_view = CurrentView::Artists;

    let capture = captured_root_view_text_bounds_in_window(&player);
    assert_eq!(capture.size().width, 1024.0);
    assert!(
        capture.size().height <= 768.0,
        "the first-launch root must fit the 1024×768 window: {:?}",
        capture.size()
    );

    for label in [
        "The Sample Band",
        "Echo Chamber",
        "Mono Tones",
        "3 artists - 3 albums",
    ] {
        let bounds = capture.find(label);
        assert!(
            bounds.y >= 0.0 && bounds.y + bounds.height <= 768.0,
            "{label:?} must be fully inside the 1024×768 window: {bounds:?}"
        );
    }

    // The eight flat-list buttons share one row: every one must fit the
    // window horizontally and line up vertically, so no label is clipped off
    // the right edge by the single-row layout.
    let flat_list_buttons = [
        "All Songs",
        "All Albums",
        "Playlists",
        "Genres",
        "Years",
        "Composers",
        "Recently Added",
        "Recently Played",
    ];
    let row_y = capture.find(flat_list_buttons[0]).y;
    for label in flat_list_buttons {
        let bounds = capture.find(label);
        assert!(
            bounds.x >= 0.0 && bounds.x + bounds.width <= 1024.0,
            "the {label:?} button must fit the window's width: {bounds:?}"
        );
        assert_eq!(bounds.y, row_y, "the {label:?} button must share one row");
    }

    let strip_readout = capture
        .fragments()
        .iter()
        .filter(|(text, _)| text == "--:--")
        .map(|(_, bounds)| *bounds)
        .next_back()
        .expect("the library transport strip's placeholder readout");
    assert!(
        strip_readout.y + strip_readout.height <= 768.0,
        "the library transport strip must be inside the 1024×768 window: {strip_readout:?}"
    );
}

// Reload is a browse-list control too: it must render on every level so a
// stale library can be refreshed without restarting or losing the current
// task's playback. Lay out the root view for each level and find its label.
#[test]
fn reload_button_is_shown_on_every_browse_level() {
    let (mut player, _state) = test_player();

    for current_view in BROWSE_VIEWS {
        let view_name = format!("{current_view:?}");
        player.current_view = current_view;
        let capture = captured_root_view_text_bounds(&player);
        let reload = capture.find("Reload");
        assert!(
            reload.width > 0.0,
            "the Reload button must lay out on {view_name}: {reload:?}"
        );
    }
}

// Reload joins the same nav row as Top and Sort, after Sort, so the three
// buttons line up rather than stacking or pushing the list down another row.
#[test]
fn browse_nav_buttons_place_reload_beside_sort() {
    let (player, _state) = test_player();
    let capture = captured_root_view_text_bounds(&player);
    let top = capture.find("Top");
    let sort = capture.find("Sort");
    let reload = capture.find("Reload");

    assert_eq!(
        reload.y,
        top.y,
        "Reload must share Top's and Sort's row: {:?}",
        capture.fragments()
    );
    assert_eq!(
        sort.y,
        reload.y,
        "Reload must share Sort's row: {:?}",
        capture.fragments()
    );
    assert!(
        reload.x >= sort.x + sort.width,
        "Reload must render to the right of Sort: {:?}",
        capture.fragments()
    );
}

// Open is a browse-list control: it sits above the list it opens from, so the
// root must push it above the first row on every level.
#[test]
fn browse_open_button_sits_above_the_browse_list() {
    let (mut player, _state) = test_player();
    player.artists.items = vec![sample_artist()];
    player.artists.loading = false;

    let capture = captured_root_view_text_bounds(&player);
    let open = capture.find("Open");
    let row = capture.find("The Sample Band");
    assert!(
        open.y < row.y,
        "Open must sit above the browse list's first row: {open:?}, row {row:?}"
    );
}

// Normal mode introduces the equalizer and browse sections with the mockups'
// title bands. A per-band widget test can pass while the root never pushes the
// bands or pushes them in the wrong place, so lay out the whole root with an
// album's songs open and read the vertical positions. The Songs view draws
// Back above its list, so the library band must come before that button too,
// not after it as a push placed with the Top/Sort group would.
#[test]
fn root_view_draws_the_equalizer_and_library_title_bands_in_order() {
    let (mut player, _state) = player_stepping_from(None);
    player.current_view = CurrentView::Songs;

    let capture = captured_root_view_text_bounds(&player);
    let equalizer = capture.find("NOSTALGIA EQUALIZER");
    let library = capture.find("NOSTALGIA LIBRARY");
    let back = capture.find("Back");
    let first_row = capture.find("1. ");

    assert!(
        equalizer.y < library.y,
        "the equalizer band must sit above the library band: {equalizer:?} vs {library:?}"
    );
    assert!(
        library.y < back.y,
        "the library band must sit above Back: {library:?} vs {back:?}"
    );
    assert!(
        back.y < first_row.y,
        "Back must sit above the first browse row: {back:?} vs {first_row:?}"
    );
}

// The root `view` decides which chrome the current level offers: Back below
// the top of the hierarchy, Retry for a failed direct-fetch level (Artists or
// a flat root list), and the All Songs/All Albums/Playlists buttons only on
// Artists. The `can_go_back` and `can_retry_list` unit tests check the
// predicates, and the per-level view tests build single panels, so a root
// mistake — the wrong predicate, a missing `matches!`, or a stale error
// checked on every level — would pass them. Lay out the whole root for each
// level and read what it draws.
#[test]
fn root_view_offers_back_retry_and_flat_list_buttons_only_where_they_belong() {
    let (mut player, _state) = test_player();
    let shows = |player: &WinampPlayer, label: &str| {
        captured_root_view_text_bounds(player)
            .texts()
            .any(|text| text == label)
    };
    let flat_list_buttons = [
        "All Songs",
        "All Albums",
        "Playlists",
        "Genres",
        "Recently Added",
        "Recently Played",
    ];
    let set_error = |player: &mut WinampPlayer, view: CurrentView, error: Option<&str>| {
        let error = error.map(str::to_string);
        match view {
            CurrentView::Artists => player.artists.error = error,
            CurrentView::Albums => player.albums.error = error,
            CurrentView::Songs => player.songs.error = error,
            CurrentView::AllSongs => player.all_songs.error = error,
            CurrentView::AllAlbums => player.all_albums.error = error,
            CurrentView::RecentlyAdded => player.recently_added.error = error,
            CurrentView::RecentlyPlayed => player.recently_played.error = error,
            CurrentView::Playlists => player.playlists.error = error,
            CurrentView::Genres => player.genres.error = error,
            CurrentView::Years => player.years.error = error,
            CurrentView::Composers => player.composers.error = error,
        }
    };

    // Artists with a healthy fetch: the flat-list entry points, but no Back
    // (nothing above it) and no Retry (nothing failed).
    for label in flat_list_buttons {
        assert!(
            shows(&player, label),
            "Artists must draw the {label:?} button"
        );
    }
    assert!(!shows(&player, "Back"), "Artists must not draw Back");
    assert!(!shows(&player, "Retry"), "Artists must not draw Retry");

    // A failed artists fetch adds Retry without adding Back, and keeps the
    // flat-list entry points.
    player.artists.error = Some("music-library fetch failed: boom".to_string());
    assert!(
        shows(&player, "Retry"),
        "a failed artists fetch must draw Retry"
    );
    assert!(!shows(&player, "Back"), "Retry must not add Back");
    for label in flat_list_buttons {
        assert!(
            shows(&player, label),
            "a failed artists fetch must keep the {label:?} button"
        );
    }

    // Every level below Artists offers Back and drops the flat-list entry
    // points, and a healthy level draws no Retry from any other level's error.
    player.artists.error = None;
    for view in BROWSE_VIEWS {
        if view == CurrentView::Artists {
            continue;
        }
        let level = format!("{view:?}");
        player.current_view = view;
        set_error(&mut player, view, None);
        assert!(shows(&player, "Back"), "{level} must draw Back");
        assert!(
            !shows(&player, "Retry"),
            "a healthy {level} must not draw Retry"
        );
        for label in flat_list_buttons {
            assert!(
                !shows(&player, label),
                "{level} must not draw the {label:?} button"
            );
        }
    }

    // Each level's own failure draws Retry on Artists and the eight flat root
    // lists. Albums and Songs are fetched through a parent row, so their own
    // errors draw no Retry; Back and reopening recover them.
    for view in BROWSE_VIEWS {
        if view == CurrentView::Artists {
            continue;
        }
        let level = format!("{view:?}");
        player.current_view = view;
        set_error(&mut player, view, Some("boom"));
        let retryable = !matches!(view, CurrentView::Albums | CurrentView::Songs);
        assert_eq!(
            shows(&player, "Retry"),
            retryable,
            "Retry visibility for a failed {level}"
        );
        set_error(&mut player, view, None);
    }
}

// The root `view` chooses the browse list to draw from `current_view`, passing
// each level its own buffer, cached row text, and current-track id. The
// per-level view tests feed each builder directly, and every root-view test
// above lays out the default Artists level, so an arm wired to the wrong
// buffer — or dropping the song caches or the playing marker — would still
// pass them. Give every buffer distinct row text, labels, and total time, then
// lay out the whole root once per level and read what it actually drew.
#[test]
fn root_view_draws_the_current_browse_levels_own_rows() {
    let (mut player, state) = test_player();

    let mut artist = sample_artist();
    artist.name = "Artist Level Row".to_string();
    let mut album = sample_album();
    album.title = "Album Level Row".to_string();
    let mut all_album = sample_album();
    all_album.title = "All Albums Level Row".to_string();
    let mut song = sample_song();
    song.title = "Songs Item Title".to_string();
    song.duration_ms = 210_000;
    let mut all_song = sample_song();
    all_song.title = "All Songs Item Title".to_string();
    all_song.duration_ms = 95_000;
    let mut recently_played_song = sample_song();
    recently_played_song.title = "Recently Played Item Title".to_string();
    recently_played_song.duration_ms = 125_000;
    let mut playlist = sample_playlist();
    playlist.name = "Playlist Level Row".to_string();
    let genre = Genre {
        name: "Genre Level Row".to_string(),
        songs: Vec::new(),
    };

    player.artists.items = vec![artist];
    player.albums.items = vec![album];
    player.songs.items = vec![song.clone()];
    player.songs.titles = vec!["Songs Cached Row".to_string()];
    player.songs.labels = vec!["9:01".to_string()];
    player.all_songs.items = vec![all_song];
    player.all_songs.titles = vec!["All Songs Cached Row".to_string()];
    player.all_songs.labels = vec!["9:02".to_string()];
    player.recently_played.items = vec![recently_played_song];
    player.recently_played.titles = vec!["Recently Played Cached Row".to_string()];
    player.recently_played.labels = vec!["9:03".to_string()];
    player.all_albums.items = vec![all_album];
    player.playlists.items = vec![playlist];
    player.genres.items = vec![genre];
    player.genres.labels = vec!["2 songs".to_string()];
    // All three song lists hold the playing track, so each arm must pass the
    // current id through to mark its own row.
    state.blocking_lock().current_track = Some("song-1".to_string());

    // The expected primary row text, the footer and cached label unique to a
    // song list, and whether this level marks the playing row.
    let cases = [
        (
            CurrentView::Artists,
            "Artist Level Row",
            "1 artist",
            "",
            false,
        ),
        (
            CurrentView::Albums,
            "The Sample Band - Album Level Row",
            "1 album - 0:00+",
            "",
            false,
        ),
        (
            CurrentView::Songs,
            "Songs Cached Row",
            "1 song - 3:30",
            "9:01",
            true,
        ),
        (
            CurrentView::AllSongs,
            "All Songs Cached Row",
            "1 song - 1:35",
            "9:02",
            true,
        ),
        (
            CurrentView::RecentlyPlayed,
            "Recently Played Cached Row",
            "1 song - 2:05",
            "9:03",
            true,
        ),
        (
            CurrentView::AllAlbums,
            "The Sample Band - All Albums Level Row",
            "1 album - 0:00+",
            "",
            false,
        ),
        (
            CurrentView::Playlists,
            "Playlist Level Row",
            "1 playlist",
            "",
            false,
        ),
        (
            CurrentView::Genres,
            "Genre Level Row",
            "1 genre - 0:00",
            "2 songs",
            false,
        ),
    ];
    let row_texts = [
        "Artist Level Row",
        "The Sample Band - Album Level Row",
        "Songs Cached Row",
        "All Songs Cached Row",
        "Recently Played Cached Row",
        "The Sample Band - All Albums Level Row",
        "Playlist Level Row",
        "Genre Level Row",
    ];

    for (view, row, footer, label, marked) in cases {
        let level = format!("{view:?}");
        player.current_view = view;
        let capture = captured_root_view_text_bounds(&player);
        let texts: Vec<&str> = capture.texts().collect();

        assert!(
            texts.contains(&row),
            "{level} must draw its own row text {row:?}: {:?}",
            capture.fragments()
        );
        assert!(
            texts.contains(&footer),
            "{level} must draw its own footer {footer:?}: {:?}",
            capture.fragments()
        );
        if !label.is_empty() {
            assert!(
                texts.contains(&label),
                "{level} must pass its cached row label {label:?}: {:?}",
                capture.fragments()
            );
        }
        for other in row_texts {
            if other != row {
                assert!(
                    !texts.contains(&other),
                    "{level} also drew another level's row {other:?}: {:?}",
                    capture.fragments()
                );
            }
        }
        // The playing row's `▶` marker is its own Tiny5 fragment (the pixel-
        // font split's part 3/4), one space left of the number on the same
        // text line. The transport and the shade strip draw `▶` glyphs too,
        // but no fragment on a row's line — so the marker next to a number,
        // not the lone fragment, marks a playing row.
        let row_marked = capture.fragments().iter().any(|(text, bounds)| {
            text == "▶"
                && capture.fragments().iter().any(|(number, line)| {
                    number == "1. "
                        && (line.y - bounds.y).abs() < 0.01
                        && line.x > bounds.x + bounds.width
                })
        });
        assert_eq!(
            row_marked,
            marked,
            "{level} marked the playing row: {:?}",
            capture.fragments()
        );
    }
}

// Every browse level's placeholder is chosen by `browse_placeholder` from
// that level's own `loading`, `error`, and (for Songs) `search_active` flags.
// The pure wording tests and each builder test cover that choice, but only a
// laid-out root proves `view` passes the right level's flags into the
// matching builder. Give one level at a time a loading flag, then a failed
// report, and read the placeholder the root actually draws; finally show an
// empty search, whose no-match wording replaces the empty-album label.
#[test]
fn root_view_draws_each_browse_levels_own_placeholder() {
    // One setter per level, so each case names its own buffer and sets
    // `current_view` itself (the enum is not `Copy`). One report per level
    // too, so a wrong arm reading its neighbour's error is caught rather than
    // matched by a shared string.
    type SetLevel = fn(&mut WinampPlayer, bool, Option<&str>);
    let cases: [(SetLevel, &str); 6] = [
        (
            |player, loading, error| {
                player.current_view = CurrentView::Artists;
                player.artists.loading = loading;
                player.artists.error = error.map(str::to_string);
            },
            "artists failed",
        ),
        (
            |player, loading, error| {
                player.current_view = CurrentView::Albums;
                player.albums.loading = loading;
                player.albums.error = error.map(str::to_string);
            },
            "albums failed",
        ),
        (
            |player, loading, error| {
                player.current_view = CurrentView::Songs;
                player.songs.loading = loading;
                player.songs.error = error.map(str::to_string);
            },
            "songs failed",
        ),
        (
            |player, loading, error| {
                player.current_view = CurrentView::AllSongs;
                player.all_songs.loading = loading;
                player.all_songs.error = error.map(str::to_string);
            },
            "all songs failed",
        ),
        (
            |player, loading, error| {
                player.current_view = CurrentView::AllAlbums;
                player.all_albums.loading = loading;
                player.all_albums.error = error.map(str::to_string);
            },
            "all albums failed",
        ),
        (
            |player, loading, error| {
                player.current_view = CurrentView::Playlists;
                player.playlists.loading = loading;
                player.playlists.error = error.map(str::to_string);
            },
            "playlists failed",
        ),
    ];

    for (set_state, report) in cases {
        let (mut player, _state) = test_player();
        // The boot-time artists fetch starts loading; clear it so only the
        // level under test decides what the root draws.
        player.artists.loading = false;

        set_state(&mut player, true, None);
        let capture = captured_root_view_text_bounds(&player);
        let texts: Vec<&str> = capture.texts().collect();
        assert!(
            texts.contains(&"Loading…"),
            "the {report} case must draw the loading placeholder: {texts:?}"
        );

        set_state(&mut player, false, Some(report));
        let capture = captured_root_view_text_bounds(&player);
        let texts: Vec<&str> = capture.texts().collect();
        assert!(
            texts.contains(&report),
            "the {report} case must draw its own report: {texts:?}"
        );
        assert!(
            !texts.contains(&"Loading…"),
            "the {report} case must drop the loading placeholder on failure: {texts:?}"
        );
    }

    let (mut player, _state) = test_player();
    player.artists.loading = false;
    player.current_view = CurrentView::Songs;
    player.search_active = true;
    let capture = captured_root_view_text_bounds(&player);
    assert!(
        capture
            .texts()
            .any(|text| text == "No songs match your search"),
        "an empty search must draw its no-match wording: {:?}",
        capture.texts().collect::<Vec<_>>()
    );
}

// The options menu draws over the normal-mode player with its row labels, and
// shade mode never draws it even if the flag is left set.
#[test]
fn options_panel_draws_over_the_player_and_drops_out_in_shade_mode() {
    let (mut player, _state) = test_player();
    player.options_visible = true;

    let normal = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = normal.texts().collect();
    for expected in ["OPTIONS", "Always on Top: Off", "Time: Elapsed", "Close"] {
        assert!(
            texts.contains(&expected),
            "the options menu must draw {expected:?}: {texts:?}"
        );
    }

    player.shaded = true;
    let shaded = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = shaded.texts().collect();
    assert!(
        !texts.contains(&"OPTIONS"),
        "shade mode must never draw the options menu: {texts:?}"
    );
}

// The options menu is modal over the whole main window, not over the unshaded
// content: with the equalizer hidden the content is much shorter than the
// 1024×768 window, and a menu laid out only inside that content would be cut
// after `Fwd 5 seconds`, losing its last ten rows. Lay the root view out at the
// window's real bounds with the equalizer both shown and hidden.
#[test]
fn options_panel_fits_the_window_with_the_equalizer_shown_or_hidden() {
    let (mut player, _state) = test_player();
    player.options_visible = true;

    for eq_panel_visible in [true, false] {
        player.eq_panel_visible = eq_panel_visible;
        let capture = captured_root_view_text_bounds_in_window(&player);
        assert_eq!(
            capture.size(),
            iced::Size::new(1024.0, 768.0),
            "the options menu must lay the root view out to the window height (equalizer visible: {eq_panel_visible})"
        );
        for (text, bounds) in capture.fragments() {
            assert!(
                bounds.y >= 0.0 && bounds.height > 0.0 && bounds.y + bounds.height <= 768.0,
                "{text:?} must be fully inside the 1024×768 window with the equalizer visible: {eq_panel_visible}: {bounds:?}"
            );
        }
        capture.find("File info");
        capture.find("About Nostalgia");
        capture.find("Close");
    }
}

// The `Sign in again` button the browse panel offers after an auth-kind
// fetch failure is drawn under the level's failure report — on any level, not
// only Artists — and nowhere else: a plain failure (including the Artists
// failure that draws Retry) must stay text-only.
#[test]
fn root_view_offers_sign_in_again_only_for_an_auth_failure() {
    use crate::ui::loading::AUTH_RECOVERY_HINT;

    let shows = |player: &WinampPlayer| {
        captured_root_view_text_bounds(player)
            .texts()
            .any(|text| text == "Sign in again")
    };

    // An auth-kind failure on the Artists level draws the button beside the
    // report.
    let (mut player, _state) = test_player();
    player.artists.loading = false;
    player.artists.error = Some(format!(
        "music-library fetch failed (loading favorite artists): HTTP 401{AUTH_RECOVERY_HINT}"
    ));
    assert!(
        shows(&player),
        "an auth-kind artists failure must draw the Sign in again button"
    );

    // The same kind of failure one level down draws it too.
    player.current_view = CurrentView::Albums;
    player.albums.loading = false;
    player.albums.error = Some(format!(
        "music-library fetch failed (loading albums for artist \"a\"): HTTP 401{AUTH_RECOVERY_HINT}"
    ));
    assert!(
        shows(&player),
        "an auth-kind albums failure must draw the Sign in again button"
    );

    // A plain failure (the same one that draws Retry on Artists) draws no
    // button, on either level.
    let (mut player, _state) = test_player();
    player.artists.loading = false;
    player.artists.error = Some("music-library fetch failed: boom".to_string());
    assert!(
        !shows(&player),
        "a plain artists failure must not draw the button"
    );
    player.current_view = CurrentView::Songs;
    player.songs.loading = false;
    player.songs.error = Some("music-library fetch failed: boom".to_string());
    assert!(
        !shows(&player),
        "a plain songs failure must not draw the button"
    );
}
