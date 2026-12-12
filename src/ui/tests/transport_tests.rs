use super::*;

// The repeat, shuffle, and equalizer toggle arms share one shape: read the
// flag, update, read it again. `assert_toggles_shared_state` owns that shape,
// so each test only names its message and the flag it flips. All three use
// `blocking_lock`, which panics inside an async runtime, so they stay plain
// tests (no `#[tokio::test]`). The Play/Pause arm is asynchronous now (it
// drives the audio backend), so it has its own `#[tokio::test]` below.
#[tokio::test]
async fn play_pause_toggles_is_playing() {
    // Load a preview so the toggle has audio to pause and resume.
    let (mut player, state) = player_playing_unrecorded_preview().await;
    assert!(state.lock().await.is_playing);

    let task = update(&mut player, Message::PlayPause);
    assert_transport_settled(task, "pause toggle").await;
    assert!(!state.lock().await.is_playing);

    let task = update(&mut player, Message::PlayPause);
    assert_transport_settled(task, "resume toggle").await;
    assert!(state.lock().await.is_playing);
}

#[test]
fn toggle_repeat_flips_shared_state() {
    assert_toggles_shared_state(Message::ToggleRepeat, |state| state.repeat);
}

#[test]
fn shuffle_toggle_flips_the_shuffle_flag() {
    assert_toggles_shared_state(Message::ToggleShuffle, |state| state.shuffle);
}

// The remote repeat and shuffle commands deliver the same toggle messages the
// transport buttons do, so a second invocation flips the same shared flags.
#[test]
fn remote_repeat_command_flips_the_repeat_flag() {
    assert_toggles_shared_state(crate::ipc::Command::Repeat.message(), |state| state.repeat);
}

#[test]
fn remote_shuffle_command_flips_the_shuffle_flag() {
    assert_toggles_shared_state(crate::ipc::Command::Shuffle.message(), |state| {
        state.shuffle
    });
}

// Stop after current is a one-shot on the player, not shared state, so this
// checks the field directly: the command flips it on then off, schedules no
// work, and leaves playback alone.
#[test]
fn remote_stop_after_current_command_flips_the_flag() {
    let (mut player, state) = test_player();
    assert!(!player.stop_after_current);

    let task = update(&mut player, crate::ipc::Command::StopAfterCurrent.message());
    assert!(player.stop_after_current);
    assert!(iced_runtime::task::into_stream(task).is_none());

    let _ = update(&mut player, crate::ipc::Command::StopAfterCurrent.message());
    assert!(!player.stop_after_current);
    assert!(!state.blocking_lock().is_playing);
}

#[test]
fn remote_manual_advance_command_flips_the_shared_flag() {
    assert_toggles_shared_state(crate::ipc::Command::ManualAdvance.message(), |state| {
        state.manual_advance
    });
}

// `Message::Stop` drives the audio backend through a `Task`, so it needs the
// async runtime and `drive_task`.
#[tokio::test]
async fn stop_clears_is_playing() {
    let (mut player, state) = player_playing_unrecorded_preview().await;
    assert!(state.lock().await.is_playing);

    let task = update(&mut player, Message::Stop);
    assert_transport_settled(task, "stop").await;
    assert!(!state.lock().await.is_playing);
}

#[tokio::test]
async fn play_and_pause_set_the_playback_flag_explicitly() {
    let (mut player, state) = player_playing_unrecorded_preview().await;

    // X restarts a song that is already playing, unlike the Play/Pause toggle.
    let task = update(&mut player, Message::Play);
    assert_transport_settled(task, "play").await;
    assert!(state.lock().await.is_playing);
    let task = update(&mut player, Message::Play);
    assert_transport_settled(task, "play again").await;
    assert!(state.lock().await.is_playing);

    // C pauses, unpauses a paused song, and pauses again.
    let task = update(&mut player, Message::Pause);
    assert_transport_settled(task, "pause").await;
    assert!(!state.lock().await.is_playing);
    let task = update(&mut player, Message::Pause);
    assert_transport_settled(task, "pause again").await;
    assert!(state.lock().await.is_playing);
    let task = update(&mut player, Message::Pause);
    assert_transport_settled(task, "pause a third time").await;
    assert!(!state.lock().await.is_playing);
}

