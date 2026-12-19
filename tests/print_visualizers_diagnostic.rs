//! The `--print-visualizers` arm's stream and exit-code contract, end to
//! end through the real binary: `src/cli/dispatch.rs`'s `PrintVisualizers`
//! arm renders `VisualizerMode::ALL`'s keys — every mode word `--visualizer`
//! accepts, one per line, in `ALL` order — on stdout and exits 0 before
//! settings load, sign-in, or the window, adding nothing to stderr. The
//! parse is pinned in-process (`print_visualizers_flag_prints_the_mode_words`
//! in `src/cli/tests.rs`) and the three words literally
//! (`all_names_the_three_words_the_cli_accepts` in
//! `src/settings/visualizer_mode.rs`); only a child process of the binary
//! can pin that the arm reaches stdout with every word in order and stays
//! silent on stderr — the glue no in-process test reaches.

mod common;

use std::path::PathBuf;

/// A settings path no test writes or reads: the arm answers before settings
/// load, so the override only keeps the child from resolving the developer's
/// own settings file. Unique per call.
fn settings_override() -> PathBuf {
    common::unique_temp_path("print-visualizers").join("settings.ini")
}

/// The vocabulary `--print-visualizers` renders: `VisualizerMode::ALL`'s
/// keys in `ALL` order — `spectrum`, `scope`, `off` — the same words
/// `all_names_the_three_words_the_cli_accepts` pins for the table itself. A
/// renamed, reordered, or dropped mode must move this list with the table
/// and the docs, or the arm's rendering has drifted from the vocabulary
/// `--visualizer` accepts.
const EXPECTED_MODES: &[&str] = &["spectrum", "scope", "off"];

#[test]
fn print_visualizers_prints_the_three_mode_words_one_per_line_and_exits_0() {
    // `run_success` pins the family's success shape — exit code 0 and empty
    // stderr — so a refusal, a loader report, or a panic would fail here.
    let stdout = common::run_success(&["--print-visualizers"], &settings_override());
    // The exact list pins the arm's whole rendering: every mode word and no
    // other line (a saved mode, a Debug-formatted list, a skipped or
    // reordered entry, or a trailing blank line would not match), one word
    // per line in `ALL` order.
    let printed: Vec<&str> = stdout.lines().collect();
    assert_eq!(printed, EXPECTED_MODES);
}
