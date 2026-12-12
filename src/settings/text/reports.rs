//! The stderr-shaped wording the settings parse reports an unusable line
//! with, and the per-file cap that keeps a damaged file from flooding
//! stderr at startup.

use crate::settings::keymap::KeyBindingProblem;

/// The most unusable lines one [`crate::settings::Settings::from_text_with_reports`] call
/// reports individually. A file gone truly bad — a truncated save, a
/// hand-mangled one — could otherwise flood stderr with thousands of lines
/// at startup, so the rest are summed into one closing line.
pub(super) const MAX_LINE_REPORTS: usize = 20;

/// The longest echoed line a report carries, before a truncation marker.
/// The line number already locates the line, so the echo only has to be
/// recognizable; a bloated id-list line must not fill a report with its tail.
const REPORT_ECHO_LIMIT: usize = 80;

/// Collects the reports one [`crate::settings::Settings::from_text_with_reports`]
/// call returns, under [`MAX_LINE_REPORTS`]: the reports it shows and a count
/// of the ones past the cap, so every unusable line still counts toward the
/// closing summary when it is not printed individually. The parse function
/// records each line through this type, so it never threads the shown list and
/// the hidden count separately.
#[derive(Default)]
pub(super) struct Reports {
    shown: Vec<String>,
    beyond_cap: usize,
    damaged: bool,
}

impl Reports {
    /// Record a line's outcome: `applied` costs no report, while a skipped
    /// line is reported against its `number`, `key`, and echoed `value`.
    pub(super) fn applied(&mut self, applied: bool, number: usize, key: &str, value: &str) {
        if !applied {
            self.damaged = true;
        }
        self.push((!applied).then(|| unusable_value_report(number, key, value)));
    }

    /// Record a recognized key whose value cannot be used, so the setting
    /// keeps the value it already had.
    pub(super) fn unusable(&mut self, number: usize, key: &str, value: &str) {
        self.damaged = true;
        self.push(Some(unusable_value_report(number, key, value)));
    }

    /// Record a `key-<action>` row's outcome: `Ok` costs no report, while a
    /// refusal names the line, the value, and the broken key-binding rule.
    pub(super) fn key_binding(
        &mut self,
        result: Result<(), KeyBindingProblem>,
        number: usize,
        key: &str,
        value: &str,
    ) {
        if let Err(problem) = result {
            self.damaged = true;
            self.push(Some(unusable_key_binding_report(
                number, key, value, problem,
            )));
        }
    }

    /// Record a non-blank line with no `=`.
    pub(super) fn not_a_key_value(&mut self, number: usize, line: &str) {
        self.damaged = true;
        self.push(Some(not_a_key_value_line_report(number, line)));
    }

    /// Record a key the player does not recognize — a newer player's setting,
    /// or a typo — without marking the file damaged: every recognized line
    /// still parsed, so the snapshot is complete for the fields it names.
    pub(super) fn unknown_key(&mut self, number: usize, key: &str) {
        self.push(Some(unknown_key_report(number, key)));
    }

    /// Whether a recognized line could not be applied, so the parsed snapshot
    /// may hold a default where the file holds a value this player cannot
    /// read.
    pub(super) fn damaged(&self) -> bool {
        self.damaged
    }

    /// Collect `report` unless the per-file cap is reached, counting every
    /// unusable line either way so the closing summary names the rest.
    pub(super) fn push(&mut self, report: Option<String>) {
        if let Some(report) = report {
            self.beyond_cap += 1;
            if self.shown.len() < MAX_LINE_REPORTS {
                self.shown.push(report);
            }
        }
    }

    /// The reports to return, with the closing summary appended when lines
    /// past [`MAX_LINE_REPORTS`] were hidden.
    pub(super) fn finish(mut self) -> Vec<String> {
        if self.beyond_cap > MAX_LINE_REPORTS {
            self.shown.push(line_reports_capped_report(
                self.beyond_cap - MAX_LINE_REPORTS,
            ));
        }
        self.shown
    }
}

