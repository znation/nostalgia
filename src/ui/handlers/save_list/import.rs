//! Importing a saved list from a text file of song ids: the OPTIONS menu's
//! `Import list...` row's panel toggle, typed path, and submit path.
//!
//! The toggle mirrors the Export list toggle (see [`super::export`]) minus the
//! saveable-view gate — import reads no showing list, so the panel opens on
//! every browse level. The file it reads is the format part 1/2's writer
//! produces: trimmed non-blank non-`#` lines are song ids in file order. The
//! list is stored under the file's stem through the same local commit the save
//! path uses (see [`super::save::commit_saved_list`]), so an exported list is
//! restorable on this machine without a restart. Import is local-only: it
//! issues no Apple Music request and touches no Save list panel state, even
//! signed in; a list's remote copy, if any, is left alone.

use std::fs;
use std::io;
use std::path::Path;

use iced::Task;

use super::commit_saved_list;
use super::*;
use crate::ui::naming;
use crate::ui::views::{
    IMPORT_LIST_BAD_ID_NOTE, IMPORT_LIST_FAILED_NOTE, IMPORT_LIST_INPUT_ID,
    IMPORT_LIST_NO_IDS_NOTE, IMPORT_LIST_TYPE_PATH_NOTE,
};

/// The OPTIONS menu's `Import list...` row: flip the naming panel that reads a
/// list file of song ids and stores the list under the file's stem. Import
/// reads no showing list, so unlike the Save and Export list toggles there is
/// no saveable-view gate: the panel opens and closes on every browse level.
/// Opening closes every other transient panel, starts with an empty box and no
/// note, and focuses and selects the box; while shaded it first restores the
/// window. Closing only clears the flag. The flag is layout-only and not
/// persisted.
pub(in crate::ui) fn toggle_import_list(player: &mut WinampPlayer) -> Task<Message> {
    if player.import_list_open {
        player.import_list_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.import_list_open = true;
    player.import_list_path.clear();
    player.import_list_note = None;
    restore_window_before(player, focus_input(IMPORT_LIST_INPUT_ID))
}

/// A keystroke in the Import list box: store the typed path and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn import_list_path_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.import_list_path = text;
    player.import_list_note = None;
    Task::none()
}

/// Enter or the panel's `Save` button: with the panel open, read the list file
/// at the typed path — trimmed non-blank non-`#` lines are song ids in file
/// order — and store them as a saved list named after the file's stem: an
/// existing list whose name matches ignoring ASCII case is replaced in place,
/// keeping its stored name and position, otherwise the list pushes onto the
/// end (see [`commit_saved_list`]), then the panel closes. Import is
/// local-only: no Apple Music request is issued and no Save list panel state
/// (`save_list_note`, `save_list_sync_epoch`) is touched, even signed in; an
/// imported list's existing remote copy, if any, is left alone.
///
/// Every refusal keeps the panel open and saves nothing: an empty or
/// whitespace-only path stores the `Type a path` note; an unreadable file
/// stores the `Import failed` note and logs the verbatim [`io::Error`] on
/// stderr; a file whose lines hold no song ids stores the `The file holds no
/// song ids` note; an id that is empty after trimming, differs from its
/// trimmed form, contains `,`, or contains any control character stores the
/// `One of the song ids is not plain text` note; and a stem
/// `naming::checked_name` refuses — empty, `:`-bearing, line-break- or
/// control-character-bearing, or over the name cap — stores that refusal's
/// note (for example `Use it without a colon`). A path whose stem cannot be
/// read as text is refused as an empty name, the same note. A panel-open check
/// only: with the panel closed the submit is a no-op.
pub(in crate::ui) fn import_list_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.import_list_open {
        return Task::none();
    }
    if player.import_list_path.trim().is_empty() {
        player.import_list_note = Some(IMPORT_LIST_TYPE_PATH_NOTE.to_string());
        return Task::none();
    }
    let contents = match fs::read_to_string(&player.import_list_path) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!("{}", import_failure_report(&player.import_list_path, &err));
            player.import_list_note = Some(IMPORT_LIST_FAILED_NOTE.to_string());
            return Task::none();
        }
    };
    let ids = parse_list_file(&contents);
    if ids.is_empty() {
        player.import_list_note = Some(IMPORT_LIST_NO_IDS_NOTE.to_string());
        return Task::none();
    }
    if !ids.iter().all(|id| is_plain_text_id(id)) {
        player.import_list_note = Some(IMPORT_LIST_BAD_ID_NOTE.to_string());
        return Task::none();
    }
    // A stem the path cannot carry as text — a path with no file-stem
    // component, or a stem in a non-UTF-8 encoding — is refused as the empty
    // name, the same note `checked_name` gives a blank box.
    let stem = Path::new(&player.import_list_path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let name = match naming::checked_name(stem) {
        Ok(name) => name.to_string(),
        Err(note) => {
            player.import_list_note = Some(note.to_string());
            return Task::none();
        }
    };
    commit_saved_list(player, &name, ids);
    player.import_list_open = false;
    player.import_list_note = None;
    Task::none()
}

