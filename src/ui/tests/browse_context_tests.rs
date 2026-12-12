use super::super::message::BrowseContextAction;
use super::*;

// The browse row's right-click context menu: which row a right press selects,
// when it opens the menu, which actions each level offers, and what a menu row
// does. The actions themselves (the open path, the row removals, the sort, the
// save-list panel, the refetch) are pinned in their own test modules; these
// pin the menu's wiring — that a menu row runs that action and closes the
// menu — and the epoch guard on the right press.

/// The shared songs buffer showing the three stepping songs, loaded and not
/// searching; returns that list's epoch.
fn songs_view(player: &mut WinampPlayer) -> u64 {
    player.current_view = CurrentView::Songs;
    let _ = update(player, Message::SongsLoaded(stepping_songs()));
    player.songs.epoch
}

/// A flat song level showing the three stepping songs, loaded and not
/// searching; returns that list's epoch.
fn flat_songs_view(player: &mut WinampPlayer, view: &CurrentView) -> u64 {
    player.current_view = match view {
        CurrentView::AllSongs => CurrentView::AllSongs,
        CurrentView::RecentlyPlayed => CurrentView::RecentlyPlayed,
        other => panic!("{other:?} is not a flat song list"),
    };
    match view {
        CurrentView::AllSongs => {
            let _ = update(player, Message::AllSongsLoaded(stepping_songs()));
            player.all_songs.epoch
        }
        CurrentView::RecentlyPlayed => {
            let _ = update(player, Message::RecentlyPlayedLoaded(stepping_songs()));
            player.recently_played.epoch
        }
        other => panic!("{other:?} is not a flat song list"),
    }
}

/// The showing album level's list, for the tests that seed an album row and
/// then read the view's own rows and selection.
fn album_list_mut<'a>(
    player: &'a mut WinampPlayer,
    view: &CurrentView,
) -> &'a mut crate::ui::browse::BrowseList<Album> {
    match view {
        CurrentView::Albums => &mut player.albums,
        CurrentView::AllAlbums => &mut player.all_albums,
        CurrentView::RecentlyAdded => &mut player.recently_added,
        other => panic!("{other:?} is not an album level"),
    }
}

/// The artists level showing two loaded artists; returns that list's epoch.
fn artists_view(player: &mut WinampPlayer) -> u64 {
    player.current_view = CurrentView::Artists;
    let _ = update(
        player,
        Message::ArtistsLoaded(vec![
            Artist {
                id: "artist-1".to_string(),
                name: "Alpha".to_string(),
                album_count: 1,
            },
            Artist {
                id: "artist-2".to_string(),
                name: "Beta".to_string(),
                album_count: 2,
            },
        ]),
    );
    player.artists.epoch
}

/// A row's right press on the showing list, through the update arm.
fn right_press(player: &mut WinampPlayer, epoch: u64, index: usize) -> Task<Message> {
    update(player, Message::BrowseRowContext { epoch, index })
}

/// Drives a context-menu row and returns the follow-up task, asserting on the
/// way that the menu row published the browse button row's own message rather
/// than a copy of its work: the menu and the button cannot drift because the
/// arm re-dispatches. `expects` names the message the row must publish.
fn run_context_action(
    player: &mut WinampPlayer,
    action: BrowseContextAction,
    expects: &str,
) -> Task<Message> {
    let task = update(player, Message::BrowseContextAction(action));
    // A context row must re-dispatch a browse message rather than do the work
    // itself: task_output fails if the arm scheduled no stream.
    let output = futures::executor::block_on(task_output(task, "context action"));
    assert_eq!(
        format!("{output:?}"),
        expects,
        "a context row must publish the browse button row's message",
    );
    update(player, output)
}

#[test]
fn a_right_press_selects_the_row_and_opens_the_menu() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);

    let task = right_press(&mut player, epoch, 1);

    assert_no_task(task);
    assert_eq!(
        player.songs.selected(),
        Some(1),
        "a right press must select the row it names"
    );
    assert!(
        player.browse_context_open,
        "a right press on a live row must open the menu"
    );
    // The press plays and navigates nothing: it only selects and opens.
    assert_eq!(player.current_view, CurrentView::Songs);
}

#[test]
fn a_right_press_rejects_a_stale_epoch_and_an_out_of_range_row() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);

    // A row rendered before the list was replaced: the epoch check rejects it,
    // so it selects nothing and opens nothing.
    let task = right_press(&mut player, epoch.wrapping_add(1), 0);
    assert_no_task(task);
    assert_eq!(
        player.songs.selected(),
        None,
        "a stale right press selected a row"
    );
    assert!(
        !player.browse_context_open,
        "a stale right press opened the menu"
    );

    // An index past the list's last row.
    let past = player.songs.items.len();
    let task = right_press(&mut player, epoch, past);
    assert_no_task(task);
    assert_eq!(
        player.songs.selected(),
        None,
        "an out-of-range right press selected a row"
    );
    assert!(
        !player.browse_context_open,
        "an out-of-range right press opened the menu"
    );
}

#[test]
fn a_right_press_replaces_the_menu_from_another_and_closes_the_other_panels() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::ToggleAbout);
    assert!(player.about_visible);

    let _ = right_press(&mut player, epoch, 0);

    assert!(
        !player.about_visible,
        "a right press left About open behind the menu"
    );
    assert!(player.browse_context_open);

    // A right press on another row moves the menu: it stays open and now names
    // the newly pressed row.
    let _ = right_press(&mut player, epoch, 2);
    assert!(player.browse_context_open);
    assert_eq!(player.songs.selected(), Some(2));

    // And the menu itself is one panel: opening Sort closes it.
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(
        !player.browse_context_open,
        "the Sort panel left the context menu open"
    );
    assert!(player.sort_menu_open);
}

