//! Shared assertions for the commands whose value is the whole remainder of
//! the line. Each such command refuses a bare/blank value with its own
//! `needs a …` line, refuses a control-bearing value with its own `takes a …
//! with no control characters` line, trims a good value, and treats a longer
//! name as unknown; only the command name, the value's noun, and the parsed
//! variant differ.

use super::*;

/// A bare or blank line is refused with the command's own `needs a …` line
/// naming `noun`, rather than accepting an empty value.
pub(super) fn assert_missing_value_refused(command: &str, noun: &str) {
    for suffix in ["", "   ", "\t\r\n"] {
        let line = format!("{command}{suffix}");
        assert_eq!(
            parse_line(&line),
            Err(format!("{command} needs a {noun}")),
            "{line:?}"
        );
    }
}

/// A control character anywhere inside the value would split the line or ride
/// the acceptance echo raw, so it is refused with the command's own `takes a …
/// with no control characters` line.
pub(super) fn assert_control_characters_refused(command: &str, noun: &str) {
    for line in [
        format!("{command} before\tvalue"),
        format!("{command} before\rvalue"),
        format!("{command} before\u{7f}value"),
        format!("{command} before\0value"),
    ] {
        assert_eq!(
            parse_line(&line),
            Err(format!(
                "{command} takes a {noun} with no control characters"
            )),
            "{line:?}"
        );
    }
}

/// The whole remainder is trimmed, so whitespace around the value disappears
/// while the value's own spaces and punctuation survive.
pub(super) fn assert_value_trimmed(command: &str, value: &str, expected: Command) {
    assert_eq!(
        parse_line(&format!("  {command}  {value} \n")),
        Ok(expected)
    );
}

/// A name that merely starts with the command is unknown, not a value.
pub(super) fn assert_unknown_command(command: &str) {
    let line = format!("{command}x");
    assert_eq!(
        parse_line(&line),
        Err(format!("unknown command \"{line}\""))
    );
}
