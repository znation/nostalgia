//! The OPTIONS menu's `Export list...` row, its EXPORT LIST panel, and the
//! text file the panel writes from the showing song list's ids.

use super::*;
use crate::test_support::unique_temp_path;

/// A player whose flat All Songs or Recently Played list shows two loaded
/// rows under that view — the shape the `Export list...` row acts on there.
fn player_showing_flat_songs(view: &CurrentView) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.current_view = match view {
        CurrentView::AllSongs => CurrentView::AllSongs,
        CurrentView::RecentlyPlayed => CurrentView::RecentlyPlayed,
        other => panic!("{other:?} is not a flat song list"),
    };
    let _ = update(
        &mut player,
        match view {
            CurrentView::AllSongs => Message::AllSongsLoaded(numbered_songs(2)),
            CurrentView::RecentlyPlayed => Message::RecentlyPlayedLoaded(numbered_songs(2)),
            other => panic!("{other:?} is not a flat song list"),
        },
    );
    (player, state)
}

// The row is a silent no-op like the Save list button's no-ops: off the
// shared songs list, and while the list is loading, failed, or empty, it
// opens no panel, changes no state, and schedules no work.
#[test]
fn toggle_export_list_is_a_noop_without_a_saveable_songs_list() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, Message::ToggleExportList);
    assert!(!player.export_list_open);

    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;

    player.songs.loading = true;
    let _ = update(&mut player, Message::ToggleExportList);
    assert!(!player.export_list_open);

    player.songs.loading = false;
    player.songs.error = Some("boom".to_string());
    let _ = update(&mut player, Message::ToggleExportList);
    assert!(!player.export_list_open);

    player.songs.error = None;
    let _ = update(&mut player, Message::SongsLoaded(Vec::new()));
    let _ = update(&mut player, Message::ToggleExportList);
    assert!(!player.export_list_open);
    assert!(player.export_list_path.is_empty());
    assert_eq!(player.export_list_note, None);
}

// A parent level stays a no-op even while a loaded song buffer is present, so
// the view, not a buffer's contents, decides — the same rule the Save list
// toggle follows.
#[test]
fn toggle_export_list_is_a_noop_on_a_parent_level() {
    let (mut player, _state) = player_showing_songs();
    player.current_view = CurrentView::Artists;
    let _ = update(&mut player, Message::ToggleExportList);
    assert!(!player.export_list_open);
}

// The row opens the panel on each of the three saveable lists, with an empty
// box and no note, and the menu it was pressed from closes; closing only
// clears the flag.
#[test]
fn the_export_list_panel_opens_on_every_saveable_list() {
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let (mut player, _state) = match view {
            CurrentView::Songs => player_showing_songs(),
            CurrentView::AllSongs | CurrentView::RecentlyPlayed => player_showing_flat_songs(&view),
            other => panic!("{other:?} is not a saveable list"),
        };

        // Opened from the OPTIONS menu, the row's press closes the menu.
        let _ = update(&mut player, Message::ToggleOptions);
        assert!(player.options_visible);
        let _ = update(&mut player, Message::ToggleExportList);

        assert!(player.export_list_open, "{view:?} did not open the panel");
        assert!(!player.options_visible, "{view:?} left the menu open");
        assert_eq!(player.export_list_path, "", "{view:?}");
        assert_eq!(player.export_list_note, None, "{view:?}");

        let _ = update(&mut player, Message::ToggleExportList);
        assert!(!player.export_list_open, "{view:?} stayed open");
    }
}

// The invariants' "while shaded it first restores the window": the EXPORT
// LIST panel must draw in the restored window, so opening from shade mode
// unshades first, batches the panel's focus work after the shade toggle, and
// opens the panel with an empty box and no note. The saveable-list gate still
// applies before any of that.
#[test]
fn toggle_export_list_while_shaded_restores_the_window_first() {
    let (mut player, _state) = player_showing_flat_songs(&CurrentView::AllSongs);
    player.shaded = true;

    assert_message_schedules_work(&mut player, Message::ToggleExportList);

    assert!(
        !player.shaded,
        "opening the panel from shade must restore the window first"
    );
    assert!(player.export_list_open);
    assert_eq!(player.export_list_path, "");
    assert_eq!(player.export_list_note, None);
}

// The OPTIONS row sits between `Add to list` and `Import list...`, and its
// press is the `ToggleExportList` message, like the Play URL row's.
#[test]
fn options_row_for_export_list_maps_to_toggle_export_list() {
    let rows = OptionsRow::ALL;
    let index = rows
        .iter()
        .position(|row| matches!(row, OptionsRow::ExportList))
        .expect("Export list is listed in OptionsRow::ALL");

    assert!(matches!(rows[index - 1], OptionsRow::AddToList));
    assert!(matches!(rows[index + 1], OptionsRow::ImportList));
    assert!(matches!(rows[index].message(), Message::ToggleExportList));
}

