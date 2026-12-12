//! The browse context menu's Playlists-level rows for a saved list: which
//! rows offer Rename, Delete, and the moves, and what the Delete list and
//! Rename list rows do, including their guards.

use super::super::message::BrowseContextAction;
use super::browse_context_tests::{right_press, run_context_action};
use super::*;

#[test]
fn context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist() {
    // The Playlists level's saved-list sentinel rows are the only place the
    // menu offers a rename, a move, and a deletion: those rows sit between Open
    // and Sort, and each move row appears only for a side with a neighbour.
    let actions = |saved_list| -> Vec<BrowseContextAction> {
        handlers::browse::context::context_rows_for(
            &CurrentView::Playlists,
            saved_list,
            false,
            false,
            None,
        )
        .into_iter()
        .map(|row| row.action)
        .collect()
    };
    let saved_list = |can_move_up: bool,
                      can_move_down: bool,
                      can_move_to_top: bool,
                      can_move_to_bottom: bool| {
        Some(handlers::browse::context::SavedListActions {
            can_move_up,
            can_move_down,
            can_move_to_top,
            can_move_to_bottom,
        })
    };
    // Alpha (index 0 of four) reaches neither earlier edge; Beta has an earlier
    // neighbour and two later lists; Gamma has a later neighbour and two
    // earlier lists; Delta (index 3) reaches neither later edge.
    assert_eq!(
        actions(saved_list(false, true, false, true)),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::AddListToList,
            BrowseContextAction::RenameList,
            BrowseContextAction::MoveListDown,
            BrowseContextAction::MoveListToBottom,
            BrowseContextAction::DeleteList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        actions(saved_list(true, true, false, true)),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::AddListToList,
            BrowseContextAction::RenameList,
            BrowseContextAction::MoveListUp,
            BrowseContextAction::MoveListDown,
            BrowseContextAction::MoveListToBottom,
            BrowseContextAction::DeleteList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        actions(saved_list(true, true, true, false)),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::AddListToList,
            BrowseContextAction::RenameList,
            BrowseContextAction::MoveListUp,
            BrowseContextAction::MoveListDown,
            BrowseContextAction::MoveListToTop,
            BrowseContextAction::DeleteList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        actions(saved_list(true, false, true, false)),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::AddListToList,
            BrowseContextAction::RenameList,
            BrowseContextAction::MoveListUp,
            BrowseContextAction::MoveListToTop,
            BrowseContextAction::DeleteList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        actions(saved_list(false, false, false, false)),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::AddListToList,
            BrowseContextAction::RenameList,
            BrowseContextAction::DeleteList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    // A library playlist row is not a saved list, so it passes `None`; the menu
    // keeps its three rows.
    assert_eq!(
        actions(None),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    // Every other level ignores the saved-list actions: only Playlists lists
    // saved lists.
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        let rows: Vec<BrowseContextAction> = handlers::browse::context::context_rows_for(
            &view,
            saved_list(true, true, true, true),
            false,
            false,
            None,
        )
        .into_iter()
        .map(|row| row.action)
        .collect();
        assert!(!rows.contains(&BrowseContextAction::RenameList), "{view:?}");
        assert!(!rows.contains(&BrowseContextAction::MoveListUp), "{view:?}");
        assert!(
            !rows.contains(&BrowseContextAction::MoveListDown),
            "{view:?}"
        );
        assert!(
            !rows.contains(&BrowseContextAction::MoveListToTop),
            "{view:?}"
        );
        assert!(
            !rows.contains(&BrowseContextAction::MoveListToBottom),
            "{view:?}"
        );
        assert!(!rows.contains(&BrowseContextAction::DeleteList), "{view:?}");
        assert!(!rows.contains(&BrowseContextAction::PlayList), "{view:?}");
        assert!(
            !rows.contains(&BrowseContextAction::AddListToList),
            "{view:?}"
        );
    }
}

#[test]
fn a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    // The fetched library playlist is row 0 and the saved sentinel row 1.
    let epoch = player.playlists.epoch;
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.browse_context_open);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::DeleteList,
        "DeleteSelectedSavedList",
    );
    assert_no_task(task);

    assert!(player.saved_playlists.is_empty());
    assert_eq!(player.playlists.items.len(), 1);
    assert_eq!(player.playlists.items[0].id, "playlist-1");
    assert!(player.playlists.selected().is_none());
    assert!(!player.browse_context_open);
}

#[test]
fn a_delete_list_row_changes_nothing_for_a_library_row_or_no_selection() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let rows = player.playlists.items.clone();

    // No selection.
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.playlists.items, rows);

    // A library playlist row selected: the library is read-only.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.playlists.items, rows);

    // The saved row selected, but another view showing.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.playlists.items, rows);
}

#[test]
fn a_rename_list_row_opens_the_prefilled_naming_panel_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    // The fetched library playlist is row 0 and the saved sentinel row 1.
    let epoch = player.playlists.epoch;
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.browse_context_open);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::RenameList,
        "RenameSelectedSavedList",
    );

    assert!(!player.browse_context_open);
    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "Morning Drive");
    assert_eq!(player.rename_list_target, Some("Morning Drive".to_string()));
    assert_eq!(player.save_list_note, None);
}

#[test]
fn a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let rows = player.playlists.items.clone();

    // No selection.
    let task = update(&mut player, Message::RenameSelectedSavedList);
    assert_no_task(task);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.playlists.items, rows);

    // A library playlist row selected: the library is read-only.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let task = update(&mut player, Message::RenameSelectedSavedList);
    assert_no_task(task);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.playlists.items, rows);
}
