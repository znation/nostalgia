//! Remote `--options` and `--sort-menu` commands open and close the two
//! transient menus through the same messages as the local controls.

use super::*;
use crate::ipc::Command;

#[test]
fn remote_menu_commands_toggle_options_and_sort() {
    let (mut player, _state) = test_player();

    player.options_selected = 5;
    let _ = update(
        &mut player,
        Command::OptionsMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.options_visible);
    assert_eq!(player.options_selected, 0);

    let _ = update(
        &mut player,
        Command::OptionsMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.options_visible);

    let _ = update(
        &mut player,
        Command::OptionsMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.options_visible);

    let _ = update(
        &mut player,
        Command::SortMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.options_visible);
    assert!(player.sort_menu_open);

    let _ = update(
        &mut player,
        Command::SortMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.sort_menu_open);

    let (mut player, _state) = player_with_window_id();
    shade_with_known_size(&mut player);
    let _ = update(
        &mut player,
        Command::SortMenu
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.shaded);
    assert!(player.sort_menu_open);
}
