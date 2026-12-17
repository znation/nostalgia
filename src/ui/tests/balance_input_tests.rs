use super::*;

fn balance(state: &Arc<Mutex<AppState>>) -> f32 {
    state.blocking_lock().balance()
}

#[test]
fn balance_keys_nudge_by_one_slider_step() {
    let (mut player, state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::BalanceRight);
    assert!((balance(&state) - views::BALANCE_STEP).abs() < f32::EPSILON);
    assert_eq!(player.mixer_drag, None);

    assert_message_schedules_no_work(&mut player, Message::BalanceLeft);
    assert_eq!(balance(&state), 0.0);

    assert_message_schedules_no_work(&mut player, Message::BalanceLeft);
    assert!((balance(&state) + views::BALANCE_STEP).abs() < f32::EPSILON);

    assert_message_schedules_no_work(&mut player, Message::BalanceRight);
    assert_eq!(balance(&state), 0.0);
}

#[test]
fn balance_keys_show_the_side_in_the_title_s_place_for_four_ticks() {
    for (message, readout) in [
        (Message::BalanceRight, "Balance: 1% Right"),
        (Message::BalanceLeft, "Balance: 1% Left"),
    ] {
        let (mut player, state) = test_player();
        seed_current_title(&mut player, &state, "Tune");
        let _ = update(&mut player, message);
        assert!(root_view_draws(&player, readout), "{readout}");
        assert!(!root_view_draws(&player, "Tune"));
        assert_eq!(player.mixer_flash_ticks, 4);

        for _ in 0..3 {
            let _ = update(&mut player, Message::MarqueeTick);
        }
        assert!(root_view_draws(&player, readout));
        let _ = update(&mut player, Message::MarqueeTick);
        assert!(root_view_draws(&player, "Tune"));
        assert!(!root_view_draws(&player, readout));
        assert_eq!(player.mixer_flash_ticks, 0);
    }
}

#[test]
fn repeated_balance_keys_clamp_at_both_ends() {
    let (mut player, state) = test_player();

    for _ in 0..300 {
        assert_message_schedules_no_work(&mut player, Message::BalanceRight);
    }
    assert_eq!(balance(&state), 1.0);
    assert!(root_view_draws(&player, "Balance: 100% Right"));

    for _ in 0..300 {
        assert_message_schedules_no_work(&mut player, Message::BalanceLeft);
    }
    assert_eq!(balance(&state), -1.0);
    assert!(root_view_draws(&player, "Balance: 100% Left"));
}

#[test]
fn remote_balance_steps_flash_and_clamp_like_the_shift_chords() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Tune");
    let volume_before = state.blocking_lock().volume();
    let current_before = state.blocking_lock().current_track.clone();

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::BalanceRight
            .message()
            .expect("action commands map to a player message"),
    );
    assert!((balance(&state) - views::BALANCE_STEP).abs() < f32::EPSILON);
    assert!(root_view_draws(&player, "Balance: 1% Right"));
    assert!(!root_view_draws(&player, "Tune"));
    assert_eq!(player.mixer_flash_ticks, 4);

    for _ in 0..3 {
        let _ = update(&mut player, Message::MarqueeTick);
    }
    assert!(root_view_draws(&player, "Balance: 1% Right"));
    let _ = update(&mut player, Message::MarqueeTick);
    assert!(root_view_draws(&player, "Tune"));
    assert_eq!(player.mixer_flash_ticks, 0);

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::BalanceLeft
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(balance(&state), 0.0);
    assert!(root_view_draws(&player, "Balance: Center"));

    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::BalanceLeft
            .message()
            .expect("action commands map to a player message"),
    );
    assert!((balance(&state) + views::BALANCE_STEP).abs() < f32::EPSILON);
    assert!(root_view_draws(&player, "Balance: 1% Left"));

    for _ in 0..300 {
        let _ = update(
            &mut player,
            crate::ipc::Command::BalanceRight
                .message()
                .expect("action commands map to a player message"),
        );
    }
    assert_eq!(balance(&state), 1.0);
    assert!(root_view_draws(&player, "Balance: 100% Right"));

    for _ in 0..300 {
        let _ = update(
            &mut player,
            crate::ipc::Command::BalanceLeft
                .message()
                .expect("action commands map to a player message"),
        );
    }
    assert_eq!(balance(&state), -1.0);
    assert!(root_view_draws(&player, "Balance: 100% Left"));

    assert_eq!(state.blocking_lock().volume(), volume_before);
    assert_eq!(state.blocking_lock().current_track, current_before);
    assert!(!state.blocking_lock().is_playing);
}
