use super::*;

// `Message::TrackPlayed` is the other half of the `TrackSelected` handoff:
// the playback task reports the track started, and `update`'s `TrackPlayed`
// arm receives that completion. The test above only *produces* the message
// (it drives the task and asserts its output); nothing feeds `TrackPlayed`
// back through `update`, so this arm — the one update branch the suite
// never reaches — could drift (e.g. scheduling a follow-up task or touching
// shared state) with no test catching it. Pin the arm's contract: it
// schedules no work and leaves the shared state untouched, pruning only the
// player-local title index. `blocking_lock` panics inside an async runtime,
// so this stays a plain test.
#[test]
fn track_played_handoff_schedules_no_work_and_leaves_shared_state_untouched() {
    let (mut player, state) = test_player();

    // A track is mid-playback when the completion handoff arrives.
    {
        let mut state = state.blocking_lock();
        state.current_track = Some("song-1".to_string());
        state.is_playing = true;
        state.set_volume(0.7);
    }

    let task = update(
        &mut player,
        Message::TrackPlayed {
            generation: 0,
            committed: true,
        },
    );

    // The arm schedules no follow-up work...
    assert_no_task(task);

    // ...and leaves the shared state exactly as it was.
    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing);
    assert_eq!(state.volume(), 0.7);
}

#[test]
fn next_track_steps_to_the_following_song() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));

    let task = update(&mut player, Message::NextTrack);

    assert_track_selected(task, 0, 1);
}

#[test]
fn next_album_steps_to_the_first_song_of_the_next_album() {
    let (mut player, _state) = player_stepping_from(Some("a1"));
    player.songs.items = album_stepping_songs();

    let task = update(&mut player, Message::NextAlbum);

    assert_track_selected(task, 0, 2);
}

#[test]
fn previous_album_steps_to_the_first_song_of_the_previous_album() {
    let (mut player, _state) = player_stepping_from(Some("b2"));
    player.songs.items = album_stepping_songs();

    let task = update(&mut player, Message::PreviousAlbum);

    assert_track_selected(task, 0, 0);
}

#[test]
fn shift_b_and_shift_z_presses_step_between_albums() {
    use iced::keyboard::{Event, Key, Modifiers, key};

    let press = |character: &str, code: key::Code| Event::KeyPressed {
        key: Key::Character(character.into()),
        modified_key: Key::Character(character.into()),
        physical_key: key::Physical::Code(code),
        location: iced::keyboard::Location::Standard,
        modifiers: Modifiers::SHIFT,
        text: None,
        repeat: false,
    };

    let (mut player, _state) = player_stepping_from(Some("a1"));
    player.songs.items = album_stepping_songs();
    let message = crate::ui::shortcuts::message_for(press("B", key::Code::KeyB))
        .expect("Shift+B must map to a message");
    assert!(matches!(message, Message::NextAlbum));
    let task = update(&mut player, message);
    assert_track_selected(task, 0, 2);

    let (mut player, _state) = player_stepping_from(Some("b2"));
    player.songs.items = album_stepping_songs();
    let message = crate::ui::shortcuts::message_for(press("Z", key::Code::KeyZ))
        .expect("Shift+Z must map to a message");
    assert!(matches!(message, Message::PreviousAlbum));
    let task = update(&mut player, message);
    assert_track_selected(task, 0, 0);
}

#[test]
fn an_album_step_with_no_album_in_that_direction_schedules_nothing() {
    let (mut player, _state) = player_stepping_from(Some("b2"));
    player.songs.items = album_stepping_songs();

    assert_no_task(update(&mut player, Message::NextAlbum));
    let (mut player, _state) = player_stepping_from(Some("a1"));
    player.songs.items = album_stepping_songs();
    assert_no_task(update(&mut player, Message::PreviousAlbum));
}

#[test]
fn previous_track_steps_to_the_preceding_song() {
    let (mut player, _state) = player_stepping_from(Some("song-2"));

    let task = update(&mut player, Message::PreviousTrack);

    assert_track_selected(task, 0, 0);
}

#[test]
fn next_track_with_no_current_track_starts_at_the_first_song() {
    let (mut player, _state) = player_stepping_from(None);

    let task = update(&mut player, Message::NextTrack);

    assert_track_selected(task, 0, 0);
}

