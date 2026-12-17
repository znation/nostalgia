use super::window_tests::make_current_track_known;
use super::*;

// Clicking the large readout switches it to the track's remaining time and
// back. The mode is presentation-only: the right-edge total never changes,
// Pause leaves the remaining value frozen, and a new selection counts down
// from that track's own length. The mode itself survives both transports and
// selections until the next click.
#[test]
fn toggle_time_display_switches_to_remaining_and_persists() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });
    player.playback_position = Some(Duration::from_secs(53));

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    assert_eq!(player.time_display, views::TimeDisplay::Remaining);
    assert_eq!(player.now_playing_elapsed(Some("song-1")), "-02:37");
    assert_eq!(player.now_playing_time(Some("song-1")), "3:30");

    let _ = update(&mut player, Message::Pause);
    assert_eq!(player.now_playing_elapsed(Some("song-1")), "-02:37");

    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 1 });
    assert_eq!(player.time_display, views::TimeDisplay::Remaining);
    assert_eq!(player.now_playing_elapsed(Some("song-2")), "-02:05");
    assert_eq!(player.now_playing_time(Some("song-2")), "2:05");

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    assert_eq!(player.time_display, views::TimeDisplay::Elapsed);
    assert_eq!(player.now_playing_elapsed(Some("song-2")), "00:00");
    assert_eq!(player.now_playing_time(Some("song-2")), "2:05");
}

#[test]
fn toggle_time_display_with_no_track_keeps_the_placeholder() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, Message::ToggleTimeDisplay);

    assert_eq!(player.time_display, views::TimeDisplay::Remaining);
    assert_eq!(player.now_playing_elapsed(None), "--:--");
}

// The indicator strip's V control hides and shows the LCD bars. It is
// presentation-only: the stored spectrum stays, so showing the bars again
// draws the current ones, the spectrum poll keeps running while they are
// hidden, and no transport or mixer state moves.
#[test]
fn toggle_visualizer_hides_and_shows_the_bars_without_clearing_the_spectrum() {
    let (mut player, state) = test_player();
    let spectrum = recording_spectrum();
    player.spectrum = Some(spectrum);
    player.spectrum_peaks = Some(spectrum);
    state.blocking_lock().play();
    let before = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.is_playing,
            state.volume(),
            state.balance(),
            state.repeat,
            state.shuffle,
        )
    };
    assert!(player.visualizer_visible);
    assert!(player.needs_spectrum_poll());

    assert_message_schedules_no_work(&mut player, Message::ToggleVisualizer);
    assert!(!player.visualizer_visible);
    assert_eq!(player.spectrum, Some(spectrum));
    assert_eq!(player.spectrum_peaks, Some(spectrum));
    assert!(
        player.needs_spectrum_poll(),
        "hiding the bars must leave the spectrum poll running"
    );

    assert_message_schedules_no_work(&mut player, Message::ToggleVisualizer);
    assert!(player.visualizer_visible);
    assert_eq!(player.spectrum, Some(spectrum));
    assert_eq!(player.spectrum_peaks, Some(spectrum));
    assert!(player.needs_spectrum_poll());

    let after = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.is_playing,
            state.volume(),
            state.balance(),
            state.repeat,
            state.shuffle,
        )
    };
    assert_eq!(
        after, before,
        "the visualizer toggle must leave transport and mixer state alone"
    );
}

// The root view must apply the stored flag, not just expose `visible_spectrum`:
// lay the real `view` out with a loaded spectrum and read the pixels in the
// The OPTIONS menu's Autoscroll song name row flips the marquee autoscroll
// flag alone: playback state, the stored offset, and the title drag are
// untouched, and a too-long line's marquee need follows the flag.
#[test]
fn toggle_autoscroll_flips_the_flag_and_gates_needs_marquee() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            album: "First Record".to_string(),
            ..known_track("A Title Too Long For The Lcd", "The Sample Band", "1. ")
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    assert!(player.needs_marquee());

    assert_message_schedules_no_work(&mut player, Message::ToggleAutoscroll);
    assert!(!player.marquee_autoscroll);
    assert!(!player.needs_marquee());

    let _ = update(&mut player, Message::ToggleAutoscroll);
    assert!(player.marquee_autoscroll);
    assert!(player.needs_marquee());
}

