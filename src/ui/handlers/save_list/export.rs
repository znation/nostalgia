//! Exporting the showing song list's ids to a text file: the OPTIONS menu's
//! `Export list...` row's panel toggle, typed path, and submit path.
//!
//! The toggle mirrors the Save list toggle (see [`super::save`]): the same
//! saveable-view gate, the same open path that closes every other transient
//! panel and restores a shaded window, and a close that only clears the flag.
//! The file it writes is the list's ids in showing order — one per line with a
//! trailing newline — and nothing else; part 2/2's reader takes that shape back
//! as a saved list.

use std::fs;
use std::io;

use iced::Task;

use super::can_save_showing_list;
use super::*;
use crate::ui::handlers::browse::showing_song_list;
use crate::ui::views::{EXPORT_LIST_FAILED_NOTE, EXPORT_LIST_INPUT_ID, EXPORT_LIST_TYPE_PATH_NOTE};

/// The OPTIONS menu's `Export list...` row: flip the naming panel that writes
/// the showing song list's ids to a text file. The shared `Songs` list and the
/// flat All Songs and Recently Played lists are exportable; on any other view,
/// or with the showing list empty, loading, or failed, the press is a silent
/// no-op — no panel, no state change — by the same gate the Save list toggle
/// follows. Opening closes every other transient panel, starts with an empty
/// box and no note, and focuses and selects the box; while shaded it first
/// restores the window. Closing only clears the flag. The flag is layout-only
/// and not persisted.
pub(in crate::ui) fn toggle_export_list(player: &mut WinampPlayer) -> Task<Message> {
    if player.export_list_open {
        player.export_list_open = false;
        return Task::none();
    }
    if !can_save_showing_list(player) {
        return Task::none();
    }
    player.close_transient_panels();
    player.export_list_open = true;
    player.export_list_path.clear();
    player.export_list_note = None;
    restore_window_before(player, focus_input(EXPORT_LIST_INPUT_ID))
}

/// A keystroke in the Export list box: store the typed path and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn export_list_path_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.export_list_path = text;
    player.export_list_note = None;
    Task::none()
}

/// Enter or the panel's `Save` button: with the panel open, write the showing
/// song list's ids — in showing order, one per line with a trailing newline —
/// to the typed path as given (relative paths resolve against the process's
/// current directory; an existing file is overwritten), then close the panel.
/// An empty or whitespace-only path stores the `Type a path` note and keeps
/// the panel open without writing; a write failure stores the `Export failed`
/// note, keeps the panel open, and logs the verbatim [`io::Error`] on stderr.
/// A panel-open check only: with the panel closed the submit is a no-op.
pub(in crate::ui) fn export_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.export_list_open {
        return Task::none();
    }
    if player.export_list_path.trim().is_empty() {
        player.export_list_note = Some(EXPORT_LIST_TYPE_PATH_NOTE.to_string());
        return Task::none();
    }
    let Some(songs) = showing_song_list(player) else {
        return Task::none();
    };
    match fs::write(&player.export_list_path, export_contents(&songs.items)) {
        Ok(()) => {
            player.export_list_open = false;
            player.export_list_note = None;
            Task::none()
        }
        Err(err) => {
            eprintln!("{}", export_failure_report(&player.export_list_path, &err));
            player.export_list_note = Some(EXPORT_LIST_FAILED_NOTE.to_string());
            Task::none()
        }
    }
}

/// Formats the export write-failure report: names the path the panel was
/// writing to and carries the underlying [`io::Error`] verbatim. Pure, so the
/// contract is testable without capturing stderr.
pub(in crate::ui) fn export_failure_report(path: &str, err: &io::Error) -> String {
    format!("exporting the showing song list to {path:?} failed: {err}")
}

/// The text file an export writes: the showing list's ids in showing order,
/// one per line with a trailing newline, and nothing else. Shared by the
/// panel's submit ([`export_list_submitted`]) and the remote `export-list`
/// command ([`export_list_remote`]), so both write byte-identical files for
/// the same list. Pure, so the composition is testable without a player.
pub(in crate::ui) fn export_contents(songs: &[Song]) -> String {
    let mut contents = String::new();
    for id in song_ids(songs) {
        contents.push_str(&id);
        contents.push('\n');
    }
    contents
}

/// The remote-control `export-list` command: write the showing song list's
/// ids to `path` exactly as the Export list panel's `Save` button does (the
/// same [`export_contents`] composition), with no panel guard and no
/// panel-state writes — unlike the panel handler it leaves the box text and
/// note alone, so a remote call never reads or touches the Export list
/// panel. The gate is the panel toggle's own [`can_save_showing_list`]
/// predicate: when the showing list is not exportable — any view but the
/// shared Songs, flat All Songs, or flat Recently Played list, or an empty,
/// loading, or failed one — it writes nothing, changes no state, and prints
/// one stderr line naming the showing list as not exportable, where the
/// panel's press is a silent no-op; a write failure prints the existing
/// [`export_failure_report`] line. The client still exits 0. Selection,
/// view, and playback are untouched either way.
pub(in crate::ui) fn export_list_remote(player: &mut WinampPlayer, path: &str) -> Task<Message> {
    if !can_save_showing_list(player) {
        eprintln!("{}", showing_list_not_exportable_report());
        return Task::none();
    }
    let Some(songs) = showing_song_list(player) else {
        return Task::none();
    };
    if let Err(err) = fs::write(path, export_contents(&songs.items)) {
        eprintln!("{}", export_failure_report(path, &err));
    }
    Task::none()
}

/// Formats the export remote's not-exportable refusal: names the showing
/// list as not exportable and the file as untouched — the one line a remote
/// caller gets where the panel toggle's gate is a silent no-op. Pure, so
/// the contract is testable without capturing stderr.
pub(in crate::ui) fn showing_list_not_exportable_report() -> String {
    "the showing list is not exportable: only a loaded, non-empty Songs, \
     All Songs, or Recently Played list exports, so no file changes"
        .to_string()
}
