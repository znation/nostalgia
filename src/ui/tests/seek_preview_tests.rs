use super::*;

// Dragging the seek bar stores the thumb value in seconds and sends nothing
// to the backend: only a release seeks.
#[test]
fn seek_preview_changed_tracks_the_drag_without_touching_the_backend() {
    let (recording, mut player, _state) = player_with_recording();

    assert_no_task(update(&mut player, Message::SeekPreviewChanged(12.5)));

    assert_eq!(player.seek_preview, Some(Duration::from_millis(12_500)));
    assert_eq!(recording.calls(), vec![]);
}

// Releasing the seek bar sends exactly one absolute seek, records the dragged
// position optimistically, and bumps the epoch so replies already in flight
// cannot restore the old position.
#[test]
fn seek_preview_released_seeks_once_to_the_dragged_position() {
    let (recording, mut player, _state) = player_with_recording();
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;
    let _ = update(&mut player, Message::SeekPreviewChanged(12.0));

    assert_message_schedules_no_work(&mut player, Message::SeekPreviewReleased);

    assert_eq!(
        recording.calls(),
        vec![AudioCall::SeekTo(Duration::from_secs(12))]
    );
    assert_eq!(player.playback_position, Some(Duration::from_secs(12)));
    assert_eq!(player.seek_preview, None);
    assert_eq!(player.position_epoch, epoch.wrapping_add(1));
}

// A release with no stored drag does nothing: no backend call, no position
// change, and no epoch bump.
#[test]
fn seek_preview_released_without_a_drag_does_nothing() {
    let (recording, mut player, _state) = player_with_recording();
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::SeekPreviewReleased);

    assert_eq!(recording.calls(), vec![]);
    assert_eq!(player.playback_position, Some(Duration::from_secs(3)));
    assert_eq!(player.position_epoch, epoch);
}

// A successful release bumps the epoch, so a position reply the poll issued
// before the seek is dropped instead of restoring the old thumb position.
#[test]
fn seek_preview_released_invalidates_an_in_flight_position_reply() {
    let (_recording, mut player, _state) = player_with_recording();
    player.playback_position = Some(Duration::from_secs(3));
    let old_epoch = player.position_epoch;
    let _ = update(&mut player, Message::SeekPreviewChanged(12.0));
    let _ = update(&mut player, Message::SeekPreviewReleased);

    let _ = update(
        &mut player,
        Message::PlaybackPosition {
            epoch: old_epoch,
            position: Some(Duration::from_secs(2)),
        },
    );

    assert_eq!(player.playback_position, Some(Duration::from_secs(12)));
}

// A rejected absolute seek is logged and leaves the optimistic state alone:
// the drag is cleared, the position and epoch stay as they were, and the next
// position poll's reply is still accepted, so it can put the thumb back on
// the player's real position. The fake counts its rejection, proving the
// release reached the failing backend instead of skipping the forward.
#[test]
fn seek_preview_released_backend_failure_leaves_the_position_alone() {
    let (audio, mut player, _state) = player_with_failing_audio(FailingAudio::failing_seek());
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;
    let _ = update(&mut player, Message::SeekPreviewChanged(12.0));

    assert_message_schedules_no_work(&mut player, Message::SeekPreviewReleased);

    assert_eq!(audio.attempts(FailingCommand::Seek), 1);
    assert_eq!(player.seek_preview, None);
    assert_eq!(player.playback_position, Some(Duration::from_secs(3)));
    assert_eq!(player.position_epoch, epoch);

    let _ = update(
        &mut player,
        Message::PlaybackPosition {
            epoch,
            position: Some(Duration::from_secs(4)),
        },
    );
    assert_eq!(player.playback_position, Some(Duration::from_secs(4)));
}

// A remote seek moves a loaded preview to the requested whole second, records
// the position optimistically, and bumps the epoch exactly as the seek bar's
// release does, so a position reply already in flight is dropped.
#[test]
fn remote_seek_seeks_a_loaded_preview_once() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::RemoteSeek(42));

    assert_preview_calls(
        &recording.calls(),
        &[AudioCall::SeekTo(Duration::from_secs(42))],
    );
    assert_eq!(player.playback_position, Some(Duration::from_secs(42)));
    assert_eq!(player.position_epoch, epoch.wrapping_add(1));
}

// Without a loaded preview a remote seek is a no-op: it neither reaches the
// backend nor touches the readout or the epoch, so it cannot start a stopped
// player.
#[test]
fn remote_seek_without_a_loaded_preview_does_nothing() {
    let (recording, mut player, _state) = player_with_recording();
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::RemoteSeek(42));

    assert_eq!(recording.calls(), vec![]);
    assert_eq!(player.playback_position, Some(Duration::from_secs(3)));
    assert_eq!(player.position_epoch, epoch);
}