// `next_track_with_no_current_track_starts_at_the_first_song` pins the
// Next half of the no-current case; this pins the Previous half — pressing
// Previous before anything has played must land on the last song, not do
// nothing. The transport arithmetic for a `None` current is pinned in
// `transport.rs` (`previous_without_current_starts_at_last`); this pins
// the `PreviousTrack` arm's wiring over the same case, which no other
// test drives (the only other `previous` wiring tests set a current track
// or load no songs).
#[test]
fn previous_track_with_no_current_track_starts_at_the_last_song() {
    let (mut player, _state) = player_stepping_from(None);

    let task = update(&mut player, Message::PreviousTrack);

    assert_track_selected(task, 0, 2);
}

// Browsing to a different album replaces `player.songs.items` with the new
// album's list while the shared `current_track` still names a song from
// the album just left — the same browse-away state the now-playing-label
// regression (`now_playing_label_keeps_the_track_name_after_browsing_to_another_album`)
// is about. Pressing Next or Previous must then step within the newly
// browsed album's songs — Next onto its first, Previous onto its last —
// not do nothing because the playing track is no longer in the buffer.
// `transport.rs` pins the arithmetic for an unknown current
// (`next_with_unknown_current_starts_at_first` and
// `previous_with_unknown_current_starts_at_last`), but no arm-level test
// drives this exact browse-away-then-step flow: the other stepping wiring
// tests set a current track that IS in `player.songs.items` or load no songs, so
// a guard in `step_track` that bailed on a current unknown to this album
// would clear every existing test.
#[test]
fn stepping_after_browsing_away_steps_within_the_new_albums_songs() {
    let (mut player, _state) = player_stepping_from(Some("song-4"));
    // Played song-4 (an album-2 song) from the library, then browsed to
    // album-1's songs (now the current buffer): the current track names a
    // song that is not in the buffer, exactly as after a browse-away.

    let next = update(&mut player, Message::NextTrack);
    assert_track_selected(next, 0, 0);

    // The buttons only schedule a step — neither mutates the current
    // track — so Previous still sees the same browse-away state.
    let previous = update(&mut player, Message::PreviousTrack);
    assert_track_selected(previous, 0, 2);
}

#[test]
fn next_track_with_no_songs_loaded_does_nothing() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::NextTrack);
}

#[test]
fn previous_track_with_no_songs_loaded_does_nothing() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::PreviousTrack);
}

// Classic Winamp's restart rule: once a loaded preview has played at least
// three seconds, Previous restarts it from zero instead of stepping. The
// expected threshold is the literal `Duration::from_secs(3)` rather than the
// handler's constant, so a changed threshold fails this test.
#[test]
fn previous_restarts_the_preview_after_three_seconds() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.songs.items = stepping_songs();
    player.playback_position = Some(Duration::from_secs(3));
    player.seek_preview = Some(Duration::from_secs(1));
    let epoch = player.position_epoch;

    let task = update(&mut player, Message::PreviousTrack);

    assert_no_task(task);
    assert_preview_calls(&recording.calls(), &[AudioCall::SeekTo(Duration::ZERO)]);
    assert_eq!(player.playback_position, Some(Duration::ZERO));
    assert_eq!(player.seek_preview, None);
    assert_eq!(player.position_epoch, epoch.wrapping_add(1));
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );
}

// Before the three-second threshold the same Previous press steps through the
// showing list exactly as it always has, sending no absolute seek.
#[test]
fn previous_steps_before_the_restart_threshold() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.songs.items = stepping_songs();
    player.playback_position = Some(Duration::from_secs(2));

    let task = update(&mut player, Message::PreviousTrack);

    assert_track_selected(task, 0, 0);
    assert_preview_calls(&recording.calls(), &[]);
}

// The restart branch precedes Shuffle's recorded-play retrace, so a late
// Previous restarts instead of walking the history and consuming an entry.
#[test]
fn previous_with_shuffle_restarts_after_the_threshold_instead_of_retracing() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.songs.items = stepping_songs();
    state.blocking_lock().shuffle = true;
    record_a_play(&mut player, &state, "song-1");
    record_a_play(&mut player, &state, "song-3");
    record_a_play(&mut player, &state, "song-2");
    player.playback_position = Some(Duration::from_secs(3));

    let task = update(&mut player, Message::PreviousTrack);

    assert_no_task(task);
    assert_preview_calls(&recording.calls(), &[AudioCall::SeekTo(Duration::ZERO)]);
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-2")
    );
}

