//! Which move-row entries the context menu offers and that choosing one
//! matches its Alt chord.

use super::super::message::BrowseContextAction;
use super::browse_context_tests::{right_press, run_context_action};
use super::*;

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
