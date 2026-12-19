//! The `--print-sort-fields` arm's stream and exit-code contract, end to
//! end through the real binary: `src/cli/dispatch.rs`'s `PrintSortFields`
//! arm renders `SortField::ALL`'s keys — every sort field word `--sort`
//! and `--sort-desc` accept, one per line, in `ALL` order — on stdout and
//! exits 0 before settings load, sign-in, or the window, adding nothing to
//! stderr. The parse is pinned in-process
//! (`print_sort_fields_flag_prints_the_sort_field_words` in
//! `src/cli/tests.rs`, which asserts the `CliAction` variant, not the
//! rendered text) and the six words literally
//! (`sort_field_keys_are_the_words_the_sort_flags_accept` in
//! `src/cli/tests.rs`); only a child process of the binary can pin that the
//! arm reaches stdout with every word in order and stays silent on stderr —
//! the glue no in-process test reaches.

mod common;

use std::path::PathBuf;

/// A settings path no test writes or reads: the arm answers before settings
/// load, so the override only keeps the child from resolving the developer's
/// own settings file. Unique per call.
fn settings_override() -> PathBuf {
    common::unique_temp_path("print-sort-fields").join("settings.ini")
}

/// The vocabulary `--print-sort-fields` renders: `SortField::ALL`'s keys in
/// `ALL` order — the same six words
/// `sort_field_keys_are_the_words_the_sort_flags_accept` pins for the table
/// itself. A renamed, reordered, or dropped field must move this list with
/// the table and the docs, or the arm's rendering has drifted from the
/// vocabulary `--sort`/`--sort-desc` accept.
const EXPECTED_SORT_FIELDS: &[&str] = &["name", "artist", "album", "track", "length", "year"];

#[test]
fn print_sort_fields_prints_the_six_field_words_one_per_line_and_exits_0() {
    // `run_success` pins the family's success shape — exit code 0 and empty
    // stderr — so a refusal, a loader report, or a panic would fail here.
    let stdout = common::run_success(&["--print-sort-fields"], &settings_override());
    // The exact list pins the arm's whole rendering: every field word and no
    // other line (a saved field, a Debug-formatted list, a skipped or
    // reordered entry, or a trailing blank line would not match), one word
    // per line in `ALL` order.
    let printed: Vec<&str> = stdout.lines().collect();
    assert_eq!(printed, EXPECTED_SORT_FIELDS);
}
