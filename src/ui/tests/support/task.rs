//! Drives an iced `Task` to its completion and asserts whether an update
//! arm schedules follow-up work.

use super::super::*;

/// The longest a driven `Task` is allowed to take before its test fails.
///
/// A task that never yields its completion message — a hung service future,
/// say — would otherwise block `drive_task` forever and stall the whole test
/// run with no indication of which task hung. This bound turns that stall
/// into a named failure.
pub(in crate::ui::tests) const TASK_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(5);

/// Awaits `future`, panicking if it does not resolve within `timeout`.
///
/// `drive_task` uses this to bound its wait on a task's completion message.
/// The timer is a detached thread that sleeps for `timeout` and wakes the
/// wait through a oneshot channel, so the bound works both under
/// `futures::executor::block_on` and inside a `#[tokio::test]` runtime
/// without depending on a runtime timer. `what` names the awaited task in the
/// panic message so a hang is diagnosable.
pub(in crate::ui::tests) async fn await_or_timeout<F: std::future::Future>(
    what: &str,
    timeout: std::time::Duration,
    future: F,
) -> F::Output {
    let (timer, fired) = futures::channel::oneshot::channel::<()>();
    let _handle = std::thread::spawn(move || {
        std::thread::sleep(timeout);
        let _ = timer.send(());
    });
    futures::pin_mut!(future);
    match futures::future::select(future, fired).await {
        futures::future::Either::Left((output, _)) => output,
        futures::future::Either::Right(_) => {
            panic!("{what} task did not complete within {timeout:?}")
        }
    }
}

/// Drives an iced `Task` to completion and hands its single `Output`
/// action to `check`. `update` only schedules work as a `Task`, so a test
/// that wants to observe the resulting message — `TrackPlayed` after
/// playback, a `*Loaded` message after a fetch, a `TrackSelected` after a
/// step — must run the task itself the way the iced runtime would. The
/// playback, fetch, and (through `assert_track_selected`) stepping tests
/// do exactly that, so the stream plumbing and the "exactly one `Output`"
/// assertion live here once instead of at each call site. A batched task — a
/// browse fetch plus its snap-to-top scroll operation — yields the widget
/// effect before the fetch's output, so non-output actions are skipped. The
/// wait is bounded by [`TASK_TIMEOUT`], so a task that hangs fails this test
/// by name rather than stalling the suite.
pub(in crate::ui::tests) async fn drive_task(
    task: Task<Message>,
    what: &str,
    mut check: impl FnMut(Message),
) {
    use futures::StreamExt;

    let mut stream = iced_runtime::task::into_stream(task).expect("task must schedule a stream");
    loop {
        let action = await_or_timeout(what, TASK_TIMEOUT, stream.next())
            .await
            .unwrap_or_else(|| panic!("{what} task ended without a completion message"));
        if let iced_runtime::Action::Output(message) = action {
            check(message);
            return;
        }
    }
}

/// Drives `task` to completion and returns its single output message — the
/// message the iced runtime would deliver. [`drive_task`] hands a task's
/// output to a callback for inspection; tests that must feed that output back
/// through `update` — the stale-reply, browse, browse-context, loading, search,
/// saved-list, flat-list, recently-added, recently-played, shortcut, shuffle
/// and play-completion tests — instead need the message itself, so the
/// capture-and-return plumbing lives here once. `what` names the task
/// in `drive_task`'s timeout panic. Callers on a plain thread reach this
/// through `futures::executor::block_on`, the same way the stepping tests
/// drive `drive_task`.
pub(in crate::ui::tests) async fn task_output(task: Task<Message>, what: &str) -> Message {
    let mut output: Option<Message> = None;
    drive_task(task, what, |message| output = Some(message)).await;
    output.expect("drive_task must pass the output to its callback")
}

/// Drives `task` to its end on the current thread and returns every output
/// message it emitted.
///
/// [`task_output`] stops at the task's single output; the tick tests instead
/// need all of a batched task's replies — a position query plus whichever of
/// the format, length, and finished queries still apply — so the
/// drain-and-collect loop lives here once. A task that schedules no stream
/// fails by name, and each wait is bounded by [`TASK_TIMEOUT`].
pub(in crate::ui::tests) fn task_outputs(task: Task<Message>, what: &str) -> Vec<Message> {
    use futures::StreamExt;

    let mut stream = iced_runtime::task::into_stream(task)
        .unwrap_or_else(|| panic!("{what} must schedule a task"));
    let mut replies = Vec::new();
    while let Some(action) =
        futures::executor::block_on(await_or_timeout(what, TASK_TIMEOUT, stream.next()))
    {
        if let iced_runtime::Action::Output(message) = action {
            replies.push(message);
        }
    }
    replies
}

