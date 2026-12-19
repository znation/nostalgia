//! Tests for the saved-list commands whose value is the whole remainder of the
//! line: `open-list`, `play-list`, `rename-list`, `save-list-as`, `export-list`,
//! `import-list`, and the seven `add-…-to-list` variants. Each takes a bare,
//! blank, or control-bearing value as a refusal with its own `needs a …` line,
//! trims a good one, and rejects an unknown or extra-argument form.

use super::remainder_helpers::{
    assert_control_characters_refused, assert_missing_value_refused, assert_unknown_command,
    assert_value_trimmed,
};
use super::*;

// `open-list` takes the whole remainder as the saved list's name, trimmed, so
// a name with spaces and punctuation survives; a bare or blank one is refused
// rather than opening nothing, and a control character would split the line.
#[test]
fn an_open_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("open-list", "saved list name");
    assert_control_characters_refused("open-list", "saved list name");
    assert_value_trimmed(
        "open-list",
        "Morning Drive?",
        Command::OpenList("Morning Drive?".to_string()),
    );
    assert_unknown_command("open-list");
}

// `play-list` takes the whole remainder as the saved list's name, trimmed, so
// a name with spaces and punctuation survives; a bare or blank one is refused
// rather than playing nothing, and a control character would split the line.
#[test]
fn a_play_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("play-list", "saved list name");
    assert_control_characters_refused("play-list", "saved list name");
    assert_value_trimmed(
        "play-list",
        "Morning Drive?",
        Command::PlayList("Morning Drive?".to_string()),
    );
    assert_unknown_command("play-list");
}

// `rename-list` takes the whole remainder as the saved list's new name,
// trimmed, so a name with spaces and punctuation survives; a bare or blank
// one is refused rather than renaming nothing, and a control character would
// split the line.
#[test]
fn a_rename_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("rename-list", "saved list name");
    assert_control_characters_refused("rename-list", "saved list name");
    assert_value_trimmed(
        "rename-list",
        "Commute",
        Command::RenameList("Commute".to_string()),
    );
    assert_unknown_command("rename-list");
}

// `save-list-as` takes the whole remainder as the saved list's name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than saving nothing, and a control character would split the
// line.
#[test]
fn a_save_list_as_line_without_a_name_is_refused() {
    assert_missing_value_refused("save-list-as", "saved list name");
    assert_control_characters_refused("save-list-as", "saved list name");
    assert_value_trimmed(
        "save-list-as",
        "Morning Drive",
        Command::SaveListAs("Morning Drive".to_string()),
    );
    assert_unknown_command("save-list-as");
    assert_eq!(parse_line("save-list"), Ok(Command::SaveList));
}

// `export-list` takes the whole remainder as the list file's path, trimmed,
// so a path's inner spaces survive; a bare or blank path is refused rather
// than exporting nothing, and a control character would split the line.
#[test]
fn an_export_list_line_without_a_path_is_refused() {
    assert_missing_value_refused("export-list", "list file path");
    assert_control_characters_refused("export-list", "list file path");
    assert_value_trimmed(
        "export-list",
        "/tmp/my list.txt",
        Command::ExportList("/tmp/my list.txt".to_string()),
    );
    assert_unknown_command("export-list");
}

// `import-list` follows `export-list`'s remainder rule: the whole trimmed
// remainder is the list file's path, so inner spaces survive; a bare or blank
// path, or one with a control character, is refused.
#[test]
fn an_import_list_line_without_a_path_is_refused() {
    assert_missing_value_refused("import-list", "list file path");
    assert_control_characters_refused("import-list", "list file path");
    assert_value_trimmed(
        "import-list",
        "/tmp/other list.txt",
        Command::ImportList("/tmp/other list.txt".to_string()),
    );
    assert_unknown_command("import-list");
}

// `add-to-list` takes the whole remainder as the saved list's name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than appending nothing, and a control character would split
// the line.
#[test]
fn an_add_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-to-list", "saved list name");
    assert_control_characters_refused("add-to-list", "saved list name");
    assert_value_trimmed(
        "add-to-list",
        "Morning Drive?",
        Command::AddToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-to-list");
}

// `add-current-to-list` follows `add-to-list`'s remainder rule: the whole
// trimmed remainder is the saved list's name, so spaces and punctuation
// survive; a bare or blank name, or one with a control character, is refused.
#[test]
fn an_add_current_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-current-to-list", "saved list name");
    assert_control_characters_refused("add-current-to-list", "saved list name");
    assert_value_trimmed(
        "add-current-to-list",
        "Morning Drive?",
        Command::AddCurrentToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-current-to-list");
}

// `add-all-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-to-list`; a bare or blank one is refused rather
// than appending nothing, and a control character would split the line.
#[test]
fn an_add_all_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-all-to-list", "saved list name");
    assert_control_characters_refused("add-all-to-list", "saved list name");
    assert_value_trimmed(
        "add-all-to-list",
        "Morning Drive?",
        Command::AddAllToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-all-to-list");
}

// `add-album-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-all-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_album_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-album-to-list", "saved list name");
    assert_control_characters_refused("add-album-to-list", "saved list name");
    assert_value_trimmed(
        "add-album-to-list",
        "Morning Drive?",
        Command::AddAlbumToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-album-to-list");
}

// `add-artist-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-album-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_artist_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-artist-to-list", "saved list name");
    assert_control_characters_refused("add-artist-to-list", "saved list name");
    assert_value_trimmed(
        "add-artist-to-list",
        "Morning Drive?",
        Command::AddArtistToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-artist-to-list");
}

// `add-list-to-list` likewise treats the whole trimmed remainder as the saved
// list's name: a bare or blank one is refused rather than appending nothing,
// and a control character would split the line.
#[test]
fn an_add_list_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-list-to-list", "saved list name");
    assert_control_characters_refused("add-list-to-list", "saved list name");
    assert_value_trimmed(
        "add-list-to-list",
        "Morning Drive?",
        Command::AddListToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-list-to-list");
}

// `add-group-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-artist-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_group_to_list_line_without_a_name_is_refused() {
    assert_missing_value_refused("add-group-to-list", "saved list name");
    assert_control_characters_refused("add-group-to-list", "saved list name");
    assert_value_trimmed(
        "add-group-to-list",
        "Morning Drive?",
        Command::AddGroupToList("Morning Drive?".to_string()),
    );
    assert_unknown_command("add-group-to-list");
}
