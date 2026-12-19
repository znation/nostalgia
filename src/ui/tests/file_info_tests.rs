use super::*;

#[test]
fn file_info_panel_draws_the_loaded_previews_format() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    player.playback_format = Some(PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    });

    let loaded = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = loaded.texts().collect();
    assert!(
        texts.contains(&"Format: 256 KBPS  44 KHZ STEREO"),
        "the File info panel must draw the loaded preview's format: {texts:?}"
    );

    // Stop clears the format (see `handlers::playback::reset_position_readout`);
    // the panel then keeps its other lines but drops the Format line.
    player.playback_format = None;
    let stopped = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = stopped.texts().collect();
    assert!(
        texts.contains(&"Title: Opening"),
        "the panel must keep its title without a loaded preview: {texts:?}"
    );
    assert!(
        texts.iter().all(|text| !text.starts_with("Format:")),
        "the panel must drop the Format line once no preview is loaded: {texts:?}"
    );
}

#[test]
fn file_info_panel_draws_each_metadata_line_only_when_the_track_has_it() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;

    const LABELS: [&str; 8] = [
        "Artist:",
        "Album:",
        "Year:",
        "Genre:",
        "Track #:",
        "Disc #:",
        "Composer:",
        "Rating:",
    ];

    let bare = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = bare.texts().collect();
    assert!(texts.contains(&"Title: Opening"), "{texts:?}");
    assert!(texts.contains(&"Length: 3:30"), "{texts:?}");
    for label in LABELS {
        assert!(
            texts.iter().all(|text| !text.starts_with(label)),
            "a track with no {label} data must not draw that line: {texts:?}"
        );
    }

    type Setter = fn(&mut views::KnownTrack);
    let cases: [(&str, Setter, Setter); 8] = [
        (
            "Artist: Band",
            |track| track.artist = "Band".to_string(),
            |track| track.artist.clear(),
        ),
        (
            "Album: Record",
            |track| track.album = "Record".to_string(),
            |track| track.album.clear(),
        ),
        (
            "Year: 1999",
            |track| track.year = Some(1999),
            |track| track.year = None,
        ),
        (
            "Genre: Rock",
            |track| track.genre = "Rock".to_string(),
            |track| track.genre.clear(),
        ),
        (
            "Track #: 4",
            |track| track.track_number = Some(4),
            |track| track.track_number = None,
        ),
        (
            "Disc #: 2",
            |track| track.disc_number = Some(2),
            |track| track.disc_number = None,
        ),
        (
            "Composer: Writer",
            |track| track.composer = "Writer".to_string(),
            |track| track.composer.clear(),
        ),
        (
            "Rating: Explicit",
            |track| track.content_rating = Some(crate::library::ContentRating::Explicit),
            |track| track.content_rating = None,
        ),
    ];

    for (line, set, clear) in cases {
        let track = player.known_tracks.get_mut("song-1").unwrap();
        set(track);
        let only = captured_root_view_text_bounds(&player);
        let texts: Vec<&str> = only.texts().collect();
        assert!(texts.contains(&line), "missing {line:?}: {texts:?}");
        for label in LABELS {
            if !line.starts_with(label) {
                assert!(
                    texts.iter().all(|text| !text.starts_with(label)),
                    "{line:?} must not also draw a {label} line: {texts:?}"
                );
            }
        }

        let track = player.known_tracks.get_mut("song-1").unwrap();
        clear(track);
        let cleared = captured_root_view_text_bounds(&player);
        let texts: Vec<&str> = cleared.texts().collect();
        assert!(
            texts
                .iter()
                .all(|text| LABELS.iter().all(|label| !text.starts_with(label))),
            "clearing {line:?} must drop its line: {texts:?}"
        );
    }

    let track = player.known_tracks.get_mut("song-1").unwrap();
    track.content_rating = Some(crate::library::ContentRating::Clean);
    let clean = captured_root_view_text_bounds(&player);
    assert!(
        clean.texts().any(|text| text == "Rating: Clean"),
        "a Clean track must draw Rating: Clean"
    );
}

