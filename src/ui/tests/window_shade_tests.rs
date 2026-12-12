//! The main window's shade transitions, pre-shade measurement, and boot restore.

use super::*;

#[test]
fn toggle_window_shade_flips_the_flag_and_measures_the_window() {
    let (mut player, _state) = player_with_window_id();
    assert!(!player.shaded);

    assert_message_schedules_work(&mut player, Message::ToggleWindowShade);
    assert!(player.shaded);

    // Once the pre-shade size is known, unshading resizes back to it.
    player.unshaded_size = Some(iced::Size::new(800.0, 600.0));
    assert_message_schedules_work(&mut player, Message::ToggleWindowShade);
    assert!(!player.shaded);
}

#[test]
fn set_window_shade_is_idempotent() {
    let (mut player, _state) = player_with_window_id();

    // The window is open, so an `unshade` command does nothing.
    assert_message_schedules_no_work(&mut player, Message::SetWindowShade(false));
    assert!(!player.shaded);

    assert_message_schedules_work(&mut player, Message::SetWindowShade(true));
    assert!(player.shaded);

    // A second `shade` must stay shaded rather than flipping the window open
    // the way the local ToggleWindowShade would.
    player.unshaded_size = Some(iced::Size::new(800.0, 600.0));
    assert_message_schedules_no_work(&mut player, Message::SetWindowShade(true));
    assert!(player.shaded);

    assert_message_schedules_work(&mut player, Message::SetWindowShade(false));
    assert!(!player.shaded);
}

#[test]
fn window_shade_measured_stores_the_size_and_resizes() {
    let (mut player, _state) = player_with_window_id();
    player.shaded = true;

    assert_message_schedules_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );

    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));
}

#[test]
fn window_shade_measurement_after_unshade_is_ignored() {
    let (mut player, _state) = player_with_window_id();

    // Shade, then unshade before the deferred measurement lands.
    let _ = update(&mut player, Message::ToggleWindowShade);
    assert!(player.shaded);
    let _ = update(&mut player, Message::ToggleWindowShade);
    assert!(!player.shaded);

    // The stale measurement must neither record the size nor clamp the
    // restored window back down to the strip.
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(player.unshaded_size, None);
}

#[test]
fn a_late_measurement_cannot_overwrite_the_captured_size() {
    let (mut player, _state) = player_with_window_id();

    // The first shade captures the real pre-shade size.
    let _ = update(&mut player, Message::ToggleWindowShade);
    let _ = update(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );
    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));

    // Roll down, then up again: the known size rolls straight up without a
    // fresh measurement that could read the strip a prior shade left.
    let _ = update(&mut player, Message::ToggleWindowShade);
    assert_message_schedules_work(&mut player, Message::ToggleWindowShade);

    // A measurement from the first shade arriving now must not overwrite the
    // captured size with the 24 px strip.
    assert_message_schedules_no_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 24.0)),
    );
    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));
}

#[test]
fn window_id_resolved_measures_a_restored_shade() {
    let (mut player, _state) = test_player();
    player.shaded = true;
    assert_eq!(player.unshaded_size, None);
    let id = iced::window::Id::unique();

    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
    assert_eq!(player.window_id, Some(id));

    assert_message_schedules_work(
        &mut player,
        Message::WindowShadeMeasured(iced::Size::new(800.0, 600.0)),
    );
    assert!(player.shaded);
    assert_eq!(player.unshaded_size, Some(iced::Size::new(800.0, 600.0)));

    let (mut player, _state) = test_player();
    let id = iced::window::Id::unique();
    assert_message_schedules_work(&mut player, Message::WindowIdResolved(Some(id)));
}

// A launch that saved both always-on-top and shade must schedule both window
// actions: `assert_message_schedules_work` cannot tell them apart, since one
// task also reads as "some work", so this drives the batched task's stream and
// names each action. Dropping either half would leave a pinned, rolled-up
// launch unmeasured: it never resizes to the strip and its first unshade has
// no size to restore.
#[test]
fn window_id_resolved_batches_a_saved_level_with_a_restored_shade_measurement() {
    let (mut player, _state) = test_player();
    player.always_on_top = true;
    player.shaded = true;
    let id = iced::window::Id::unique();

    let task = update(&mut player, Message::WindowIdResolved(Some(id)));
    let (level, measurement) = futures::executor::block_on(two_window_actions(task, id));

    assert!(level, "the saved always-on-top level must still be applied");
    assert!(
        measurement,
        "the restored shade must still query the launch size"
    );
}

/// Whether the first two window actions a task emits for `id` are the
/// always-on-top level and the size query, each awaited under
/// [`TASK_TIMEOUT`]. The batched actions are both available immediately, while
/// the stream then waits on the size reply this bare test runtime never
/// services, so the two polls — not a drain — are the bounded read.
async fn two_window_actions(task: Task<Message>, id: iced::window::Id) -> (bool, bool) {
    use futures::StreamExt;

    let mut stream =
        iced_runtime::task::into_stream(task).expect("the boot handler must schedule work");
    let mut level = false;
    let mut measurement = false;
    for _ in 0..2 {
        let action = await_or_timeout("boot window actions", TASK_TIMEOUT, stream.next())
            .await
            .expect("the boot handler must schedule two window actions");
        match action {
            iced_runtime::Action::Window(iced_runtime::window::Action::SetLevel(
                action_id,
                iced::window::Level::AlwaysOnTop,
            )) if action_id == id => {
                level = true;
            }
            iced_runtime::Action::Window(iced_runtime::window::Action::GetSize(action_id, _))
                if action_id == id =>
            {
                measurement = true;
            }
            other => panic!("the boot handler scheduled an unexpected action: {other:?}"),
        }
    }
    (level, measurement)
}
