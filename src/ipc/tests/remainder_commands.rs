//! Tests for the commands whose value is the whole remainder of the line.
//! Each takes a bare, blank, or control-bearing value as a refusal with its
//! own `needs a …` line, trims a good one, and rejects an unknown or
//! extra-argument form.

use super::*;

// `play-url` takes the whole remainder as the URL, trimmed, so a URL that
// carries spaces, a query's `?`/`&`, or a percent escape round-trips
// intact; a bare or blank one is refused rather than playing an empty box.
#[test]
fn a_play_url_line_without_a_url_is_refused() {
    for line in ["play-url", "play-url   ", "play-url\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("play-url needs a URL".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  play-url  https://example.com/a b?x=1&y=%20 \n"),
        Ok(Command::PlayUrl(
            "https://example.com/a b?x=1&y=%20".to_string()
        ))
    );
    assert_eq!(
        parse_line("play-urlx"),
        Err("unknown command \"play-urlx\"".to_string())
    );
}

// `bookmark` takes the whole remainder as the URL, trimmed, with the same
// refusals as `play-url`. The one-word `bookmarks` panel toggle still parses
// because the remainder form needs whitespace after the name.
#[test]
fn a_bookmark_line_without_a_url_is_refused() {
    for line in ["bookmark", "bookmark   ", "bookmark\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("bookmark needs a URL".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  bookmark  https://radio.example/live \n"),
        Ok(Command::Bookmark("https://radio.example/live".to_string()))
    );
    assert_eq!(parse_line("bookmarks"), Ok(Command::Bookmarks));
    assert_eq!(
        parse_line("bookmarkx"),
        Err("unknown command \"bookmarkx\"".to_string())
    );
}

