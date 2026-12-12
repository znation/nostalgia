//! Which context-menu rows each browse level offers, and in what order.

use super::super::message::BrowseContextAction;
use super::*;

#[test]
fn context_rows_for_lists_each_levels_actions() {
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
    let actions = |view: &CurrentView, saved: bool| -> Vec<BrowseContextAction> {
        handlers::browse::context::context_rows_for(
            view,
            if saved {
                saved_list(true, true, true, true)
            } else {
                None
            },
            false,
            false,
            None,
        )
        .into_iter()
        .map(|row| row.action)
        .collect()
    };
    assert_eq!(
        actions(&CurrentView::Songs, false),
        [
            BrowseContextAction::Open,
            BrowseContextAction::FileInfo,
            BrowseContextAction::PlayNext,
            BrowseContextAction::Remove,
            BrowseContextAction::Crop,
            BrowseContextAction::Clear,
            BrowseContextAction::RemoveDuplicates,
            BrowseContextAction::SaveList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    // The two flat song lists offer File info and Save list, but not the
    // edits that are the shared Songs buffer's alone: Remove and Clear are the
    // browse buttons' songs-view-only edits, so the menu omits them where
    // their message is a no-op. Save list follows the save guard on all three
    // song levels.
    for view in [CurrentView::AllSongs, CurrentView::RecentlyPlayed] {
        assert_eq!(
            actions(&view, false),
            [
                BrowseContextAction::Open,
                BrowseContextAction::FileInfo,
                BrowseContextAction::PlayNext,
                BrowseContextAction::SaveList,
                BrowseContextAction::Sort,
                BrowseContextAction::Reload,
            ],
            "{view:?}"
        );
    }
    // The song levels gain Add to list directly after Save list when at least
    // one saved list exists; with none there is nowhere to append, so it is
    // absent, and no other level ever draws it.
    let actions_with_lists = |view: &CurrentView, saved: bool| -> Vec<BrowseContextAction> {
        handlers::browse::context::context_rows_for(
            view,
            if saved {
                saved_list(true, true, true, true)
            } else {
                None
            },
            true,
            false,
            None,
        )
        .into_iter()
        .map(|row| row.action)
        .collect()
    };
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let rows = actions_with_lists(&view, false);
        let save = rows
            .iter()
            .position(|action| *action == BrowseContextAction::SaveList)
            .unwrap_or_else(|| panic!("{view:?} must offer Save list"));
        assert_eq!(
            rows.get(save + 1),
            Some(&BrowseContextAction::AddToList),
            "{view:?} must draw Add to list directly after Save list: {rows:?}"
        );
        assert_eq!(
            rows.get(save + 2),
            Some(&BrowseContextAction::AddAllToList),
            "{view:?} must draw Add all to list directly after Add to list: {rows:?}"
        );
        assert!(
            !actions(&view, false).contains(&BrowseContextAction::AddToList),
            "{view:?} must draw no Add to list without saved lists"
        );
        assert!(
            !actions(&view, false).contains(&BrowseContextAction::AddAllToList),
            "{view:?} must draw no Add all to list without saved lists"
        );
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::AddAlbumToList),
            "{view:?} must draw no Add album to list"
        );
    }
    for view in [
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::AddToList),
            "{view:?} must draw no Add to list"
        );
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::AddAllToList),
            "{view:?} must draw no Add all to list"
        );
    }
    // The album levels' rows are albums, so they add `Play album` directly
    // after `Open`; the Playlists level adds `Play list` there, because both a
    // library playlist row and a saved list's sentinel name a playable list.
    // Every other non-song level offers only the two actions that work on any
    // list and no File info. With saved lists the album levels draw
    // `Add album to list` directly after `Play album`; without them there is
    // nowhere to append, so the row is absent.
    assert_eq!(
        actions(&CurrentView::Artists, false),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayArtist,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        actions_with_lists(&CurrentView::Artists, false),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayArtist,
            BrowseContextAction::AddArtistToList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        actions(&CurrentView::Playlists, false),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayList,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    // The group levels' rows name a group, so they add the level's own direct
    // play row directly after `Open`; with saved lists the level's add row
    // follows that play row, and without them it is absent.
    for (view, play_label, add_label) in [
        (CurrentView::Genres, "Play genre", "Add genre to list"),
        (CurrentView::Years, "Play year", "Add year to list"),
        (
            CurrentView::Composers,
            "Play composer",
            "Add composer to list",
        ),
    ] {
        let rows = handlers::browse::context::context_rows_for(&view, None, false, false, None);
        assert_eq!(
            rows.iter().map(|row| row.action).collect::<Vec<_>>(),
            [
                BrowseContextAction::Open,
                BrowseContextAction::PlayGroup,
                BrowseContextAction::Sort,
                BrowseContextAction::Reload,
            ],
            "{view:?}"
        );
        assert_eq!(rows[1].label, play_label, "{view:?}");
        assert!(
            !rows
                .iter()
                .any(|row| row.action == BrowseContextAction::AddGroupToList),
            "{view:?} must draw no group add row without saved lists"
        );
        let rows = handlers::browse::context::context_rows_for(&view, None, true, false, None);
        assert_eq!(
            rows.iter().map(|row| row.action).collect::<Vec<_>>(),
            [
                BrowseContextAction::Open,
                BrowseContextAction::PlayGroup,
                BrowseContextAction::AddGroupToList,
                BrowseContextAction::Sort,
                BrowseContextAction::Reload,
            ],
            "{view:?}"
        );
        assert_eq!(rows[1].label, play_label, "{view:?}");
        assert_eq!(rows[2].label, add_label, "{view:?}");
    }
    let other_levels: [CurrentView; 0] = [];
    for view in [
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
    ] {
        assert_eq!(
            actions(&view, false),
            [
                BrowseContextAction::Open,
                BrowseContextAction::PlayAlbum,
                BrowseContextAction::Sort,
                BrowseContextAction::Reload,
            ],
            "{view:?}"
        );
        assert_eq!(
            actions_with_lists(&view, false),
            [
                BrowseContextAction::Open,
                BrowseContextAction::PlayAlbum,
                BrowseContextAction::AddAlbumToList,
                BrowseContextAction::Sort,
                BrowseContextAction::Reload,
            ],
            "{view:?}"
        );
    }
    for view in other_levels {
        assert_eq!(
            actions(&view, false),
            [
                BrowseContextAction::Open,
                BrowseContextAction::Sort,
                BrowseContextAction::Reload,
            ],
            "{view:?}"
        );
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::PlayAlbum),
            "{view:?} must draw no Play album"
        );
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::AddAlbumToList),
            "{view:?} must draw no Add album to list"
        );
    }
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::PlayArtist),
            "{view:?} must draw no Play artist"
        );
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::AddArtistToList),
            "{view:?} must draw no Add artist to list"
        );
    }
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::Playlists,
    ] {
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::PlayGroup),
            "{view:?} must draw no group play row"
        );
        assert!(
            !actions_with_lists(&view, false).contains(&BrowseContextAction::AddGroupToList),
            "{view:?} must draw no group add row"
        );
    }
    // The row moves follow Add all to list and precede Sort, in the same order
    // on every level, and only when the caller offers them.
    let all_row_moves = Some(handlers::browse::context::RowMoveActions {
        can_move_up: true,
        can_move_down: true,
        can_move_to_top: true,
        can_move_to_bottom: true,
    });
    let row_move_actions = |view: &CurrentView, saved_lists_exist: bool| {
        handlers::browse::context::context_rows_for(
            view,
            None,
            saved_lists_exist,
            false,
            all_row_moves,
        )
        .into_iter()
        .map(|row| row.action)
        .collect::<Vec<_>>()
    };
    assert_eq!(
        row_move_actions(&CurrentView::Songs, true),
        [
            BrowseContextAction::Open,
            BrowseContextAction::FileInfo,
            BrowseContextAction::PlayNext,
            BrowseContextAction::Remove,
            BrowseContextAction::Crop,
            BrowseContextAction::Clear,
            BrowseContextAction::RemoveDuplicates,
            BrowseContextAction::SaveList,
            BrowseContextAction::AddToList,
            BrowseContextAction::AddAllToList,
            BrowseContextAction::MoveRowUp,
            BrowseContextAction::MoveRowDown,
            BrowseContextAction::MoveRowToTop,
            BrowseContextAction::MoveRowToBottom,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
    assert_eq!(
        row_move_actions(&CurrentView::Artists, false),
        [
            BrowseContextAction::Open,
            BrowseContextAction::PlayArtist,
            BrowseContextAction::MoveRowUp,
            BrowseContextAction::MoveRowDown,
            BrowseContextAction::MoveRowToTop,
            BrowseContextAction::MoveRowToBottom,
            BrowseContextAction::Sort,
            BrowseContextAction::Reload,
        ]
    );
}
