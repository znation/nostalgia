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
}
