//! The OPTIONS menu's `Import list...` row, its IMPORT LIST panel, and the
//! saved list the panel reads from a text file of song ids — the reader for
//! the format part 1/2's `Export list...` writer produces.

use super::*;
use crate::test_support::{ScratchDir, scratch_dir, unique_temp_path};

/// Writes `contents` to `{label}.txt` inside a fresh scratch directory and
/// returns the guard plus the file's path. The [`ScratchDir`] removes the
/// directory when it drops, so no test carries a manual cleanup line; bind
/// the guard (`_root`, not `_`) for the test's duration.
fn write_list_file(label: &str, contents: &str) -> (ScratchDir, std::path::PathBuf) {
    let root = scratch_dir(label);
    let path = root.join(format!("{label}.txt"));
    std::fs::write(&path, contents).expect("the fixture file is writable");
    (root, path)
}

// Import reads no showing list, so unlike the Save and Export list toggles
// there is no saveable-view gate: the row opens the panel on every browse
// level. The menu it was pressed from closes, the box starts empty with no
// note, and closing only clears the flag.
#[test]
fn the_import_list_panel_opens_on_every_browse_level() {
    for view in [
        CurrentView::Songs,
        CurrentView::Artists,
        CurrentView::Playlists,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let (mut player, _state) = test_player();
        player.current_view = view;

        // Opened from the OPTIONS menu, the row's press closes the menu.
        let _ = update(&mut player, Message::ToggleOptions);
        assert!(player.options_visible);
        let _ = update(&mut player, Message::ToggleImportList);

        assert!(player.import_list_open, "{view:?} did not open the panel");
        assert!(!player.options_visible, "{view:?} left the menu open");
        assert_eq!(player.import_list_path, "", "{view:?}");
        assert_eq!(player.import_list_note, None, "{view:?}");

        let _ = update(&mut player, Message::ToggleImportList);
        assert!(!player.import_list_open, "{view:?} stayed open");
    }
}

// The invariants' "while shaded it first restores the window": the IMPORT
// LIST panel must draw in the restored window, so opening from shade mode
// unshades first, batches the panel's focus work after the shade toggle, and
// opens the panel with an empty box and no note.
#[test]
fn toggle_import_list_while_shaded_restores_the_window_first() {
    let (mut player, _state) = test_player();
    player.shaded = true;

    assert_message_schedules_work(&mut player, Message::ToggleImportList);

    assert!(
        !player.shaded,
        "opening the panel from shade must restore the window first"
    );
    assert!(player.import_list_open);
    assert_eq!(player.import_list_path, "");
    assert_eq!(player.import_list_note, None);
}

// The OPTIONS row sits between `Export list...` and `About Nostalgia`, and
// its press is the `ToggleImportList` message, like the Export list row's.
#[test]
fn options_row_for_import_list_maps_to_toggle_import_list() {
    let rows = OptionsRow::ALL;
    let index = rows
        .iter()
        .position(|row| matches!(row, OptionsRow::ImportList))
        .expect("Import list is listed in OptionsRow::ALL");

    assert!(matches!(rows[index - 1], OptionsRow::ExportList));
    assert!(matches!(rows[index + 1], OptionsRow::About));
    assert!(matches!(rows[index].message(), Message::ToggleImportList));
}

// The row's message is not an `OptionsChoice`, so keyboard activation must
// still dispatch it: Enter opens the panel and closes the menu.
#[test]
fn options_activate_on_import_list_opens_the_panel_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleOptions);
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::ImportList))
        .expect("Import list is listed in OptionsRow::ALL");

    let _ = update(&mut player, Message::OptionsActivate);
    assert!(player.import_list_open);
    assert!(!player.options_visible);
}

// A hand-written list file — ids one per line, a `#` comment line, blank and
// whitespace-only lines — imports under the file's stem with the file's ids
// in order, closes the panel with no note, and refreshes the cached Playlists
// sentinel rows so the list shows without a restart.
#[test]
fn import_list_submitted_imports_a_fixture_file_under_its_stem() {
    let (mut player, _state) = test_player();
    load_sample_playlists(&mut player);
    let (_root, path) = write_list_file(
        "import-fixture",
        "# my morning drive\nsong-3\n\n   \nsong-1\nsong-0\n",
    );
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(!player.import_list_open);
    assert_eq!(player.import_list_note, None);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "import-fixture");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-3", "song-1", "song-0"]
    );
    let sentinel = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the Playlists list must hold the imported sentinel row");
    assert_eq!(sentinel.name, "import-fixture");
    assert_eq!(sentinel.song_count, Some(3));
}

