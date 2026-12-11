//! The stderr-shaped wording the settings parse reports an unusable line
//! with, and the per-file cap that keeps a damaged file from flooding
//! stderr at startup.

/// The most unusable lines one [`crate::settings::Settings::from_text_with_reports`] call
/// reports individually. A file gone truly bad — a truncated save, a
/// hand-mangled one — could otherwise flood stderr with thousands of lines
/// at startup, so the rest are summed into one closing line.
pub(super) const MAX_LINE_REPORTS: usize = 20;

/// The longest echoed line a report carries, before a truncation marker.
/// The line number already locates the line, so the echo only has to be
/// recognizable; a bloated id-list line must not fill a report with its tail.
const REPORT_ECHO_LIMIT: usize = 80;

/// `Some(report)` when the line was not applied, `None` when it was: the
/// shape [`record_report`] collects, so an applied line costs no report.
pub(super) fn unusable_value(applied: bool, number: usize, key: &str) -> Option<String> {
    (!applied).then(|| unusable_value_report(number, key))
}

/// Collect one report unless the per-file cap is reached, counting every
/// unusable line either way so the closing summary names the rest.
pub(super) fn record_report(
    reports: &mut Vec<String>,
    beyond_cap: &mut usize,
    report: Option<String>,
) {
    if let Some(report) = report {
        *beyond_cap += 1;
        if reports.len() < MAX_LINE_REPORTS {
            reports.push(report);
        }
    }
}

/// The report for a non-blank line with no `=`: names the line number and an
/// echo truncated to [`REPORT_ECHO_LIMIT`], and says the other lines still
/// load, so a hand-edited stray line is located instead of silently ignored.
pub(super) fn not_a_key_value_line_report(number: usize, line: &str) -> String {
    format!(
        "ignoring settings line {number} ({}): it is not a key=value line, so \
         nothing is loaded from it; the other settings lines still load",
        echo_line(line),
    )
}

/// The report for a key the player does not recognize (a misspelled one,
/// say): names the line number and the key, and says nothing was loaded from
/// it, so a typo'd key is explained instead of silently ignored.
pub(super) fn unknown_key_report(number: usize, key: &str) -> String {
    format!(
        "ignoring settings line {number}: unknown key '{key}', so no setting \
         is loaded from it; the other settings lines still load"
    )
}

/// The report for a recognized key whose value cannot be used (a malformed
/// number, boolean, word, position, band index, preset name, or line shape):
/// names the line number and the key, and says the setting keeps its
/// default, so a value that resets a control is explained instead of silent.
pub(super) fn unusable_value_report(number: usize, key: &str) -> String {
    format!(
        "ignoring settings line {number}: the '{key}' value cannot be used, \
         so that setting keeps its default; the other settings lines still load"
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

/// The line as a report echoes it: whole when it fits
/// [`REPORT_ECHO_LIMIT`], else the leading characters and a truncation
/// marker, so a bloated id-list line does not fill the report.
fn echo_line(line: &str) -> String {
    if line.chars().count() <= REPORT_ECHO_LIMIT {
        line.to_owned()
    } else {
        let mut echo: String = line.chars().take(REPORT_ECHO_LIMIT).collect();
        echo.push('…');
        echo
    }
}
