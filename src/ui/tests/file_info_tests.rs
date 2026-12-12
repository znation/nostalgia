use super::*;

use crate::ui::views::NOTE_EDIT_LINE_BREAK_NOTE;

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

// The Edit note flow saves the typed note for the File info panel's track and
// the panel then draws it: open the box (empty prefill — no note is saved),
// type, submit, and the state map carries the note and the root view draws
// the `Notes:` line.
#[test]
fn edit_note_saves_and_draws_the_note() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert!(player.note_edit_open);
    assert!(player.note_edit_text.is_empty(), "no note is saved");

    let _ = update(&mut player, Message::NoteEditChanged("Great take".into()));
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!player.note_edit_open, "the submit closes the box");
    assert!(player.file_info_visible, "the File info panel stays open");
    assert_eq!(
        state
            .blocking_lock()
            .notes
            .get("song-1")
            .map(String::as_str),
        Some("Great take")
    );

    let texts: Vec<String> = captured_root_view_text_bounds(&player)
        .texts()
        .map(str::to_owned)
        .collect();
    assert!(
        texts.iter().any(|text| text == "Notes: Great take"),
        "the panel must draw the saved note: {texts:?}"
    );
}

// A multi-line paste cannot become a note: the settings file stores each note
// on one `note-<id>=` row, so the submit keeps the box open with the note and
// saves nothing rather than letting the writer flatten the break into a space.
#[test]
fn note_edit_submit_refuses_a_line_break_and_saves_nothing() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);

    for typed in ["  Great\ntake  ", "  Great\rtake  "] {
        let _ = update(&mut player, Message::NoteEditChanged(typed.to_string()));
        let _ = update(&mut player, Message::NoteEditSubmitted);
        assert!(player.note_edit_open, "{typed:?} must keep the box open");
        assert_eq!(
            player.note_edit_note,
            Some(NOTE_EDIT_LINE_BREAK_NOTE),
            "{typed:?}"
        );
        assert_eq!(
            player.note_edit_text, typed,
            "{typed:?} must keep the box text"
        );
        assert!(
            !state.blocking_lock().notes.contains_key("song-1"),
            "{typed:?} must save nothing"
        );
    }

    // The root view draws the refusal through the overlay, so the user can read
    // why the box stayed open.
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&NOTE_EDIT_LINE_BREAK_NOTE),
        "the refused box must draw its reason: {texts:?}"
    );

    // Typing clears the refusal, so a clean note then saves and closes the box.
    let _ = update(&mut player, Message::NoteEditChanged("Great take".into()));
    assert_eq!(player.note_edit_note, None);
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!player.note_edit_open, "a clean submit closes the box");
    assert_eq!(
        state
            .blocking_lock()
            .notes
            .get("song-1")
            .map(String::as_str),
        Some("Great take")
    );
}

// Opening the box prefills it with the saved note, and a blank submit deletes
// the note — the state map entry is gone and the panel draws no `Notes:`
// line.
#[test]
fn edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    state
        .blocking_lock()
        .notes
        .insert("song-1".to_string(), "Great take".to_string());
    player.file_info_visible = true;

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert_eq!(player.note_edit_text, "Great take");

    let _ = update(&mut player, Message::NoteEditChanged("   ".into()));
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!state.blocking_lock().notes.contains_key("song-1"));

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.iter().all(|text| !text.starts_with("Notes:")),
        "a deleted note must draw no line: {texts:?}"
    );
}

// Closing the Edit note box lands back on the File info panel — the box's
// flag clears but the File info flag stays up, and the panel keeps drawing.
#[test]
fn closing_the_note_edit_box_returns_to_the_file_info_panel() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert!(!player.note_edit_open);
    assert!(player.file_info_visible);
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"Title: Opening"), "{texts:?}");
    assert!(
        texts.iter().all(|text| *text != "EDIT NOTE"),
        "the closed box must not draw: {texts:?}"
    );
}