#[test]
fn the_close_row_and_escape_close_the_menu_without_running_an_action() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let before = player.songs.selected();

    assert_message_schedules_no_work(&mut player, Message::CloseBrowseContext);

    assert!(
        !player.browse_context_open,
        "CloseBrowseContext left the menu open"
    );
    assert_eq!(
        player.songs.selected(),
        before,
        "closing the menu changed the selection"
    );
    assert!(!player.transient_panel_open());

    // Escape reaches the same closer through the shared transient-panel path.
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.transient_panel_open());
    assert_message_schedules_no_work(&mut player, Message::EscapePressed);
    assert!(!player.browse_context_open);
    assert_eq!(player.songs.selected(), before);

    // The remote dismiss closes the menu the remote open command re-opened;
    // no toggle command can close this panel.
    let view = player.current_view;
    let _ = update(
        &mut player,
        crate::ipc::Command::OpenBrowseContext.message(),
    );
    assert!(player.browse_context_open);
    assert_message_schedules_no_work(&mut player, crate::ipc::Command::Dismiss.message());
    assert!(!player.browse_context_open);
    assert_eq!(
        player.songs.selected(),
        before,
        "the remote dismiss changed the selection"
    );
    assert_eq!(player.current_view, view);
}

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

#[test]
fn row_move_rows_follow_the_selection_and_edges() {
    let expected = |up, down, top, bottom| {
        Some(handlers::browse::context::RowMoveActions {
            can_move_up: up,
            can_move_down: down,
            can_move_to_top: top,
            can_move_to_bottom: bottom,
        })
    };
    let row_move_actions =
        |player: &WinampPlayer| handlers::browse::context::row_move_actions(player);
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(5)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;

    assert_eq!(
        row_move_actions(&player),
        None,
        "a list with no selected row offers no move row"
    );
    // The to-edge rows are omitted when they would travel only the same one
    // place Move row up/down already covers.
    for (index, up, down, top, bottom) in [
        (0, false, true, false, true),
        (1, true, true, false, true),
        (2, true, true, true, true),
        (3, true, true, true, false),
        (4, true, false, true, false),
    ] {
        select(&mut player, epoch, index);
        assert_eq!(
            row_move_actions(&player),
            expected(up, down, top, bottom),
            "row {index} of five"
        );
    }

    select(&mut player, epoch, 2);
    player.songs.loading = true;
    assert_eq!(
        row_move_actions(&player),
        None,
        "a loading list offers no move row"
    );
    player.songs.loading = false;
    player.songs.error = Some("offline".to_string());
    assert_eq!(
        row_move_actions(&player),
        None,
        "a failed list offers no move row"
    );

    // A saved-list sentinel passes None for the row moves: its persistent
    // list moves keep the menu's only order vocabulary.
    let saved_list = Some(handlers::browse::context::SavedListActions {
        can_move_up: true,
        can_move_down: true,
        can_move_to_top: true,
        can_move_to_bottom: true,
    });
    let rows = handlers::browse::context::context_rows_for(
        &CurrentView::Playlists,
        saved_list,
        false,
        false,
        None,
    );
    for row in rows {
        assert!(
            !matches!(
                row.action,
                BrowseContextAction::MoveRowUp
                    | BrowseContextAction::MoveRowDown
                    | BrowseContextAction::MoveRowToTop
                    | BrowseContextAction::MoveRowToBottom
            ),
            "a saved-list sentinel drew {}",
            row.label
        );
    }
}

#[test]
fn choosing_a_move_row_moves_the_selected_row_like_the_chord() {
    let seeded = || {
        let (mut player, state) = test_player();
        let _ = update(&mut player, Message::AllSongsLoaded(numbered_songs(2)));
        let _ = update(&mut player, Message::SongsLoaded(numbered_songs(5)));
        player.current_view = CurrentView::Songs;
        player.search_active = true;
        player.search_query = "keep".to_string();
        state.blocking_lock().current_track = Some("song-2".to_string());
        (player, state)
    };
    let song_ids = |player: &WinampPlayer| {
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    };
    let all_song_ids = |player: &WinampPlayer| {
        player
            .all_songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    };
    let state_snapshot = |state: &Arc<Mutex<AppState>>| {
        let state = state.blocking_lock();
        (
            state.repeat,
            state.shuffle,
            state.manual_advance,
            state.current_track.clone(),
        )
    };

    for (action, message, expected) in [
        (
            BrowseContextAction::MoveRowUp,
            Message::MoveSelectedRowUp,
            "MoveSelectedRowUp",
        ),
        (
            BrowseContextAction::MoveRowDown,
            Message::MoveSelectedRowDown,
            "MoveSelectedRowDown",
        ),
        (
            BrowseContextAction::MoveRowToTop,
            Message::MoveSelectedRowToTop,
            "MoveSelectedRowToTop",
        ),
        (
            BrowseContextAction::MoveRowToBottom,
            Message::MoveSelectedRowToBottom,
            "MoveSelectedRowToBottom",
        ),
    ] {
        let (mut menu, menu_state) = seeded();
        let epoch = menu.songs.epoch;
        let all_songs_before = all_song_ids(&menu);
        let all_songs_epoch = menu.all_songs.epoch;
        let track_before = state_snapshot(&menu_state);

        let _ = right_press(&mut menu, epoch, 2);
        assert!(menu.browse_context_open, "{action:?} must open the menu");
        let _ = run_context_action(&mut menu, action, expected);

        let (mut chord, chord_state) = seeded();
        let chord_epoch = chord.songs.epoch;
        select(&mut chord, chord_epoch, 2);
        let _ = update(&mut chord, message);

        assert_eq!(song_ids(&menu), song_ids(&chord), "{action:?}");
        assert_eq!(menu.songs.selected(), chord.songs.selected(), "{action:?}");
        assert_eq!(menu.songs.epoch, chord.songs.epoch, "{action:?}");
        assert_eq!(menu.current_view, chord.current_view, "{action:?}");
        assert_eq!(menu.search_active, chord.search_active, "{action:?}");
        assert_eq!(menu.search_query, chord.search_query, "{action:?}");
        assert_eq!(all_song_ids(&menu), all_songs_before, "{action:?}");
        assert_eq!(menu.all_songs.epoch, all_songs_epoch, "{action:?}");
        assert_eq!(
            state_snapshot(&menu_state),
            track_before,
            "{action:?} changed playback or a transport setting"
        );
        assert_eq!(
            state_snapshot(&menu_state),
            state_snapshot(&chord_state),
            "{action:?} differs from its chord"
        );
    }
}