// The Previous/Next buttons read the player's songs buffer and the shared
// current track, hand the direction to the transport helper, and schedule
// the stepped track as `Message::TrackSelected` (or no task when there is
// nothing to step through). The stepping arithmetic is tested in
// `transport.rs`; these tests pin the arm's wiring — that it reads the
// player's state and forwards the stepped track. The arms use
// `blocking_lock`, which panics inside an async runtime, so each test
// calls `update` on a plain thread and only then drives the returned
// task's stream.
/// Drives `task` to its single output and asserts it is a `TrackSelected`
/// for the given epoch and index into the player's songs, as the iced
/// runtime would deliver the button's task. The stepping tests drive their
/// tasks exactly the way the playback and fetch tests do, so they route
/// through [`drive_task`] instead of repeating the `into_stream`/`next`
/// plumbing; this stays a plain function (rather than `async`) because the
/// stepping arms use `blocking_lock`, which panics inside an async runtime.
pub(in crate::ui::tests) fn assert_track_selected(
    task: Task<Message>,
    expected_epoch: u64,
    expected_index: usize,
) {
    futures::executor::block_on(drive_task(task, "stepping", |message| match message {
        Message::TrackSelected { epoch, index } => {
            assert_eq!(epoch, expected_epoch);
            assert_eq!(index, expected_index);
        }
        other => panic!("unexpected stepping task output: {other:?}"),
    }));
}

/// Drives `task` to its single output and asserts it is a `TrackPlayed`
/// completion carrying `expected_generation` and `expected_committed`, as the
/// iced runtime would deliver the play task's completion. The two `play_into`
/// tests both drive a play to completion and pin the same contract — the
/// completion carries the generation the play was issued as, so `update` can
/// tell a superseded play's completion from the current one, and whether the
/// play itself committed, so a failed play is not recorded — so the
/// drive-and-assert block lives here once. Async, unlike
/// [`assert_track_selected`], because the `play_into` tests run inside a tokio
/// runtime.
pub(in crate::ui::tests) async fn assert_track_played(
    task: Task<Message>,
    expected_generation: u64,
    expected_committed: bool,
) {
    drive_task(task, "play", |message| match message {
        Message::TrackPlayed {
            generation,
            committed,
        } => {
            assert_eq!(generation, expected_generation);
            assert_eq!(committed, expected_committed);
        }
        other => panic!("unexpected play task output: {other:?}"),
    })
    .await;
}

/// Drives `task` to its single output and asserts it is
/// `Message::TransportSettled`, the completion every transport arm emits.
/// The arms all schedule the same payload-less completion, so the
/// drive-and-assert block lives here once and each call site only names the
/// action it drove.
pub(in crate::ui::tests) async fn assert_transport_settled(task: Task<Message>, what: &str) {
    drive_task(task, what, |message| {
        assert!(matches!(message, Message::TransportSettled));
    })
    .await;
}

/// Asserts that an update arm scheduled no follow-up work: `update`
/// returns `Task::none()` for an arm with nothing to run, and iced's `Task`
/// represents that as no stream to run. The suite repeats this same
/// `into_stream(task).is_none()` probe — directly for the `TrackPlayed`
/// handoff (which still prunes the player-local title index) and a rejected
/// selection press, and through [`assert_message_schedules_no_work`] for the
/// arms it names — so it lives here once and "this arm schedules nothing"
/// reads as the named contract it is.
pub(in crate::ui::tests) fn assert_no_task(task: Task<Message>) {
    assert!(iced_runtime::task::into_stream(task).is_none());
}

/// Drives `message` through `update` and asserts the arm schedules no
/// follow-up work. Some arms are true no-ops — a selection press the
/// epoch/index guard rejects, Next/Previous with an empty `songs` buffer, a
/// title-bar window action before the window id resolves, and a shade
/// measurement that arrives after the shade it belongs to — while others
/// (`Play`, `Pause`, the volume nudges, and the shade and always-on-top
/// toggles whose resize/level call the missing window id skips) still mutate
/// the shared state and only skip the follow-up task. Both kinds repeat the
/// update-then-[`assert_no_task`] sequence, so it lives here once and each
/// call site names only the message it drives.
pub(in crate::ui::tests) fn assert_message_schedules_no_work(
    player: &mut WinampPlayer,
    message: Message,
) {
    assert_no_task(update(player, message));
}

/// Drives `message` through `update` and asserts the arm schedules follow-up
/// work. The arms that must run a task once their guard passes — a title-bar
/// window action with a resolved window id, the shade and always-on-top
/// toggles, and a recorded shade measurement — each need the same
/// `into_stream(update(..)).is_some()` probe, so it lives here once and each
/// call site names only the message it drives.
pub(in crate::ui::tests) fn assert_message_schedules_work(
    player: &mut WinampPlayer,
    message: Message,
) {
    assert!(
        iced_runtime::task::into_stream(update(player, message)).is_some(),
        "the update arm must schedule follow-up work"
    );
}