// A remote `--time-display` and `--autoscroll` deliver the same messages as
// their local controls, so each flips only its display flag and schedules no
// work; playback, the active browse view, and the search stay as they were,
// and the marquee keeps its stopped offset while autoscroll is off.
#[test]
fn remote_display_toggles_flip_the_readout_and_autoscroll() {
    use crate::ipc::Command;

    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            album: "First Record".to_string(),
            ..known_track("A Title Too Long For The Lcd", "The Sample Band", "1. ")
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().play();
    player.current_view = CurrentView::AllSongs;
    player.search_query = "kept".to_string();
    player.search_active = true;
    player.marquee_offset = 7;
    let before = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.is_playing,
            state.volume(),
            state.balance(),
        )
    };

    assert_eq!(player.time_display, views::TimeDisplay::Elapsed);
    assert_message_schedules_no_work(
        &mut player,
        Command::TimeDisplay
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.time_display, views::TimeDisplay::Remaining);
    assert_message_schedules_no_work(
        &mut player,
        Command::TimeDisplay
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.time_display, views::TimeDisplay::Elapsed);

    assert!(player.needs_marquee());
    assert_message_schedules_no_work(
        &mut player,
        Command::Autoscroll
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.marquee_autoscroll);
    assert!(!player.needs_marquee());
    assert_eq!(player.marquee_offset, 7);
    assert_message_schedules_no_work(
        &mut player,
        Command::Autoscroll
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.marquee_autoscroll);
    assert!(player.needs_marquee());
    assert_eq!(player.marquee_offset, 7);

    assert_eq!(player.current_view, CurrentView::AllSongs);
    assert_eq!(player.search_query, "kept");
    assert!(player.search_active);
    let after = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.is_playing,
            state.volume(),
            state.balance(),
        )
    };
    assert_eq!(
        after, before,
        "the remote display toggles must leave transport and mixer state alone"
    );
}

// LCD's visualizer row. Showing it paints a bright green bar; hiding it leaves
// that row empty. Passing the raw spectrum through instead of the gated one
// would keep the bars green here.
#[test]
fn hidden_visualizer_draws_no_bars_in_the_root_view() {
    let (mut player, _state) = test_player();
    player.spectrum = Some(recording_spectrum());
    let mut renderer = layout_capture::headless_renderer();

    player.visualizer_visible = true;
    let (shown_text, shown_pixels) = {
        let mut shown = view(&player);
        layout_capture::capture_text_and_pixels(&mut shown, &mut renderer, &iced::Theme::Dark)
    };

    player.visualizer_visible = false;
    let hidden_pixels = {
        let mut hidden = view(&player);
        let (_hidden_text, hidden_pixels) =
            layout_capture::capture_text_and_pixels(&mut hidden, &mut renderer, &iced::Theme::Dark);
        hidden_pixels
    };

    // `MONO` starts just below the 24px visualizer row, and the strip's `O`
    // locates its left edge (the strip itself is 12px wide). Stop 4px above the
    // status text so only the bar row's pixels are read.
    let status = shown_text.find("MONO");
    let strip_left = shown_text.find("O").x;
    let bars = iced::Rectangle {
        x: strip_left + 12.0,
        y: status.y - 24.0,
        width: 200.0,
        height: 20.0,
    };
    let shown_green = shown_pixels.max_green_in(bars);
    let hidden_green = hidden_pixels.max_green_in(bars);
    assert!(
        shown_green > 200,
        "the visible visualizer must draw its green bars: {bars:?} has green {shown_green}"
    );
    assert!(
        hidden_green < 50,
        "hiding the visualizer must leave its row without bars: {bars:?} has green {hidden_green}"
    );
}

