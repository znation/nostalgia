//! The browse context menu's `Add to list` row and its `ADD TO LIST` panel:
//! capturing the right-clicked song, appending it to a saved list by name, the
//! refusals, and the panel's open/close state.

use super::*;

/// A saved-list fixture in stored order.
fn saved(name: &str, ids: &[&str]) -> crate::settings::SavedPlaylist {
    crate::settings::SavedPlaylist {
        name: name.to_string(),
        song_ids: ids.iter().map(|id| (*id).to_string()).collect(),
    }
}

/// A player showing three loaded song rows on `Songs` with row `index`
/// selected, the shape the context menu's `Add to list` row acts on.
fn songs_player_with_selection(index: usize) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![
        saved("Commute", &["song-a", "song-b"]),
        saved("Mid", &["song-c"]),
        saved("Evening", &["song-d"]),
    ];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index });
    (player, state)
}

#[test]
fn the_add_to_list_row_opens_the_panel_for_the_selected_song() {
    let (mut player, _state) = songs_player_with_selection(1);
    // Another transient panel is open; the append opener must replace it.
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);
    assert!(!player.browse_context_open);

    let task = update(&mut player, Message::AddToListSelected);

    assert!(player.add_to_list_open, "the panel must open");
    assert_eq!(
        player.add_to_list_song.as_deref(),
        Some("song-1"),
        "the target must be the selected row's song"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(!player.browse_context_open, "the menu must be closed");
    assert!(!player.sort_menu_open, "another panel must be closed");
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "opening must focus and select the name box"
    );
}

#[test]
fn add_to_list_selected_is_a_noop_on_other_views_or_without_a_selection() {
    // No selection on the Songs level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let task = update(&mut player, Message::AddToListSelected);
    assert_no_task(task);
    assert!(!player.add_to_list_open, "no selection opened the panel");

    // A selected row on a non-song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![Artist {
            id: "artist-1".to_string(),
            name: "Alpha".to_string(),
            album_count: 1,
        }]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    assert_eq!(player.artists.selected(), Some(0));
    let task = update(&mut player, Message::AddToListSelected);
    assert_no_task(task);
    assert!(
        !player.add_to_list_open,
        "a non-song view opened the append panel"
    );
}

#[test]
fn add_to_list_submitted_appends_the_id_keeping_name_and_order() {
    let (mut player, _state) = songs_player_with_selection(2);
    let before = player.saved_playlists.clone();
    let _ = update(&mut player, Message::AddToListSelected);

    let _ = update(
        &mut player,
        Message::AddToListNameChanged("  mid  ".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(player.add_to_list_song, None, "the target must clear");
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player.saved_playlists.len(),
        3,
        "a list was added or removed"
    );
    assert_eq!(player.saved_playlists[0], before[0], "another list changed");
    assert_eq!(player.saved_playlists[2], before[2], "another list changed");
    let target = &player.saved_playlists[1];
    assert_eq!(target.name, "Mid", "the stored name must not change");
    assert_eq!(
        target.song_ids,
        ["song-c", "song-2"],
        "the id must append last, keeping earlier ids in order"
    );
}

#[test]
fn add_to_list_submitted_appends_a_second_copy_of_an_existing_id() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-0".to_string(), "song-c".to_string()];
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mid".to_string()),
    );

    let _ = update(&mut player, Message::AddToListSubmitted);

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-0", "song-c", "song-0"],
        "a duplicate id must append a second copy"
    );
}

#[test]
fn add_to_list_submitted_refuses_blank_colon_line_break_and_unknown_names() {
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();
    let _ = update(&mut player, Message::AddToListSelected);
    let target = player.add_to_list_song.clone();

    for (input, note) in [
        ("", crate::ui::naming::EMPTY_NAME_NOTE),
        ("Mid:Drive", crate::ui::naming::COLON_NAME_NOTE),
        ("Mid\nDrive", crate::ui::naming::LINE_BREAK_NAME_NOTE),
        ("No Such List", crate::ui::views::SAVE_LIST_NO_SUCH_NOTE),
    ] {
        let _ = update(
            &mut player,
            Message::AddToListNameChanged(input.to_string()),
        );
        let task = update(&mut player, Message::AddToListSubmitted);
        assert_no_task(task);
        assert!(player.add_to_list_open, "{input:?} closed the panel");
        assert_eq!(player.add_to_list_note, Some(note), "{input:?}");
        assert_eq!(
            player.add_to_list_song, target,
            "{input:?} changed the captured song"
        );
        assert_eq!(
            player.saved_playlists, before,
            "{input:?} changed a saved list"
        );
    }
}

#[test]
fn add_to_list_submitted_is_a_noop_with_the_panel_closed_or_no_target() {
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();

    // The panel closed: the same name that would append does nothing.
    player.add_to_list_name = "Mid".to_string();
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, before);
    assert!(!player.add_to_list_open);

    // The panel open but with no captured song id.
    player.add_to_list_open = true;
    player.add_to_list_song = None;
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, before);
}

#[test]
fn closing_the_panel_clears_its_song_name_and_note() {
    let (mut player, _state) = songs_player_with_selection(1);
    let _ = update(&mut player, Message::AddToListSelected);
    player.add_to_list_name = "Mid".to_string();
    player.add_to_list_note = Some(crate::ui::naming::EMPTY_NAME_NOTE);
    assert!(player.add_to_list_song.is_some());

    let task = update(&mut player, Message::CloseAddToList);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(player.add_to_list_song, None);
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
}
