//! Remote toggles for the Jump to time, Jump to File, and About panels.

use crate::ipc::Command;

use super::*;

/// Drives `command`'s message through `update` twice: the first press must
/// open the panel `visible` names, and the second must close it.
fn assert_toggles(
    player: &mut WinampPlayer,
    command: Command,
    visible: impl Fn(&WinampPlayer) -> bool,
) {
    let _ = update(
        player,
        command
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(visible(player), "{command:?} must open its panel");
    let _ = update(
        player,
        command
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!visible(player), "{command:?} must close its panel");
}

#[test]
fn remote_jump_and_about_commands_toggle_their_panels() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    player.playback_duration = Some(Duration::from_secs(30));

    assert_toggles(&mut player, Command::JumpTime, |p| p.jump_time_visible);
    assert_toggles(&mut player, Command::JumpFile, |p| p.jump_file_visible);
    assert_toggles(&mut player, Command::About, |p| p.about_visible);

    // Opening About while Jump to time is open closes Jump to time through the
    // shared transient-panel close, exactly as the local `M` button does.
    let _ = update(
        &mut player,
        Command::JumpTime
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.jump_time_visible);
    let _ = update(
        &mut player,
        Command::About
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.jump_time_visible);
    assert!(player.about_visible);
}
