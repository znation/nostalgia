//! The browse context menu's rows that dispatch an action and close the menu:
//! Open, File info, Remove, Clear, Remove duplicates, Sort, Save list, and
//! Reload.

use super::super::message::BrowseContextAction;
use super::browse_context_tests::{right_press, run_context_action, songs_view};
use super::*;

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