// A round trip against part 1/2's writer: export a showing Songs list, then
// import the exported file back — the same ids, in the same order, under the
// exported file's stem.
#[test]
fn an_exported_showing_list_imports_back_under_its_file_stem() {
    let (mut player, _state) = player_showing_songs();
    let songs = numbered_songs(2);
    let root = scratch_dir("import-round-trip");
    let path = root.join("morning-drive.txt");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    // Part 1/2's writer: the showing list's ids, one per line.
    let _ = update(&mut player, Message::ToggleExportList);
    let _ = update(&mut player, Message::ExportListChanged(typed.clone()));
    let _ = update(&mut player, Message::ExportListSubmitted);
    assert!(!player.export_list_open);

    // Part 2/2's reader: the file comes back as a saved list named after the
    // file's stem, holding exactly those ids in that order.
    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(!player.import_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "morning-drive");
    let expected: Vec<String> = songs.iter().map(|song| song.id.clone()).collect();
    assert_eq!(player.saved_playlists[0].song_ids, expected);
}

// An id the settings line cannot carry — one bearing a `,`, one bearing a
// control character, one padded with whitespace — stores the
// `One of the song ids is not plain text` note, keeps the panel open, and
// saves no list.
#[test]
fn import_list_submitted_refuses_an_id_the_settings_line_cannot_carry() {
    for (label, contents) in [
        ("import-comma", "song-0,song-1\n"),
        ("import-control", "song-0\u{1}song-1\n"),
        ("import-padded", "  song-0  \n"),
    ] {
        let (mut player, _state) = test_player();
        let (_root, path) = write_list_file(label, contents);
        let typed = path
            .to_str()
            .expect("the scratch path is UTF-8")
            .to_string();

        let _ = update(&mut player, Message::ToggleImportList);
        let _ = update(&mut player, Message::ImportListChanged(typed));
        let _ = update(&mut player, Message::ImportListSubmitted);

        let context = "the panel must stay open with the refusal note";
        assert!(player.import_list_open, "{label} closed the panel");
        assert_eq!(
            player.import_list_note.as_deref(),
            Some(crate::ui::views::IMPORT_LIST_BAD_ID_NOTE),
            "{label} {context}"
        );
        assert!(player.saved_playlists.is_empty(), "{label} saved a list");
    }
}

// A file whose lines are all blank or `#`-leading comments stores
// `The file holds no song ids` and saves no list.
#[test]
fn import_list_submitted_refuses_a_file_without_song_ids() {
    let (mut player, _state) = test_player();
    let (_root, path) = write_list_file("import-empty", "# just a comment\n\n   \n# another\n");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(player.import_list_open);
    assert_eq!(
        player.import_list_note.as_deref(),
        Some(crate::ui::views::IMPORT_LIST_NO_IDS_NOTE)
    );
    assert!(player.saved_playlists.is_empty());
}

// A stem `naming::checked_name` refuses — here one bearing the settings
// line's `:` separator — stores that refusal's note, keeps the panel open,
// and saves no list.
#[test]
fn import_list_submitted_refuses_a_colon_bearing_stem() {
    let (mut player, _state) = test_player();
    let root = scratch_dir("import-colon-stem");
    let path = root.join("bad:name.txt");
    std::fs::write(&path, "song-0\n").expect("the fixture file is writable");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(player.import_list_open);
    assert_eq!(
        player.import_list_note.as_deref(),
        Some(crate::ui::naming::COLON_NAME_NOTE)
    );
    assert!(player.saved_playlists.is_empty());
}