// A rejected restart seek is only logged: the track stays queued with its
// position and epoch unchanged, and no step is scheduled. The fake counts its
// rejection, proving the restart reached the failing backend.
#[test]
fn a_failed_previous_restart_leaves_the_track_queued() {
    let (audio, mut player, state) = player_with_failing_audio(FailingAudio::failing_seek());
    futures::executor::block_on(player.apple_music_service.play_track(
        "song-1",
        Some(PREVIEW_URL),
        || true,
    ))
    .unwrap();
    player.songs.items = stepping_songs();
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    let task = update(&mut player, Message::PreviousTrack);

    assert_no_task(task);
    assert_eq!(audio.attempts(FailingCommand::Seek), 1);
    assert_eq!(player.playback_position, Some(Duration::from_secs(3)));
    assert_eq!(player.position_epoch, epoch);
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );
}

// The rejected-restart log names the track and the position that triggered
// the restart, so a developer can tell which preview failed. The id is
// `Debug`-escaped like the play log, so a hostile library id cannot inject
// terminal output.
#[test]
fn a_failed_restart_report_names_the_track_and_position() {
    let report = crate::ui::handlers::playback::stepping::restart_failure_report(
        Some("song\n1"),
        Duration::from_secs(3),
        &"the audio thread is gone",
    );

    assert_eq!(
        report,
        "restarting track \"song\\n1\" after 3s failed: the audio thread is gone"
    );
}

// The restart branch works from the loaded preview even when shared state
// names no current track, so the report still says which preview the failed
// seek belonged to.
#[test]
fn a_failed_restart_report_without_a_track_names_the_loaded_preview() {
    let report = crate::ui::handlers::playback::stepping::restart_failure_report(
        None,
        Duration::from_secs(5),
        &"no seek",
    );

    assert_eq!(
        report,
        "restarting the loaded preview after 5s failed: no seek"
    );
}

// Next and Previous can step the playing row outside the visible list, so
// while a song list is showing each step reveals the landed row, scrolling
// only as far as needed and not at all when it is already visible. From
// song-2 in a one-row viewport showing song-2's top, Next lands on song-3
// (index 2) and scrolls to its bottom edge, while Previous lands on song-1
// (index 0) and scrolls up to its top.
#[test]
fn next_and_previous_reveal_the_landed_row_only_when_it_leaves_the_viewport() {
    const ROW: f32 = views::BROWSE_ROW_HEIGHT;
    const PAD: f32 = views::BROWSE_LIST_PADDING;

    let (mut player, _state) = player_stepping_from(Some("song-2"));
    player.current_view = CurrentView::Songs;

    futures::executor::block_on(assert_task_reveals_browse_row(
        update(&mut player, Message::NextTrack),
        "next",
        ROW,
        PAD + ROW,
        PAD + 3.0 * ROW - ROW,
    ));

    let (mut player, _state) = player_stepping_from(Some("song-2"));
    player.current_view = CurrentView::Songs;
    futures::executor::block_on(assert_task_reveals_browse_row(
        update(&mut player, Message::PreviousTrack),
        "previous",
        ROW,
        PAD + ROW,
        PAD,
    ));

    let (mut player, _state) = player_stepping_from(Some("song-2"));
    player.current_view = CurrentView::Songs;
    let effects = futures::executor::block_on(browse_scroll_effects_at(
        update(&mut player, Message::NextTrack),
        "next within a tall viewport",
        10.0 * ROW,
        0.0,
    ));
    assert!(!effects.any());
}

// A step only follows the playing row when a song list is showing: the other
// browse levels carry no playing marker, and their lists keep their offset.
#[test]
fn stepping_while_another_browse_level_shows_does_not_scroll() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    assert_view(&player, CurrentView::Artists);

    futures::executor::block_on(assert_task_scrolls_nothing(
        update(&mut player, Message::NextTrack),
        "next from artists",
    ));
}

// The Next arm forwards the shared Repeat flag to the transport helper:
// from the last song, Next wraps to the first when Repeat is on and
// re-lands on the last when it is off. The arithmetic is pinned in
// `transport.rs` (`next_wraps_from_last_to_first` and
// `next_stays_on_last_without_repeat`); this pins the arm's wiring over
// the shared flag, which no other test drives.
#[test]
fn next_track_follows_the_shared_repeat_flag_at_the_albums_end() {
    assert_repeat_wraps_at_the_edge(Message::NextTrack, "song-3", 2, 0);
}

