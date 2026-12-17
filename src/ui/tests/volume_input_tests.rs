use super::*;

#[test]
fn volume_up_and_down_nudge_by_the_slider_step() {
    let (mut player, state) = test_player();

    let start = state.blocking_lock().volume();
    assert_message_schedules_no_work(&mut player, Message::VolumeUp);
    let raised = state.blocking_lock().volume();
    assert!((raised - (start + views::VOLUME_STEP)).abs() < f32::EPSILON);

    assert_message_schedules_no_work(&mut player, Message::VolumeDown);
    let lowered = state.blocking_lock().volume();
    assert!((lowered - start).abs() < f32::EPSILON);
}

#[test]
fn volume_keys_clamp_at_the_ends() {
    let (mut player, state) = test_player();

    for _ in 0..200 {
        assert_message_schedules_no_work(&mut player, Message::VolumeUp);
    }
    assert_eq!(state.blocking_lock().volume(), 1.0);

    for _ in 0..200 {
        assert_message_schedules_no_work(&mut player, Message::VolumeDown);
    }
    assert_eq!(state.blocking_lock().volume(), 0.0);
}

#[test]
fn volume_wheel_nudges_by_one_slider_step_and_ignores_zero() {
    let (mut player, state) = test_player();

    let start = state.blocking_lock().volume();
    assert_message_schedules_no_work(&mut player, Message::VolumeWheel(1.0));
    let raised = state.blocking_lock().volume();
    assert!((raised - (start + views::VOLUME_STEP)).abs() < f32::EPSILON);

    assert_message_schedules_no_work(&mut player, Message::VolumeWheel(-1.0));
    let lowered = state.blocking_lock().volume();
    assert!((lowered - start).abs() < f32::EPSILON);

    assert_message_schedules_no_work(&mut player, Message::VolumeWheel(0.0));
    assert!((state.blocking_lock().volume() - start).abs() < f32::EPSILON);
}

#[test]
fn volume_wheel_clamps_at_the_ends() {
    let (mut player, state) = test_player();

    for _ in 0..200 {
        assert_message_schedules_no_work(&mut player, Message::VolumeWheel(1.0));
    }
    assert_eq!(state.blocking_lock().volume(), 1.0);

    for _ in 0..200 {
        assert_message_schedules_no_work(&mut player, Message::VolumeWheel(-1.0));
    }
    assert_eq!(state.blocking_lock().volume(), 0.0);
}

#[test]
fn remote_volume_steps_flash_and_clamp_like_the_arrows() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Tune");
    let start = state.blocking_lock().volume();
    let balance_before = state.blocking_lock().balance();
    let current_before = state.blocking_lock().current_track.clone();

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::VolumeUp
            .message()
            .expect("action commands map to a player message"),
    );
    let raised = state.blocking_lock().volume();
    assert!((raised - (start + views::VOLUME_STEP)).abs() < f32::EPSILON);
    assert!(root_view_draws(&player, "Volume: 51%"));
    assert!(!root_view_draws(&player, "Tune"));
    assert_eq!(player.mixer_flash_ticks, 4);

    for _ in 0..3 {
        let _ = update(&mut player, Message::MarqueeTick);
    }
    assert!(root_view_draws(&player, "Volume: 51%"));
    let _ = update(&mut player, Message::MarqueeTick);
    assert!(root_view_draws(&player, "Tune"));
    assert_eq!(player.mixer_flash_ticks, 0);

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::VolumeDown
            .message()
            .expect("action commands map to a player message"),
    );
    assert!((state.blocking_lock().volume() - start).abs() < f32::EPSILON);

    for _ in 0..200 {
        let _ = update(
            &mut player,
            crate::ipc::Command::VolumeUp
                .message()
                .expect("action commands map to a player message"),
        );
    }
    assert_eq!(state.blocking_lock().volume(), 1.0);
    assert!(root_view_draws(&player, "Volume: 100%"));

    for _ in 0..200 {
        let _ = update(
            &mut player,
            crate::ipc::Command::VolumeDown
                .message()
                .expect("action commands map to a player message"),
        );
    }
    assert_eq!(state.blocking_lock().volume(), 0.0);
    assert!(root_view_draws(&player, "Volume: 0%"));

    assert_eq!(state.blocking_lock().balance(), balance_before);
    assert_eq!(state.blocking_lock().current_track, current_before);
    assert!(!state.blocking_lock().is_playing);
}