#[test]
fn an_add_to_list_row_closes_the_menu_and_opens_the_panel_for_the_right_clicked_song() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddToList,
        "AddToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add to list row left the menu open"
    );
    assert!(
        player.add_to_list_open,
        "an Add to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs.first().map(String::as_str),
        Some("song-2"),
        "the append target must be the right-clicked row's song, not the playing track"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add to list row must run the panel opener's focus work"
    );
}

#[test]
fn an_add_all_to_list_row_opens_the_panel_for_the_whole_showing_list() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddAllToList,
        "AddAllToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add all to list row left the menu open"
    );
    assert!(
        player.add_to_list_open,
        "an Add all to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-2", "song-3"],
        "the panel must carry every showing id in showing order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add all to list row must run the panel opener's focus work"
    );
}

#[test]
fn an_add_list_to_list_row_opens_the_panel_for_the_saved_lists_stored_ids() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Source".to_string(),
            song_ids: vec!["song-a".to_string(), "song-b".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Target".to_string(),
            song_ids: vec!["song-d".to_string()],
        },
    ];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    // The fetched library playlist is row 0, saved Source row 1, saved Target
    // row 2.
    let rows_before = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.browse_context_open);
    let songs_before: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let songs_epoch = player.songs.epoch;
    let playback_before = state.blocking_lock().current_track.clone();

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddListToList,
        "AddListToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add list to list row left the menu open"
    );
    assert_view(&player, CurrentView::Playlists);
    assert_eq!(
        player.playlists.selected(),
        Some(1),
        "the right-clicked saved list must stay selected"
    );
    assert_eq!(
        player.playlists.items, rows_before,
        "the Playlists rows must be unchanged"
    );
    assert!(
        player.add_to_list_open,
        "an Add list to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-a", "song-b"],
        "the panel must carry the saved list's ids in stored order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        songs_before,
        "the shared songs list must be unchanged"
    );
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(
        state.blocking_lock().current_track,
        playback_before,
        "opening the panel must not change playback"
    );
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add list to list row must run the panel opener's focus work"
    );
}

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
fn a_play_album_row_closes_the_menu_and_switches_to_songs() {
    let mut player = player_in_albums();
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::PlayAlbum,
        "PlayAlbumSelected",
    );

    assert!(
        !player.browse_context_open,
        "a Play album row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Album);
    // The album fetch replaces the songs list before its reply lands, so the
    // previous album's rows cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
}

#[test]
fn a_play_artist_row_closes_the_menu_and_switches_to_songs() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::PlayArtist,
        "PlayArtistSelected",
    );

    assert!(
        !player.browse_context_open,
        "a Play artist row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    // The artist fetch replaces the songs list before its reply lands, so the
    // previous songs cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
}

#[test]
fn an_add_artist_to_list_row_closes_the_menu_and_switches_to_songs() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::AddArtistToList,
        "AddArtistToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add artist to list row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Artist);
    // The artist fetch replaces the songs list before its reply lands, so the
    // previous songs cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
    assert!(!player.add_to_list_open);
}

#[test]
fn a_play_list_row_closes_the_menu_and_loads_the_playlists_songs() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    player.current_view = CurrentView::Playlists;
    let epoch = player.playlists.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let fetch = run_context_action(
        &mut player,
        BrowseContextAction::PlayList,
        "PlaySelectedPlaylist",
    );

    assert!(
        !player.browse_context_open,
        "a Play list row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Playlist);
    // The playlist fetch replaces the songs list before its reply lands, so
    // the previous list's rows cannot be shown or pressed.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);

    let reply = futures::executor::block_on(task_output(fetch, "load playlist songs"));
    let _play = update(&mut player, reply);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-4"],
    );
}

#[test]
fn a_play_group_row_closes_the_menu_and_switches_to_songs() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let _task = run_context_action(
        &mut player,
        BrowseContextAction::PlayGroup,
        "PlayGroupSelected",
    );

    assert!(
        !player.browse_context_open,
        "a Play genre row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Genre);
    let ids: Vec<&str> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.as_str())
        .collect();
    assert_eq!(ids, ["song-1", "song-3"]);
    assert!(!player.songs.loading);
}

