//! The `--print-actions` arm's stream and exit-code contract, end to end
//! through the real binary: `src/cli/dispatch.rs`'s `PrintActions` arm
//! renders the keymap's `ACTIONS` table — every action name `--set-key`
//! accepts, one per line, in table order — on stdout and exits 0 before
//! settings load, sign-in, or the window, adding nothing to stderr. The
//! parse is pinned in-process (`print_actions_flag_prints_the_action_names`
//! in `src/cli/tests.rs`) and the table's vocabulary literally
//! (`the_set_key_action_vocabulary_is_pinned_literally` in
//! `src/cli/tests/flag_argument_text.rs`); only a child process of the
//! binary can pin that the arm reaches stdout with every name in order and
//! stays silent on stderr — the glue no in-process test reaches.

mod common;

use std::path::PathBuf;

/// A settings path no test writes or reads: the arm answers before settings
/// load, so the override only keeps the child from resolving the developer's
/// own settings file. Unique per call.
fn settings_override() -> PathBuf {
    common::unique_temp_path("print-actions").join("settings.ini")
}

/// The vocabulary `--print-actions` renders: every name in the keymap's
/// `ACTIONS` table, one per line, in table order — the same list
/// `the_set_key_action_vocabulary_is_pinned_literally` pins for the table
/// itself. A new, renamed, or dropped action must move this list with the
/// table and the docs, or the arm's rendering has drifted from the vocabulary
/// `--set-key` accepts.
const EXPECTED_ACTIONS: &[&str] = &[
    "previous",
    "previous-album",
    "play",
    "pause",
    "stop",
    "fade-out",
    "next",
    "next-album",
    "repeat",
    "shuffle",
    "always-on-top",
    "time-display",
    "equalizer-panel",
    "library-panel",
    "preferences",
    "jump-file",
    "play-url",
    "save-list",
    "bookmarks",
    "open-selected",
    "open-browse-context",
    "back",
    "remove-selected",
    "scroll-top",
    "scroll-bottom",
    "scroll-page-down",
    "scroll-page-up",
    "reload-library",
    "volume-up",
    "volume-down",
    "balance-left",
    "balance-right",
    "seek-backward",
    "seek-forward",
    "search",
    "first-track",
    "last-track",
    "reverse-browse",
    "randomize-browse",
    "window-shade",
    "visualization-window",
    "jump-time",
    "stop-after-current",
    "remove-all",
    "move-browse-selection-up",
    "move-browse-selection-down",
    "about",
    "move-row-up",
    "move-row-down",
    "move-row-to-top",
    "move-row-to-bottom",
];

#[test]
fn print_actions_prints_every_action_name_one_per_line_in_table_order_and_exits_0() {
    // `run_success` pins the family's success shape — exit code 0 and empty
    // stderr — so a refusal, a loader report, or a panic would fail here.
    let stdout = common::run_success(&["--print-actions"], &settings_override());
    // The exact list pins the arm's whole rendering: every table name and
    // no other line (a chord, a saved override, a Debug-formatted list, a
    // skipped or reordered entry, or a trailing blank line would not match),
    // one name per line in `ACTIONS` order.
    let printed: Vec<&str> = stdout.lines().collect();
    assert_eq!(printed, EXPECTED_ACTIONS);
}