// The player row's EQ button shows and hides the equalizer section. It is a
// layout toggle only: the shared equalizer state and the values the audio
// layer would read must survive it, and hiding the section must leave the
// library section in place but move it up into the freed height.
#[test]
fn toggle_equalizer_panel_hides_and_restores_the_section() {
    let (mut player, state) = test_player();
    let mut artist = sample_artist();
    artist.name = "Panel Toggle Artist".to_string();
    player.artists.items = vec![artist];
    // Turn the audio equalizer on so the panel's own button reads `EQ: On`;
    // hiding the panel must not switch it off.
    state.blocking_lock().toggle_equalizer();
    let before = {
        let state = state.blocking_lock();
        (
            state.eq_enabled,
            state.eq_preamp(),
            state.eq_bands(),
            state.eq_preset(),
        )
    };
    assert!(player.eq_panel_visible);

    let open = captured_root_view_text_bounds(&player);
    let open_band = open.find("NOSTALGIA EQUALIZER");
    let open_library = open.find("NOSTALGIA LIBRARY");
    open.find("EQ: On");
    open.find("Panel Toggle Artist");

    assert_message_schedules_no_work(&mut player, Message::ToggleEqualizerPanel);
    assert!(!player.eq_panel_visible);

    let hidden = captured_root_view_text_bounds(&player);
    let hidden_texts: Vec<&str> = hidden.texts().collect();
    assert!(
        !hidden_texts.contains(&"NOSTALGIA EQUALIZER"),
        "hiding the panel must drop its title band: {hidden_texts:?}"
    );
    assert!(
        !hidden_texts.contains(&"EQ: On"),
        "hiding the panel must drop the equalizer's own on/off button: {hidden_texts:?}"
    );
    assert!(
        hidden_texts.contains(&"EQ"),
        "the transport row's EQ button must stay drawn: {hidden_texts:?}"
    );
    let hidden_library = hidden.find("NOSTALGIA LIBRARY");
    let hidden_artist = hidden.find("Panel Toggle Artist");
    assert!(
        hidden_library.y < open_library.y,
        "the library band must move up into the freed height: {hidden_library:?} vs {open_library:?}"
    );
    assert!(
        hidden_artist.y > hidden_library.y,
        "the browse list must keep drawing its rows below the library band"
    );

    assert_message_schedules_no_work(&mut player, Message::ToggleEqualizerPanel);
    assert!(player.eq_panel_visible);

    let restored = captured_root_view_text_bounds(&player);
    assert_eq!(restored.find("NOSTALGIA EQUALIZER"), open_band);
    assert_eq!(restored.find("EQ: On").y, open.find("EQ: On").y);
    assert_eq!(restored.find("NOSTALGIA LIBRARY"), open_library);

    let after = {
        let state = state.blocking_lock();
        (
            state.eq_enabled,
            state.eq_preamp(),
            state.eq_bands(),
            state.eq_preset(),
        )
    };
    assert_eq!(
        after, before,
        "the panel toggle must leave the equalizer's state untouched"
    );
}