// The File info panel is wired through the root `view`, not just the panel
// builder: the chrome test builds the overlay directly and the handler test
// only flips the flag, so both would pass if the root branch were wrong. Lay
// out the real tree with a known current track, then make that id unknown and
// show the unresolved fallback drops the panel again.
#[test]
fn root_view_draws_the_file_info_panel_for_a_known_current_track() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            title: "Opening".to_string(),
            artist: "The Sample Band".to_string(),
            album: String::new(),
            year: None,
            genre: String::new(),
            track_number: None,
            disc_number: None,
            composer: String::new(),
            content_rating: None,
            number: "1. ".to_string(),
            time: "3:30".to_string(),
            duration_ms: 210_000,
            artwork_url: None,
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    player.file_info_visible = true;

    let shown = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = shown.texts().collect();
    for expected in [
        "FILE INFO",
        "Title: Opening",
        "Artist: The Sample Band",
        "Length: 3:30",
    ] {
        assert!(
            texts.contains(&expected),
            "the root view must draw the File info {expected:?}: {texts:?}"
        );
    }

    state.blocking_lock().current_track = Some("missing".to_string());
    let unresolved = captured_root_view_text_bounds(&player);
    assert!(
        unresolved.texts().all(|text| text != "FILE INFO"),
        "an unresolved current track must draw the plain base: {:?}",
        unresolved.texts().collect::<Vec<_>>()
    );
}

// A song-list selection determines what the File info panel names: the
// selected row's song, with no `Format:` line because no preview is loaded
// for it, not the playing track and its format line. The no-selection case
// still names the loaded track exactly as it did before selections counted.
#[test]
fn file_info_overlay_names_the_selected_rows_song() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    player.playback_format = Some(PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    });
    seed_browse_lists(&mut player);
    player.current_view = CurrentView::AllSongs;
    player.file_info_visible = true;

    let fallback = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = fallback.texts().collect();
    assert!(
        texts.contains(&"Title: Playing"),
        "the panel must name the loaded track without a selection: {texts:?}"
    );
    assert!(
        texts.contains(&"Format: 256 KBPS  44 KHZ STEREO"),
        "the loaded track's panel must draw the format line: {texts:?}"
    );

    assert!(player.all_songs.select_row(0, 0).is_some());
    let selected = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = selected.texts().collect();
    assert!(
        texts.contains(&"Title: Opening"),
        "the panel must name the selected row's song: {texts:?}"
    );
    assert!(
        texts.contains(&"Artist: The Sample Band"),
        "the selected row's panel must draw its artist: {texts:?}"
    );
    assert!(
        texts.iter().all(|text| !text.starts_with("Format:")),
        "the selected row's panel must not draw a Format line: {texts:?}"
    );

    // Opening the panel for the row never plays it or touches the played
    // track's recorded entry or the current track itself.
    assert_eq!(
        player.known_tracks["song-1"].title, "Playing",
        "the recorded entry must stay untouched"
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1"),
        "the current track must stay untouched"
    );
}

// The File info panel names the showing song list's selected row when one is
// picked, not the current track: `WinampPlayer::file_info_track` resolves the
// row through a shared `KnownTrack::from_song`, the same mapping
// `track_selected` records the played track with.
#[test]
fn file_info_track_resolves_the_selected_song_row() {
    let (mut player, state) = test_player();
    let mut songs = stepping_songs();
    songs[1].year = Some(1999);
    let _ = update(&mut player, Message::AllSongsLoaded(songs));
    player.current_view = CurrentView::AllSongs;
    assert!(player.all_songs.select_row(1, 1).is_some());

    // With no current track at all, the selection alone resolves the row's
    // song; the entry is not the played-track record, so `number` is empty and
    // no playback format comes back.
    let (track, format) = player.file_info_track().expect("selected row resolves");
    assert_eq!(track.title, "Two");
    assert_eq!(track.artist, "The Sample Band");
    assert_eq!(track.album, "First Record");
    assert_eq!(track.year, Some(1999));
    assert_eq!(track.time, "2:05");
    assert_eq!(track.number, "");
    assert_eq!(format, None);

    // With a current track also loaded, the selection still wins.
    state.blocking_lock().current_track = Some("song-1".to_string());
    player
        .known_tracks
        .insert("song-1".to_string(), known_track("Playing", "", ""));
    let (track, _) = player.file_info_track().expect("selected row resolves");
    assert_eq!(track.title, "Two");
}

