use super::*;

/// Drives a natural preview end, asserts it schedules a selection of `index`
/// at `epoch`, and plays that selection to completion.
fn advance_on_preview_end(player: &mut WinampPlayer, epoch: u64, index: usize) {
    let selected = drive_playback_finished(player);
    assert!(
        matches!(
            selected,
            Message::TrackSelected { epoch: e, index: i } if e == epoch && i == index
        ),
        "preview end must select index {index} at epoch {epoch}"
    );
    let task = update(player, selected);
    futures::executor::block_on(drive_task(task, "preview end play", |_| {}));
}

// A preview that ends while playing must step forward exactly as Next would:
// from song-1, the showing list's next song is song-2. The scheduled selection
// resolves against the same list, and its play commits the new current track.
#[test]
fn preview_end_advances_to_the_next_song() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");

    advance_on_preview_end(&mut player, 0, 1);

    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-2"));
    assert!(state.is_playing);
}

// The All Songs view draws from `all_songs`, so a natural end there must step
// the flat list, not the browsed `songs` buffer, and carry the flat list's
// epoch. `songs` holds only "song-4" while `all_songs` holds the three-song
// stepping album, so a preview end that read `songs` could not select index 1.
#[test]
fn preview_end_in_all_songs_steps_the_flat_list() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.songs.items = second_album_songs();
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let all_songs_epoch = player.all_songs.epoch;

    advance_on_preview_end(&mut player, all_songs_epoch, 1);

    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-2"));
    assert!(state.is_playing);
}

// A natural preview end follows the advanced row exactly as Next does: from
// song-1 it reveals song-2's row, scrolling only as far as the one-row
// viewport needs, and not at all when the row is already visible.
#[test]
fn a_finished_preview_scrolls_the_song_list_to_the_advanced_row() {
    const ROW: f32 = views::BROWSE_ROW_HEIGHT;
    const PAD: f32 = views::BROWSE_LIST_PADDING;

    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) = player_playing_stepping_song(&recording, "song-1");
    player.current_view = CurrentView::Songs;
    let epoch = player.position_epoch;

    futures::executor::block_on(assert_task_reveals_browse_row(
        update(
            &mut player,
            Message::PlaybackFinished {
                epoch,
                finished: true,
            },
        ),
        "preview end",
        ROW,
        0.0,
        PAD + 2.0 * ROW - ROW,
    ));
}

#[test]
fn a_finished_preview_within_the_viewport_does_not_scroll() {
    const ROW: f32 = views::BROWSE_ROW_HEIGHT;

    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) = player_playing_stepping_song(&recording, "song-1");
    player.current_view = CurrentView::Songs;
    let epoch = player.position_epoch;

    let effects = futures::executor::block_on(browse_scroll_effects_at(
        update(
            &mut player,
            Message::PlaybackFinished {
                epoch,
                finished: true,
            },
        ),
        "preview end within the viewport",
        10.0 * ROW,
        0.0,
    ));
    assert!(!effects.any());
}

// Repeat wraps a natural end at the last song back to the first, just as the
// Next button does.
#[test]
fn preview_end_wraps_to_the_first_song_with_repeat_on() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-3");
    state.blocking_lock().repeat = true;

    advance_on_preview_end(&mut player, 0, 0);

    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );
}

// Repeat wraps a one-song list back to itself: the pick equals the current
// song, which is still a step that replays it rather than the Repeat-off Stop
// path. The three-song fixture above never exercises this equal-id pick.
#[test]
fn preview_end_repeats_a_single_song_with_repeat_on() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.songs.items.truncate(1);
    state.blocking_lock().repeat = true;

    advance_on_preview_end(&mut player, 0, 0);

    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing);
}

// A song that plays to its natural end is done, so its saved resume position
// goes: the ended song's entry is removed from the shared state and the same
// update's persist writes the settings file without its `resume-` line, so a
// relaunch (or a Repeat wrap that replays it) starts it from the beginning.
#[test]
fn preview_end_clears_the_ended_song_saved_resume_position() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    {
        let mut locked = state.blocking_lock();
        locked.resume_positions.insert("song-1".to_string(), 30);
        // Seed the save-path parity so only the end's change writes a file:
        // the snapshot the launch would have adopted.
        player.saved_settings = Settings::from_state(&locked);
    }
    // The live readout still holds the ended preview's last polled second:
    // the end must clear it, or the same update's persist would re-record the
    // line it just discarded.
    player.playback_position = Some(Duration::from_secs(29));

    advance_on_preview_end(&mut player, 0, 1);

    assert!(
        state.blocking_lock().resume_positions.is_empty(),
        "the ended song's entry must go"
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1, "only the end's change writes");
    assert!(
        snapshots[0].resume_positions().is_empty(),
        "the written file must carry no resume line"
    );
}