// The player row's PL button shows and hides the whole library section. Like
// the EQ toggle it is layout-only: the player panels stay drawn, the shared
// playback and equalizer state and the browse level survive it, and toggling
// back restores every removed element at its original bounds.
#[test]
fn toggle_library_panel_hides_and_restores_the_library_section() {
    let (mut player, state) = test_player();
    let mut artist = sample_artist();
    artist.name = "Library Toggle Artist".to_string();
    player.artists.items = vec![artist];
    let before = playback_snapshot(&state);
    assert_eq!(player.current_view, CurrentView::Artists);
    assert!(player.library_panel_visible);
    let browse_target = Some(iced::advanced::widget::Id::new(BROWSE_LIST_ID));
    assert!(
        root_scrollable_ids(&player).contains(&browse_target),
        "the open library must build the browse scroll target"
    );

    let open = captured_root_view_text_bounds(&player);
    let open_band = open.find("NOSTALGIA LIBRARY");
    let open_artist = open.find("Library Toggle Artist");
    let open_footer = captured_root_view_volume_slider(&player)
        .expect("the library footer's volume slider must be drawn while the library shows");
    let eq = open.find("EQ");
    let pl = open.find("PL");
    assert_eq!(pl.y, eq.y, "PL must share the transport row's EQ row");
    assert!(
        pl.x >= eq.x + eq.width,
        "PL must start at or after EQ's right edge: {pl:?} vs {eq:?}"
    );

    assert_message_schedules_no_work(&mut player, Message::ToggleLibraryPanel);
    assert!(!player.library_panel_visible);
    let hidden_scrollables = root_scrollable_ids(&player);
    assert!(
        !hidden_scrollables.contains(&browse_target),
        "hiding the library must build no browse scroll target: {hidden_scrollables:?}"
    );

    let hidden = captured_root_view_text_bounds(&player);
    let hidden_texts: Vec<&str> = hidden.texts().collect();
    for gone in [
        "NOSTALGIA LIBRARY",
        "Library Toggle Artist",
        "Open",
        "Top",
        "Clear",
    ] {
        assert!(
            !hidden_texts.contains(&gone),
            "hiding the library must drop {gone}: {hidden_texts:?}"
        );
    }
    for kept in ["PL", "EQ", "NOSTALGIA EQUALIZER", "◀◀", "■", "▶▶"] {
        assert!(
            hidden_texts.contains(&kept),
            "the player panels must keep drawing {kept}: {hidden_texts:?}"
        );
    }
    assert_eq!(
        captured_root_view_volume_slider(&player),
        None,
        "hiding the library must drop its footer"
    );

    assert_message_schedules_no_work(&mut player, Message::ToggleLibraryPanel);
    assert!(player.library_panel_visible);

    let restored = captured_root_view_text_bounds(&player);
    assert_eq!(restored.find("NOSTALGIA LIBRARY"), open_band);
    assert_eq!(restored.find("Library Toggle Artist"), open_artist);
    assert_eq!(captured_root_view_volume_slider(&player), Some(open_footer));

    let after = playback_snapshot(&state);
    assert_eq!(
        after, before,
        "the library panel toggle must leave playback, volume, and equalizer state untouched"
    );
    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "the library panel toggle must not change the browse level"
    );
}

// Escape closes whichever transient panel is showing, like its `Close` button
// or the backdrop, without touching playback, transport, mixer, browse, or
// selection state. With no panel open it is a no-op.
#[test]
fn escape_closes_each_transient_panel_without_touching_anything_else() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    make_current_track_known(&mut player, &state);
    player.playback_duration = Some(Duration::from_secs(210));
    let _ = update(&mut player, Message::SelectRow { epoch: 1, index: 0 });

    assert!(!player.transient_panel_open());
    assert_message_schedules_no_work(&mut player, Message::EscapePressed);
    assert!(!player.transient_panel_open());

    let before = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.current_track.clone(),
            state.volume(),
            state.balance(),
            state.repeat,
            state.shuffle,
            player.songs.selected(),
        )
    };

    for toggle in [
        Message::ToggleAbout,
        Message::ToggleOptions,
        Message::ToggleFileInfo,
        Message::ToggleJumpTime,
        Message::ToggleSavePreset,
        Message::ToggleSaveList,
        Message::TogglePlayUrl,
        Message::TogglePreferences,
        Message::ToggleJumpFile,
        Message::ToggleSortMenu,
    ] {
        let _ = update(&mut player, toggle);
        assert!(player.transient_panel_open());
        assert_message_schedules_no_work(&mut player, Message::EscapePressed);
        assert!(!player.transient_panel_open());
    }

    let after = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.current_track.clone(),
            state.volume(),
            state.balance(),
            state.repeat,
            state.shuffle,
            player.songs.selected(),
        )
    };
    assert_eq!(
        after, before,
        "Escape must close panels without changing playback, mixer, or browse state"
    );
    assert_eq!(
        player.current_view,
        CurrentView::Songs,
        "Escape must not change the browse level"
    );
}

