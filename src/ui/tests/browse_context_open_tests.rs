//! The keyboard (Shift+F10) and remote (`--open-browse-context`) routes that
//! open the browse context menu on the selected row without navigating.

use super::super::message::BrowseContextAction;
use super::browse_context_tests::{run_context_action, songs_view};
use super::*;

#[test]
fn open_browse_context_opens_the_menu_for_the_selected_row_without_navigating() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    assert_eq!(player.songs.selected(), Some(1));

    let task = update(&mut player, Message::OpenBrowseContext);

    assert_no_task(task);
    assert!(
        player.browse_context_open,
        "the keyboard route must open the menu"
    );
    assert_eq!(
        player.songs.selected(),
        Some(1),
        "the keyboard route must keep the selection it opens on"
    );
    assert_eq!(player.current_view, CurrentView::Songs);
    assert!(!player.songs.loading);
}

// The remote twin of Shift+F10: `--open-browse-context` must open the same
// menu for the selected row without navigating or changing the selection.
#[test]
fn remote_open_browse_context_opens_the_menu_for_the_selected_row() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    assert_eq!(player.songs.selected(), Some(1));

    let task = update(
        &mut player,
        crate::ipc::Command::OpenBrowseContext
            .message()
            .expect("action commands map to a player message"),
    );

    assert_no_task(task);
    assert!(
        player.browse_context_open,
        "the remote route must open the menu"
    );
    assert_eq!(
        player.songs.selected(),
        Some(1),
        "the remote route must keep the selection it opens on"
    );
    assert_eq!(player.current_view, CurrentView::Songs);
    assert!(!player.songs.loading);
}

#[test]
fn open_browse_context_follows_the_moved_selection() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::MoveBrowseSelectionDown);
    assert_eq!(player.songs.selected(), Some(1));

    let task = update(&mut player, Message::OpenBrowseContext);

    assert_no_task(task);
    assert!(player.browse_context_open);
    assert_eq!(
        player.songs.selected(),
        Some(1),
        "the menu must open over the newly selected row"
    );

    // The menu names the row the selection moved to: File info opens on "Two".
    let task = run_context_action(&mut player, BrowseContextAction::FileInfo, "ToggleFileInfo");
    assert_no_task(task);
    let (track, _format) = player.file_info_track().expect("the row resolves");
    assert_eq!(track.title, "Two");
}

#[test]
fn open_browse_context_with_no_selection_opens_no_menu() {
    let (mut player, _state) = test_player();
    let _ = songs_view(&mut player);
    assert_eq!(player.songs.selected(), None);

    let task = update(&mut player, Message::OpenBrowseContext);

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "the keyboard route opened a menu with no selected row"
    );
}

#[test]
fn open_browse_context_closes_another_panel_before_opening() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::ToggleAbout);
    assert!(player.about_visible);

    let task = update(&mut player, Message::OpenBrowseContext);

    assert_no_task(task);
    assert!(
        !player.about_visible,
        "the keyboard route left About open behind the menu"
    );
    assert!(player.browse_context_open);
}

#[test]
fn open_browse_context_restores_a_shaded_window() {
    let (mut player, _state) = player_with_window_id();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::OpenBrowseContext);

    assert!(
        !player.shaded,
        "the keyboard route must restore the window before opening"
    );
    assert!(player.browse_context_open);
    assert_eq!(player.songs.selected(), Some(0));
}
