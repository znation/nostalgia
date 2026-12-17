//! Seek messages and commands that forward the signed five-second step to the
//! audio backend: the arrow keys, the remote seek commands, the options menu rows,
//! and a rejected seek that still schedules no work.

use super::*;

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

    assert_message_schedules_no_work(
        &mut player,
        Command::SeekBack
            .message()
            .expect("action commands map to a player message"),
    );
    assert_message_schedules_no_work(
        &mut player,
        Command::SeekForward
            .message()
            .expect("action commands map to a player message"),
    );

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
