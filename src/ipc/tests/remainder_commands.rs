//! Tests for the commands whose value is the whole remainder of the line.
//! Each takes a bare, blank, or control-bearing value as a refusal with its
//! own `needs a …` line, trims a good one, and rejects an unknown or
//! extra-argument form.

use super::remainder_helpers::{
    assert_control_characters_refused, assert_missing_value_refused, assert_unknown_command,
    assert_value_trimmed,
};
use super::*;

// `play-url` takes the whole remainder as the URL, trimmed, so a URL that
// carries spaces, a query's `?`/`&`, or a percent escape round-trips
// intact; a bare or blank one is refused rather than playing an empty box.
#[test]
fn a_play_url_line_without_a_url_is_refused() {
    assert_missing_value_refused("play-url", "URL");
    assert_value_trimmed(
        "play-url",
        "https://example.com/a b?x=1&y=%20",
        Command::PlayUrl("https://example.com/a b?x=1&y=%20".to_string()),
    );
    assert_unknown_command("play-url");
}

// `bookmark` takes the whole remainder as the URL, trimmed, with the same
// refusals as `play-url`. The one-word `bookmarks` panel toggle still parses
// because the remainder form needs whitespace after the name.
#[test]
fn a_bookmark_line_without_a_url_is_refused() {
    assert_missing_value_refused("bookmark", "URL");
    assert_value_trimmed(
        "bookmark",
        "https://radio.example/live",
        Command::Bookmark("https://radio.example/live".to_string()),
    );
    assert_eq!(parse_line("bookmarks"), Ok(Command::Bookmarks));
    assert_unknown_command("bookmark");
}

// A control character inside a bookmark URL would split the one-command line
// or ride the acceptance echo raw, so the listener refuses it, not just the
// CLI client; surrounding whitespace is still trimmed.
#[test]
fn a_bookmark_with_an_embedded_control_character_is_refused() {
    assert_control_characters_refused("bookmark", "URL");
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
    assert_missing_value_refused("delete-bookmark", "URL");
    assert_control_characters_refused("delete-bookmark", "URL");
    assert_value_trimmed(
        "delete-bookmark",
        "https://radio.example/live?x=1",
        Command::DeleteBookmark("https://radio.example/live?x=1".to_string()),
    );
    assert_unknown_command("delete-bookmark");
}

// `save-preset-as` takes the whole remainder as the preset name, trimmed, so a
// name with spaces and punctuation survives; a bare or blank one is refused
// rather than saving nothing, and a control character would split the line.
#[test]
fn a_save_preset_as_line_without_a_name_is_refused() {
    assert_missing_value_refused("save-preset-as", "preset name");
    assert_control_characters_refused("save-preset-as", "preset name");
    assert_value_trimmed(
        "save-preset-as",
        "My Studio",
        Command::SavePresetAs("My Studio".to_string()),
    );
    assert_unknown_command("save-preset-as");
    assert_eq!(parse_line("save-preset"), Ok(Command::SavePreset));
}

// `set-note` takes the whole remainder as the note, trimmed, so spaces and
// punctuation survive; a bare or blank one is refused rather than deleting a
// note, and a control character would split the line. `clear-note` takes no
// argument.
#[test]
fn a_set_note_line_without_a_note_is_refused() {
    assert_missing_value_refused("set-note", "note");
    assert_control_characters_refused("set-note", "note");
    assert_value_trimmed(
        "set-note",
        "Great take!",
        Command::SetNote("Great take!".to_string()),
    );
    assert_unknown_command("set-note");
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
    assert_missing_value_refused("set-title-format", "format");
    assert_control_characters_refused("set-title-format", "format");
    assert_value_trimmed(
        "set-title-format",
        "%a - %t",
        Command::SetTitleFormat("%a - %t".to_string()),
    );
    assert_unknown_command("set-title-format");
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
    assert_missing_value_refused("set-skin", "skin pack path");
    assert_control_characters_refused("set-skin", "skin pack path");
    assert_value_trimmed(
        "set-skin",
        "/packs/classic pack.wsz",
        Command::SetSkin("/packs/classic pack.wsz".to_string()),
    );
    assert_unknown_command("set-skin");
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
    assert_missing_value_refused("set-output-device", "device name");
    assert_control_characters_refused("set-output-device", "device name");
    assert_value_trimmed(
        "set-output-device",
        "Headphones",
        Command::SetOutputDevice("Headphones".to_string()),
    );
    assert_unknown_command("set-output-device");
    assert_eq!(
        parse_line("clear-output-device"),
        Ok(Command::ClearOutputDevice)
    );
    assert_eq!(
        parse_line("clear-output-device extra"),
        Err("unexpected argument \"extra\" after \"clear-output-device\"".to_string())
    );
}

// `set-key` takes the whole remainder as the `action=keysym` pair, trimmed,
// so a padded pair keeps its `=` and sides; a bare or blank one is refused
// rather than binding nothing, and a control character would split the line.
// The pair's own rules — no `=`, a blank side, an unknown action, a
// malformed keysym, a claimed chord — are the handler's, not the parser's:
// the wire carries the pair verbatim and the running handler answers a
// malformed one with its own stderr line.
#[test]
fn a_set_key_line_without_a_value_is_refused() {
    assert_missing_value_refused("set-key", "action=keysym");
    assert_control_characters_refused("set-key", "action=keysym");
    assert_value_trimmed("set-key", "next=j", Command::SetKey("next=j".to_string()));
    assert_eq!(
        parse_line("set-key next"),
        Ok(Command::SetKey("next".to_string()))
    );
    assert_unknown_command("set-key");
}

// `eq-preset` takes the whole remainder as the preset name, trimmed, so a
// built-in name with spaces and punctuation survives; a bare or blank one is
// refused rather than applying nothing, and a control character would split
// the line.
#[test]
fn an_eq_preset_line_without_a_name_is_refused() {
    assert_missing_value_refused("eq-preset", "preset name");
    assert_control_characters_refused("eq-preset", "preset name");
    assert_value_trimmed(
        "eq-preset",
        "Full Bass & Treble",
        Command::EqPreset("Full Bass & Treble".to_string()),
    );
    assert_unknown_command("eq-preset");
}

// `rename-preset` takes the whole remainder as the new preset name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than renaming to nothing, and a control character would split
// the line.
#[test]
fn a_rename_preset_line_without_a_name_is_refused() {
    assert_missing_value_refused("rename-preset", "preset name");
    assert_control_characters_refused("rename-preset", "preset name");
    assert_value_trimmed(
        "rename-preset",
        "Fuzz Supreme",
        Command::RenamePreset("Fuzz Supreme".to_string()),
    );
    assert_unknown_command("rename-preset");
}

// `delete-preset` takes the whole remainder as the preset name, trimmed, so a
// saved custom's name with spaces and punctuation survives; a bare or blank
// one is refused rather than deleting nothing, and a control character would
// split the line.
#[test]
fn a_delete_preset_line_without_a_name_is_refused() {
    assert_missing_value_refused("delete-preset", "preset name");
    assert_control_characters_refused("delete-preset", "preset name");
    assert_value_trimmed(
        "delete-preset",
        "My Studio",
        Command::DeletePreset("My Studio".to_string()),
    );
    assert_unknown_command("delete-preset");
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