// The position and finished queries are batched by one poll, so the ended
// preview's own position reply can land after its finished reply. That stale
// batch mate must be dropped: otherwise it restores the live position and the
// same update's persist re-records the resume line the natural end discarded.
#[test]
fn a_position_reply_from_the_ended_polls_tick_cannot_restore_the_resume_line() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    {
        let mut locked = state.blocking_lock();
        locked.resume_positions.insert("song-1".to_string(), 30);
        player.saved_settings = Settings::from_state(&locked);
    }
    player.playback_position = Some(Duration::from_secs(29));
    let epoch = player.position_epoch;

    let selected = drive_playback_finished(&mut player);
    assert!(matches!(selected, Message::TrackSelected { .. }));

    let _ = update(
        &mut player,
        Message::PlaybackPosition {
            epoch,
            position: Some(Duration::from_secs(29)),
        },
    );

    assert_eq!(player.playback_position, None);
    assert!(state.blocking_lock().resume_positions.is_empty());
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1, "only the end's clear may write");
    assert!(snapshots[0].resume_positions().is_empty());
}

// The Stop path of a natural end (Repeat off at the last song) discards the
// ended song's saved resume position too, and the readout's live position
// goes with it so the same update's persist cannot re-record the last polled
// seconds under the ended song's id.
#[test]
fn preview_end_that_stops_clears_the_saved_resume_position_too() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-3");
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    {
        let mut locked = state.blocking_lock();
        locked.resume_positions.insert("song-3".to_string(), 95);
        player.saved_settings = Settings::from_state(&locked);
    }

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));

    let locked = state.blocking_lock();
    assert!(!locked.is_playing);
    assert!(
        locked.resume_positions.is_empty(),
        "the ended song's entry must go on the Stop path too"
    );
    drop(locked);
    assert_eq!(player.playback_position, None);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert!(snapshots[0].resume_positions().is_empty());
}

// With Repeat off, a natural end at the last song takes the Stop path: the
// transport becomes stopped, the song stays queued for Play, and the readout,
// status row's format, visualizer, and seek bar clear together.
#[test]
fn preview_end_at_the_last_song_stops_when_repeat_is_off() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-3");
    player.playback_position = Some(Duration::from_secs(95));
    player.playback_format = Some(PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    });
    player.playback_duration = Some(Duration::from_secs(30));
    player.spectrum = Some(recording_spectrum());
    player.seek_preview = Some(Duration::from_secs(5));

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));

    assert_eq!(recording.calls(), vec![AudioCall::Stop]);
    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("song-3"));
    assert_eq!(player.playback_position, None);
    assert_eq!(player.playback_format, None);
    assert_eq!(player.playback_duration, None);
    assert_eq!(player.spectrum, None);
    assert_eq!(player.seek_preview, None);
}

// Shuffle picks a non-current song on a natural end, as it does for Next. A
// two-song list makes the pick deterministic: song-1 is current, so the only
// candidate is song-2.
#[test]
fn preview_end_with_shuffle_on_picks_the_other_song() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.songs.items.truncate(2);
    state.blocking_lock().shuffle = true;

    advance_on_preview_end(&mut player, 0, 1);

    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-2")
    );
}

// The preview-end advance shares Next's round: with song-1 and song-2
// played, a natural end on song-2 lands on song-3.
#[test]
fn preview_end_with_shuffle_on_plays_the_unplayed_song() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    state.blocking_lock().shuffle = true;
    record_a_play(&mut player, &state, "song-1");
    record_a_play(&mut player, &state, "song-2");

    advance_on_preview_end(&mut player, 0, 2);

    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-3")
    );
}

// Repeat alone repeats a one-song list, but Shuffle changes the forward step:
// `shuffled_track_id` can only pick the current song, so the advance filters it
// out and stops rather than replaying, whether Repeat is on or off. The
// two-song Shuffle test above never reaches this no-other-song path.
#[test]
fn preview_end_with_shuffle_on_a_single_song_stops() {
    for repeat in [false, true] {
        let recording = Arc::new(RecordingAudio::default());
        let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
        player.songs.items.truncate(1);
        {
            let mut state = state.blocking_lock();
            state.shuffle = true;
            state.repeat = repeat;
        }

        let settled = drive_playback_finished(&mut player);
        assert!(
            matches!(settled, Message::TransportSettled),
            "Shuffle with a single song and Repeat {repeat} must take the Stop path"
        );
        assert_eq!(recording.calls(), vec![AudioCall::Stop]);
        let state = state.blocking_lock();
        assert!(!state.is_playing);
        assert_eq!(state.current_track.as_deref(), Some("song-1"));
    }
}