// Importing over an existing list's name — ignoring ASCII case — replaces
// that list's ids in place, keeping its stored name and position, and leaves
// the list's recorded remote copy alone; the cached Playlists sentinel row
// follows the new id count.
#[test]
fn import_list_replaces_an_existing_list_in_place() {
    let (mut player, _state) = player_showing_playlists(&["Mix"]);
    player
        .saved_playlist_remotes
        .insert("Mix".to_string(), "p.recorded".to_string());
    let (_root, path) = write_list_file("mix", "song-7\nsong-8\n");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(!player.import_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Mix");
    assert_eq!(player.saved_playlists[0].song_ids, vec!["song-7", "song-8"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix"),
        Some(&"p.recorded".to_string())
    );
    let sentinel = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the Playlists list must hold the saved sentinel row");
    assert_eq!(sentinel.name, "Mix");
    assert_eq!(sentinel.song_count, Some(2));
}

// A signed-in import is local-only: it issues no request through the
// injectable transport seam, touches no Save list panel state — neither the
// note line nor the sync epoch — and leaves the imported list's recorded
// remote copy alone, exactly as a local row edit leaves it.
#[test]
fn a_signed_in_import_issues_no_request_and_touches_no_save_list_state() {
    let stub = StubTransport::returning(crate::test_support::CREATED_PLAYLIST_BODY);
    let (mut player, stub) = signed_in_player_showing_songs(stub);
    player.save_list_note = Some("a note from an earlier save");
    let epoch = player.save_list_sync_epoch;
    let (_root, path) = write_list_file("mix-signed-in", "song-4\nsong-5\n");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();
    player
        .saved_playlist_remotes
        .insert("mix-signed-in".to_string(), "p.recorded".to_string());

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(!player.import_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "mix-signed-in");
    assert_eq!(player.saved_playlists[0].song_ids, vec!["song-4", "song-5"]);
    assert!(
        stub.calls().is_empty(),
        "a signed-in import must issue no request: {:?}",
        stub.calls()
    );
    assert_eq!(player.save_list_note, Some("a note from an earlier save"));
    assert_eq!(player.save_list_sync_epoch, epoch);
    assert_eq!(
        player.saved_playlist_remotes.get("mix-signed-in"),
        Some(&"p.recorded".to_string())
    );
}

// A path that cannot be read keeps the panel open with the `Import failed`
// note and saves no list.
#[test]
fn import_list_submitted_keeps_the_panel_open_on_a_read_failure() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleImportList);

    // A path under a directory that does not exist cannot be read.
    let path = unique_temp_path("import-list-failure")
        .join("missing-dir")
        .join("list.txt");
    let typed = path.to_str().expect("the temp path is UTF-8").to_string();
    let _ = update(&mut player, Message::ImportListChanged(typed));

    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(player.import_list_open);
    assert_eq!(
        player.import_list_note.as_deref(),
        Some(crate::ui::views::IMPORT_LIST_FAILED_NOTE)
    );
    assert!(player.saved_playlists.is_empty());
}

// An empty or whitespace-only path keeps the panel open with the
// `Type a path` note and reads nothing; a keystroke clears the note, so the
// next submit re-asks from a clean slate.
#[test]
fn import_list_submitted_refuses_an_empty_or_whitespace_path() {
    for path in ["", "   ", "\t"] {
        let (mut player, _state) = test_player();
        let _ = update(&mut player, Message::ToggleImportList);
        let _ = update(&mut player, Message::ImportListChanged(path.to_string()));

        let _ = update(&mut player, Message::ImportListSubmitted);

        let context = "the panel must stay open with the refusal note";
        assert!(player.import_list_open, "{path:?} closed the panel");
        assert_eq!(
            player.import_list_note.as_deref(),
            Some(crate::ui::views::IMPORT_LIST_TYPE_PATH_NOTE),
            "{path:?} {context}"
        );
        assert!(player.saved_playlists.is_empty(), "{path:?} saved a list");

        let _ = update(
            &mut player,
            Message::ImportListChanged("list.txt".to_string()),
        );
        assert_eq!(player.import_list_note, None, "{path:?} {context}");
    }
}

// Reopening the panel starts a fresh box: the previous path and note are gone.
#[test]
fn reopening_the_import_list_panel_clears_the_path_and_note() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleImportList);
    let path = unique_temp_path("import-list-reopen")
        .join("missing-dir")
        .join("list.txt");
    let typed = path.to_str().expect("the temp path is UTF-8").to_string();
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);
    assert!(player.import_list_open);

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ToggleImportList);

    assert!(player.import_list_open);
    assert_eq!(player.import_list_path, "");
    assert_eq!(player.import_list_note, None);
}

// The imported list persists through the existing save pipeline: the settings
// snapshot carries its `user_playlist=` line with no new settings field, and
// an unchanged follow-up writes nothing more.
#[test]
fn an_imported_list_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = attach_settings_store(&mut player);
    let (_root, path) = write_list_file("import-persist", "song-1\nsong-2\n");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].saved_playlists().len(), 1);
    assert_eq!(snapshots[0].saved_playlists()[0].name, "import-persist");
    assert_eq!(
        snapshots[0].saved_playlists()[0].song_ids,
        vec!["song-1", "song-2"]
    );
    assert!(
        snapshots[0]
            .to_text()
            .contains("user_playlist=import-persist:song-1,song-2")
    );

    // An unchanged follow-up writes nothing more.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

