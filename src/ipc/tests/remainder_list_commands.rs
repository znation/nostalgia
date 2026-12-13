//! Tests for the saved-list commands whose value is the whole remainder of the
//! line: `open-list`, `play-list`, `rename-list`, `save-list-as`, and the seven
//! `add-…-to-list` variants. Each takes a bare, blank, or control-bearing value
//! as a refusal with its own `needs a …` line, trims a good one, and rejects an
//! unknown or extra-argument form.

use super::*;

// `open-list` takes the whole remainder as the saved list's name, trimmed, so
// a name with spaces and punctuation survives; a bare or blank one is refused
// rather than opening nothing, and a control character would split the line.
#[test]
fn an_open_list_line_without_a_name_is_refused() {
    for line in ["open-list", "open-list   ", "open-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("open-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "open-list Morning\tDrive",
        "open-list Morning\rDrive",
        "open-list Morning\u{7f}Drive",
        "open-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("open-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  open-list  Morning Drive? \n"),
        Ok(Command::OpenList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("open-listx"),
        Err("unknown command \"open-listx\"".to_string())
    );
}

// `play-list` takes the whole remainder as the saved list's name, trimmed, so
// a name with spaces and punctuation survives; a bare or blank one is refused
// rather than playing nothing, and a control character would split the line.
#[test]
fn a_play_list_line_without_a_name_is_refused() {
    for line in ["play-list", "play-list   ", "play-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("play-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "play-list Morning\tDrive",
        "play-list Morning\rDrive",
        "play-list Morning\u{7f}Drive",
        "play-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("play-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  play-list  Morning Drive? \n"),
        Ok(Command::PlayList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("play-listx"),
        Err("unknown command \"play-listx\"".to_string())
    );
}

// `rename-list` takes the whole remainder as the saved list's new name,
// trimmed, so a name with spaces and punctuation survives; a bare or blank
// one is refused rather than renaming nothing, and a control character would
// split the line.
#[test]
fn a_rename_list_line_without_a_name_is_refused() {
    for line in ["rename-list", "rename-list   ", "rename-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("rename-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "rename-list Morning\tDrive",
        "rename-list Morning\rDrive",
        "rename-list Morning\u{7f}Drive",
        "rename-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("rename-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  rename-list  Commute \n"),
        Ok(Command::RenameList("Commute".to_string()))
    );
    assert_eq!(
        parse_line("rename-listx"),
        Err("unknown command \"rename-listx\"".to_string())
    );
}

// `save-list-as` takes the whole remainder as the saved list's name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than saving nothing, and a control character would split the
// line.
#[test]
fn a_save_list_as_line_without_a_name_is_refused() {
    for line in ["save-list-as", "save-list-as   ", "save-list-as\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("save-list-as needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "save-list-as Morning\tDrive",
        "save-list-as Morning\rDrive",
        "save-list-as Morning\u{7f}Drive",
        "save-list-as Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("save-list-as takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  save-list-as  Morning Drive \n"),
        Ok(Command::SaveListAs("Morning Drive".to_string()))
    );
    assert_eq!(
        parse_line("save-list-asx"),
        Err("unknown command \"save-list-asx\"".to_string())
    );
    assert_eq!(parse_line("save-list"), Ok(Command::SaveList));
}

// `add-to-list` takes the whole remainder as the saved list's name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than appending nothing, and a control character would split
// the line.
#[test]
fn an_add_to_list_line_without_a_name_is_refused() {
    for line in ["add-to-list", "add-to-list   ", "add-to-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("add-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-to-list Morning\tDrive",
        "add-to-list Morning\rDrive",
        "add-to-list Morning\u{7f}Drive",
        "add-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-to-list  Morning Drive? \n"),
        Ok(Command::AddToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-to-listx"),
        Err("unknown command \"add-to-listx\"".to_string())
    );
}
// `add-current-to-list` follows `add-to-list`'s remainder rule: the whole
// trimmed remainder is the saved list's name, so spaces and punctuation
// survive; a bare or blank name, or one with a control character, is refused.
#[test]
fn an_add_current_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-current-to-list",
        "add-current-to-list   ",
        "add-current-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-current-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-current-to-list Morning\tDrive",
        "add-current-to-list Morning\rDrive",
        "add-current-to-list Morning\u{7f}Drive",
        "add-current-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err(
                "add-current-to-list takes a saved list name with no control characters"
                    .to_string()
            ),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-current-to-list  Morning Drive? \n"),
        Ok(Command::AddCurrentToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-current-to-listx"),
        Err("unknown command \"add-current-to-listx\"".to_string())
    );
}
// `add-all-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-to-list`; a bare or blank one is refused rather
// than appending nothing, and a control character would split the line.
#[test]
fn an_add_all_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-all-to-list",
        "add-all-to-list   ",
        "add-all-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-all-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-all-to-list Morning\tDrive",
        "add-all-to-list Morning\rDrive",
        "add-all-to-list Morning\u{7f}Drive",
        "add-all-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-all-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-all-to-list  Morning Drive? \n"),
        Ok(Command::AddAllToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-all-to-listx"),
        Err("unknown command \"add-all-to-listx\"".to_string())
    );
}
// `add-album-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-all-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_album_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-album-to-list",
        "add-album-to-list   ",
        "add-album-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-album-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-album-to-list Morning\tDrive",
        "add-album-to-list Morning\rDrive",
        "add-album-to-list Morning\u{7f}Drive",
        "add-album-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-album-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-album-to-list  Morning Drive? \n"),
        Ok(Command::AddAlbumToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-album-to-listx"),
        Err("unknown command \"add-album-to-listx\"".to_string())
    );
}
// `add-artist-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-album-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_artist_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-artist-to-list",
        "add-artist-to-list   ",
        "add-artist-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-artist-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-artist-to-list Morning\tDrive",
        "add-artist-to-list Morning\rDrive",
        "add-artist-to-list Morning\u{7f}Drive",
        "add-artist-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err(
                "add-artist-to-list takes a saved list name with no control characters".to_string()
            ),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-artist-to-list  Morning Drive? \n"),
        Ok(Command::AddArtistToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-artist-to-listx"),
        Err("unknown command \"add-artist-to-listx\"".to_string())
    );
}
// `add-list-to-list` likewise treats the whole trimmed remainder as the saved
// list's name: a bare or blank one is refused rather than appending nothing,
// and a control character would split the line.
#[test]
fn an_add_list_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-list-to-list",
        "add-list-to-list   ",
        "add-list-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-list-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-list-to-list Morning\tDrive",
        "add-list-to-list Morning\rDrive",
        "add-list-to-list Morning\u{7f}Drive",
        "add-list-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-list-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-list-to-list  Morning Drive? \n"),
        Ok(Command::AddListToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-list-to-listx"),
        Err("unknown command \"add-list-to-listx\"".to_string())
    );
}
// `add-group-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-artist-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_group_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-group-to-list",
        "add-group-to-list   ",
        "add-group-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-group-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-group-to-list Morning\tDrive",
        "add-group-to-list Morning\rDrive",
        "add-group-to-list Morning\u{7f}Drive",
        "add-group-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-group-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-group-to-list  Morning Drive? \n"),
        Ok(Command::AddGroupToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-group-to-listx"),
        Err("unknown command \"add-group-to-listx\"".to_string())
    );
}