// Without a selected song row the resolver falls back to the current track's
// `known_tracks` entry with its loaded `playback_format` — a group-list
// selection (Genres) or no selection at all is no song row.
#[test]
fn file_info_track_falls_back_to_the_current_track_without_a_selection() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    let format = PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    };
    player.playback_format = Some(format);

    // A selected row in the Genres group list is not a song row.
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(vec![sample_song()])),
    );
    player.current_view = CurrentView::Genres;
    assert!(player.genres.select_row(1, 0).is_some());
    let (track, resolved) = player.file_info_track().expect("current track resolves");
    assert_eq!(track.title, "Playing");
    assert_eq!(resolved, Some(format));

    // A song-list view with nothing selected likewise falls back to the
    // current track.
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let (track, resolved) = player.file_info_track().expect("current track resolves");
    assert_eq!(track.title, "Playing");
    assert_eq!(resolved, Some(format));
}

// A resolution for the current track records the restored song exactly as
// `track_selected`'s play-path mapping does — but with a blank `number`,
// since the restored track's row position in whatever past list selected it
// is not persisted — and touches no transport state: the restored track
// stays stopped.
#[test]
fn current_track_resolved_records_the_restored_track() {
    let (mut player, state) = test_player();
    state.blocking_lock().current_track = Some("song-1".to_string());
    let song = sample_song();

    let _ = update(
        &mut player,
        Message::CurrentTrackResolved {
            id: "song-1".to_string(),
            song: Some(song.clone()),
        },
    );

    let track = player
        .known_tracks
        .get("song-1")
        .expect("restored track recorded");
    assert_eq!(track.title, song.title);
    assert_eq!(track.artist, song.artist);
    assert_eq!(track.album, song.album);
    assert_eq!(track.year, song.year);
    assert_eq!(track.genre, song.genre);
    assert_eq!(track.time, views::format_track_time(song.duration_ms));
    assert_eq!(track.number, "");
    assert!(!state.blocking_lock().is_playing);
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );
}

// The resolved line replaces the short id-fallback line, so the marquee
// restarts from character zero and a title drag in progress is dropped — the
// same fresh-line reset `track_selected` applies. A resolution the handler
// drops (a stale id) must leave the running scroll and the drag where they are.
#[test]
fn current_track_resolved_resets_the_marquee_and_drops_a_title_drag() {
    let (mut player, state) = test_player();
    state.blocking_lock().current_track = Some("song-1".to_string());
    player.marquee_offset = 7;
    // Pressing the scrolling line starts a drag from the current offset.
    let _ = update(&mut player, Message::TitleDragPressed);
    assert!(
        player.title_drag.is_some(),
        "the press must start a title drag"
    );

    let _ = update(
        &mut player,
        Message::CurrentTrackResolved {
            id: "song-1".to_string(),
            song: Some(sample_song()),
        },
    );

    assert_eq!(
        player.marquee_offset, 0,
        "the resolved title starts at character zero"
    );
    assert!(
        player.title_drag.is_none(),
        "a resolved title drops the drag of the id line it replaced"
    );

    // A dropped resolution changes neither: the scroll keeps running.
    player.marquee_offset = 4;
    let _ = update(&mut player, Message::TitleDragPressed);
    let _ = update(
        &mut player,
        Message::CurrentTrackResolved {
            id: "song-9".to_string(),
            song: Some(sample_song()),
        },
    );
    assert_eq!(player.marquee_offset, 4, "a stale resolution moves nothing");
    assert!(
        player.title_drag.is_some(),
        "a stale resolution must not end a drag in progress"
    );
}

