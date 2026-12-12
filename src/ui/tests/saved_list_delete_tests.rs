//! Deleting saved lists from the Save list panel and the Playlists context menu.

use super::*;

#[test]
fn delete_list_submitted_removes_the_named_saved_list() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Morning Drive".to_string(),
            song_ids: vec!["song-1".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Evening Drive".to_string(),
            song_ids: vec!["song-2".to_string(), "song-3".to_string()],
        },
    ];
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.1".to_string()),
        ("Evening Drive".to_string(), "p.2".to_string()),
    ]);
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("  MORNING drive ".to_string()),
    );

    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.saved_playlists.len(), 1);
    let kept = &player.saved_playlists[0];
    assert_eq!(kept.name, "Evening Drive");
    assert_eq!(
        kept.song_ids,
        vec!["song-2".to_string(), "song-3".to_string()]
    );
    // The deleted list's remote id goes with it; the survivor's stays.
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Evening Drive".to_string(), "p.2".to_string())])
    );
}

// The Playlists context menu's `Delete list` row removes the selected saved
// list and its sentinel row in place, leaving the library row, the other
// saved list, its ids, and its row order untouched; the selection goes with
// the row and the view stays Playlists.
#[test]
fn delete_selected_saved_list_removes_the_row_and_the_saved_entry() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.1".to_string()),
        ("Evening Drive".to_string(), "p.2".to_string()),
    ]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });
    let library_row = player.playlists.items[0].clone();
    let first_saved_row = player.playlists.items[1].clone();

    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-1".to_string()]
    );
    assert_eq!(player.playlists.items, vec![library_row, first_saved_row]);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Morning Drive");
    assert!(player.playlists.selected().is_none());
    assert_eq!(player.current_view, CurrentView::Playlists);
    // The deleted list's remote id goes with it.
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())])
    );
}

// The context row is a no-op with no selection, on a library playlist row
// (the library is read-only), and while another view is showing.
#[test]
fn delete_selected_saved_list_is_a_noop_off_the_playlists_view_or_without_a_saved_selection() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let saved = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();

    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);
}

// Deleting refuses inline and removes nothing: an empty box keeps the panel
// open with `Type a name`, a colon shows `Use it without a colon`, a pasted
// line break shows `Use one line`, and a name no saved list carries shows
// `No such playlist` with the panel staying open and the typed name kept.
#[test]
fn delete_list_submitted_refuses_blank_colon_line_break_and_unknown_names() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    let _ = update(&mut player, Message::ToggleSaveList);

    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::EMPTY_NAME_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("A:name".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::COLON_NAME_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning\nDrive".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::LINE_BREAK_NAME_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Nocturne".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(
        player.save_list_open,
        "an unknown name must keep the panel open"
    );
    assert_eq!(player.save_list_note, Some(views::SAVE_LIST_NO_SUCH_NOTE));
    assert_eq!(player.save_list_name, "Nocturne");
    assert_eq!(
        player.saved_playlists[0].name, "Morning Drive",
        "an unknown name must remove nothing"
    );
}

// A closed panel ignores a delete: nothing is removed and the flag stays
// closed.
#[test]
fn delete_list_submitted_is_a_noop_with_the_panel_closed() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.save_list_name = "Morning Drive".to_string();
    player.save_list_open = false;

    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
}

// Deleting the saved list whose songs are currently showing touches only
// the saved list: the showing rows, the playing track, and the view stay
// exactly as they were, like a removed preset's applied curve.
#[test]
fn deleting_the_showing_saved_list_leaves_the_showing_rows_untouched() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: numbered_songs(2).iter().map(|s| s.id.clone()).collect(),
    }];
    let showing_ids: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );

    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert!(player.saved_playlists.is_empty());
    assert!(player.current_view == CurrentView::Songs);
    let still_showing: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    assert_eq!(still_showing, showing_ids, "the showing rows must stay");
}