// The four transport arms must reach the injected backend, not just flip the
// shared flag. Each message is driven over its own recording backend and the
// call it records is pinned: Play resumes a paused preview, Pause pauses, Stop
// stops, and PlayPause pauses while playing. A regression that left an arm on
// the synchronous `AppState` mutator would flip the flag but record no call.
#[tokio::test]
async fn transport_messages_drive_the_audio_backend() {
    // Play (the X key): resume a paused preview.
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_preview(Arc::clone(&recording)).await;
    player.apple_music_service.pause().await.unwrap();
    assert_transport_settled(update(&mut player, Message::Play), "play").await;
    assert_preview_calls(&recording.calls(), &[AudioCall::Pause, AudioCall::Resume]);
    assert!(state.lock().await.is_playing);

    // Play while playing: restarts the preview from zero.
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_preview(Arc::clone(&recording)).await;
    assert_transport_settled(update(&mut player, Message::Play), "restart").await;
    assert_preview_calls(&recording.calls(), &[AudioCall::SeekTo(Duration::ZERO)]);
    assert!(state.lock().await.is_playing);

    // Pause (the C key).
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_preview(Arc::clone(&recording)).await;
    assert_transport_settled(update(&mut player, Message::Pause), "pause").await;
    assert_preview_calls(&recording.calls(), &[AudioCall::Pause]);
    assert!(!state.lock().await.is_playing);

    // Stop.
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_preview(Arc::clone(&recording)).await;
    assert_transport_settled(update(&mut player, Message::Stop), "stop").await;
    assert_preview_calls(&recording.calls(), &[AudioCall::Stop]);
    assert!(!state.lock().await.is_playing);

    // PlayPause while playing: pauses.
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_preview(Arc::clone(&recording)).await;
    assert_transport_settled(update(&mut player, Message::PlayPause), "toggle").await;
    assert_preview_calls(&recording.calls(), &[AudioCall::Pause]);
    assert!(!state.lock().await.is_playing);
}

// Every transport arm shares `transport_into`, whose error branch logs the
// backend's rejection and then still emits `TransportSettled` so the view
// re-renders. No other UI test reaches that branch: the recording fake
// succeeds at every command. The service calls the backend before it writes
// shared state, so a rejected command must also leave the playing flag alone.
// `attempts` proves each arm reached a failing backend rather than skipping
// it, which a settled-and-unchanged assertion alone could not tell apart.
#[tokio::test]
async fn rejected_transport_commands_still_settle_and_keep_playing_state() {
    let (audio, mut player, state) =
        player_with_failing_audio(FailingAudio::failing_transport_and_seek());
    player
        .apple_music_service
        .play_track("song-1", Some(PREVIEW_URL), || true)
        .await
        .unwrap();
    assert!(state.lock().await.is_playing);

    for (message, what) in [
        (Message::Pause, "rejected pause"),
        (Message::Stop, "rejected stop"),
        (Message::Play, "rejected play restart"),
        (Message::PlayPause, "rejected toggle"),
    ] {
        assert_transport_settled(update(&mut player, message), what).await;
        assert!(
            state.lock().await.is_playing,
            "{what} must leave the playing flag set"
        );
    }

    // Play on a playing preview restarts it with a seek, not a transport
    // command, so it refuses through the seek counter and the other three
    // through the transport one.
    assert_eq!(audio.attempts(FailingCommand::Transport), 3);
    assert_eq!(audio.attempts(FailingCommand::Seek), 1);
}

// The UI must hand the selected song's preview URL to the service, so the
// audio backend plays the right asset. This drives `TrackSelected` through
// `update` and the returned play task to completion, then asserts the
// recording backend saw exactly that URL — the end-to-end wiring the one-line
// `preview_url.as_deref()` handoff exists for.
#[tokio::test]
async fn track_selected_plays_the_songs_preview_url() {
    let (recording, mut player, _state) = player_with_recording();

    player.songs.items = vec![Song {
        id: "song-1".to_string(),
        title: "One".to_string(),
        album: String::new(),
        preview_url: Some(PREVIEW_URL.to_string()),
        ..sample_song()
    }];

    let task = update(&mut player, Message::TrackSelected { epoch: 0, index: 0 });
    drive_task(task, "play", |_| {}).await;

    assert_preview_calls(&recording.calls(), &[]);
}