// The row's message is not an `OptionsChoice`, so keyboard activation must
// still dispatch it: Enter opens the panel and closes the menu.
#[test]
fn options_activate_on_export_list_opens_the_panel_and_closes_the_menu() {
    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Message::ToggleOptions);
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::ExportList))
        .expect("Export list is listed in OptionsRow::ALL");

    let _ = update(&mut player, Message::OptionsActivate);
    assert!(player.export_list_open);
    assert!(!player.options_visible);
}

// A successful submit writes the showing list's ids in showing order, one per
// line with a trailing newline, to the typed path, and closes the panel with
// no note.
#[test]
fn export_list_submitted_writes_the_showing_ids_and_closes_the_panel() {
    let (mut player, _state) = player_showing_songs();
    let songs = numbered_songs(2);
    let _ = update(&mut player, Message::ToggleExportList);

    let path = unique_temp_path("export-list");
    let typed = path.to_str().expect("the temp path is UTF-8").to_string();
    let _ = update(&mut player, Message::ExportListChanged(typed));

    let _ = update(&mut player, Message::ExportListSubmitted);

    assert!(!player.export_list_open);
    assert_eq!(player.export_list_note, None);
    let written = std::fs::read_to_string(&path).expect("the submit wrote the file");
    let mut expected = String::new();
    for song in &songs {
        expected.push_str(&song.id);
        expected.push('\n');
    }
    assert_eq!(written, expected);
    let _ = std::fs::remove_file(&path);
}

// An empty or whitespace-only path keeps the panel open with the
// `Type a path` note and writes no file; a keystroke clears the note, so the
// next submit re-asks from a clean slate.
#[test]
fn export_list_submitted_refuses_an_empty_or_whitespace_path() {
    for path in ["", "   ", "\t"] {
        let (mut player, _state) = player_showing_songs();
        let _ = update(&mut player, Message::ToggleExportList);
        let _ = update(&mut player, Message::ExportListChanged(path.to_string()));

        let _ = update(&mut player, Message::ExportListSubmitted);

        let context = "the panel must stay open with the refusal note";
        assert!(player.export_list_open, "{path:?} closed the panel");
        assert_eq!(
            player.export_list_note.as_deref(),
            Some(crate::ui::views::EXPORT_LIST_TYPE_PATH_NOTE),
            "{path:?} {context}"
        );
        assert!(
            !std::path::Path::new(path).exists(),
            "{path:?} wrote a file"
        );

        let _ = update(
            &mut player,
            Message::ExportListChanged("list.txt".to_string()),
        );
        assert_eq!(player.export_list_note, None, "{path:?} {context}");
    }
}

// A path that cannot be written keeps the panel open with the `Export failed`
// note, and the file is not created.
#[test]
fn export_list_submitted_keeps_the_panel_open_on_a_write_failure() {
    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Message::ToggleExportList);

    // A path under a directory that does not exist cannot be written.
    let path = unique_temp_path("export-list-failure")
        .join("missing-dir")
        .join("list.txt");
    let typed = path.to_str().expect("the temp path is UTF-8").to_string();
    let _ = update(&mut player, Message::ExportListChanged(typed));

    let _ = update(&mut player, Message::ExportListSubmitted);

    assert!(player.export_list_open);
    assert_eq!(
        player.export_list_note.as_deref(),
        Some(crate::ui::views::EXPORT_LIST_FAILED_NOTE)
    );
    assert!(!path.exists());
}

// The stderr report a failed export logs: it names the path the panel was
// writing to and carries the verbatim `io::Error`, the write twin of the
// save's sync-failure report.
#[test]
fn the_export_failure_report_names_the_path_and_carries_the_error() {
    let err = std::io::Error::new(std::io::ErrorKind::NotFound, "no such file or directory");
    let report = handlers::save_list::export_failure_report("/tmp/lists/gone.txt", &err);

    assert_eq!(
        report,
        "exporting the showing song list to \"/tmp/lists/gone.txt\" failed: no such file or directory"
    );
}

// Reopening the panel starts a fresh box: the previous path and note are gone.
#[test]
fn reopening_the_export_list_panel_clears_the_path_and_note() {
    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Message::ToggleExportList);
    let path = unique_temp_path("export-list-reopen")
        .join("missing-dir")
        .join("list.txt");
    let typed = path.to_str().expect("the temp path is UTF-8").to_string();
    let _ = update(&mut player, Message::ExportListChanged(typed));
    let _ = update(&mut player, Message::ExportListSubmitted);
    assert!(player.export_list_open);

    let _ = update(&mut player, Message::ToggleExportList);
    let _ = update(&mut player, Message::ToggleExportList);

    assert!(player.export_list_open);
    assert_eq!(player.export_list_path, "");
    assert_eq!(player.export_list_note, None);
}