#[test]
fn an_add_group_to_list_row_opens_the_panel_for_the_selected_groups_songs() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = right_press(&mut player, epoch, 0);
    let songs_before: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let songs_epoch = player.songs.epoch;
    let playback_before = state.blocking_lock().current_track.clone();

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddGroupToList,
        "AddGroupToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add genre to list row left the menu open"
    );
    assert_view(&player, CurrentView::Genres);
    assert_eq!(
        player.genres.selected(),
        Some(0),
        "the right-clicked group must stay selected"
    );
    assert!(
        player.add_to_list_open,
        "an Add genre to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-3"],
        "the panel must carry the group's ids in stored order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        songs_before,
        "the shared songs list must be unchanged"
    );
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(
        state.blocking_lock().current_track,
        playback_before,
        "opening the panel must not change playback"
    );
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add genre to list row must run the panel opener's focus work"
    );
}

#[test]
fn an_add_group_to_list_row_is_a_no_op_off_a_group_view_with_no_selection_or_with_no_songs() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    assert_no_task(update(&mut player, Message::AddGroupToListSelected));
    assert!(
        !player.add_to_list_open,
        "off a group view the row must open nothing"
    );

    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(stepping_songs())),
    );
    assert_eq!(player.genres.selected(), None);
    assert_no_task(update(&mut player, Message::AddGroupToListSelected));
    assert!(
        !player.add_to_list_open,
        "with no selected row the row must open nothing"
    );

    let _ = update(
        &mut player,
        Message::GenresLoaded(vec![Genre {
            name: "Empty".to_string(),
            songs: Vec::new(),
        }]),
    );
    let epoch = player.genres.epoch;
    let _ = right_press(&mut player, epoch, 0);
    assert_no_task(update(&mut player, Message::AddGroupToListSelected));
    assert!(
        !player.add_to_list_open,
        "a group with no songs must open nothing"
    );
}

#[test]
fn an_add_album_to_list_row_fetches_the_album_and_opens_the_panel_for_its_songs() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let fetch = run_context_action(
        &mut player,
        BrowseContextAction::AddAlbumToList,
        "AddAlbumToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add album to list row left the menu open"
    );
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Album);
    // The album fetch replaces the songs list before its reply lands, so the
    // previous album's rows cannot be shown or pressed, and the panel waits
    // for the album's own songs.
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
    assert!(!player.add_to_list_open);

    let reply = futures::executor::block_on(task_output(fetch, "load album songs"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::AlbumSongsToAddLoaded(_))
        ),
        "an Add album to list must fetch through the album append reply"
    );
    let focus = update(&mut player, reply);

    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
    assert!(
        player.add_to_list_open,
        "the album append reply must open the panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-2", "song-3"],
        "the panel must carry every album id in album order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(focus).is_some(),
        "opening the panel must run its focus work"
    );
    let state = state.blocking_lock();
    assert_eq!(
        state.current_track, None,
        "the append must not start a track"
    );
    assert!(!state.is_playing, "the append must not start playback");
}

#[test]
fn an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection() {
    // Off the album levels the message has no album row to fetch.
    let (mut player, state) = test_player();
    let _ = songs_view(&mut player);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];

    let task = update(&mut player, Message::AddAlbumToListSelected);

    assert_no_task(task);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_view(&player, CurrentView::Songs);
    assert_eq!(state.blocking_lock().current_track, None);

    // On an album level with no selected row there is no album to fetch.
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    assert_eq!(player.albums.selected(), None);

    let task = update(&mut player, Message::AddAlbumToListSelected);

    assert_no_task(task);
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_view(&player, CurrentView::Albums);
}

#[test]
fn a_remote_album_append_fetches_the_selected_album_without_changing_the_view() {
    for view in [
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
    ] {
        let (mut player, state) = test_player();
        player.saved_playlists = vec![crate::settings::SavedPlaylist {
            name: "Commute".to_string(),
            song_ids: Vec::new(),
        }];
        player.current_view = view;
        let list = album_list_mut(&mut player, &view);
        list.items = vec![sample_album()];
        let epoch = list.epoch;
        let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
        let before_view = player.current_view;
        let before_selection = album_list_mut(&mut player, &view).selected();
        assert_eq!(before_selection, Some(0), "the test must select a row");
        let before_rows: Vec<String> = album_list_mut(&mut player, &view)
            .items
            .iter()
            .map(|album| album.id.clone())
            .collect();
        let before_songs: Vec<String> = player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect();

        let task = update(
            &mut player,
            Message::AddAlbumToListRemote("commute".to_string()),
        );

        assert_eq!(
            player.current_view, before_view,
            "{view:?}: the view changed"
        );
        assert_eq!(
            album_list_mut(&mut player, &view).selected(),
            before_selection,
            "{view:?}: the selection changed"
        );
        assert_eq!(
            album_list_mut(&mut player, &view)
                .items
                .iter()
                .map(|album| album.id.clone())
                .collect::<Vec<_>>(),
            before_rows,
            "{view:?}: the showing rows changed"
        );
        assert_eq!(
            player
                .songs
                .items
                .iter()
                .map(|song| song.id.clone())
                .collect::<Vec<_>>(),
            before_songs,
            "{view:?}: the songs list changed"
        );
        assert!(!player.add_to_list_open, "{view:?}: the panel opened");
        assert_eq!(
            state.blocking_lock().current_track,
            None,
            "{view:?}: the command started playback"
        );

        let reply = futures::executor::block_on(task_output(task, "load album songs"));
        let Message::AlbumSongsToAddRemoteLoaded {
            name,
            session,
            songs,
        } = &reply
        else {
            panic!(
                "{view:?}: the command must fetch through the remote album reply, got {reply:?}"
            );
        };
        assert_eq!(
            name, "commute",
            "{view:?}: the reply names the requested list"
        );
        assert_eq!(
            session,
            &player.apple_music_service.session(),
            "{view:?}: the reply carries the session the fetch was issued under"
        );
        assert_ids(
            songs,
            |song| song.id.as_str(),
            &["song-1", "song-2", "song-3"],
        );
        assert!(
            !player.add_to_list_open,
            "{view:?}: the reply opened the panel"
        );
    }
}

