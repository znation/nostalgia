//! The `--print-views` arm's stream and exit-code contract, end to
//! end through the real binary: `src/cli/dispatch.rs`'s `PrintViews`
//! arm renders `ViewName::ALL`'s keys — every browse-view word `--view`
//! accepts, one per line, in `ALL` order — on stdout and exits 0 before
//! settings load, sign-in, or the window, adding nothing to stderr. The
//! parse is pinned in-process (`print_views_flag_prints_the_view_words`
//! in `src/cli/tests.rs`, which asserts the `CliAction` variant, not the
//! rendered text) and the eight words literally
//! (`view_name_keys_are_the_eight_root_words_in_all_order` in
//! `src/ipc/protocol/values.rs`); only a child process of the binary
//! can pin that the arm reaches stdout with every word in order and
//! stays silent on stderr — the glue no in-process test reaches.

mod common;

use std::path::PathBuf;

/// A settings path no test writes or reads: the arm answers before settings
/// load, so the override only keeps the child from resolving the developer's
/// own settings file. Unique per call.
fn settings_override() -> PathBuf {
    common::unique_temp_path("print-views").join("settings.ini")
}

/// The vocabulary `--print-views` renders: `ViewName::ALL`'s keys in `ALL`
/// order — the same eight words `view_name_keys_are_the_eight_root_words_in_all_order`
/// pins for the table itself. A renamed, reordered, or dropped view must move
/// this list with the table and the docs, or the arm's rendering has drifted
/// from the vocabulary `--view` accepts.
const EXPECTED_VIEWS: &[&str] = &[
    "all-songs",
    "all-albums",
    "recently-added",
    "recently-played",
    "playlists",
    "genres",
    "years",
    "composers",
];

#[test]
fn print_views_prints_the_eight_view_words_one_per_line_and_exits_0() {
    // `run_success` pins the family's success shape — exit code 0 and empty
    // stderr — so a refusal, a loader report, or a panic would fail here.
    let stdout = common::run_success(&["--print-views"], &settings_override());
    // The exact list pins the arm's whole rendering: every view word and no
    // other line (a saved view, a Debug-formatted list, a skipped or
    // reordered entry, or a trailing blank line would not match), one word
    // per line in `ALL` order.
    let printed: Vec<&str> = stdout.lines().collect();
    assert_eq!(printed, EXPECTED_VIEWS);
}