// A control character inside a bookmark URL would split the one-command line
// or ride the acceptance echo raw, so the listener refuses it, not just the
// CLI client; surrounding whitespace is still trimmed.
#[test]
fn a_bookmark_with_an_embedded_control_character_is_refused() {
    for line in [
        "bookmark https://example.com/a\tb",
        "bookmark https://example.com/a\rb",
        "bookmark https://example.com/a\u{7f}b",
        "bookmark https://example.com/a\0b",
    ] {
        assert_eq!(
            parse_line(line),
            Err("bookmark takes a URL with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("bookmark\thttps://example.com/a b\r\n"),
        Ok(Command::Bookmark("https://example.com/a b".to_string()))
    );
}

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

// `delete-bookmark` takes the whole remainder as the URL, trimmed, so a URL
// with spaces or a query survives; a bare or blank one is refused rather than
// deleting nothing, and a control character would split the line.
#[test]
fn a_delete_bookmark_line_without_a_url_is_refused() {
    for line in [
        "delete-bookmark",
        "delete-bookmark   ",
        "delete-bookmark\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("delete-bookmark needs a URL".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "delete-bookmark https://radio.example/\tlive",
        "delete-bookmark https://radio.example/\rlive",
        "delete-bookmark https://radio.example/\u{7f}live",
        "delete-bookmark https://radio.example/\0live",
    ] {
        assert_eq!(
            parse_line(line),
            Err("delete-bookmark takes a URL with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  delete-bookmark  https://radio.example/live?x=1 \n"),
        Ok(Command::DeleteBookmark(
            "https://radio.example/live?x=1".to_string()
        ))
    );
    assert_eq!(
        parse_line("delete-bookmarkx"),
        Err("unknown command \"delete-bookmarkx\"".to_string())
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

// `save-preset-as` takes the whole remainder as the preset name, trimmed, so a
// name with spaces and punctuation survives; a bare or blank one is refused
// rather than saving nothing, and a control character would split the line.
#[test]
fn a_save_preset_as_line_without_a_name_is_refused() {
    for line in [
        "save-preset-as",
        "save-preset-as   ",
        "save-preset-as\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("save-preset-as needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "save-preset-as My\tStudio",
        "save-preset-as My\rStudio",
        "save-preset-as My\u{7f}Studio",
        "save-preset-as My\0Studio",
    ] {
        assert_eq!(
            parse_line(line),
            Err("save-preset-as takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  save-preset-as  My Studio \n"),
        Ok(Command::SavePresetAs("My Studio".to_string()))
    );
    assert_eq!(
        parse_line("save-preset-asx"),
        Err("unknown command \"save-preset-asx\"".to_string())
    );
    assert_eq!(parse_line("save-preset"), Ok(Command::SavePreset));
}

// `set-note` takes the whole remainder as the note, trimmed, so spaces and
// punctuation survive; a bare or blank one is refused rather than deleting a
// note, and a control character would split the line. `clear-note` takes no
// argument.
#[test]
fn a_set_note_line_without_a_note_is_refused() {
    for line in ["set-note", "set-note   ", "set-note\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("set-note needs a note".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-note Great\ttake",
        "set-note Great\rtake",
        "set-note Great\u{7f}take",
        "set-note Great\0take",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-note takes a note with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-note  Great take! \n"),
        Ok(Command::SetNote("Great take!".to_string()))
    );
    assert_eq!(
        parse_line("set-notex"),
        Err("unknown command \"set-notex\"".to_string())
    );
    assert_eq!(parse_line("clear-note"), Ok(Command::ClearNote));
    assert_eq!(
        parse_line("clear-note extra"),
        Err("unexpected argument \"extra\" after \"clear-note\"".to_string())
    );
}

// `set-title-format` takes the whole remainder as the format, trimmed, so
// tokens and their surrounding spaces survive; a bare or blank one is refused
// rather than clearing the format, and a control character would split the
// line. `clear-title-format` takes no argument.
#[test]
fn a_set_title_format_line_without_a_format_is_refused() {
    for line in [
        "set-title-format",
        "set-title-format   ",
        "set-title-format\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-title-format needs a format".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-title-format %a\t- %t",
        "set-title-format %a\r- %t",
        "set-title-format %a\u{7f}- %t",
        "set-title-format %a\0- %t",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-title-format takes a format with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-title-format  %a - %t \n"),
        Ok(Command::SetTitleFormat("%a - %t".to_string()))
    );
    assert_eq!(
        parse_line("set-title-formatx"),
        Err("unknown command \"set-title-formatx\"".to_string())
    );
    assert_eq!(
        parse_line("clear-title-format"),
        Ok(Command::ClearTitleFormat)
    );
    assert_eq!(
        parse_line("clear-title-format extra"),
        Err("unexpected argument \"extra\" after \"clear-title-format\"".to_string())
    );
}

// `set-skin` takes the whole remainder as the pack path, trimmed, so a path's
// spaces survive; a bare or blank one is refused rather than clearing the
// saved pack, and a control character would split the line. `clear-skin`
// takes no argument.
#[test]
fn a_set_skin_line_without_a_path_is_refused() {
    for line in ["set-skin", "set-skin   ", "set-skin\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("set-skin needs a skin pack path".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-skin /packs\tclassic.wsz",
        "set-skin /packs\rclassic.wsz",
        "set-skin /packs\u{7f}classic.wsz",
        "set-skin /packs\0classic.wsz",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-skin takes a skin pack path with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-skin  /packs/classic pack.wsz \n"),
        Ok(Command::SetSkin("/packs/classic pack.wsz".to_string()))
    );
    assert_eq!(
        parse_line("set-skinx"),
        Err("unknown command \"set-skinx\"".to_string())
    );
    assert_eq!(parse_line("clear-skin"), Ok(Command::ClearSkin));
    assert_eq!(
        parse_line("clear-skin extra"),
        Err("unexpected argument \"extra\" after \"clear-skin\"".to_string())
    );
}

// `set-output-device` takes the whole remainder as the device name, trimmed,
// so a name's internal spaces survive; a bare or blank one is refused rather
// than selecting the host default, and a control character would split the
// line. `clear-output-device` takes no argument.
#[test]
fn a_set_output_device_line_without_a_device_is_refused() {
    for line in [
        "set-output-device",
        "set-output-device   ",
        "set-output-device\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-output-device needs a device name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-output-device Head\tphones",
        "set-output-device Head\rphones",
        "set-output-device Head\u{7f}phones",
        "set-output-device Head\0phones",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-output-device takes a device name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-output-device  Headphones \n"),
        Ok(Command::SetOutputDevice("Headphones".to_string()))
    );
    assert_eq!(
        parse_line("set-output-devicex"),
        Err("unknown command \"set-output-devicex\"".to_string())
    );
    assert_eq!(
        parse_line("clear-output-device"),
        Ok(Command::ClearOutputDevice)
    );
    assert_eq!(
        parse_line("clear-output-device extra"),
        Err("unexpected argument \"extra\" after \"clear-output-device\"".to_string())
    );
}

// `eq-preset` takes the whole remainder as the preset name, trimmed, so a
// built-in name with spaces and punctuation survives; a bare or blank one is
// refused rather than applying nothing, and a control character would split
// the line.
#[test]
fn an_eq_preset_line_without_a_name_is_refused() {
    for line in ["eq-preset", "eq-preset   ", "eq-preset\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("eq-preset needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "eq-preset Rock\tPop",
        "eq-preset Rock\rPop",
        "eq-preset Rock\u{7f}Pop",
        "eq-preset Rock\0Pop",
    ] {
        assert_eq!(
            parse_line(line),
            Err("eq-preset takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  eq-preset  Full Bass & Treble \n"),
        Ok(Command::EqPreset("Full Bass & Treble".to_string()))
    );
    assert_eq!(
        parse_line("eq-presetx"),
        Err("unknown command \"eq-presetx\"".to_string())
    );
}

// `rename-preset` takes the whole remainder as the new preset name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than renaming to nothing, and a control character would split
// the line.
#[test]
fn a_rename_preset_line_without_a_name_is_refused() {
    for line in ["rename-preset", "rename-preset   ", "rename-preset\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("rename-preset needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "rename-preset Fuzz\tSupreme",
        "rename-preset Fuzz\rSupreme",
        "rename-preset Fuzz\u{7f}Supreme",
        "rename-preset Fuzz\0Supreme",
    ] {
        assert_eq!(
            parse_line(line),
            Err("rename-preset takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  rename-preset  Fuzz Supreme \n"),
        Ok(Command::RenamePreset("Fuzz Supreme".to_string()))
    );
    assert_eq!(
        parse_line("rename-presetx"),
        Err("unknown command \"rename-presetx\"".to_string())
    );
}

// `delete-preset` takes the whole remainder as the preset name, trimmed, so a
// saved custom's name with spaces and punctuation survives; a bare or blank
// one is refused rather than deleting nothing, and a control character would
// split the line.
#[test]
fn a_delete_preset_line_without_a_name_is_refused() {
    for line in ["delete-preset", "delete-preset   ", "delete-preset\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("delete-preset needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "delete-preset My\tStudio",
        "delete-preset My\rStudio",
        "delete-preset My\u{7f}Studio",
        "delete-preset My\0Studio",
    ] {
        assert_eq!(
            parse_line(line),
            Err("delete-preset takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  delete-preset  My Studio \n"),
        Ok(Command::DeletePreset("My Studio".to_string()))
    );
    assert_eq!(
        parse_line("delete-presetx"),
        Err("unknown command \"delete-presetx\"".to_string())
    );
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
// A search query takes the whole remainder, trimmed, so its internal spaces
// and punctuation survive; a bare or blank one is refused rather than
// submitting an empty box, and a control character would split the line.
#[test]
fn a_search_line_without_a_query_is_refused() {
    for line in [
        "search",
        "search   ",
        "search\t\r\n",
        "catalog-search",
        "catalog-search   ",
        "catalog-search\t\r\n",
        "search echo\tart",
        "search echo\nart",
        "search echo\u{7f}art",
        "search echo\0art",
        "catalog-search echo\tart",
        "catalog-search echo\nart",
        "catalog-search echo\u{7f}art",
        "catalog-search echo\0art",
    ] {
        assert!(parse_line(line).is_err(), "{line:?} must be refused");
    }
    assert_eq!(
        parse_line("  search  far away? \n"),
        Ok(Command::Search("far away?".to_string()))
    );
    assert_eq!(
        parse_line("catalog-search  catalog hit\r\n"),
        Ok(Command::CatalogSearch("catalog hit".to_string()))
    );
}
