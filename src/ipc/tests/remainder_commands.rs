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