// The Escape closer and the subscription gate must cover the same panels:
// `transient_panel_open` decides whether Escape is delivered, and
// `close_transient_panels` is what closes it. These three panels open through
// routes other than the toggle messages the test above walks, and no test
// drove Escape while they were up, so a flag the closer missed would leave
// Escape looking dead for that panel.
#[test]
fn escape_closes_the_bookmark_add_and_note_panels() {
    // The Bookmarks panel's own toggle.
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleBookmarks);
    assert!(player.bookmarks_open);
    assert!(player.transient_panel_open());
    assert_message_schedules_no_work(&mut player, Message::EscapePressed);
    assert!(!player.bookmarks_open);
    assert!(!player.transient_panel_open());

    // The ADD TO LIST panel, opened from the browse context menu's row: its
    // captured target and typed name must go with it.
    let (mut player, _state) = super::add_to_list_tests::songs_player_with_selection(1);
    let _ = update(&mut player, Message::AddToListSelected);
    assert!(player.add_to_list_open);
    assert!(!player.add_to_list_songs.is_empty());
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Commute".to_string()),
    );
    assert!(player.transient_panel_open());
    assert_message_schedules_no_work(&mut player, Message::EscapePressed);
    assert!(!player.add_to_list_open);
    assert!(player.add_to_list_songs.is_empty());
    assert!(player.add_to_list_name.is_empty());
    assert_eq!(player.add_to_list_note, None);
    assert!(!player.transient_panel_open());

    // The File info panel's Edit note box: Escape closes the box and its
    // panel together and clears the box's typed text, settled track binding,
    // and refusal note, so a reopen starts clean.
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);
    let _ = update(
        &mut player,
        Message::NoteEditChanged("draft\ntext".to_string()),
    );
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(player.note_edit_open);
    assert!(player.note_edit_note.is_some());
    assert!(player.transient_panel_open());
    assert_message_schedules_no_work(&mut player, Message::EscapePressed);
    assert!(!player.file_info_visible);
    assert!(!player.note_edit_open);
    assert!(player.note_edit_text.is_empty());
    assert_eq!(player.note_edit_note, None);
    assert_eq!(player.note_edit_track_id, None);
    assert!(!player.transient_panel_open());
}

// The visualizer row's click walks spectrum -> scope -> hidden -> spectrum,
// scheduling no work. Hiding keeps the stored spectrum and its poll alive, so
// the next cycle draws the current levels again.
#[test]
fn cycle_visualizer_mode_walks_spectrum_scope_hidden() {
    let (mut player, _state) = test_player();
    let spectrum = recording_spectrum();
    player.spectrum = Some(spectrum);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Spectrum);

    assert_message_schedules_no_work(&mut player, Message::CycleVisualizerMode);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Scope);
    assert!(player.visualizer_visible);
    assert!(player.visualizer_scope);

    assert_message_schedules_no_work(&mut player, Message::CycleVisualizerMode);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Off);
    assert!(!player.visualizer_visible);
    assert_eq!(
        player.spectrum,
        Some(spectrum),
        "hiding must keep the stored spectrum"
    );

    assert_message_schedules_no_work(&mut player, Message::CycleVisualizerMode);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Spectrum);
    assert_eq!(player.spectrum, Some(spectrum));
}

// The remote command selects each drawing exactly rather than cycling, sets
// both display flags the mode reads, schedules no work, and keeps the stored
// spectrum and its poll while hidden.
#[test]
fn set_visualizer_mode_selects_each_drawing_and_keeps_the_spectrum() {
    let (mut player, state) = test_player();
    state.blocking_lock().play();
    let spectrum = recording_spectrum();
    player.spectrum = Some(spectrum);
    player.spectrum_peaks = Some(spectrum);

    assert_message_schedules_no_work(
        &mut player,
        Message::SetVisualizerMode(VisualizerMode::Scope),
    );
    assert_eq!(player.visualizer_mode(), VisualizerMode::Scope);
    assert!(player.visualizer_visible);
    assert!(player.visualizer_scope);

    assert_message_schedules_no_work(&mut player, Message::SetVisualizerMode(VisualizerMode::Off));
    assert_eq!(player.visualizer_mode(), VisualizerMode::Off);
    assert!(!player.visualizer_visible);
    assert_eq!(
        player.spectrum,
        Some(spectrum),
        "hiding must keep the stored spectrum"
    );
    assert!(
        player.needs_spectrum_poll(),
        "hiding must leave the spectrum poll running"
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::SetVisualizerMode(VisualizerMode::Spectrum),
    );
    assert_eq!(player.visualizer_mode(), VisualizerMode::Spectrum);
    assert!(player.visualizer_visible);
    assert!(!player.visualizer_scope);
    assert_eq!(player.spectrum, Some(spectrum));
}

