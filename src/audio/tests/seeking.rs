//! Coverage for seeking the loaded preview: the seek bar's scale from the
//! decoded source, clamping an absolute seek to the preview length, the
//! relative-step saturation and sub-second cases, the seek player's target
//! composition, and the failure report's target and cause.

use super::*;

// The seek bar's scale is the decoded source's own length, which a
// `SamplesBuffer` reports from its sample count, channel count, and rate.
#[test]
fn duration_for_source_reads_a_samples_buffers_length() {
    let source = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(2).unwrap(),
        SampleRate::new(2).unwrap(),
        vec![0.0_f32; 6],
    );

    assert_eq!(
        duration_for_source(&source),
        Some(Duration::from_millis(1500))
    );
}

// An absolute seek is clamped to the loaded preview's own length, and passes
// through unchanged when the backend reports no length to clamp against.
#[test]
fn clamp_seek_clamps_to_the_preview_length_and_passes_through_without_one() {
    assert_eq!(
        clamp_seek(Duration::from_secs(45), Some(Duration::from_secs(30))),
        Duration::from_secs(30)
    );
    assert_eq!(
        clamp_seek(Duration::from_secs(45), None),
        Duration::from_secs(45)
    );
}

#[test]
fn seek_target_moves_forward_and_backward() {
    assert_eq!(
        seek_target(Duration::from_secs(10), 5),
        Duration::from_secs(15)
    );
    assert_eq!(
        seek_target(Duration::from_secs(10), -5),
        Duration::from_secs(5)
    );
}

#[test]
fn seek_target_saturates_at_the_start() {
    assert_eq!(seek_target(Duration::from_secs(3), -5), Duration::ZERO);
}

// A preview's position carries its sub-second part (rodio reports the
// decoder's exact position), so a five-second step must move by exactly
// five seconds rather than snapping to or dropping the whole-second part.
#[test]
fn seek_target_preserves_the_sub_second_position() {
    let position = Duration::from_millis(10_250);
    assert_eq!(seek_target(position, 5), Duration::from_millis(15_250));
    assert_eq!(seek_target(position, -5), Duration::from_millis(5_250));
}

// The forward twin of `seek_target_saturates_at_the_start`: the doc comment
// promises saturation at `Duration::MAX` instead of overflowing, so a
// position close enough to the end to overflow stays there.
#[test]
fn seek_target_saturates_at_the_end() {
    assert_eq!(
        seek_target(Duration::MAX - Duration::from_secs(1), 5),
        Duration::MAX
    );
}

// `i64::MIN` cannot be negated in an `i64`, so the offset's magnitude is
// taken with `unsigned_abs`; a regression to `-(offset)` would panic in
// debug builds on this boundary instead of seeking to the start.
#[test]
fn seek_target_handles_the_largest_negative_offset() {
    assert_eq!(
        seek_target(Duration::from_secs(10), i64::MIN),
        Duration::ZERO
    );
}

#[test]
fn seek_player_seeks_relative_to_the_players_position() {
    let player = RecordingSeekPlayer {
        position: Duration::from_secs(10),
        ..Default::default()
    };

    seek_player(&player, -5);
    seek_player(&player, 5);

    assert_eq!(
        *player.targets.lock().unwrap(),
        vec![Duration::from_secs(5), Duration::from_secs(15)]
    );
}

// A rejected seek's report must name the absolute target as well as the
// backend's cause; the target is what distinguishes a failed forward step
// from a failed backward one or a seek-bar release, and the bare cause alone
// cannot. `15s` is `Duration`'s `Debug` form, which the report uses.
#[test]
fn seek_failure_report_names_the_target_and_the_cause() {
    assert_eq!(
        seek_failure_report(Duration::from_secs(15), &"seek refused"),
        "seeking the preview to 15s failed: seek refused"
    );
}