// The left and right arrow arms must reach the injected backend: a seek that
// only changed UI state would leave the playing preview at its old position.
// This drives both arms through `update` over a recording backend and pins
// the signed five-second offsets they forwarded. The expected offsets are
// literals rather than `views::SEEK_STEP_SECS`: docs/usage.md promises the
// arrows seek five seconds, and an assertion written in terms of the same
// constant the arms read would still pass if that documented step changed.
#[test]
fn seek_messages_drive_the_audio_backend() {
    let (recording, mut player, state) = player_with_recording();

    assert_message_schedules_no_work(&mut player, Message::SeekBackward);
    assert_message_schedules_no_work(&mut player, Message::SeekForward);

    assert_eq!(
        recording.calls(),
        vec![AudioCall::SeekBy(-5), AudioCall::SeekBy(5)]
    );
    assert_eq!(*state.blocking_lock(), AppState::default());
}

// The remote seek-back and seek-forward commands must take the arrows' path,
// not a second seek implementation: dispatching their messages forwards the
// same signed five-second offsets the arrows do, schedules no work, and leaves
// shared state alone. Like `seek_messages_drive_the_audio_backend` above, the
// expected offsets are literals because docs/usage.md promises five seconds.
#[test]
fn remote_seek_steps_seek_like_the_arrows() {
    use crate::ipc::Command;

    let (recording, mut player, state) = player_with_recording();

    assert_message_schedules_no_work(&mut player, Command::SeekBack.message());
    assert_message_schedules_no_work(&mut player, Command::SeekForward.message());

    assert_eq!(
        recording.calls(),
        vec![AudioCall::SeekBy(-5), AudioCall::SeekBy(5)]
    );
    assert_eq!(*state.blocking_lock(), AppState::default());
}

// The options menu's Back 5 seconds and Fwd 5 seconds rows must reuse the
// arrow arms exactly: choosing either by mouse or by Enter closes the menu,
// schedules no work, and forwards the same signed five-second offset to the
// backend, pinned as a literal like `seek_messages_drive_the_audio_backend`
// above. Keyboard activation reaches the choice through the row's position
// in `OptionsRow::ALL` (`OptionsRow` has no `PartialEq`), so both routes are
// driven.
#[test]
fn options_back_and_fwd_seconds_rows_seek_like_the_arrows() {
    for (choice, expected) in [
        (OptionsChoice::SeekBackward, -5),
        (OptionsChoice::SeekForward, 5),
    ] {
        let (recording, mut player, state) = player_with_recording();

        // Mouse: the row's own message.
        player.options_visible = true;
        assert_message_schedules_no_work(&mut player, Message::OptionsChoice(choice));
        assert!(!player.options_visible, "{choice:?} must close the menu");

        // Keyboard: the highlighted row activated with Enter.
        player.options_visible = true;
        player.options_selected = OptionsRow::ALL
            .iter()
            .position(|row| {
                matches!(
                    (row, choice),
                    (OptionsRow::SeekBackward, OptionsChoice::SeekBackward)
                        | (OptionsRow::SeekForward, OptionsChoice::SeekForward)
                )
            })
            .unwrap();
        assert_message_schedules_no_work(&mut player, Message::OptionsActivate);
        assert!(!player.options_visible, "{choice:?} must close the menu");

        assert_eq!(
            recording.calls(),
            vec![AudioCall::SeekBy(expected), AudioCall::SeekBy(expected)]
        );
        assert_eq!(*state.blocking_lock(), AppState::default());
    }
}