#[test]
fn a_remote_artist_append_fetches_the_selected_artist_without_changing_the_view() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let before_rows: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|artist| artist.id.clone())
        .collect();
    assert_eq!(
        player.artists.selected(),
        Some(0),
        "the test must select a row"
    );
    assert!(player.songs.items.is_empty());

    let task = update(
        &mut player,
        Message::AddArtistToListRemote("morning drive".to_string()),
    );

    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "the command changed the view"
    );
    assert_eq!(
        player.artists.selected(),
        Some(0),
        "the command changed the selection"
    );
    assert_eq!(
        player
            .artists
            .items
            .iter()
            .map(|artist| artist.id.clone())
            .collect::<Vec<_>>(),
        before_rows,
        "the showing rows changed"
    );
    assert!(
        player.songs.items.is_empty(),
        "the command stored songs in the songs list"
    );
    assert!(
        !player.songs.loading,
        "the command marked the songs list loading"
    );
    assert!(!player.add_to_list_open, "the panel opened");
    assert_eq!(
        state.blocking_lock().current_track,
        None,
        "the command started playback"
    );

    let reply = futures::executor::block_on(task_output(task, "load artist songs"));
    let Message::ArtistSongsToAddRemoteLoaded {
        name,
        session,
        songs,
    } = &reply
    else {
        panic!("the command must fetch through the remote artist reply, got {reply:?}");
    };
    assert_eq!(name, "morning drive", "the reply names the requested list");
    assert_eq!(
        session,
        &player.apple_music_service.session(),
        "the reply carries the session the fetch was issued under"
    );
    // artist-1's two albums in library order: album-1's three songs, then
    // album-2's one.
    assert_ids(
        songs,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3", "song-4"],
    );
    assert!(!player.add_to_list_open, "the reply opened the panel");
}

/// A signed-in player over a REST transport whose every request fails, so a
/// remote append's fetch reaches its failure arm instead of the sample
/// library's answer.
fn signed_in_failing_player() -> (WinampPlayer, StubTransport) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::failing("library lookup down");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (WinampPlayer::new(state, service), stub)
}

// A failed remote album append used to map its error to an empty song list, so
// the command was indistinguishable from an album with no songs and nothing
// reached stderr. The failure must instead come back as the explicit
// `RemoteSongsToAddFailed` reply naming the list, the album, and the cause,
// while still appending nothing.
#[test]
fn a_failed_remote_album_append_fetch_is_reported_not_an_empty_album() {
    let (mut player, stub) = signed_in_failing_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(
        &mut player,
        Message::AddAlbumToListRemote("Commute".to_string()),
    );
    let reply = futures::executor::block_on(task_output(task, "fetch the remote album append"));
    let Message::RemoteSongsToAddFailed { report } = &reply else {
        panic!("a failed append fetch must report, not look like an empty album: {reply:?}");
    };
    assert!(
        !stub.calls().is_empty(),
        "the command must attempt the album fetch"
    );
    assert!(
        report.contains("Commute")
            && report.contains("album-1")
            && report.contains("library lookup down"),
        "the report must name the saved list, the album, and the cause: {report}"
    );
    assert!(
        player.saved_playlists[0].song_ids.is_empty(),
        "a failed fetch must append nothing"
    );
    assert!(!player.add_to_list_open, "the reply opened the panel");
}

// The artist twin: a failed artist fetch must not look like an artist whose
// albums hold no songs.
#[test]
fn a_failed_remote_artist_append_fetch_is_reported_not_an_empty_artist() {
    let (mut player, stub) = signed_in_failing_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(
        &mut player,
        Message::AddArtistToListRemote("morning drive".to_string()),
    );
    let reply = futures::executor::block_on(task_output(task, "fetch the remote artist append"));
    let Message::RemoteSongsToAddFailed { report } = &reply else {
        panic!("a failed append fetch must report, not look like an empty artist: {reply:?}");
    };
    assert!(
        !stub.calls().is_empty(),
        "the command must attempt the artist fetch"
    );
    assert!(
        report.contains("morning drive")
            && report.contains("artist-1")
            && report.contains("library lookup down"),
        "the report must name the saved list, the artist, and the cause: {report}"
    );
    assert!(
        player.saved_playlists[0].song_ids.is_empty(),
        "a failed fetch must append nothing"
    );
    assert!(!player.add_to_list_open, "the reply opened the panel");
}