// A remote seek that lands while a transport transition is still reaching the
// backend is a no-op. Stop clears the readout and begins its transition before
// the backend discards the preview, so `has_loaded_preview` still answers true
// through that window (it reports true while the transition holds the
// transport lock). Seeking then would queue a seek for the preview being
// discarded and put the position Stop just cleared back on the stopped
// readout, where no poll runs to clear it again.
#[test]
fn remote_seek_during_a_transport_transition_does_nothing() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));

    assert_message_schedules_work(&mut player, Message::Stop);
    assert_eq!(player.playback_position, None);
    assert!(player.pending_position_transitions > 0);
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::RemoteSeek(42));

    assert_preview_calls(&recording.calls(), &[]);
    assert_eq!(player.playback_position, None);
    assert_eq!(player.position_epoch, epoch);
}

// The top-row percent seek scales the loaded preview's known length with
// integer Duration arithmetic: 10% of a 3:20 preview is exactly 20 seconds. It
// reaches the backend once, records the position, and bumps the epoch so a
// position reply already in flight cannot overwrite the new position.
#[test]
fn seek_to_percent_seeks_to_the_requested_fraction() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.playback_duration = Some(Duration::from_secs(200));
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::SeekToPercent(10));

    assert_preview_calls(
        &recording.calls(),
        &[AudioCall::SeekTo(Duration::from_secs(20))],
    );
    assert_eq!(player.playback_position, Some(Duration::from_secs(20)));
    assert_eq!(player.position_epoch, epoch.wrapping_add(1));
}

// 0 on the top row seeks to 100% of the known length, not past it.
#[test]
fn seek_to_percent_one_hundred_seeks_to_the_end() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.playback_duration = Some(Duration::from_secs(200));

    assert_message_schedules_no_work(&mut player, Message::SeekToPercent(100));

    assert_preview_calls(
        &recording.calls(),
        &[AudioCall::SeekTo(Duration::from_secs(200))],
    );
    assert_eq!(player.playback_position, Some(Duration::from_secs(200)));
}

// A percent seek with no known preview length is a no-op: no backend call, no
// position change, and no epoch bump.
#[test]
fn seek_to_percent_without_a_known_length_does_nothing() {
    let (recording, mut player, _state) = player_with_recording();
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::SeekToPercent(50));

    assert_eq!(recording.calls(), vec![]);
    assert_eq!(player.playback_position, Some(Duration::from_secs(3)));
    assert_eq!(player.position_epoch, epoch);
}

// A zero known length is nothing to scale, so a percent seek leaves the player
// alone instead of seeking to 0.
#[test]
fn seek_to_percent_with_a_zero_length_does_nothing() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.playback_duration = Some(Duration::ZERO);
    player.playback_position = Some(Duration::from_secs(3));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::SeekToPercent(50));

    assert_preview_calls(&recording.calls(), &[]);
    assert_eq!(player.playback_position, Some(Duration::from_secs(3)));
    assert_eq!(player.position_epoch, epoch);
}

// A percent seek that lands while a transport transition is still reaching the
// backend is a no-op even if a length is still recorded: it must not queue a
// seek for a preview the transition is about to discard.
#[test]
fn seek_to_percent_during_a_transport_transition_does_nothing() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));

    assert_message_schedules_work(&mut player, Message::Stop);
    assert!(player.pending_position_transitions > 0);
    player.playback_duration = Some(Duration::from_secs(200));
    let epoch = player.position_epoch;

    assert_message_schedules_no_work(&mut player, Message::SeekToPercent(50));

    assert_preview_calls(&recording.calls(), &[]);
    assert_eq!(player.playback_position, None);
    assert_eq!(player.position_epoch, epoch);
}

// A percent seek bumps the epoch, so a position reply issued before the press
// is dropped instead of restoring the old position.
#[test]
fn seek_to_percent_invalidates_an_in_flight_position_reply() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) =
        futures::executor::block_on(player_playing_preview(Arc::clone(&recording)));
    player.playback_duration = Some(Duration::from_secs(200));
    player.playback_position = Some(Duration::from_secs(3));
    let old_epoch = player.position_epoch;

    let _ = update(&mut player, Message::SeekToPercent(10));
    let _ = update(
        &mut player,
        Message::PlaybackPosition {
            epoch: old_epoch,
            position: Some(Duration::from_secs(2)),
        },
    );

    assert_eq!(player.playback_position, Some(Duration::from_secs(20)));
}