// A rejection from the seek backend must only be logged: the seek arm still
// schedules no work and leaves shared state alone. The fake counts its
// rejected calls, proving the message reached the failing backend instead of
// skipping the forward.
#[test]
fn a_seek_backend_failure_still_schedules_no_work() {
    let (audio, mut player, state) = player_with_failing_audio(FailingAudio::failing_seek());

    assert_message_schedules_no_work(&mut player, Message::SeekForward);

    assert_eq!(audio.attempts(FailingCommand::Seek), 1);
    assert_eq!(*state.blocking_lock(), AppState::default());
}

// `Message::TrackSelected` wraps playback in a `Task`; the arm itself only
// schedules it, so the real behavior lives in the returned task. Drive that
// task to completion (as the iced runtime would) and assert the shared
// state it mutates through the service.
#[tokio::test]
async fn track_selected_starts_playback_of_the_selected_track() {
    let (mut player, state) = test_player();
    player.songs.items = vec![sample_song()];

    let task = update(&mut player, Message::TrackSelected { epoch: 0, index: 0 });
    drive_task(task, "playback", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected playback task output: {other:?}"),
    })
    .await;

    let state = state.lock().await;
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing);
}

// With nothing current, Play starts the showing song list's selected row
// through the same `TrackSelected` message a press sends, so the row's play,
// the Now Playing bar's record, and the browse reveal all follow the press
// path. The second row is deliberately not the first: an index-0 fallback
// would pass a first-row test by accident.
#[tokio::test]
async fn play_starts_the_selected_song_with_nothing_current() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Songs;
    player.songs.items = stepping_songs();
    assert!(player.songs.select_row(0, 1).is_some());
    assert!(state.lock().await.current_track.is_none());

    let task = update(&mut player, Message::Play);
    let output = task_output(task, "idle play").await;
    let Message::TrackSelected { epoch, index } = output else {
        panic!("Play with nothing current must start the selected row, got {output:?}");
    };
    assert_eq!(epoch, player.songs.epoch);
    assert_eq!(index, 1);

    let task = update(&mut player, Message::TrackSelected { epoch, index });
    drive_task(task, "idle row play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected idle row play task output: {other:?}"),
    })
    .await;

    let state = state.lock().await;
    assert_eq!(state.current_track.as_deref(), Some("song-2"));
    assert!(state.is_playing);
}

// With no row selected, each of the three song lists starts its own first
// row; a view that fell through to the shared `songs` buffer would play the
// wrong list's song when a different list is showing.
#[tokio::test]
async fn play_starts_the_first_song_when_no_row_is_selected() {
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let (mut player, state) = test_player();
        player.current_view = view;
        let expected_epoch = match view {
            CurrentView::AllSongs => {
                player.all_songs.items = stepping_songs();
                player.all_songs.epoch
            }
            CurrentView::RecentlyPlayed => {
                player.recently_played.items = stepping_songs();
                player.recently_played.epoch
            }
            _ => {
                player.songs.items = stepping_songs();
                player.songs.epoch
            }
        };
        assert!(state.lock().await.current_track.is_none());

        let task = update(&mut player, Message::Play);
        let output = task_output(task, "idle play").await;
        let Message::TrackSelected { epoch, index } = output else {
            panic!("Play on a {view:?} list must start its first row, got {output:?}");
        };
        assert_eq!(epoch, expected_epoch);
        assert_eq!(index, 0, "{view:?} must start its first row");

        let task = update(&mut player, Message::TrackSelected { epoch, index });
        drive_task(task, "idle first-row play", |message| match message {
            Message::TrackPlayed { committed, .. } => assert!(committed),
            other => panic!("unexpected idle first-row play task output: {other:?}"),
        })
        .await;

        let state = state.lock().await;
        assert_eq!(
            state.current_track.as_deref(),
            Some("song-1"),
            "{view:?} must start its own first song"
        );
        assert!(state.is_playing);
    }
}