/// Parses a list file's contents into song ids, in file order: every line is
/// trimmed for the blank and `#`-comment check — a blank line and a
/// `#`-leading line are skipped — and every other line is collected as one id
/// exactly as typed. The collected id keeps its surrounding whitespace on
/// purpose: the submit's id validation refuses a padded id rather than
/// trimming it silently, so an id the settings line would carry shifted on the
/// round trip never reaches the file. [`str::lines`] splits on `\n` and
/// strips a trailing `\r`, so a CRLF file's lines carry no line-break control
/// character. Pure, so the parsing contract is testable without a file.
fn parse_list_file(contents: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        ids.push(line.to_string());
    }
    ids
}

/// Whether `id` is a song id the settings line can carry unchanged: not empty
/// after trimming, equal to its trimmed form, free of `,` (the id tail's
/// separator), and free of any control character (the file is line-based).
/// Pure, so the validation contract is testable without a player.
fn is_plain_text_id(id: &str) -> bool {
    let trimmed = id.trim();
    !trimmed.is_empty() && id == trimmed && !id.contains(',') && !id.chars().any(char::is_control)
}

/// Formats the import read-failure report: names the path the panel was
/// reading and carries the underlying [`io::Error`] verbatim. Pure, so the
/// contract is testable without capturing stderr.
pub(in crate::ui) fn import_failure_report(path: &str, err: &io::Error) -> String {
    format!("importing the saved list from {path:?} failed: {err}")
}

/// The remote-control `import-list` command: read the list file at `path` —
/// trimmed non-blank non-`#` lines are song ids in file order — and store
/// them as a saved list named after the file's stem exactly as the Import
/// list panel's `Save` button does (see [`import_list_submitted`]), with no
/// panel guard and no panel-state writes — unlike the panel handler it
/// leaves the box text and note alone, so a remote call never reads or
/// touches the Import list panel. Import reads no showing list, so unlike
/// the export remote there is no gate: every browse level imports. Every
/// refusal stores nothing and prints exactly one stderr line — an
/// unreadable file the existing [`import_failure_report`] line, a file
/// holding no song ids ([`import_no_ids_report`]), an id the settings line
/// cannot carry ([`import_bad_id_report`]), a stem `naming::checked_name`
/// refuses (its refusal note is the line) — and the client still exits 0.
/// Import is local-only: no Apple Music request is issued and no Save list
/// panel state is touched, even signed in, leaving any existing remote copy
/// alone.
pub(in crate::ui) fn import_list_remote(player: &mut WinampPlayer, path: &str) -> Task<Message> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!("{}", import_failure_report(path, &err));
            return Task::none();
        }
    };
    let ids = parse_list_file(&contents);
    if ids.is_empty() {
        eprintln!("{}", import_no_ids_report(path));
        return Task::none();
    }
    if !ids.iter().all(|id| is_plain_text_id(id)) {
        eprintln!("{}", import_bad_id_report(path));
        return Task::none();
    }
    // A stem the path cannot carry as text — a path with no file-stem
    // component, or a stem in a non-UTF-8 encoding — is refused as the
    // empty name, the same note `checked_name` gives a blank box.
    let stem = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let name = match naming::checked_name(stem) {
        Ok(name) => name.to_string(),
        Err(note) => {
            eprintln!("{note}");
            return Task::none();
        }
    };
    commit_saved_list(player, &name, ids);
    Task::none()
}

/// Formats the import remote's no-ids refusal: names the path the remote was
/// reading and states that its lines hold no song ids, so nothing is stored.
/// Pure, so the contract is testable without capturing stderr.
pub(in crate::ui) fn import_no_ids_report(path: &str) -> String {
    format!("importing the saved list from {path:?} failed: the file holds no song ids")
}

/// Formats the import remote's bad-id refusal: names the path the remote was
/// reading and states that one of the song ids is not plain text, so nothing
/// is stored. Pure, so the contract is testable without capturing stderr.
pub(in crate::ui) fn import_bad_id_report(path: &str) -> String {
    format!("importing the saved list from {path:?} failed: one of the song ids is not plain text")
}