// With Shuffle on and Repeat off, the natural end of the song that completed
// the round stops like the last song of an unshuffled list, keeping it queued.
#[test]
fn preview_end_with_shuffle_on_and_repeat_off_stops_after_the_round() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-3");
    state.blocking_lock().shuffle = true;
    for id in ["song-1", "song-2", "song-3"] {
        record_a_play(&mut player, &state, id);
    }

    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));
    assert_eq!(recording.calls(), vec![AudioCall::Stop]);
    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("song-3"));
}

// The round-end stop is one-shot: after it, Play restarts the queued song as
// the first play of the new round, so the next natural end advances.
#[test]
fn preview_end_after_a_round_end_stop_advances_again() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-3");
    state.blocking_lock().shuffle = true;
    for id in ["song-1", "song-2", "song-3"] {
        record_a_play(&mut player, &state, id);
    }
    let settled = drive_playback_finished(&mut player);
    assert!(matches!(settled, Message::TransportSettled));
    let _ = update(&mut player, settled);

    {
        let mut state = state.blocking_lock();
        state.play();
    }
    match drive_playback_finished(&mut player) {
        Message::TrackSelected { index, .. } => assert!(index == 0 || index == 1),
        other => panic!("expected a new round's TrackSelected, got {other:?}"),
    }
}

// Repeat on starts a new round instead of stopping.
#[test]
fn preview_end_with_shuffle_and_repeat_on_starts_a_new_round() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-3");
    {
        let mut state = state.blocking_lock();
        state.shuffle = true;
        state.repeat = true;
    }
    for id in ["song-1", "song-2", "song-3"] {
        record_a_play(&mut player, &state, id);
    }

    match drive_playback_finished(&mut player) {
        Message::TrackSelected { index, .. } => assert!(index == 0 || index == 1),
        other => panic!("expected a new round's TrackSelected, got {other:?}"),
    }
}

// Pause and Stop never advance: the finished signal may still arrive from a
// poll issued before the transport changed, and a paused or stopped player has
// nothing to step past.
#[test]
fn preview_end_while_paused_or_stopped_does_not_advance() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");

    state.blocking_lock().pause();
    let epoch = player.position_epoch;
    assert_message_schedules_no_work(
        &mut player,
        Message::PlaybackFinished {
            epoch,
            finished: true,
        },
    );

    state.blocking_lock().stop();
    let epoch = player.position_epoch;
    assert_message_schedules_no_work(
        &mut player,
        Message::PlaybackFinished {
            epoch,
            finished: true,
        },
    );
}

// A finished reply in flight across a transport change must not advance: a
// stale epoch is dropped, and a reply that lands while a transition is still
// reaching the backend is dropped too, so it cannot step from the previous
// track's list. A not-finished reply is likewise a no-op.
#[test]
fn preview_end_with_a_stale_epoch_or_pending_transition_is_dropped() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) = player_playing_stepping_song(&recording, "song-1");

    let stale = player.position_epoch.wrapping_add(1);
    assert_message_schedules_no_work(
        &mut player,
        Message::PlaybackFinished {
            epoch: stale,
            finished: true,
        },
    );

    let epoch = player.position_epoch;
    player.pending_position_transitions = 1;
    assert_message_schedules_no_work(
        &mut player,
        Message::PlaybackFinished {
            epoch,
            finished: true,
        },
    );

    player.pending_position_transitions = 0;
    assert_message_schedules_no_work(
        &mut player,
        Message::PlaybackFinished {
            epoch,
            finished: false,
        },
    );
}

// The successor the next advance would pick gets its preview preloaded the
// moment a play commits, so the advance appends an already-decoded preview
// instead of stalling on a download: from song-1 the pick is song-2, so the
// recording backend must see song-2's URL asked for.
#[test]
fn a_committed_play_preloads_the_successors_preview_url() {
    let (recording, mut player, state) = player_with_recording();
    player.songs.items = stepping_songs();
    player.songs.items[0].preview_url = Some("https://example.test/one.m4a".to_string());
    player.songs.items[1].preview_url = Some("https://example.test/two.m4a".to_string());

    record_a_play(&mut player, &state, "song-1");

    assert_eq!(
        recording.calls(),
        vec![AudioCall::Preload(
            "https://example.test/two.m4a".to_string()
        )]
    );
}

