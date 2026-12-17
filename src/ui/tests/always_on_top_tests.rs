//! Always On Top: the toggle sets the flag and every open window's level, a
//! newly opened playlist or visualization window inherits the level only while
//! the flag holds, the remote command flips it, and a missing window id still
//! flips the flag.

use super::*;

#[test]
fn toggle_always_on_top_flips_the_flag_and_sets_the_window_level() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    assert!(!player.always_on_top);

    assert_eq!(
        window_levels(update(&mut player, Message::ToggleAlwaysOnTop)),
        vec![(main, iced::window::Level::AlwaysOnTop)]
    );
    assert!(player.always_on_top);

    assert_eq!(
        window_levels(update(&mut player, Message::ToggleAlwaysOnTop)),
        vec![(main, iced::window::Level::Normal)]
    );
    assert!(!player.always_on_top);
}

#[test]
fn one_toggle_sets_the_level_of_every_open_window() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let playlist = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;
    player.visualization_window = Some(visualization);

    let mut pinned = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    pinned.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::AlwaysOnTop),
        (playlist, iced::window::Level::AlwaysOnTop),
        (visualization, iced::window::Level::AlwaysOnTop),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(pinned, expected);
    assert!(player.always_on_top);

    let mut unpinned = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    unpinned.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::Normal),
        (playlist, iced::window::Level::Normal),
        (visualization, iced::window::Level::Normal),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(unpinned, expected);
    assert!(!player.always_on_top);
}

#[test]
fn one_toggle_skips_a_playlist_window_waiting_for_its_close_confirmation() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");
    let closing = iced::window::Id::unique();
    let visualization = iced::window::Id::unique();
    player.playlist_window = Some(closing);
    player.playlist_window_visible = false;
    player.visualization_window = Some(visualization);

    let mut levels = window_levels(update(&mut player, Message::ToggleAlwaysOnTop));
    levels.sort_by_key(|(id, _)| *id);
    let mut expected = vec![
        (main, iced::window::Level::AlwaysOnTop),
        (visualization, iced::window::Level::AlwaysOnTop),
    ];
    expected.sort_by_key(|(id, _)| *id);
    assert_eq!(levels, expected);
    assert!(player.always_on_top);
}

#[test]
fn window_opened_pins_a_playlist_window_only_while_always_on_top_holds() {
    let (mut player, _state) = player_with_window_id();
    let playlist = iced::window::Id::unique();
    player.playlist_window = Some(playlist);
    player.playlist_window_visible = true;

    assert_message_schedules_no_work(&mut player, Message::WindowOpened(playlist));

    player.always_on_top = true;
    assert_eq!(
        window_levels(update(&mut player, Message::WindowOpened(playlist))),
        vec![(playlist, iced::window::Level::AlwaysOnTop)]
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::WindowOpened(iced::window::Id::unique()),
    );

    player.playlist_window_visible = false;
    assert_message_schedules_no_work(&mut player, Message::WindowOpened(playlist));
}

#[test]
fn visualization_window_opened_pins_it_only_while_always_on_top_holds() {
    let (mut player, _state) = player_with_window_id();
    let visualization = iced::window::Id::unique();
    player.visualization_window = Some(visualization);

    assert_message_schedules_no_work(
        &mut player,
        Message::VisualizationWindowOpened(visualization),
    );

    player.always_on_top = true;
    assert_eq!(
        window_levels(update(
            &mut player,
            Message::VisualizationWindowOpened(visualization)
        )),
        vec![(visualization, iced::window::Level::AlwaysOnTop)]
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::VisualizationWindowOpened(iced::window::Id::unique()),
    );
}

#[test]
fn remote_always_on_top_command_flips_the_flag_and_sets_the_window_level() {
    let (mut player, _state) = player_with_window_id();
    assert!(!player.always_on_top);

    assert_message_schedules_work(
        &mut player,
        crate::ipc::Command::AlwaysOnTop
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.always_on_top);

    assert_message_schedules_work(
        &mut player,
        crate::ipc::Command::AlwaysOnTop
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.always_on_top);
}

#[test]
fn toggle_always_on_top_without_a_window_id_still_flips_the_flag() {
    let (mut player, _state) = test_player();
    assert_eq!(player.window_id, None);

    assert_message_schedules_no_work(&mut player, Message::ToggleAlwaysOnTop);
    assert!(player.always_on_top);
}

/// Collects every window-level action a task emits, waiting for the stream to
/// end under [`TASK_TIMEOUT`]. A batch of `set_level` effects completes at
/// once, so this drains rather than reading a fixed count.
fn window_levels(task: Task<Message>) -> Vec<(iced::window::Id, iced::window::Level)> {
    use futures::StreamExt;

    futures::executor::block_on(async {
        let mut stream =
            iced_runtime::task::into_stream(task).expect("the handler must schedule work");
        let mut levels = Vec::new();
        while let Some(action) =
            await_or_timeout("window levels", TASK_TIMEOUT, stream.next()).await
        {
            match action {
                iced_runtime::Action::Window(iced_runtime::window::Action::SetLevel(id, level)) => {
                    levels.push((id, level));
                }
                other => panic!("the handler scheduled an unexpected action: {other:?}"),
            }
        }
        levels
    })
}
