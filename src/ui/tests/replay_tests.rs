//! Replaying a track the transport has no loaded preview for: the URL
//! remembered after Stop, the id restored at boot, and the superseded,
//! stale, and failed replay replies.

use super::*;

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

// Play after Stop replays the same in-session track, not a row press: the
// sample song supplies no preview URL, so the replay takes the resolve path
// (`replay_resolved` -> `begin_play` with no row) rather than the
// remembered-preview resume. It must keep the playlist number the row press
// recorded; only a launch-restored id with no row has a blank number.
#[tokio::test]
async fn a_replay_after_stop_keeps_the_rows_playlist_number() {
    let (_, mut player, _) = player_with_recording();
    // `song-4`'s genre matches no AUTO preset, so the replay's `begin_play`
    // does not take the equalizer's blocking path inside this async test.
    let row_song = Song {
        id: "song-4".to_string(),
        ..sample_song()
    };
    player.songs.items = vec![row_song];

    let task = update(&mut player, Message::TrackSelected { epoch: 0, index: 0 });
    drive_task(task, "row play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected row play output: {other:?}"),
    })
    .await;
    assert_eq!(
        player
            .known_tracks
            .get("song-4")
            .map(|known| known.number.as_str()),
        Some("1. "),
        "the row press must record its playlist number"
    );

    let task = update(&mut player, Message::Stop);
    assert_transport_settled(task, "stop after the row play").await;

    // No preview URL was remembered, so Play resolves the current id through
    // the library seam and replays it through `begin_play` with no row.
    let resolve_task = update(&mut player, Message::Play);
    let mut resolved = None;
    drive_task(resolve_task, "stop replay resolve", |message| {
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
    drive_task(task, "stop replay play", |message| match message {
        Message::TrackPlayed { committed, .. } => assert!(committed),
        other => panic!("unexpected replay play output: {other:?}"),
    })
    .await;

    assert_eq!(
        player
            .known_tracks
            .get("song-4")
            .map(|known| known.number.as_str()),
        Some("1. "),
        "a replay of the same row must keep its playlist number"
    );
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