// The media Play/Pause key shares the stopped path, so from a stopped idle
// player it also starts the showing song list's first row.
#[tokio::test]
async fn play_pause_from_stopped_starts_the_first_song() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Songs;
    player.songs.items = stepping_songs();
    assert!(!state.lock().await.is_playing);

    let task = update(&mut player, Message::PlayPause);
    let output = task_output(task, "idle play/pause").await;
    let Message::TrackSelected { epoch, index } = output else {
        panic!("Play/Pause from stopped must start the first row, got {output:?}");
    };
    assert_eq!(epoch, player.songs.epoch);
    assert_eq!(index, 0);

    let task = update(&mut player, Message::TrackSelected { epoch, index });
    drive_task(task, "idle play/pause row play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected idle play/pause task output: {other:?}"),
    })
    .await;

    let state = state.lock().await;
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing);
}

// A stale non-empty `songs` buffer must not start a row from a non-song view:
// only Songs, All Songs, and Recently Played own the rows Play may start.
#[tokio::test]
async fn play_in_a_nonsong_view_keeps_the_transport_path() {
    let (mut player, state) = test_player();
    player.current_view = CurrentView::Artists;
    player.songs.items = stepping_songs();

    assert_transport_settled(update(&mut player, Message::Play), "play from Artists").await;

    let state = state.lock().await;
    assert!(state.current_track.is_none());
    assert!(!state.is_playing);
}

// An empty song list is also what a loading or failed fetch leaves behind, so
// all three keep the plain transport path and start no row.
#[tokio::test]
async fn play_with_an_empty_loading_or_failed_song_list_starts_nothing() {
    for state in ["empty", "loading", "failed"] {
        let (mut player, shared) = test_player();
        player.current_view = CurrentView::Songs;
        match state {
            "loading" => player.songs.clear(),
            "failed" => player.songs.fail("library unavailable".to_string()),
            _ => {}
        }

        assert_transport_settled(update(&mut player, Message::Play), state).await;

        let shared = shared.lock().await;
        assert!(
            shared.current_track.is_none(),
            "{state} list started a track"
        );
        assert!(!shared.is_playing, "{state} list started playback");
    }
}

// Play after Stop still restarts the URL `stop` remembered: the new replay
// decision must keep this on the service's resume path rather than resolving
// the current id through the library seam (which would replay the sample
// song's missing preview and stop the transport instead of sounding the URL).
#[tokio::test]
async fn play_after_stop_restarts_the_remembered_preview() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_preview(Arc::clone(&recording)).await;

    assert_transport_settled(update(&mut player, Message::Stop), "stop").await;
    assert_transport_settled(update(&mut player, Message::Play), "play after stop").await;

    assert_preview_calls(
        &recording.calls(),
        &[
            AudioCall::Stop,
            AudioCall::SetEqualizer(crate::audio::EqSnapshot::default()),
            AudioCall::Play(PREVIEW_URL.to_string()),
        ],
    );
    assert!(state.lock().await.is_playing);
}

// At launch with a restored last-played track — the state carries its id but
// the service has neither a loaded preview nor a remembered URL — Play
// resolves the saved id through the service seam and replays it through the
// row-press machinery, exactly as a press on its row would: the state marks
// it playing and the Now Playing index learns its title. A relaunch where
// Play silently did nothing left the promise in docs/usage.md false.
// The replayed song's genre matches no AUTO preset, so the row-press body
// the reply drives stays lock-free enough for the async runtime — `song-1`'s
// Rock would take `apply_auto_preset`'s shared-state read, and identical
// behavior is already covered by the plain threading tests above.
#[tokio::test]
async fn play_replays_the_track_restored_at_boot() {
    let (recording, mut player, state) = player_with_recording();
    // The boot path restored this id; nothing has played since.
    state.lock().await.current_track = Some("song-4".to_string());
    assert!(!state.lock().await.is_playing);

    let resolve_task = update(&mut player, Message::Play);
    assert!(
        !state.lock().await.is_playing,
        "the resolve alone must not start playback"
    );

    // The resolve replies with the saved id's library song; feed the reply
    // through update the way the runtime would.
    let mut resolved = None;
    drive_task(resolve_task, "boot replay resolve", |message| {
        resolved = Some(message)
    })
    .await;
    let Some(Message::ReplayResolved {
        track_id,
        generation,
        lookup,
    }) = resolved
    else {
        panic!("the replay resolve did not reply with ReplayResolved");
    };
    assert_eq!(track_id, "song-4");
    assert!(
        matches!(lookup, ReplayLookup::Song(_)),
        "the sample library must know the saved id"
    );

    let task = update(
        &mut player,
        Message::ReplayResolved {
            track_id,
            generation,
            lookup,
        },
    );
    drive_task(task, "boot replay play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected replay task output: {other:?}"),
    })
    .await;

    let state = state.lock().await;
    assert_eq!(state.current_track.as_deref(), Some("song-4"));
    assert!(state.is_playing, "the restored track must be playing");
    assert_eq!(
        player
            .known_tracks
            .get("song-4")
            .map(|known| known.title.as_str()),
        Some("B-side"),
        "the replay must record the title the row press would have"
    );
    // The asset-less sample song commits without a preview, exactly as a
    // press on its row does: the service stops the (empty) previous player
    // and starts nothing.
    assert_eq!(recording.calls(), &[AudioCall::Stop]);
}