// The remote `export-list` command writes the showing list's ids exactly as
// the panel's submit does — a byte-identical file — without opening, closing,
// or editing the Export list panel: the box text and note stay as they were,
// and selection, view, and playback are untouched.
#[test]
fn the_export_remote_writes_byte_identically_to_the_panel_and_touches_no_panel_state() {
    let (mut player, _state) = player_showing_songs();
    let songs = numbered_songs(2);

    // The panel's write, for the byte-identical comparison.
    let panel_path = unique_temp_path("export-remote-panel");
    let typed = panel_path
        .to_str()
        .expect("the temp path is UTF-8")
        .to_string();
    let _ = update(&mut player, Message::ToggleExportList);
    let _ = update(&mut player, Message::ExportListChanged(typed));
    let _ = update(&mut player, Message::ExportListSubmitted);
    let panel_bytes = std::fs::read_to_string(&panel_path).expect("the panel wrote the file");
    let _ = std::fs::remove_file(&panel_path);

    // The remote's write, against a box text the remote must leave alone.
    let remote_path = unique_temp_path("export-remote");
    let remote = remote_path
        .to_str()
        .expect("the temp path is UTF-8")
        .to_string();
    player.export_list_path = "a typed path from an earlier panel".to_string();
    let view = player.current_view;
    let _ = update(&mut player, Message::ExportListRemote(remote));

    let remote_bytes = std::fs::read_to_string(&remote_path).expect("the remote wrote the file");
    assert_eq!(
        remote_bytes, panel_bytes,
        "the two routes wrote different bytes"
    );
    let mut expected = String::new();
    for song in &songs {
        expected.push_str(&song.id);
        expected.push('\n');
    }
    assert_eq!(remote_bytes, expected);

    // No panel state changed: the remote never opened the panel, never read
    // or cleared its box text, and never moved the view.
    assert!(!player.export_list_open);
    assert_eq!(
        player.export_list_path,
        "a typed path from an earlier panel"
    );
    assert_eq!(player.export_list_note, None);
    assert_eq!(player.current_view, view);
    let _ = std::fs::remove_file(&remote_path);
}

// The remote's gate is the panel toggle's own `can_save_showing_list`
// predicate: a view whose showing list is not exportable — any other view,
// or an empty, loading, or failed one — writes nothing and changes no state;
// the one stderr line it prints is the report function's, pinned below.
#[test]
fn the_export_remote_writes_nothing_when_the_showing_list_is_not_exportable() {
    for view in [
        CurrentView::Artists,
        CurrentView::Playlists,
        CurrentView::Songs,
    ] {
        let (mut player, _state) = player_showing_songs();
        player.current_view = view;
        if view == CurrentView::Songs {
            // The shared Songs list empty is out, like the toggle's no-op.
            let _ = update(&mut player, Message::SongsLoaded(Vec::new()));
        }
        let path = unique_temp_path("export-remote-refused");
        let remote = path.to_str().expect("the temp path is UTF-8").to_string();

        let _ = update(&mut player, Message::ExportListRemote(remote));

        let context = "{view:?} must not export";
        assert!(!path.exists(), "{context} wrote a file");
        assert!(!player.export_list_open, "{context} opened the panel");
        assert_eq!(player.export_list_note, None, "{context}");
        assert_eq!(player.current_view, view, "{context} moved the view");
    }
}

// A path that cannot be written stores nothing: the remote prints the
// existing `export_failure_report` line (pinned above) on the player's stderr,
// and the file stays uncreated with no panel state touched.
#[test]
fn the_export_remote_writes_nothing_on_a_write_failure() {
    let (mut player, _state) = player_showing_songs();
    let path = unique_temp_path("export-remote-failure")
        .join("missing-dir")
        .join("list.txt");
    let remote = path.to_str().expect("the temp path is UTF-8").to_string();

    let _ = update(&mut player, Message::ExportListRemote(remote));

    assert!(!path.exists());
    assert!(!player.export_list_open);
    assert_eq!(player.export_list_note, None);
}

// The one stderr line the remote prints when the gate refuses: it names the
// showing list as not exportable and the file as untouched.
#[test]
fn the_not_exportable_report_names_the_showing_list_and_the_untouched_file() {
    let report = handlers::save_list::showing_list_not_exportable_report();
    assert_eq!(
        report,
        "the showing list is not exportable: only a loaded, non-empty Songs, \
         All Songs, or Recently Played list exports, so no file changes"
    );
}
