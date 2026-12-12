//! Renaming saved lists from the Playlists row, the naming panel, and the remote command.

use super::*;

// The Playlists context menu's `Rename list` row opens the shared naming panel
// in rename mode: the box holds the selected saved list's exact stored name
// and the panel records that name as its target. No selection, a library
// playlist row, and another view open nothing.
#[test]
fn rename_list_selected_prefills_the_panel_with_the_rows_name() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::RenameSelectedSavedList);

    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "Morning Drive");
    assert_eq!(player.rename_list_target, Some("Morning Drive".to_string()));
    assert_eq!(player.save_list_note, None);

    // No selection: nothing opens.
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);

    // A library playlist row is not a saved list.
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);

    // The saved row selected, but another view showing.
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);
}

// Renaming commits in place: the target keeps its position and song ids, the
// showing sentinel row takes the new name, the library row and every other
// saved list stay untouched, and the panel closes with the target cleared.
#[test]
fn rename_list_submitted_renames_in_place_keeping_ids_and_order() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-a".to_string(), "song-b".to_string()];
    player.saved_playlists[1].song_ids = vec!["song-c".to_string()];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let library_row = player.playlists.items[0].clone();
    let evening_row = player.playlists.items[2].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );

    let task = update(&mut player, Message::RenameListSubmitted);
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-a".to_string(), "song-b".to_string()]
    );
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(
        player.saved_playlists[1].song_ids,
        vec!["song-c".to_string()]
    );
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert_eq!(player.playlists.items[2], evening_row);
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
    assert_eq!(player.current_view, CurrentView::Playlists);
    // The remote id follows the list to its new stored name.
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.1".to_string())])
    );
}

// Renaming a list to its own name in another casing is accepted, stores the
// new casing, and creates no second entry.
#[test]
fn rename_list_submitted_changes_only_its_own_name_case() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("MORNING DRIVE".to_string()),
    );
    let _ = update(&mut player, Message::RenameListSubmitted);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "MORNING DRIVE");
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(player.playlists.items[1].name, "MORNING DRIVE");
}

// Renaming refuses inline and changes nothing: an empty box, a colon name, a
// pasted line break, and a name another saved list already carries each keep
// the panel open with their note and leave the saved lists, rows, and target
// as they were.
#[test]
fn rename_list_submitted_refuses_blank_colon_line_break_and_taken_names() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    let saved = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);

    for (name, note) in [
        ("", crate::ui::naming::EMPTY_NAME_NOTE),
        ("A:name", crate::ui::naming::COLON_NAME_NOTE),
        ("Morning\nDrive", crate::ui::naming::LINE_BREAK_NAME_NOTE),
        ("Evening Drive", views::SAVE_LIST_TAKEN_NAME_NOTE),
    ] {
        let _ = update(&mut player, Message::SaveListNameChanged(name.to_string()));
        let task = update(&mut player, Message::RenameListSubmitted);
        assert_no_task(task);
        assert!(player.save_list_open, "{name:?} must keep the panel open");
        assert_eq!(player.save_list_note, Some(note), "{name:?}");
        assert_eq!(
            player.saved_playlists, saved,
            "{name:?} must change nothing"
        );
        assert_eq!(player.playlists.items, rows, "{name:?} must change no row");
        assert_eq!(
            player.rename_list_target,
            Some("Morning Drive".to_string()),
            "{name:?} must keep the target"
        );
    }
}

// A closed panel ignores a rename submit, and a target whose saved list has
// disappeared closes the panel and changes nothing.
#[test]
fn rename_list_submitted_is_a_noop_with_the_panel_closed_or_a_stale_target() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let rows = player.playlists.items.clone();
    player.save_list_name = "Renamed".to_string();
    assert!(!player.save_list_open);
    let task = update(&mut player, Message::RenameListSubmitted);
    assert_no_task(task);
    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(player.playlists.items, rows);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(player.save_list_open);
    player.saved_playlists.clear();
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Renamed".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);
    assert_no_task(task);
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
    assert!(player.saved_playlists.is_empty());
    assert_eq!(player.playlists.items, rows);
}

// The remote `rename-list` command renames the selected saved list directly:
// the list keeps its stored position and song ids, its sentinel row and
// recorded remote id take the trimmed new name, and the selection and view
// stay put. No panel opens, and its state is left untouched.
#[test]
fn rename_selected_saved_list_renames_in_place_without_the_panel() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-a".to_string(), "song-b".to_string()];
    player.saved_playlists[1].song_ids = vec!["song-c".to_string()];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let library_row = player.playlists.items[0].clone();
    let evening_row = player.playlists.items[2].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("  Commute  ".to_string()),
    );
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-a".to_string(), "song-b".to_string()]
    );
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(
        player.saved_playlists[1].song_ids,
        vec!["song-c".to_string()]
    );
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert_eq!(player.playlists.items[2], evening_row);
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(player.playlists.selected(), Some(1));
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_name, "");
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.1".to_string())])
    );
}

// A remote rename to the target's own name in another casing stores the new
// casing without creating a second saved list or a second remote id.
#[test]
fn rename_selected_saved_list_changes_only_its_own_name_case() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("morning drive".to_string()),
    );
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "morning drive");
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(player.playlists.items[1].name, "morning drive");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("morning drive".to_string(), "p.1".to_string())])
    );
}

// A taken name and each refused name shape change nothing and draw no note:
// the remote command is a no-op, not the panel's inline refusal.
#[test]
fn rename_selected_saved_list_refuses_taken_and_invalid_names() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.1".to_string()),
        ("Evening Drive".to_string(), "p.2".to_string()),
    ]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    for name in ["Evening Drive", "Com:mute", "   ", "Com\nmute"] {
        let saved = player.saved_playlists.clone();
        let rows = player.playlists.items.clone();
        let remotes = player.saved_playlist_remotes.clone();
        let task = update(
            &mut player,
            Message::RenameSelectedSavedListTo(name.to_string()),
        );
        assert_no_task(task);
        assert_eq!(player.saved_playlists, saved, "{name:?}");
        assert_eq!(player.playlists.items, rows, "{name:?}");
        assert_eq!(player.saved_playlist_remotes, remotes, "{name:?}");
        assert!(!player.save_list_open, "{name:?}");
        assert_eq!(player.save_list_note, None, "{name:?}");
        assert_eq!(player.rename_list_target, None, "{name:?}");
    }
}

// The remote command is a no-op with no selection, on a library playlist row,
// on another view, and on a stale sentinel whose saved list is gone.
#[test]
fn rename_selected_saved_list_is_a_noop_off_a_live_saved_sentinel() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let saved = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let remotes = player.saved_playlist_remotes.clone();
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.saved_playlist_remotes, remotes);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    player.current_view = CurrentView::Playlists;
    player.saved_playlists.clear();
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert!(player.saved_playlists.is_empty());
    assert_eq!(player.playlists.items, rows);
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
}

// Closing the rename panel drops rename mode, and the browse button then
// opens save mode with its own empty box.
#[test]
fn closing_or_reopening_the_naming_panel_drops_the_rename_mode() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(player.save_list_open);
    assert_eq!(player.rename_list_target, Some("Morning Drive".to_string()));

    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);

    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(player.save_list_open);
    assert_eq!(player.rename_list_target, None);
    assert!(player.save_list_name.is_empty());
    assert_eq!(player.save_list_note, None);
}