// A failed resolution (None) records nothing, and a resolution for an id the
// state no longer points at is dropped: a user who picked another song in the
// seconds before the answer must not be answered retroactively — the new
// selection's own `track_selected` entry, number prefix included, stands.
#[test]
fn current_track_resolved_skips_a_stale_or_failed_resolution() {
    let (mut player, state) = test_player();
    state.blocking_lock().current_track = Some("song-1".to_string());

    let _ = update(
        &mut player,
        Message::CurrentTrackResolved {
            id: "song-1".to_string(),
            song: None,
        },
    );
    assert!(
        player.known_tracks.is_empty(),
        "a failed resolution records nothing"
    );

    // A stale resolution after a real selection: `song-1` owns its play-path
    // entry, and a late answer for `song-9` is dropped.
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });
    let _ = update(
        &mut player,
        Message::CurrentTrackResolved {
            id: "song-9".to_string(),
            song: Some(sample_song()),
        },
    );
    assert!(!player.known_tracks.contains_key("song-9"));
    assert_eq!(
        player
            .known_tracks
            .get("song-1")
            .map(|track| track.number.as_str()),
        Some("1. ")
    );

    // A late answer for the same id is dropped too: the play's entry — its
    // title and number prefix — stands rather than being replaced by the
    // restored-track mapping's blank number.
    let _ = update(
        &mut player,
        Message::CurrentTrackResolved {
            id: "song-1".to_string(),
            song: Some(sample_song()),
        },
    );
    assert_eq!(
        player
            .known_tracks
            .get("song-1")
            .map(|track| (track.title.as_str(), track.number.as_str())),
        Some(("One", "1. "))
    );
}

// The boot and sign-in issues are free once the track resolved: an id already
// in `known_tracks`, and no current track at all, schedule no follow-up work.
#[test]
fn resolve_current_track_skips_the_work_an_already_known_track_needs() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    let task = super::handlers::playback::resolve::resolve_current_track(&mut player);
    assert_no_task(task);

    let (mut player, _state) = test_player();
    let task = super::handlers::playback::resolve::resolve_current_track(&mut player);
    assert_no_task(task);
}

// A network blip while the cover is being fetched must not suppress it for the
// rest of the session. A transient failure releases the in-flight claim without
// recording a cache miss, so the panel's next open can fetch the URL again; a
// permanent failure still records the miss and stays unretried, as before.
#[test]
fn a_transient_artwork_failure_is_retried_on_a_reopen_and_a_permanent_one_is_not() {
    let (mut player, _state) = test_player();
    let url = "https://example.test/art.jpg";

    let _ = handlers::file_info::artwork_loaded(
        &mut player,
        url.to_string(),
        Err(crate::artwork::ArtworkFailure::transient("timed out")),
    );
    assert!(
        !player.artwork.contains(url),
        "a transient failure must not be cached as a miss"
    );
    assert!(
        player.artwork.begin(url),
        "a reopened panel must be able to claim the URL again"
    );

    let _ = handlers::file_info::artwork_loaded(
        &mut player,
        url.to_string(),
        Err(crate::artwork::ArtworkFailure::permanent("HTTP 404")),
    );
    assert!(
        player.artwork.contains(url),
        "a permanent failure must be remembered"
    );
    assert!(
        !player.artwork.begin(url),
        "a dead URL must not be fetched again"
    );
}

// The cover-art seam: the panel draws only the handle the fetch reports, so
// these tests drive the request, the settled reply, and the laid-out panel
// together. Every other File info test builds the view without artwork, so a
// regression that stopped the fetch from being scheduled — or stopped the
// settled handle from reaching the panel — would leave them all green.
const COVER_URL: &str = "https://example.test/300x300bb.jpg";
const NEXT_COVER_URL: &str = "https://example.test/next-300x300bb.jpg";

/// A handle whose bytes differ per call, so a test can tell one settled cover
/// from another. The panel never decodes in a layout-only test.
fn cover_handle(seed: u8) -> iced::widget::image::Handle {
    iced::widget::image::Handle::from_bytes(vec![seed; 4])
}

/// A minimal valid PNG the artwork dimension guard accepts, so a test can
/// persist a cover that `artwork::fetch_with` decodes into a handle. The panel
/// never decodes it in a layout-only test; the guard reads only the header.
fn disk_png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(&13_u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    bytes
}