// The media-key Play/Pause reaches the same replay from its stopped branch,
// so the keyboard alone starts a relaunched session's restored track.
#[tokio::test]
async fn play_pause_toggles_start_of_a_replay_from_stopped() {
    let (recording, mut player, state) = player_with_recording();
    // `song-5`'s genre matches no AUTO preset, like the test above.
    state.lock().await.current_track = Some("song-5".to_string());

    let resolve_task = update(&mut player, Message::PlayPause);
    let mut resolved = None;
    drive_task(resolve_task, "boot replay resolve", |message| {
        resolved = Some(message)
    })
    .await;
    let Some(Message::ReplayResolved {
        track_id,
        generation,
        lookup,
    }) = resolved
    else {
        panic!("the replay resolve did not reply with ReplayResolved");
    };
    assert_eq!(track_id, "song-5");

    let task = update(
        &mut player,
        Message::ReplayResolved {
            track_id,
            generation,
            lookup,
        },
    );
    drive_task(task, "boot replay play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected replay task output: {other:?}"),
    })
    .await;

    let state = state.lock().await;
    assert_eq!(state.current_track.as_deref(), Some("song-5"));
    assert!(state.is_playing);
    assert_eq!(recording.calls(), &[AudioCall::Stop]);
}

// A resolve reply the boot path no longer owns is dropped: the restored id
// must still be the shared state's current track, and nothing may be playing
// or loaded when it lands, so a track the user picked while the resolve was
// in flight cannot be knocked out by the replay. A reply naming a different id
// is the stale case; the harder case is a selection issued after Play but
// before the resolve replies, whose own play has not committed yet, so
// `current_track` still names the restored track.
#[tokio::test]
async fn a_replay_reply_a_newer_selection_superseded_is_dropped() {
    let (_, mut player, state) = player_with_recording();
    state.lock().await.current_track = Some("song-1".to_string());

    // A reply naming another track is not the boot restore's reply.
    let task = update(
        &mut player,
        Message::ReplayResolved {
            track_id: "song-2".to_string(),
            generation: 0,
            lookup: ReplayLookup::Song(Box::new(sample_song())),
        },
    );
    assert_no_task(task);
    assert!(!state.lock().await.is_playing);

    // Now the real supersession: Play issues the boot resolve for song-4, the
    // user picks song-1 before the reply lands, and the selection's play is
    // still pending (so `current_track` is unchanged when the reply arrives).
    // The play generation has moved on, so the reply must not issue a newer
    // play over the user's selection.
    state.lock().await.current_track = Some("song-4".to_string());
    player.songs.items = vec![sample_song()];

    let resolve_task = update(&mut player, Message::Play);
    let selection_task = update(&mut player, Message::TrackSelected { epoch: 0, index: 0 });

    let mut resolved = None;
    drive_task(resolve_task, "superseded replay resolve", |message| {
        resolved = Some(message)
    })
    .await;
    let Some(Message::ReplayResolved {
        track_id,
        generation,
        lookup,
    }) = resolved
    else {
        panic!("the replay resolve did not reply with ReplayResolved");
    };
    assert_eq!(track_id, "song-4");

    let task = update(
        &mut player,
        Message::ReplayResolved {
            track_id,
            generation,
            lookup,
        },
    );
    assert_no_task(task);

    // The user's selection still wins.
    drive_task(selection_task, "selected play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected selection task output: {other:?}"),
    })
    .await;
    let state = state.lock().await;
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(state.is_playing);
}