// A CRLF-edited file imports: `str::lines` strips each line's trailing `\r`,
// so the ids carry no line-break control character and the file's ids import
// under the stem.
#[test]
fn import_list_submitted_accepts_a_crlf_file() {
    let (mut player, _state) = test_player();
    let (_root, path) = write_list_file("import-crlf", "song-2\r\nsong-0\r\n");
    let typed = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ToggleImportList);
    let _ = update(&mut player, Message::ImportListChanged(typed));
    let _ = update(&mut player, Message::ImportListSubmitted);

    assert!(!player.import_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "import-crlf");
    assert_eq!(player.saved_playlists[0].song_ids, vec!["song-2", "song-0"]);
}

// The remote `import-list` command stores the file's ids under the file's
// stem exactly as the panel's submit does — a parent level imports too, since
// the remote has no gate — without opening, closing, or editing the Import
// list panel: the box text and note stay as they were.
#[test]
fn the_import_remote_stores_the_file_under_its_stem_without_panel_state() {
    let (mut player, _state) = test_player();
    load_sample_playlists(&mut player);
    player.current_view = CurrentView::Artists;
    let (_root, path) = write_list_file("remote-import", "# note\nsong-2\n\nsong-0\n");
    let remote = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();
    player.import_list_path = "a typed path from an earlier panel".to_string();

    let _ = update(&mut player, Message::ImportListRemote(remote));

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "remote-import");
    assert_eq!(player.saved_playlists[0].song_ids, vec!["song-2", "song-0"]);
    // No panel state changed: the remote never opened the panel, never read
    // or cleared its box text, and never moved the view.
    assert!(!player.import_list_open);
    assert_eq!(
        player.import_list_path,
        "a typed path from an earlier panel"
    );
    assert_eq!(player.import_list_note, None);
    assert_eq!(player.current_view, CurrentView::Artists);
}

// An existing list whose name matches the file's stem ignoring ASCII case is
// replaced in place by the remote, keeping its stored name and position, and
// a new stem pushes onto the end — exactly as the panel's commit does.
#[test]
fn the_import_remote_replaces_an_existing_list_in_place() {
    let (mut player, _state) = player_showing_playlists(&["Mix"]);
    player
        .saved_playlist_remotes
        .insert("Mix".to_string(), "p.recorded".to_string());
    let (_root, path) = write_list_file("mix", "song-7\nsong-8\n");
    let remote = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ImportListRemote(remote));

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Mix");
    assert_eq!(player.saved_playlists[0].song_ids, vec!["song-7", "song-8"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix"),
        Some(&"p.recorded".to_string())
    );
}

// A path that cannot be read stores nothing: the remote prints the existing
// `import_failure_report` line (pinned in the panel tests' module) on the
// player's stderr, and no list is saved.
#[test]
fn the_import_remote_stores_nothing_on_an_unreadable_file() {
    let (mut player, _state) = test_player();
    let path = unique_temp_path("import-remote-failure")
        .join("missing-dir")
        .join("list.txt");
    let remote = path.to_str().expect("the temp path is UTF-8").to_string();

    let _ = update(&mut player, Message::ImportListRemote(remote));

    assert!(player.saved_playlists.is_empty());
    assert!(!player.import_list_open);
    assert_eq!(player.import_list_note, None);
}

// A file whose lines hold no song ids stores nothing: the remote prints the
// no-ids report line on the player's stderr, and no list is saved.
#[test]
fn the_import_remote_stores_nothing_on_a_file_holding_no_song_ids() {
    for contents in ["", "\n   \n", "# only a comment\n"] {
        let (mut player, _state) = test_player();
        let (_root, path) = write_list_file("import-remote-empty", contents);
        let remote = path
            .to_str()
            .expect("the scratch path is UTF-8")
            .to_string();

        let _ = update(&mut player, Message::ImportListRemote(remote));

        assert!(
            player.saved_playlists.is_empty(),
            "{contents:?} saved a list"
        );
        assert!(!player.import_list_open);
        assert_eq!(player.import_list_note, None);
    }
}