/// Asserts the panel's track starts no further artwork fetch: the URL is
/// already claimed, cached, or absent, so the re-check schedules nothing.
fn assert_no_artwork_fetch(player: &mut WinampPlayer) {
    assert!(
        super::handlers::file_info::request_artwork(player).is_none(),
        "a cover URL already fetched, in flight, or absent must not start another fetch"
    );
}

#[test]
fn opening_the_file_info_panel_requests_the_tracks_artwork() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    player.known_tracks.get_mut("song-1").unwrap().artwork_url = Some(COVER_URL.to_string());

    // Opening schedules the fetch; without it the panel can never draw art.
    let task = update(&mut player, Message::ToggleFileInfo);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "opening the panel for a track with a cover URL must schedule its fetch"
    );
    // The open claimed the URL, so a second request schedules no second fetch.
    assert_no_artwork_fetch(&mut player);

    // Until the reply settles, the panel is text-only.
    assert_eq!(player.file_info_artwork(), None);
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_none(),
        "the panel must draw no cover before the fetch settles"
    );

    let handle = cover_handle(1);
    let _ = super::handlers::file_info::artwork_loaded(
        &mut player,
        COVER_URL.to_string(),
        Ok(handle.clone()),
    );
    assert_eq!(player.file_info_artwork(), Some(handle));
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_some(),
        "the settled handle must make the root view draw the cover"
    );
}

// The disk tier's File-info leg: a cover a previous launch persisted to the
// cache file beside the settings file is served to the panel with no network
// fetch. The fetch body File info runs — `artwork::fetch_with`, which `fetch`
// calls with the process-wide store — is driven here with the track's cover
// already on disk and an injected counting download that fails the test if it
// runs, so the handle reaching the panel can only have come from disk. The
// panel open and the settled reply are the real handlers.
#[test]
fn file_info_renders_a_cover_the_disk_cache_holds_without_a_download() {
    let root = crate::test_support::scratch_dir("file-info-disk-cache");
    let disk = crate::artwork::disk::ArtworkDisk::beside_settings(Some(&root.join("settings.ini")));
    // A previous launch persisted this cover for the track's artwork URL.
    disk.store(COVER_URL, &disk_png(300, 300));

    // The fetch body File info runs: a disk hit returns the stored cover and
    // never calls the download.
    let downloads = std::sync::atomic::AtomicUsize::new(0);
    let handle = crate::artwork::fetch_with(COVER_URL, &disk, |_| {
        downloads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Err(crate::artwork::ArtworkFailure::transient(
            "no network in this test",
        ))
    })
    .expect("the disk hit must serve the stored cover");
    assert_eq!(
        downloads.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "a disk hit must never run the download"
    );

    // Opening File info for the track and settling that fetch draws the cover.
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    player.known_tracks.get_mut("song-1").unwrap().artwork_url = Some(COVER_URL.to_string());
    let _ = update(&mut player, Message::ToggleFileInfo);

    let _ = super::handlers::file_info::artwork_loaded(
        &mut player,
        COVER_URL.to_string(),
        Ok(handle.clone()),
    );
    assert_eq!(player.file_info_artwork(), Some(handle));
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_some(),
        "a cover the disk cache holds must be drawn by the panel"
    );
}

#[test]
fn a_track_without_an_artwork_url_schedules_no_fetch() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");

    assert_no_task(update(&mut player, Message::ToggleFileInfo));
    assert!(player.file_info_visible);
    assert_eq!(player.file_info_artwork(), None);
    assert!(captured_root_view_container(&player, views::ARTWORK_ID).is_none());
}

#[test]
fn a_failed_artwork_fetch_leaves_the_panel_text_only_and_is_not_retried() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    player.known_tracks.get_mut("song-1").unwrap().artwork_url = Some(COVER_URL.to_string());
    let _ = update(&mut player, Message::ToggleFileInfo);

    let _ = super::handlers::file_info::artwork_loaded(
        &mut player,
        COVER_URL.to_string(),
        Err(crate::artwork::ArtworkFailure::permanent(
            "artwork request returned HTTP 404",
        )),
    );

    assert_eq!(player.file_info_artwork(), None);
    assert!(captured_root_view_container(&player, views::ARTWORK_ID).is_none());
    // A failed cover never blocks the metadata.
    assert!(root_view_draws(&player, "Title: Playing"));
    // The failure is remembered, so the dead URL is not fetched again.
    assert_no_artwork_fetch(&mut player);
}