// The Previous arm forwards the shared Repeat flag to the transport
// helper, the mirror of the Next test above: from the first song,
// Previous wraps to the last when Repeat is on and re-lands on the first
// when it is off. The arithmetic is pinned in `transport.rs`
// (`previous_wraps_from_first_to_last` and
// `previous_stays_on_first_without_repeat`); this pins the Previous arm's
// wiring over the shared flag, which no other test drives — the other
// Previous wiring tests set a current track with Repeat off, start from
// no current track, or load no songs, so an arm that dropped the shared
// flag (or passed a stale one) would clear every existing test and only
// fail here.
#[test]
fn previous_track_follows_the_shared_repeat_flag_at_the_albums_start() {
    assert_repeat_wraps_at_the_edge(Message::PreviousTrack, "song-1", 0, 2);
}

// Songs view draws from `all_songs`, so Next there moves through the flat
// rows, not the browsed `songs` buffer. `songs` holds a single song while the
// flat list holds the three-song stepping album, so a Next that stepped
// `songs` could not yield the flat list's second row (epoch 1, index 1).
#[test]
fn next_track_in_all_songs_steps_the_flat_list() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(second_album_songs()));
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    player.state.blocking_lock().current_track = Some("song-1".to_string());

    let task = update(&mut player, Message::NextTrack);
    assert_track_selected(task, 1, 1);
}

#[test]
fn first_track_selects_the_first_song() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));

    let task = update(&mut player, Message::FirstTrack);

    assert_track_selected(task, 0, 0);
}

#[test]
fn remote_first_and_last_track_jump_like_ctrl_z_and_ctrl_b() {
    use crate::ipc::Command;

    let (mut player, _state) = player_stepping_from(Some("song-1"));

    let task = update(&mut player, Command::FirstTrack.message());
    assert_track_selected(task, 0, 0);
    let task = update(&mut player, Command::LastTrack.message());
    assert_track_selected(task, 0, stepping_songs().len() - 1);
}

#[test]
fn last_track_selects_the_last_song() {
    let (mut player, _state) = player_stepping_from(Some("song-0"));

    let task = update(&mut player, Message::LastTrack);

    assert_track_selected(task, 0, stepping_songs().len() - 1);
}

#[test]
fn edge_jumps_ignore_shuffle_and_repeat() {
    let (mut player, state) = player_stepping_from(Some("song-1"));
    {
        let mut state = state.blocking_lock();
        state.shuffle = true;
        state.repeat = true;
    }

    let task = update(&mut player, Message::FirstTrack);
    assert_track_selected(task, 0, 0);
    let task = update(&mut player, Message::LastTrack);
    assert_track_selected(task, 0, stepping_songs().len() - 1);
}

#[test]
fn edge_jumps_with_no_songs_loaded_do_nothing() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::FirstTrack);
    assert_message_schedules_no_work(&mut player, Message::LastTrack);
}

#[test]
fn edge_jumps_in_all_songs_use_the_flat_list() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(second_album_songs()));
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;

    let task = update(&mut player, Message::FirstTrack);
    assert_track_selected(task, 1, 0);
    let task = update(&mut player, Message::LastTrack);
    assert_track_selected(task, 1, stepping_songs().len() - 1);
}

#[test]
fn edge_jumps_scroll_the_showing_song_list() {
    const ROW: f32 = views::BROWSE_ROW_HEIGHT;
    const PAD: f32 = views::BROWSE_LIST_PADDING;

    let (mut player, _state) = player_stepping_from(Some("song-1"));
    player.current_view = CurrentView::Songs;
    let last = stepping_songs().len() - 1;

    futures::executor::block_on(assert_task_reveals_browse_row(
        update(&mut player, Message::FirstTrack),
        "first",
        ROW,
        PAD + last as f32 * ROW,
        PAD,
    ));
    futures::executor::block_on(assert_task_reveals_browse_row(
        update(&mut player, Message::LastTrack),
        "last",
        ROW,
        0.0,
        PAD + (last as f32 + 1.0) * ROW - ROW,
    ));
}

#[test]
fn preview_end_with_stop_after_current_stops_and_clears_it() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.stop_after_current = true;

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));

    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(!player.stop_after_current);
}

