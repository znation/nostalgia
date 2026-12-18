//! The `--print-devices` arm's stream and exit-code contract, end to end
//! through the real binary: `src/cli/dispatch.rs`'s `PrintDevices` arm runs the
//! bounded host enumeration, and on success prints the names through
//! `cli::output_device_names_text` on stdout and exits 0 — before settings
//! load, sign-in, or the window. The renderer and the parser are pinned
//! in-process (`src/cli/tests.rs`) and the enumeration machinery by
//! `src/audio/tests/device_switch.rs`; only a child process of the binary
//! can pin that this arm reaches the renderer, lands the names on stdout,
//! stays silent on stderr, and exits 0 — the glue no in-process test
//! reaches. A host with no output devices prints nothing and still exits
//! 0, so the assertions hold on every host the suite runs on.

mod common;

use std::path::PathBuf;

/// A settings path no test writes or reads: the arm answers before settings
/// load, so the override only keeps the child from resolving the developer's
/// own settings file. Unique per call.
fn settings_override() -> PathBuf {
    common::unique_temp_path("print-devices").join("settings.ini")
}

/// Runs the binary's `--print-devices` with the settings override pointed at
/// a fresh scratch path, pinning the family's success shape — exit 0, silent
/// stderr — and returning stdout. The arm exits as soon as the diagnostic
/// renders.
fn run_print_devices() -> String {
    common::run_success(&["--print-devices"], &settings_override())
}

#[test]
fn print_devices_prints_the_device_names_on_stdout_and_exits_0() {
    let stdout = run_print_devices();
    // The names land on stdout through the renderer: one per line, each a
    // non-empty name (an enumeration error, a refusal, or a Debug-formatted
    // list would not be), and every line debug-escaped, so no raw control
    // character from a device description reaches the terminal.
    for line in stdout.lines() {
        assert!(!line.is_empty(), "every printed name is a line: {stdout:?}");
        assert!(
            !line.chars().any(char::is_control),
            "the renderer escapes control characters: {stdout:?}"
        );
    }
}