#[test]
fn an_open_panel_requests_artwork_for_a_track_that_changes_under_it() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Playing");
    player.known_tracks.get_mut("song-1").unwrap().artwork_url = Some(COVER_URL.to_string());
    let _ = update(&mut player, Message::ToggleFileInfo);
    let first = cover_handle(1);
    let _ = super::handlers::file_info::artwork_loaded(
        &mut player,
        COVER_URL.to_string(),
        Ok(first.clone()),
    );
    assert_eq!(player.file_info_artwork(), Some(first));

    // The next track commits while the panel stays open; its art has never
    // been fetched.
    player.known_tracks.insert(
        "song-2".to_string(),
        views::KnownTrack {
            artwork_url: Some(NEXT_COVER_URL.to_string()),
            ..known_track("Next", "", "2. ")
        },
    );
    state.blocking_lock().current_track = Some("song-2".to_string());
    let task = update(&mut player, Message::Ignored);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "an open panel must fetch the art of the track it now names"
    );
    assert_no_artwork_fetch(&mut player);

    // The panel names the new track, and it must not keep the old cover.
    assert!(root_view_draws(&player, "Title: Next"));
    assert_eq!(player.file_info_artwork(), None);
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_none(),
        "the panel must not draw the previous track's cover"
    );

    let second = cover_handle(2);
    let _ = super::handlers::file_info::artwork_loaded(
        &mut player,
        NEXT_COVER_URL.to_string(),
        Ok(second.clone()),
    );
    assert_eq!(player.file_info_artwork(), Some(second));
    assert!(captured_root_view_container(&player, views::ARTWORK_ID).is_some());
}

// The File info panel's navigation buttons: the `Artist:` and `Album:` lines
// draw as buttons only when the track's names resolve in the cached browse
// list, and a press re-checks the target, closes the panel exactly as Alt+3's
// close does, and delegates to the row-press handler — so the jump's view
// switch, fetch, and reply behave exactly as pressing the same row from the
// list does.
#[test]
fn file_info_artist_button_closes_the_panel_and_jumps_to_the_artists_albums() {
    // The albums reply names the sample album; the whole-library songs read
    // that fills album durations answers with no rows.
    let stub = StubTransport::returning_bodies(&[
        r#"{"data":[{"id":"album-1","attributes":{"name":"First Record","artistName":"The Sample Band"}}]}"#,
        crate::test_support::EMPTY_DATA_BODY,
    ]);
    let (mut player, state, stub) = signed_in_player_with(stub);
    seed_navigable_current_track(&mut player, &state);
    player.artists.items = vec![sample_artist()];
    player.file_info_visible = true;
    // An Edit note box state the navigation close must clear, exactly as
    // Alt+3's close does.
    player.note_edit_open = true;
    player.note_edit_text = "draft".to_string();
    player.note_edit_track_id = Some("song-1".to_string());

    let epoch = player.artists.epoch;
    let task = update(&mut player, Message::FileInfoArtist { epoch, index: 0 });
    assert!(
        !player.file_info_visible,
        "the jump must close the File info panel"
    );
    assert!(
        !player.note_edit_open
            && player.note_edit_text.is_empty()
            && player.note_edit_track_id.is_none(),
        "the jump must clear the Edit note box state like Alt+3's close"
    );
    assert_eq!(player.current_view, CurrentView::Albums);

    // `task_output` drives the scheduled fetch and fails by name when the arm
    // scheduled no work.
    let reply = futures::executor::block_on(task_output(task, "artist jump fetch"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::AlbumsLoaded(albums) if !albums.is_empty())
        ),
        "the fetch must reply with the artist's albums: {reply:?}"
    );
    assert!(
        stub.calls()
            .iter()
            .any(|(url, _)| url.ends_with("/me/library/artists/artist-1/albums")),
        "the stub must record the artist's albums fetch: {:?}",
        stub.calls()
    );
    let _ = update(&mut player, reply);
    assert_eq!(
        player.albums.items,
        vec![Album {
            artist_id: "artist-1".to_string(),
            ..sample_album()
        }],
        "the Albums list must hold the fetched artist's albums"
    );
}

