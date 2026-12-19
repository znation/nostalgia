//! Escaping rules for text a stderr report carries.
//!
//! Reports quote paths and file text another account can choose. Debug-escaping
//! them keeps a control character from reaching the terminal raw, where it
//! could rewrite the report or split it into extra lines.

use std::path::Path;

/// Text from a saved path or an archive entry name as a report carries it:
/// debug-escaped, so a control character cannot reach the terminal raw.
pub(crate) fn escaped_report_text(text: &str) -> String {
    text.escape_debug().to_string()
}

/// A path as a report carries it: its display form, debug-escaped like
/// [`escaped_report_text`], so a control character in a configured directory
/// cannot drive the terminal the report is written to.
pub(crate) fn report_path(path: &Path) -> String {
    escaped_report_text(&path.display().to_string())
}

/// Text a reply carries as it reaches the terminal: every character that
/// needs escaping (a control character, or a Unicode format character such as
/// a direction override) is debug-escaped, so the text's owner cannot drive
/// the terminal that prints it. Ordinary printable text, including the quotes
/// this program's own listener puts around a Debug-formatted argument, is kept
/// as-is so a normal message still reads naturally.
///
/// One stance, three call sites: the client's [`crate::ipc::refusal`] escapes a
/// socket reply's reason with it, the remote `now-playing` query's handler
/// escapes the untrusted track label and the queued Play-next row's title in
/// its payload line with it, and the
/// read-only diagnostics' shared line renderer (`lines_text` in
/// `crate::cli`) escapes every saved item it prints, because the settings
/// loader keeps some of them (a note's id and value, a saved list's ids)
/// verbatim.
pub(crate) fn escape_terminal_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        let debug = character.escape_debug().to_string();
        if debug == character.to_string() || matches!(character, '"' | '\'' | '\\') {
            escaped.push(character);
        } else {
            escaped.push_str(&debug);
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaped_report_text_keeps_plain_text_and_escapes_terminal_controls() {
        assert_eq!(escaped_report_text("plain/path.ini"), "plain/path.ini");
        assert_eq!(
            escaped_report_text("bad\u{1b}[31m\nline"),
            "bad\\u{1b}[31m\\nline"
        );
    }

    #[test]
    fn report_path_escapes_terminal_controls_in_a_path() {
        let path = Path::new("/cfg/nostalgia\u{1b}[31m\n/settings.ini");

        let report = report_path(path);

        assert!(!report.contains('\u{1b}'), "{report}");
        assert!(!report.contains('\n'), "{report}");
        assert!(report.contains("\\u{1b}[31m\\n"), "{report}");
        assert!(report.contains("/cfg/nostalgia"), "{report}");
    }

    #[test]
    fn escape_terminal_text_keeps_printable_text_and_escapes_controls_and_format_characters() {
        // Ordinary printable text, including the quotes a listener puts around
        // a Debug-formatted argument, stays as-is.
        assert_eq!(
            escape_terminal_text("plain \"reason\" 100%"),
            "plain \"reason\" 100%"
        );
        // A control character is debug-escaped, not passed raw.
        assert_eq!(
            escape_terminal_text("bad\u{1b}[31m\nline"),
            "bad\\u{1b}[31m\\nline"
        );
        // A Unicode format character (a direction override) is escaped too.
        assert_eq!(
            escape_terminal_text("over\u{202e}ride"),
            "over\\u{202e}ride"
        );
    }
}