// A restored id that names no song in the library (a stale id from a
// deleted track) leaves the transport stopped: the reply carries no song and
// no remembered URL covers it, so there is nothing to replay.
#[tokio::test]
async fn a_replay_of_a_stale_unresolvable_id_leaves_the_transport_stopped() {
    let (_, mut player, state) = player_with_recording();
    state.lock().await.current_track = Some("gone-track".to_string());

    let resolve_task = update(&mut player, Message::Play);
    let mut resolved = None;
    drive_task(resolve_task, "stale replay resolve", |message| {
        resolved = Some(message)
    })
    .await;
    let Some(Message::ReplayResolved {
        track_id,
        generation,
        lookup,
    }) = resolved
    else {
        panic!("the replay resolve did not reply with ReplayResolved");
    };
    assert_eq!(track_id, "gone-track");
    assert!(
        matches!(lookup, ReplayLookup::Missing),
        "a stale id must resolve as missing, not failed"
    );

    let task = update(
        &mut player,
        Message::ReplayResolved {
            track_id,
            generation,
            lookup,
        },
    );
    assert_no_task(task);

    let state = state.lock().await;
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("gone-track"));
}

/// A player over a signed-in service whose every REST request fails, with a
/// [`RecordingAudio`] the caller keeps. Signed in is the case that matters:
/// a session makes the replay lookup go to the REST library, so a failed
/// request reaches the resolve handler's error arm instead of the sample
/// library's "no such id" answer.
fn signed_in_failing_player() -> (
    Arc<RecordingAudio>,
    StubTransport,
    WinampPlayer,
    Arc<Mutex<AppState>>,
) {
    let recording = Arc::new(RecordingAudio::default());
    let stub = StubTransport::failing("library lookup down");
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::with_audio(
        state.clone(),
        Box::new(stub.clone()),
        recording.clone() as Arc<dyn crate::audio::AudioOutput>,
    );
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (
        recording,
        stub,
        WinampPlayer::new(state.clone(), service),
        state,
    )
}

// The resolve handler's error arm: when the signed-in library lookup itself
// fails, the failure must fold to no song rather than ending the boot replay
// with an error, so the reply ships the same stopped transport the sample
// library's "no such id" answer does. The stub call pins that the error came
// from the REST lookup (a sessionless service would have answered `Ok(None)`
// from the sample library), and the recorded audio pins that a folded failure
// never starts playback.
#[tokio::test]
async fn a_failed_signed_in_replay_lookup_leaves_the_transport_stopped() {
    let (recording, stub, mut player, state) = signed_in_failing_player();
    state.lock().await.current_track = Some("gone-track".to_string());

    let resolve_task = update(&mut player, Message::Play);
    let mut resolved = None;
    drive_task(resolve_task, "failed replay resolve", |message| {
        resolved = Some(message)
    })
    .await;
    let Some(Message::ReplayResolved {
        track_id,
        generation,
        lookup,
    }) = resolved
    else {
        panic!("the replay resolve did not reply with ReplayResolved");
    };
    assert_eq!(track_id, "gone-track");
    assert!(
        matches!(lookup, ReplayLookup::Failed),
        "a failed lookup must be distinct from a missing library row"
    );

    let urls: Vec<String> = stub
        .calls()
        .into_iter()
        .map(|(url, _session)| url)
        .collect();
    assert_eq!(
        urls.as_slice(),
        ["https://api.music.apple.com/v1/me/library/songs/gone-track".to_string()],
        "the failure must come from the id-scoped library lookup"
    );

    let task = update(
        &mut player,
        Message::ReplayResolved {
            track_id,
            generation,
            lookup,
        },
    );
    assert_no_task(task);

    let state = state.lock().await;
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some("gone-track"));
    assert!(
        recording.calls().is_empty(),
        "a folded lookup failure must not start playback"
    );
}