// The two failure tests above drive a returned error through the real fetch.
// The fetch is also bounded by `FETCH_TIMEOUT`, and the timeout arm must
// report through `RemoteSongsToAddFailed` too rather than load an empty song
// list, which is the indistinguishable-from-no-songs failure the reply
// exists to prevent. Waiting out the real 30-second bound is not a unit test,
// so this pins the shared mapping the album and artist commands both use:
// a returned error and a timeout each build the failure reply naming the
// context, the timeout one naming its bound.
#[test]
fn a_remote_songs_to_add_reply_maps_an_error_and_a_timeout_to_the_report() {
    use crate::apple_music::AppleMusicError;
    use crate::ui::handlers::browse::selection::remote_songs_to_add_reply;

    fn loaded(songs: Vec<Song>) -> Message {
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session: None,
            songs,
        }
    }

    let context = "adding album \"First Record\" (id \"album-1\") songs to saved list \"Commute\"";

    match remote_songs_to_add_reply(context, Some(Ok(vec![sample_song()])), loaded) {
        Message::AlbumSongsToAddRemoteLoaded {
            name,
            session,
            songs,
        } => {
            assert_eq!(name, "Commute");
            assert!(session.is_none());
            assert_eq!(songs.len(), 1);
            assert_eq!(songs[0].id, "song-1");
        }
        other => panic!("a successful fetch must reply with the songs, got {other:?}"),
    }

    match remote_songs_to_add_reply(
        context,
        Some(Err(AppleMusicError::new("library lookup down"))),
        loaded,
    ) {
        Message::RemoteSongsToAddFailed { report } => assert_eq!(
            report,
            "music-library fetch failed (adding album \"First Record\" (id \"album-1\") songs to saved list \"Commute\"): library lookup down"
        ),
        other => panic!("a failed fetch must report its cause, got {other:?}"),
    }

    match remote_songs_to_add_reply(context, None, loaded) {
        Message::RemoteSongsToAddFailed { report } => assert_eq!(
            report,
            "music-library fetch failed (adding album \"First Record\" (id \"album-1\") songs to saved list \"Commute\"); timed out after 30s"
        ),
        other => panic!("a timed-out fetch must report, not load an empty list, got {other:?}"),
    }
}

#[test]
fn a_remote_album_append_is_a_no_op_off_the_album_levels_with_no_row_or_an_unknown_name() {
    // Off the album levels there is no album row to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    let _ = songs_view(&mut player);

    assert_no_task(update(
        &mut player,
        Message::AddAlbumToListRemote("Commute".to_string()),
    ));

    // On an album level with no selected row there is no album to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    assert_eq!(player.albums.selected(), None);

    assert_no_task(update(
        &mut player,
        Message::AddAlbumToListRemote("Commute".to_string()),
    ));

    // An unknown name is rejected before the album fetch is issued.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![sample_album()];
    let epoch = player.albums.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    assert_no_task(update(
        &mut player,
        Message::AddAlbumToListRemote("No Such List".to_string()),
    ));
    assert_eq!(player.current_view, CurrentView::Albums);
    assert_eq!(player.albums.selected(), Some(0));
}

#[test]
fn a_remote_artist_append_is_a_no_op_off_artists_with_no_row_or_an_unknown_name() {
    // Off Artists there is no artist row to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    let _ = songs_view(&mut player);

    assert_no_task(update(
        &mut player,
        Message::AddArtistToListRemote("Morning Drive".to_string()),
    ));

    // On Artists with no selected row there is no artist to fetch.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    assert_eq!(player.artists.selected(), None);

    assert_no_task(update(
        &mut player,
        Message::AddArtistToListRemote("Morning Drive".to_string()),
    ));

    // An unknown name is rejected before the artist fetch is issued.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: Vec::new(),
    }];
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![sample_artist()];
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    assert_no_task(update(
        &mut player,
        Message::AddArtistToListRemote("No Such List".to_string()),
    ));
    assert_eq!(player.current_view, CurrentView::Artists);
    assert_eq!(player.artists.selected(), Some(0));
}

#[test]
fn an_album_append_reply_after_back_or_another_view_opens_no_panel() {
    // A reply that lands after Back or another view replaced the Songs view is
    // dropped even though the songs list still holds its generation.
    let (mut player, _state) = test_player();
    player.songs.items = stepping_songs();
    let issued = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Artists;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued,
            session: 0,
            reply: Box::new(Message::AlbumSongsToAddLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert!(!player.add_to_list_open, "a late reply must open no panel");
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );

    // A newer request for the same list supersedes the reply even while the
    // Songs view is still showing: the stale reply stores nothing.
    let (mut player, _state) = test_player();
    player.songs.items = stepping_songs();
    let stale = player.songs.begin_fetch().issued();
    let _current = player.songs.begin_fetch().issued();
    player.current_view = CurrentView::Songs;

    let task = update(
        &mut player,
        Message::BrowseReply {
            issued: stale,
            session: 0,
            reply: Box::new(Message::AlbumSongsToAddLoaded(second_album_songs())),
        },
    );

    assert_no_task(task);
    assert!(!player.add_to_list_open, "a stale reply must open no panel");
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-1", "song-2", "song-3"],
    );
}

#[test]
fn an_open_row_plays_the_selected_song_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(&mut player, BrowseContextAction::Open, "OpenSelected");

    assert!(
        !player.browse_context_open,
        "an Open row left the menu open"
    );
    // The same message the Open button and a double-click reach: the songs
    // level's open action is the track selection for the selected row.
    assert_track_selected(task, epoch, 1);
}

#[test]
fn a_file_info_row_opens_the_panel_for_the_right_clicked_song_and_closes_the_menu() {
    let (mut player, state) = test_player();
    let epoch = songs_view(&mut player);
    // A different track is already playing: File info must name the row the
    // menu was opened on, not the current track, and playback must not move.
    seed_current_title(&mut player, &state, "Playing");
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(&mut player, BrowseContextAction::FileInfo, "ToggleFileInfo");

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "a File info row left the menu open"
    );
    assert!(
        player.file_info_visible,
        "a File info row must open the File info panel"
    );
    let (track, format) = player.file_info_track().expect("the row resolves");
    assert_eq!(track.title, "Two");
    assert_eq!(track.artist, "The Sample Band");
    assert_eq!(format, None);
    // The right press only selected the row, and the row action only toggled
    // the panel: playback and the showing view stay as they were.
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(player.current_view, CurrentView::Songs);
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1"),
        "a File info row changed the current track",
    );
}