// A backend that cannot accept the advisory preload fails the request the UI
// logs, but the committed play stands: the current track and transport flag are
// exactly what the play set, so a closed backend never undoes a play that
// already sounded.
#[test]
fn a_refused_preload_leaves_the_committed_play_untouched() {
    let (audio, mut player, state) = player_with_failing_audio(FailingAudio::failing_preload());
    player.songs.items = stepping_songs();
    player.songs.items[0].preview_url = Some("https://example.test/one.m4a".to_string());
    player.songs.items[1].preview_url = Some("https://example.test/two.m4a".to_string());

    record_a_play(&mut player, &state, "song-1");

    assert_eq!(audio.attempts(FailingCommand::Preload), 1);
    let state = state.blocking_lock();
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing);
}

// The report a refused preload logs names the URL the UI asked the backend to
// hold and the backend's cause, and echoes the URL with `Debug` so a value
// carrying control characters reads as escaped text rather than splitting the
// stderr line.
#[test]
fn the_preload_failure_report_names_the_url_and_the_cause() {
    assert_eq!(
        crate::ui::handlers::playback::preload_failure_report(
            "https://example.test/preview.m4a",
            &"the audio device is gone"
        ),
        "preview preload of \"https://example.test/preview.m4a\" failed: the audio device is gone"
    );
    assert_eq!(
        crate::ui::handlers::playback::preload_failure_report(
            "https://example.test/a\nb.m4a",
            &"the audio device is gone"
        ),
        "preview preload of \"https://example.test/a\\nb.m4a\" failed: the audio device is gone"
    );
}

// A failed play committed nothing, so there is no current track whose
// successor the next advance would play and the preload must not fire.
#[test]
fn a_failed_play_preloads_nothing() {
    let (recording, mut player, state) = player_with_recording();
    player.songs.items = stepping_songs();
    player.songs.items[0].preview_url = Some("https://example.test/one.m4a".to_string());
    player.songs.items[1].preview_url = Some("https://example.test/two.m4a".to_string());
    {
        let mut state = state.blocking_lock();
        state.current_track = Some("song-1".to_string());
        state.is_playing = true;
    }
    let generation = player
        .plays_generation
        .load(std::sync::atomic::Ordering::SeqCst);

    let _ = update(
        &mut player,
        Message::TrackPlayed {
            generation,
            committed: false,
        },
    );

    assert!(
        recording.calls().is_empty(),
        "a failed play must not preload"
    );
}

// A play a newer selection superseded committed nothing either: its stale
// generation is skipped exactly like the play history's recording is.
#[test]
fn a_superseded_play_preloads_nothing() {
    let (recording, mut player, state) = player_with_recording();
    player.songs.items = stepping_songs();
    player.songs.items[0].preview_url = Some("https://example.test/one.m4a".to_string());
    player.songs.items[1].preview_url = Some("https://example.test/two.m4a".to_string());
    {
        let mut state = state.blocking_lock();
        state.current_track = Some("song-1".to_string());
        state.is_playing = true;
    }
    let stale = player
        .plays_generation
        .load(std::sync::atomic::Ordering::SeqCst);
    RequestGeneration::issue(&player.plays_generation);

    let _ = update(
        &mut player,
        Message::TrackPlayed {
            generation: stale,
            committed: true,
        },
    );

    assert!(
        recording.calls().is_empty(),
        "a superseded play must not preload"
    );
}

// With Repeat off, the last song's forward pick re-lands on the current song
// (a preview end there stops, but Next replays it), so the preload holds the
// current song's own URL — the replay then starts without a download.
#[test]
fn the_last_song_preloads_its_own_url_because_next_replays_it() {
    let (recording, mut player, state) = player_with_recording();
    player.songs.items = stepping_songs();
    for song in &mut player.songs.items {
        song.preview_url = Some("https://example.test/preview.m4a".to_string());
    }

    record_a_play(&mut player, &state, "song-3");

    assert_eq!(
        recording.calls(),
        vec![AudioCall::Preload(
            "https://example.test/preview.m4a".to_string()
        )]
    );
}

// A successor without a preview asset cannot be preloaded: the URL the
// backend would fetch does not exist, and a play of that song stops the
// transport instead of starting audio.
#[test]
fn a_successor_without_a_preview_url_preloads_nothing() {
    let (recording, mut player, state) = player_with_recording();
    player.songs.items = stepping_songs();
    player.songs.items[0].preview_url = Some("https://example.test/one.m4a".to_string());

    record_a_play(&mut player, &state, "song-1");

    assert!(
        recording.calls().is_empty(),
        "no successor URL means no preload"
    );
}