#[test]
fn preview_end_after_stop_after_current_fired_advances_again() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.stop_after_current = true;
    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));
    let _ = update(&mut player, settled);

    {
        let mut state = state.blocking_lock();
        state.current_track = Some("song-1".to_string());
        state.play();
    }
    let advanced = drive_playback_finished(&mut player);
    assert!(matches!(advanced, Message::TrackSelected { .. }));
}

#[test]
fn stop_after_current_survives_a_dropped_finished_reply() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.stop_after_current = true;
    let stale = player.position_epoch.wrapping_add(1);

    let task = update(
        &mut player,
        Message::PlaybackFinished {
            epoch: stale,
            finished: true,
        },
    );

    assert!(iced_runtime::task::into_stream(task).is_none());
    assert!(player.stop_after_current);
    assert!(state.blocking_lock().is_playing);
}

#[test]
fn toggle_stop_after_current_flips_only_the_flag() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");

    let task = update(&mut player, Message::ToggleStopAfterCurrent);
    assert!(player.stop_after_current);
    assert!(iced_runtime::task::into_stream(task).is_none());
    let _ = update(&mut player, Message::ToggleStopAfterCurrent);
    assert!(!player.stop_after_current);
    assert!(state.blocking_lock().is_playing);
    assert!(recording.calls().is_empty());
}

// With Manual playlist advance on, a natural end takes the Stop path even
// though a next song exists: playback stops, the ended song stays queued for
// Play, and the flag stays on.
#[test]
fn preview_end_with_manual_advance_stops_and_keeps_the_song() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    state.blocking_lock().manual_advance = true;

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));

    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.manual_advance);
}

// Manual advance outranks Repeat: Repeat would replay the one-song list, but
// the natural end stops instead.
#[test]
fn preview_end_with_manual_advance_overrides_repeat() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.songs.items.truncate(1);
    {
        let mut state = state.blocking_lock();
        state.repeat = true;
        state.manual_advance = true;
    }

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));

    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
}

// Manual advance outranks Shuffle: Shuffle would advance to the other song of
// the list, but the natural end stops instead.
#[test]
fn preview_end_with_manual_advance_overrides_shuffle() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    {
        let mut state = state.blocking_lock();
        state.shuffle = true;
        state.manual_advance = true;
    }

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));

    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
}

// After the options row disables Manual playlist advance, the natural end
// follows the ordinary advance rules again.
#[test]
fn preview_end_after_disabling_manual_advance_advances_again() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    state.blocking_lock().manual_advance = true;

    // The options row toggles through the shared state method; flip it off
    // exactly as the row does, closing the menu like every choice does.
    player.options_visible = true;
    let _ = update(
        &mut player,
        Message::OptionsChoice(OptionsChoice::ManualAdvance),
    );
    assert!(!player.options_visible);
    assert!(!state.blocking_lock().manual_advance);

    let advanced = drive_playback_finished(&mut player);
    assert!(matches!(advanced, Message::TrackSelected { .. }));
}

// The shared toggle flips only the manual-advance flag: nothing else in the
// state or the transport moves, and no audio command is issued.
#[test]
fn stepping_toggle_manual_advance_flips_only_the_flag() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");

    let task = crate::ui::handlers::playback::toggle_manual_advance(&mut player);
    assert!(iced_runtime::task::into_stream(task).is_none());
    assert!(state.blocking_lock().manual_advance);

    let task = crate::ui::handlers::playback::toggle_manual_advance(&mut player);
    assert!(iced_runtime::task::into_stream(task).is_none());
    {
        let state = state.blocking_lock();
        assert!(!state.manual_advance);
        assert!(state.is_playing);
        assert_eq!(state.current_track.as_deref(), Some("song-1"));
    }
    assert!(recording.calls().is_empty());
}

/// Four songs in two contiguous albums, for the remote-control album steps:
/// `a1`/`a2` on First, `b1`/`b2` on Second.
fn album_stepping_songs() -> Vec<Song> {
    vec![
        Song {
            id: "a1".to_string(),
            album: "First".to_string(),
            ..sample_song()
        },
        Song {
            id: "a2".to_string(),
            album: "First".to_string(),
            ..sample_song()
        },
        Song {
            id: "b1".to_string(),
            album: "Second".to_string(),
            ..sample_song()
        },
        Song {
            id: "b2".to_string(),
            album: "Second".to_string(),
            ..sample_song()
        },
    ]
}