// An id the settings line cannot carry — one bearing a `,`, one padded with
// whitespace, one bearing a control character — stores nothing: the remote
// prints the bad-id report line on the player's stderr, and no list is saved.
#[test]
fn the_import_remote_stores_nothing_on_an_id_the_settings_line_cannot_carry() {
    for (label, contents) in [
        ("import-remote-comma", "song-0,song-1\n"),
        ("import-remote-padded", " song-0\n"),
        ("import-remote-control", "song-\u{7}0\n"),
    ] {
        let (mut player, _state) = test_player();
        let (_root, path) = write_list_file(label, contents);
        let remote = path
            .to_str()
            .expect("the scratch path is UTF-8")
            .to_string();

        let _ = update(&mut player, Message::ImportListRemote(remote));

        assert!(
            player.saved_playlists.is_empty(),
            "{contents:?} saved a list"
        );
        assert!(!player.import_list_open);
        assert_eq!(player.import_list_note, None);
    }
}

// A stem `naming::checked_name` refuses — here one bearing a colon — stores
// nothing: the remote prints the refusal's note as its one stderr line, and
// no list is saved.
#[test]
fn the_import_remote_stores_nothing_on_a_refused_stem() {
    let (mut player, _state) = test_player();
    let root = scratch_dir("import-remote-colon");
    let path = root.join("bad:stem.txt");
    std::fs::write(&path, "song-0\n").expect("the fixture file is writable");
    let remote = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ImportListRemote(remote));

    assert!(player.saved_playlists.is_empty());
    assert!(!player.import_list_open);
    assert_eq!(player.import_list_note, None);
}

// A signed-in remote import is local-only: it issues no request through the
// injectable transport seam, touches no Save list panel state — neither the
// note line nor the sync epoch — and leaves the imported list's recorded
// remote copy alone, exactly as the panel's import does.
#[test]
fn a_signed_in_import_remote_issues_no_request_and_touches_no_save_list_state() {
    let stub = StubTransport::returning(crate::test_support::CREATED_PLAYLIST_BODY);
    let (mut player, stub) = signed_in_player_showing_songs(stub);
    player.save_list_note = Some("a note from an earlier save");
    let epoch = player.save_list_sync_epoch;
    let (_root, path) = write_list_file("mix-remote-signed-in", "song-4\nsong-5\n");
    let remote = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();
    player
        .saved_playlist_remotes
        .insert("mix-remote-signed-in".to_string(), "p.recorded".to_string());

    let _ = update(&mut player, Message::ImportListRemote(remote));

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "mix-remote-signed-in");
    assert_eq!(player.saved_playlists[0].song_ids, vec!["song-4", "song-5"]);
    assert!(
        stub.calls().is_empty(),
        "a signed-in remote import must issue no request: {:?}",
        stub.calls()
    );
    assert_eq!(player.save_list_note, Some("a note from an earlier save"));
    assert_eq!(player.save_list_sync_epoch, epoch);
    assert_eq!(
        player.saved_playlist_remotes.get("mix-remote-signed-in"),
        Some(&"p.recorded".to_string())
    );
}

// The remote-imported list persists through the existing save pipeline: the
// settings snapshot carries its `user_playlist=` line with no new settings
// field, and an unchanged follow-up writes nothing more.
#[test]
fn an_import_remote_list_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = attach_settings_store(&mut player);
    let (_root, path) = write_list_file("import-remote-persist", "song-1\nsong-2\n");
    let remote = path
        .to_str()
        .expect("the scratch path is UTF-8")
        .to_string();

    let _ = update(&mut player, Message::ImportListRemote(remote));
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].saved_playlists().len(), 1);
    assert_eq!(
        snapshots[0].saved_playlists()[0].name,
        "import-remote-persist"
    );
    assert_eq!(
        snapshots[0].saved_playlists()[0].song_ids,
        vec!["song-1", "song-2"]
    );
    assert!(
        snapshots[0]
            .to_text()
            .contains("user_playlist=import-remote-persist:song-1,song-2")
    );

    // An unchanged follow-up writes nothing more.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

// The one stderr lines the remote prints for the two file refusals: each
// names the path the remote was reading and the problem, mirroring the panel
// notes' wording in the shared `importing the saved list from` prefix.
#[test]
fn the_import_remote_refusal_reports_name_the_path_and_the_problem() {
    let no_ids = handlers::save_list::import_no_ids_report("/tmp/lists/empty.txt");
    assert_eq!(
        no_ids,
        "importing the saved list from \"/tmp/lists/empty.txt\" failed: the file holds no song ids"
    );
    let bad_id = handlers::save_list::import_bad_id_report("/tmp/lists/odd.txt");
    assert_eq!(
        bad_id,
        "importing the saved list from \"/tmp/lists/odd.txt\" failed: one of the song ids is not plain text"
    );
}