#[test]
fn file_info_album_button_closes_the_panel_and_jumps_to_the_albums_songs() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000}}]}"#,
    );
    let (mut player, state, stub) = signed_in_player_with(stub);
    seed_navigable_current_track(&mut player, &state);
    // A non-album view resolves the target against the per-artist `albums`
    // list, the list `AlbumSelected` opens from.
    player.albums.items = vec![sample_album()];
    player.current_view = CurrentView::Songs;
    player.file_info_visible = true;

    let epoch = player.albums.epoch;
    let task = update(&mut player, Message::FileInfoAlbum { epoch, index: 0 });
    assert!(
        !player.file_info_visible,
        "the jump must close the File info panel"
    );
    assert_eq!(player.current_view, CurrentView::Songs);

    let reply = futures::executor::block_on(task_output(task, "album jump fetch"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::SongsLoaded(songs) if !songs.is_empty())
        ),
        "the fetch must reply with the album's songs: {reply:?}"
    );
    assert!(
        stub.calls()
            .iter()
            .any(|(url, _)| url.ends_with("/me/library/albums/album-1/tracks")),
        "the stub must record the album's songs fetch: {:?}",
        stub.calls()
    );
    let _ = update(&mut player, reply);
    assert_eq!(
        player.songs.items,
        vec![Song {
            album: String::new(),
            ..sample_song()
        }],
        "the songs list must hold the fetched album's songs"
    );
}

// The album target resolves against the album list the current view shows:
// from All Albums the press reads `all_albums`, whose epoch differs from the
// per-artist list's, so the jump can only land when the resolver names this
// view's list.
#[test]
fn file_info_album_button_resolves_against_the_views_album_list() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000}}]}"#,
    );
    let (mut player, state, _stub) = signed_in_player_with(stub);
    seed_navigable_current_track(&mut player, &state);
    // All Albums holds the row; the per-artist list stays empty, so a target
    // resolved against `albums` would find nothing.
    player.all_albums.store(vec![sample_album()]);
    player.current_view = CurrentView::AllAlbums;
    player.file_info_visible = true;

    let epoch = player.all_albums.epoch;
    let task = update(&mut player, Message::FileInfoAlbum { epoch, index: 0 });
    assert!(
        !player.file_info_visible,
        "the jump must close the File info panel"
    );
    assert_eq!(player.current_view, CurrentView::Songs);

    let reply = futures::executor::block_on(task_output(task, "all-albums jump fetch"));
    let _ = update(&mut player, reply);
    assert_eq!(
        player.songs.items,
        vec![Song {
            album: String::new(),
            ..sample_song()
        }],
        "the jump must land the album's songs from the view's album list"
    );
}

// A press whose target the list no longer answers — a replaced list's epoch,
// or an index past the rows — changes nothing at all: the panel stays open,
// no fetch is issued, and the view stays.
#[test]
fn file_info_navigation_with_a_stale_target_changes_nothing() {
    let (mut player, state) = test_player();
    seed_navigable_current_track(&mut player, &state);
    player.artists.items = vec![sample_artist()];
    player.albums.items = vec![sample_album()];
    player.file_info_visible = true;

    assert_message_schedules_no_work(&mut player, Message::FileInfoArtist { epoch: 1, index: 0 });
    assert_message_schedules_no_work(&mut player, Message::FileInfoAlbum { epoch: 1, index: 0 });
    assert_message_schedules_no_work(&mut player, Message::FileInfoArtist { epoch: 0, index: 9 });
    assert_message_schedules_no_work(&mut player, Message::FileInfoAlbum { epoch: 0, index: 9 });

    assert!(
        player.file_info_visible,
        "a stale target must leave the panel open"
    );
    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "a stale target must not move the view"
    );
}