#[test]
fn a_remove_row_drops_the_selected_song_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::Remove,
        "RemoveSelectedBrowse",
    );

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "a Remove row left the menu open"
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-1", "song-3"],
        "the Remove row must drop the selected row",
    );
}

#[test]
fn a_clear_row_empties_the_showing_songs_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 0);

    let task = run_context_action(&mut player, BrowseContextAction::Clear, "RemoveAllBrowse");

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "a Clear row left the menu open"
    );
    assert!(
        player.songs.items.is_empty(),
        "the Clear row left rows behind"
    );
    // One-shot like the Clear button: the epoch bump rejects the press rendered
    // before the clear.
    assert_eq!(player.songs.epoch, epoch.wrapping_add(1));
    assert_eq!(player.current_view, CurrentView::Songs);
}

#[test]
fn a_remove_duplicates_row_dedupes_the_songs_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![
            stepping_songs()[0].clone(),
            stepping_songs()[1].clone(),
            stepping_songs()[0].clone(),
        ]),
    );
    let epoch = player.songs.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::RemoveDuplicates,
        "RemoveDuplicatesBrowse",
    );

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "a Remove duplicates row left the menu open"
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-1", "song-2"],
        "the Remove duplicates row must keep only the first copy",
    );
    // One-shot like the Clear button: the epoch bump rejects a press rendered
    // before the dedupe.
    assert_ne!(player.songs.epoch, epoch);
    assert_eq!(player.songs.selected(), None);
}

#[test]
fn a_sort_row_closes_the_menu_and_opens_the_sort_panel() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 0);

    let task = run_context_action(&mut player, BrowseContextAction::Sort, "ToggleSortMenu");

    assert_no_task(task);
    assert!(!player.browse_context_open, "a Sort row left the menu open");
    assert!(
        player.sort_menu_open,
        "a Sort row must open the Sort panel over the same list"
    );
    // Sorting itself is still the panel's rows' job: the showing order and the
    // epoch are untouched.
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-1", "song-2", "song-3"],
        "the Sort row reordered rows itself",
    );
    assert_eq!(player.songs.epoch, epoch);
}

#[test]
fn a_save_list_row_closes_the_menu_and_opens_the_naming_panel() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 0);

    let task = run_context_action(&mut player, BrowseContextAction::SaveList, "ToggleSaveList");

    assert!(
        !player.browse_context_open,
        "a Save list row left the menu open"
    );
    assert!(
        player.save_list_open,
        "a Save list row must open the naming panel"
    );
    // The panel opening focuses its name box, so the task is the panel's own
    // focus work rather than nothing.
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Save list row must run the panel opener's focus work"
    );
    assert_eq!(player.save_list_name, "");
}

#[test]
fn a_save_list_row_opens_on_the_flat_song_lists() {
    for view in [CurrentView::AllSongs, CurrentView::RecentlyPlayed] {
        let (mut player, _state) = test_player();
        let epoch = flat_songs_view(&mut player, &view);
        let _ = right_press(&mut player, epoch, 0);

        let task = run_context_action(&mut player, BrowseContextAction::SaveList, "ToggleSaveList");

        assert!(
            !player.browse_context_open,
            "a {view:?} Save list row left the menu open"
        );
        assert!(
            player.save_list_open,
            "a {view:?} Save list row must open the naming panel"
        );
        assert_eq!(player.save_list_name, "", "{view:?}");
        assert!(
            iced_runtime::task::into_stream(task).is_some(),
            "a {view:?} Save list row must run the panel opener's focus work"
        );
    }
}

#[test]
fn a_save_list_row_is_a_noop_where_the_button_is_one() {
    let (mut player, _state) = test_player();
    // A loading songs list: `can_save_showing_list` refuses, like the button.
    player.current_view = CurrentView::Songs;
    player.songs.loading = true;
    let epoch = player.songs.epoch;
    let _ = right_press(&mut player, epoch, 0);

    let task = run_context_action(&mut player, BrowseContextAction::SaveList, "ToggleSaveList");

    assert_no_task(task);
    assert!(
        !player.save_list_open,
        "a Save list row opened the panel over a loading list"
    );
    assert!(!player.browse_context_open);
}

#[test]
fn a_reload_row_closes_the_menu_and_refetches() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 0);

    let task = run_context_action(&mut player, BrowseContextAction::Reload, "ReloadLibrary");

    assert!(
        !player.browse_context_open,
        "a Reload row left the menu open"
    );
    // Reload's own contract (it refetches the artists list and returns to the
    // Artists level) is pinned in the browse list tests; here the menu must
    // schedule that work rather than swallow it.
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "a Reload row must schedule the refetch"
    );
    assert_eq!(player.current_view, CurrentView::Artists);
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

#[test]
fn a_menu_row_on_a_closed_menu_still_runs_its_action() {
    // The menu rows map to the browse buttons' messages, whose arms are not
    // gated on the menu being open. A row only ever arrives from the drawn
    // menu, so this pins that the action handler adds no extra gate: Remove
    // behaves exactly as the Remove button does with no menu open.
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    assert!(!player.browse_context_open);

    let _ = run_context_action(
        &mut player,
        BrowseContextAction::Remove,
        "RemoveSelectedBrowse",
    );

    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-2", "song-3"],
        "Remove outside the menu must match the Remove button",
    );
}

