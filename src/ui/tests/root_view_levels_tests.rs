//! The root view's per-level rows and each browse level's own placeholder.
//!
//! The root `view` must draw each browse level from that level's own buffer,
//! cached row text, and playing marker, and choose each level's placeholder
//! from that level's own loading, error, and search flags. These tests lay the
//! whole root out once per level and read what it actually drew.

use super::*;

// The root `view` chooses the browse list to draw from `current_view`, passing
// each level its own buffer, cached row text, and current-track id. The
// per-level view tests feed each builder directly, and a root-view test that
// lays out only the default Artists level would still pass an arm wired to the
// wrong buffer — or dropping the song caches or the playing marker. Give every
// buffer distinct row text, labels, and total time, then lay out the whole
// root once per level and read what it actually drew.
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
    let mut recently_added_album = sample_album();
    recently_added_album.title = "Recently Added Level Row".to_string();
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
    player.recently_added.items = vec![recently_added_album];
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
            CurrentView::RecentlyAdded,
            "The Sample Band - Recently Added Level Row",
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
        "The Sample Band - Recently Added Level Row",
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
    let cases: [(SetLevel, &str); 7] = [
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
                player.current_view = CurrentView::RecentlyAdded;
                player.recently_added.loading = loading;
                player.recently_added.error = error.map(str::to_string);
            },
            "recently added failed",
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

/// The song list a view names — one of the three levels the Play-next queue
/// marks. Panics on any other view, which has no song list to mark.
fn song_list_of(view: CurrentView, player: &mut WinampPlayer) -> &mut BrowseList<Song> {
    match view {
        CurrentView::Songs => &mut player.songs,
        CurrentView::AllSongs => &mut player.all_songs,
        CurrentView::RecentlyPlayed => &mut player.recently_played,
        other => unreachable!("{other:?} is not a song level"),
    }
}

// The Play-next queue's `Next` marker is derived once per frame by
// `view_library` from the pending queue and the showing list, threaded into
// each of the three song views, and composed onto the queued row's length
// label there (`Next  <length>`). The state-level pins cover `queued_row`'s
// view/epoch/id gate, and the view-level pin feeds the row builder a queued
// index directly, so only a laid-out root proves the screen actually threads
// the marker onto the queued row of each song level — and that a pending
// queue draws no marker on a level without a song list. Queue row 1 of the
// level under test and read the labels the root draws.
#[test]
fn root_view_draws_the_next_marker_on_the_queued_row_of_each_song_level() {
    // Every duration below formats by the pinned `format_track_time`
    // contract — 45s reads `0:45`, 3m30s `3:30`, an hour `60:00` — so the
    // queued row's expected label is `Next  3:30` and the plain rows keep
    // theirs; the three differ, so a marker routed to the wrong row fails.
    let durations = [45_000, 210_000, 3_600_000];
    let titles = ["Marker Row One", "Marker Row Two", "Marker Row Three"];

    for (view, level) in [
        (CurrentView::Songs, "Songs"),
        (CurrentView::AllSongs, "All Songs"),
        (CurrentView::RecentlyPlayed, "Recently Played"),
    ] {
        let (mut player, _state) = test_player();
        player.current_view = view;
        let list = song_list_of(view, &mut player);
        for (index, duration) in durations.iter().enumerate() {
            let mut song = sample_song();
            song.id = format!("next-marker-song-{}", index + 1);
            song.duration_ms = *duration;
            list.items.push(song);
        }
        list.titles = titles.iter().map(|t| t.to_string()).collect();
        let queued_id = list.items[1].id.clone();
        player.play_next = Some(crate::ui::player::PlayNext {
            view,
            epoch: list.epoch,
            index: 1,
            song_id: queued_id,
        });

        let capture = captured_root_view_text_bounds(&player);
        let texts: Vec<&str> = capture.texts().collect();
        assert!(
            texts.contains(&"Next  3:30"),
            "{level} must mark its queued row's length label: {texts:?}"
        );
        assert!(
            texts.contains(&"Marker Row Two"),
            "{level} must draw the queued row: {texts:?}"
        );
        for (index, plain) in [(0, "0:45"), (2, "60:00")] {
            assert!(
                texts.contains(&plain),
                "{level} must keep row {index}'s plain label {plain:?}: {texts:?}"
            );
            assert!(
                !texts.contains(&format!("Next  {plain}").as_str()),
                "{level} must mark only the queued row: {texts:?}"
            );
        }
    }

    // A queue left over from a song level draws no marker once the user is
    // on a level with no song list: `queued_row` resolves the showing list,
    // and Artists has none.
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    let mut artist = sample_artist();
    artist.name = "Artists Level Row".to_string();
    player.artists.items = vec![artist];
    player.play_next = Some(crate::ui::player::PlayNext {
        view: CurrentView::Songs,
        epoch: 0,
        index: 0,
        song_id: "song-1".to_string(),
    });
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&"Artists Level Row"),
        "the Artists level must still draw its row: {texts:?}"
    );
    assert!(
        !texts.iter().any(|text| text.starts_with("Next")),
        "a pending queue must draw no Next marker off the song levels: {texts:?}"
    );
}