// The remote `--equalizer` and `--library` commands publish the same panel
// messages the local controls use, so each flips only its section's visibility
// flag and schedules no work. A shaded player ignores both, like the local
// toggles, because shade mode builds neither docked section.
#[test]
fn remote_panel_commands_toggle_the_sections() {
    let (mut player, _state) = test_player();
    assert!(player.eq_panel_visible);
    assert!(player.library_panel_visible);

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::EqualizerPanel
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.eq_panel_visible);
    assert!(player.library_panel_visible);

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::LibraryPanel
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.eq_panel_visible);
    assert!(!player.library_panel_visible);

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::EqualizerPanel
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.eq_panel_visible);
    assert!(!player.library_panel_visible);

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::LibraryPanel
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.library_panel_visible);

    player.shaded = true;
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::EqualizerPanel
            .message()
            .expect("action commands map to a player message"),
    );
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::LibraryPanel
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.eq_panel_visible);
    assert!(player.library_panel_visible);
}

// The remote `--file-info` and `--preferences` commands publish the same
// transient-panel messages as Alt+3 and Ctrl+P, so each opens and closes its
// panel, and opening one closes the other.
#[test]
fn remote_panel_commands_toggle_file_info_and_preferences() {
    let (mut player, _state) = test_player();
    assert!(!player.file_info_visible);
    assert!(!player.preferences_open);

    // With no selected song row and no current track, File info stays closed.
    let _ = update(
        &mut player,
        crate::ipc::Command::FileInfo
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.file_info_visible);

    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let epoch = player.all_songs.epoch;
    player.all_songs.select_row(epoch, 0);

    let _ = update(
        &mut player,
        crate::ipc::Command::FileInfo
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.file_info_visible);

    let _ = update(
        &mut player,
        crate::ipc::Command::Preferences
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.preferences_open);
    assert!(!player.file_info_visible);

    let _ = update(
        &mut player,
        crate::ipc::Command::Preferences
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.preferences_open);

    let _ = update(
        &mut player,
        crate::ipc::Command::FileInfo
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.file_info_visible);

    let _ = update(
        &mut player,
        crate::ipc::Command::FileInfo
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.file_info_visible);
}

// The remote `--dismiss` command publishes Escape's own message, so it closes
// whichever transient panel is showing exactly like the key and is a no-op
// with none open, without touching playback, mixer, or browse state.
#[test]
fn remote_dismiss_closes_the_showing_panel_like_escape() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    make_current_track_known(&mut player, &state);
    let _ = update(&mut player, Message::SelectRow { epoch: 1, index: 0 });

    let before = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.current_track.clone(),
            state.volume(),
            state.balance(),
            state.repeat,
            state.shuffle,
            player.songs.selected(),
            player.current_view,
            player.songs.epoch,
        )
    };

    assert!(!player.transient_panel_open());
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::Dismiss
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.transient_panel_open());

    // Options opened through the remote route closes through the remote
    // dismiss, with no work scheduled.
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::OptionsMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.options_visible);
    assert!(player.transient_panel_open());
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::Dismiss
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.options_visible);
    assert!(!player.transient_panel_open());

    // A second dismiss with nothing open is a no-op.
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::Dismiss
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.transient_panel_open());

    let after = {
        let state = state.blocking_lock();
        (
            state.transport_mode(),
            state.current_track.clone(),
            state.volume(),
            state.balance(),
            state.repeat,
            state.shuffle,
            player.songs.selected(),
            player.current_view,
            player.songs.epoch,
        )
    };
    assert_eq!(
        after, before,
        "the remote dismiss must leave playback, mixer, and browse state untouched"
    );
}

// The indicator strip's V hides and shows the current drawing without
// forgetting it: hiding the oscilloscope keeps the scope flag, so showing it
// again draws the scope rather than the spectrum.
#[test]
fn toggle_visualizer_from_scope_hides_and_shows_the_scope() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, Message::CycleVisualizerMode);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Scope);

    assert_message_schedules_no_work(&mut player, Message::ToggleVisualizer);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Off);
    assert!(!player.visualizer_visible);
    assert!(player.visualizer_scope);

    assert_message_schedules_no_work(&mut player, Message::ToggleVisualizer);
    assert_eq!(player.visualizer_mode(), VisualizerMode::Scope);
    assert!(player.visualizer_visible);
    assert!(player.visualizer_scope);
}