#[test]
fn a_right_press_on_a_song_row_publishes_its_epoch_and_position() {
    // The acceptance case from the row's own widget: the right press reaches
    // the update loop with the row's list epoch and position, exactly like the
    // left press's SelectRow, and a left press still works beside it.
    let (mut player, _state) = player_stepping_from(None);
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    assert!(player.songs.items.len() >= 2, "need at least two rows");

    let capture = captured_root_view_text_bounds(&player);
    let second_row = capture.find("2. ");
    let messages = root_right_press_messages(&player, second_row);
    let contexts: Vec<String> = messages
        .iter()
        .filter(|message| matches!(message, Message::BrowseRowContext { .. }))
        .map(|message| format!("{message:?}"))
        .collect();
    assert_eq!(
        contexts,
        vec![format!("BrowseRowContext {{ epoch: {epoch}, index: 1 }}")],
        "a right press on the second row must publish one press naming it",
    );

    // The MouseArea wrapping must not swallow the left press: selection still
    // reaches the update loop.
    let left = layout_capture::publish_at(
        view(&player),
        &mut layout_capture::headless_renderer(),
        &[
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Left,
            )),
        ],
        iced::Point::new(second_row.center_x(), second_row.center_y()),
    );
    let selects: Vec<&Message> = left
        .iter()
        .filter(|message| matches!(message, Message::SelectRow { .. }))
        .collect();
    assert_eq!(
        selects.len(),
        1,
        "a left press on the row must still publish one SelectRow: {left:?}"
    );

    // A right press outside the browse rows — over the title bar's wordmark,
    // above the list — publishes no context press.
    let above = root_right_press_messages(&player, capture.find("NOSTALGIA"));
    assert!(
        !above
            .iter()
            .any(|message| matches!(message, Message::BrowseRowContext { .. })),
        "a right press outside the browse rows published a context press: {above:?}"
    );
}

#[test]
fn a_right_press_works_on_every_browse_level() {
    // The selection arm covers all eleven lists; a right press must reach the
    // same list the showing view renders on each of them.
    for view in BROWSE_VIEWS {
        let (mut player, _state) = test_player();
        let epoch = match &view {
            CurrentView::Artists => {
                player.artists.items = vec![sample_artist()];
                player.artists.epoch
            }
            CurrentView::Albums => {
                player.albums.items = vec![sample_album()];
                player.albums.epoch
            }
            CurrentView::Songs => {
                player.songs.items = vec![sample_song()];
                player.songs.epoch
            }
            CurrentView::AllSongs => {
                player.all_songs.items = vec![sample_song()];
                player.all_songs.epoch
            }
            CurrentView::AllAlbums => {
                player.all_albums.items = vec![sample_album()];
                player.all_albums.epoch
            }
            CurrentView::RecentlyAdded => {
                player.recently_added.items = vec![sample_album()];
                player.recently_added.epoch
            }
            CurrentView::RecentlyPlayed => {
                player.recently_played.items = vec![sample_song()];
                player.recently_played.epoch
            }
            CurrentView::Playlists => {
                player.playlists.items = vec![sample_playlist()];
                player.playlists.epoch
            }
            CurrentView::Genres => {
                player.genres.items = vec![Genre {
                    name: "rock".to_string(),
                    songs: Vec::new(),
                }];
                player.genres.epoch
            }
            CurrentView::Years => {
                player.years.items = vec![Year {
                    name: "2001".to_string(),
                    songs: Vec::new(),
                }];
                player.years.epoch
            }
            CurrentView::Composers => {
                player.composers.items = vec![Composer {
                    name: "Amy".to_string(),
                    songs: Vec::new(),
                }];
                player.composers.epoch
            }
        };
        player.current_view = view;

        let task = right_press(&mut player, epoch, 0);

        assert_no_task(task);
        let selected = match &player.current_view {
            CurrentView::Artists => player.artists.selected(),
            CurrentView::Albums => player.albums.selected(),
            CurrentView::Songs => player.songs.selected(),
            CurrentView::AllSongs => player.all_songs.selected(),
            CurrentView::AllAlbums => player.all_albums.selected(),
            CurrentView::RecentlyAdded => player.recently_added.selected(),
            CurrentView::RecentlyPlayed => player.recently_played.selected(),
            CurrentView::Playlists => player.playlists.selected(),
            CurrentView::Genres => player.genres.selected(),
            CurrentView::Years => player.years.selected(),
            CurrentView::Composers => player.composers.selected(),
        };
        assert_eq!(
            selected,
            Some(0),
            "a right press on a {:?} row must select it",
            player.current_view
        );
        assert!(
            player.browse_context_open,
            "a right press on a {:?} row must open the menu",
            player.current_view
        );
    }

    // Open on a level routes to that level's action, not the song one.
    let (mut player, _state) = test_player();
    let epoch = artists_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let task = run_context_action(&mut player, BrowseContextAction::Open, "OpenSelected");
    assert!(!player.browse_context_open);
    let output = futures::executor::block_on(task_output(task, "artist open"));
    assert!(
        matches!(output, Message::ArtistSelected { epoch: e, index: 1 } if e == epoch),
        "an artist Open row must dispatch the artist action: {output:?}",
    );
}

#[test]
fn a_right_press_on_a_failed_or_empty_list_opens_no_menu() {
    // A list with no rows draws no row button, so this is the defensive case:
    // an index-carrying press cannot name a row, and the menu never opens over
    // nothing.
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    player.songs.loading = false;
    player.songs.fail("no albums".to_string());
    let epoch = player.songs.epoch;

    let task = right_press(&mut player, epoch, 0);

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "a right press over a failed list opened the menu"
    );
}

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
        crate::ipc::Command::OpenBrowseContext.message(),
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