/// The report for a non-blank line with no `=`: names the line number and an
/// echo truncated to [`REPORT_ECHO_LIMIT`], and says the other lines still
/// load, so a hand-edited stray line is located instead of silently ignored.
/// The echo is escaped first: a settings file can be replaced by another
/// account while a legacy directory is group-writable, and the reports go to
/// the user's terminal, so a line carrying a terminal escape sequence must
/// read as text rather than reach the terminal raw.
pub(super) fn not_a_key_value_line_report(number: usize, line: &str) -> String {
    format!(
        "ignoring settings line {number} ({}): it is not a key=value line, so \
         nothing is loaded from it; the other settings lines still load",
        echo_bounded(line),
    )
}

/// The report for a key the player does not recognize (a misspelled one,
/// say): names the line number and the key, and says nothing was loaded from
/// it, so a typo'd key is explained instead of silently ignored. The key is
/// escaped like a line echo, since it, too, comes from the settings file and
/// reaches the terminal.
pub(super) fn unknown_key_report(number: usize, key: &str) -> String {
    format!(
        "ignoring settings line {number}: unknown key '{}', so no setting \
         is loaded from it; the other settings lines still load",
        echo_bounded(key),
    )
}

/// The report for a recognized key whose value cannot be used (a malformed
/// number, boolean, word, position, band index, preset name, or line shape):
/// names the line number, the key, and the offending value, and says the line
/// is skipped, so the setting keeps the value it already had — its default, or
/// the value an earlier line of the same file set. The key and value are
/// escaped and bounded like a line echo: an `eq_band_` family key keeps the
/// file's own text, and a value can be a long id list or a stray paste, so
/// neither is all constant or necessarily short.
pub(super) fn unusable_value_report(number: usize, key: &str, value: &str) -> String {
    let (key, value) = (echo_bounded(key), echo_bounded(value));
    format!(
        "ignoring settings line {number}: the '{key}' value '{value}' cannot be used, \
         so that setting keeps the value it already had; the other settings lines still load"
    )
}

/// The closing report for a file with more unusable lines than
/// [`MAX_LINE_REPORTS`]: names how many further lines were not reported, so
/// the count is not silently lost to the cap.
pub(super) fn line_reports_capped_report(hidden: usize) -> String {
    format!(
        "…and {hidden} further unusable settings lines are not reported; \
         the other settings lines still load"
    )
}

/// The report for a `key-<action>` row the keymap refused: names the line,
/// the row, the value, and which rule it broke, so a hand-edited binding is
/// fixable from the report instead of only being skipped. The key and value
/// are escaped like every other settings-file text.
pub(super) fn unusable_key_binding_report(
    number: usize,
    key: &str,
    value: &str,
    problem: KeyBindingProblem,
) -> String {
    let (key, value) = (echo_bounded(key), echo_bounded(value));
    match problem {
        KeyBindingProblem::UnknownAction => format!(
            "ignoring settings line {number}: '{key}' names an unknown action, so no \
             binding changes; the other settings lines still load"
        ),
        KeyBindingProblem::MalformedKeysym => format!(
            "ignoring settings line {number}: the '{key}' value '{value}' is not a valid \
             keysym (one non-control, non-whitespace character or a named key, optionally \
             prefixed by ctrl+ (or control+), shift+, alt+, and logo+ (or cmd+), each at most \
             once), so that action keeps the binding it already had; the other settings \
             lines still load"
        ),
        KeyBindingProblem::AlreadyClaimed { action } => format!(
            "ignoring settings line {number}: the '{key}' value '{value}' is already \
             claimed by the '{action}' override, so that action keeps the binding it \
             already had; the other settings lines still load"
        ),
    }
}

/// The text as a report echoes it: whole when it fits [`REPORT_ECHO_LIMIT`],
/// else the leading characters and a truncation marker, so a bloated id-list
/// line, settings key, or keysym value does not fill the report. Each echoed
/// character is escaped, so a control character or a direction-override
/// character reads as text instead of driving the terminal.
fn echo_bounded(text: &str) -> String {
    let mut chars = text.chars();
    let mut echo = String::new();
    for character in chars.by_ref().take(REPORT_ECHO_LIMIT) {
        echo.extend(character.escape_debug());
    }
    if chars.next().is_some() {
        echo.push('…');
    }
    echo
}