// The resolvers behind the buttons: an empty field or an empty list resolves
// nothing, the match is the row's exact display name (a mere prefix resolves
// nothing), and of two rows sharing the name the earlier row wins.
#[test]
fn file_info_navigation_resolvers_need_an_exact_name_in_a_row() {
    let (mut player, state) = test_player();
    seed_navigable_current_track(&mut player, &state);
    let track = player.known_tracks.get("song-1").unwrap().clone();

    // Empty lists hold no rows and resolve nothing.
    assert_eq!(player.file_info_artist_target(&track), None);
    assert_eq!(player.file_info_album_target(&track), None);

    // The first of two rows sharing the display name wins, for both lists.
    player.artists.items = vec![
        sample_artist(),
        Artist {
            id: "artist-2".to_string(),
            name: sample_artist().name.clone(),
            album_count: 0,
        },
    ];
    player.albums.items = vec![
        sample_album(),
        Album {
            id: "album-2".to_string(),
            title: sample_album().title.clone(),
            ..sample_album()
        },
    ];
    assert_eq!(
        player.file_info_artist_target(&track),
        Some((player.artists.epoch, 0))
    );
    assert_eq!(
        player.file_info_album_target(&track),
        Some((player.albums.epoch, 0))
    );

    // A name that only prefixes a row's name resolves nothing, and an empty
    // field resolves nothing even with rows loaded.
    let prefix = views::KnownTrack {
        artist: "The Sample Ban".to_string(),
        ..track.clone()
    };
    assert_eq!(player.file_info_artist_target(&prefix), None);
    let empty = views::KnownTrack {
        album: String::new(),
        ..track.clone()
    };
    assert_eq!(player.file_info_album_target(&empty), None);
}

// The album resolver follows the view: a non-album view resolves against the
// per-artist `albums` list, each album view against its own list — the same
// choice `showing_album_list` makes for the row presses — each at that list's
// epoch, and an empty album-view list resolves nothing even when another list
// holds the row.
#[test]
fn file_info_album_target_resolves_the_view_album_list() {
    let (mut player, state) = test_player();
    seed_navigable_current_track(&mut player, &state);
    let track = player.known_tracks.get("song-1").unwrap().clone();
    // Distinct epochs: `albums` replaced twice, `all_albums` once, so a
    // target naming the wrong list carries a different epoch.
    player.albums.store(vec![sample_album()]);
    player.albums.store(vec![sample_album()]);
    player.all_albums.store(vec![sample_album()]);

    // A non-album view resolves against the per-artist `albums` list.
    player.current_view = CurrentView::Songs;
    assert_eq!(
        player.file_info_album_target(&track),
        Some((player.albums.epoch, 0))
    );
    // The Albums view reads the same per-artist list.
    player.current_view = CurrentView::Albums;
    assert_eq!(
        player.file_info_album_target(&track),
        Some((player.albums.epoch, 0))
    );
    // All Albums and Recently Added read their own lists.
    player.current_view = CurrentView::AllAlbums;
    assert_eq!(
        player.file_info_album_target(&track),
        Some((player.all_albums.epoch, 0))
    );
    player.recently_added.store(vec![sample_album()]);
    player.current_view = CurrentView::RecentlyAdded;
    assert_eq!(
        player.file_info_album_target(&track),
        Some((player.recently_added.epoch, 0))
    );
    // An empty album-view list resolves nothing even when another list holds
    // the row.
    player.current_view = CurrentView::AllAlbums;
    player.all_albums.items = vec![];
    assert_eq!(player.file_info_album_target(&track), None);
}

/// A current track whose artist and album match the shared sample rows —
/// "The Sample Band" and "First Record" — the shape the File info navigation
/// tests resolve their targets against.
fn seed_navigable_current_track(player: &mut WinampPlayer, state: &Arc<Mutex<AppState>>) {
    seed_current_title(player, state, "Opening");
    let track = player.known_tracks.get_mut("song-1").unwrap();
    track.artist = sample_artist().name.clone();
    track.album = sample_album().title.clone();
}