// The remote set-note command writes the showing song list's selected row's
// note, not the current track's, through the Edit note box's own write: the
// next settings snapshot carries the selected song's row (and a relaunch
// restores it), while the current track keeps its own note, neither note panel
// changes, and the view, selection, and current track stay put.
#[test]
fn set_note_remote_saves_the_selected_rows_note_without_opening_the_panel() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    seed_current_title(&mut player, &state, "Playing");
    state
        .blocking_lock()
        .notes
        .insert("song-1".to_string(), "Current note".to_string());
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let epoch = player.all_songs.epoch;
    assert!(player.all_songs.select_row(epoch, 1).is_some());
    player.file_info_visible = true;
    player.note_edit_open = true;
    player.note_edit_text = "Typed text".to_string();

    let _ = update(
        &mut player,
        Message::SetNoteRemote("  Great take  ".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(
            state.notes.get("song-2").map(String::as_str),
            Some("Great take")
        );
        assert_eq!(
            state.notes.get("song-1").map(String::as_str),
            Some("Current note"),
            "the current track's own note must stay untouched"
        );
        assert_eq!(state.current_track.as_deref(), Some("song-1"));
    }
    assert!(player.file_info_visible, "the panel must not close");
    assert!(player.note_edit_open, "the note box must not close");
    assert_eq!(player.note_edit_text, "Typed text");
    assert_eq!(player.current_view, CurrentView::AllSongs);
    assert_eq!(player.all_songs.selected(), Some(1));

    let snapshots = store.snapshots();
    let saved = snapshots.last().expect("the note change persisted");
    let text = saved.to_text();
    assert!(text.contains("note-song-2=Great take\n"), "{text}");
    assert!(text.contains("note-song-1=Current note\n"), "{text}");
    // The written file's note row survives a settings round-trip.
    let restored = Settings::from_text(&text);
    assert_eq!(
        restored.notes().get("song-2").map(String::as_str),
        Some("Great take")
    );
}

// Without a selected song row the remote set-note command writes the current
// track's note, exactly as the Edit note box would, and leaves every other
// note alone.
#[test]
fn set_note_remote_falls_back_to_the_current_track() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    seed_current_title(&mut player, &state, "Playing");
    state
        .blocking_lock()
        .notes
        .insert("song-2".to_string(), "Another note".to_string());
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    assert_eq!(player.all_songs.selected(), None);

    let _ = update(
        &mut player,
        Message::SetNoteRemote("Great take".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(
            state.notes.get("song-1").map(String::as_str),
            Some("Great take")
        );
        assert_eq!(
            state.notes.get("song-2").map(String::as_str),
            Some("Another note")
        );
    }
    let snapshots = store.snapshots();
    let saved = snapshots.last().expect("the note change persisted");
    assert!(
        saved.to_text().contains("note-song-1=Great take\n"),
        "{}",
        saved.to_text()
    );
}

// The remote clear-note command removes exactly the target's note through the
// Edit note box's blank write; a second clear changes nothing and writes no
// settings snapshot.
#[test]
fn clear_note_remote_removes_only_the_targets_note_and_is_idempotent() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    seed_current_title(&mut player, &state, "Playing");
    {
        let mut state = state.blocking_lock();
        state
            .notes
            .insert("song-1".to_string(), "Current note".to_string());
        state
            .notes
            .insert("song-2".to_string(), "Selected note".to_string());
    }
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let epoch = player.all_songs.epoch;
    assert!(player.all_songs.select_row(epoch, 1).is_some());

    let _ = update(&mut player, Message::ClearNoteRemote);
    {
        let state = state.blocking_lock();
        assert!(!state.notes.contains_key("song-2"));
        assert_eq!(
            state.notes.get("song-1").map(String::as_str),
            Some("Current note")
        );
    }
    let snapshots_after_first_clear = store.snapshots().len();

    let _ = update(&mut player, Message::ClearNoteRemote);
    assert_eq!(
        store.snapshots().len(),
        snapshots_after_first_clear,
        "clearing a note that is already gone must write no settings"
    );
    assert!(!state.blocking_lock().notes.contains_key("song-2"));
}

// With no selected row and no current track both remote note commands are
// silent no-ops that still go through the successful message path: no note
// changes and no settings snapshot is written.
#[test]
fn note_remote_commands_are_noops_without_a_target() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    assert_eq!(state.blocking_lock().current_track, None);

    let _ = update(
        &mut player,
        Message::SetNoteRemote("Great take".to_string()),
    );
    let _ = update(&mut player, Message::ClearNoteRemote);

    assert!(state.blocking_lock().notes.is_empty());
    assert!(
        store.snapshots().is_empty(),
        "a no-op note command must write no settings"
    );
    assert!(!player.file_info_visible);
    assert!(!player.note_edit_open);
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

// The box is bound to the song it opened for: the current track ending (a new
// current track landing in state while the box holds) must not move the typed
// note to the song that took over.
#[test]
fn a_note_saved_after_a_track_advance_stays_with_the_song_the_box_named() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert_eq!(player.note_edit_track_id.as_deref(), Some("song-1"));
    let _ = update(&mut player, Message::NoteEditChanged("Great take".into()));

    // The song ends and the next one starts before the submit: File info now
    // names "song-2", but the typed note was written about "song-1".
    player
        .known_tracks
        .insert("song-2".to_string(), known_track("Closing", "", ""));
    state.blocking_lock().current_track = Some("song-2".to_string());

    let _ = update(&mut player, Message::NoteEditSubmitted);
    let notes = state.blocking_lock().notes.clone();
    assert_eq!(
        notes.get("song-1").map(String::as_str),
        Some("Great take"),
        "the note must stay with the song the box named: {notes:?}"
    );
    assert!(
        !notes.contains_key("song-2"),
        "the song that took over must get no note: {notes:?}"
    );
}