// The transport row draws both Play and Pause in every playback state, so
// the row is playback-independent. Lay out the whole root `view` while
// stopped and while playing and assert the Play and Pause glyphs keep the
// same bounds, alongside the Previous/Next markers that bracket the row.
#[test]
fn transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states() {
    use iced::Rectangle;

    let (player, state) = test_player();
    let row_glyphs = |capture: &layout_capture::TextCapture| {
        let previous = capture.find("◀◀");
        let next = capture.find("▶▶");
        capture
            .fragments()
            .iter()
            .filter(|(text, bounds)| {
                bounds.y == previous.y
                    && bounds.x >= previous.x
                    && bounds.x <= next.x + next.width
                    && ["◀◀", "▶", "II", "■", "▶▶"].contains(&text.as_str())
            })
            .map(|(text, bounds)| (text.clone(), *bounds))
            .collect::<Vec<(String, Rectangle)>>()
    };

    state.blocking_lock().is_playing = false;
    let stopped = captured_root_view_text_bounds(&player);
    let stopped_glyphs = row_glyphs(&stopped);

    state.blocking_lock().is_playing = true;
    let playing = captured_root_view_text_bounds(&player);
    let playing_glyphs = row_glyphs(&playing);

    assert!(
        stopped_glyphs.iter().any(|(text, _)| text == "▶")
            && stopped_glyphs.iter().any(|(text, _)| text == "II"),
        "the transport row must draw both Play and Pause: {:?}",
        stopped.fragments()
    );
    assert_eq!(
        stopped_glyphs,
        playing_glyphs,
        "the transport row must not move or change when playback starts: {:?}",
        playing.fragments()
    );
}

// The main transport row is built in `src/ui/views/transport.rs`, but only the
// root `view` shows whether it reaches the window. Lay out the whole root and
// find the Previous and Next glyphs: they must share one row with Previous
// left of Next, matching the mockup's compact button order.
#[test]
fn root_view_draws_the_transport_glyph_row() {
    let (player, _state) = test_player();
    let capture = captured_root_view_text_bounds(&player);
    let previous = capture.find("◀◀");
    let next = capture.find("▶▶");

    assert_eq!(
        previous.y,
        next.y,
        "Previous and Next must share the transport row: {:?}",
        capture.fragments()
    );
    assert!(
        next.x >= previous.x + previous.width,
        "Next must render to the right of Previous: {:?}",
        capture.fragments()
    );
}

// The root `view` resolves the LCD's transport mode from the shared state, so
// the glyph the user sees follows Play, Pause, and Stop. The unit tests in
// `src/ui/views/tests/` pass a mode straight to the row and cannot catch the
// root handing it a stale or hard-coded mode. Lay out the whole root `view`
// after each state change and read the glyphs it would draw.
#[test]
fn root_view_draws_the_glyph_for_the_shared_transport_mode() {
    let (player, state) = test_player();
    // The LCD's glyph is drawn before the transport row's, so the first
    // fragment carrying one of these three glyphs is the LCD's.
    let shown_glyphs = |player: &WinampPlayer| {
        let capture = captured_root_view_text_bounds(player);
        capture
            .fragments()
            .iter()
            .find(|(text, _)| ["▶", "II", "■"].contains(&text.as_str()))
            .map(|(text, _)| vec![text.clone()])
            .unwrap_or_default()
    };

    state.blocking_lock().stop();
    assert_eq!(
        shown_glyphs(&player),
        vec!["■"],
        "a stopped transport must draw the stopped glyph"
    );

    state.blocking_lock().play();
    assert_eq!(
        shown_glyphs(&player),
        vec!["▶"],
        "a playing transport must draw the playing glyph"
    );

    state.blocking_lock().pause();
    assert_eq!(
        shown_glyphs(&player),
        vec!["II"],
        "a paused transport must draw the paused glyph"
    );

    state.blocking_lock().stop();
    assert_eq!(
        shown_glyphs(&player),
        vec!["■"],
        "Stop after Pause must draw the stopped glyph again"
    );
}
