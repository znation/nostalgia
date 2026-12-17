//! The `--print-devices` arm's stream and exit-code contract, end to end
//! through the real binary: `src/main.rs`'s `PrintDevices` arm runs the
//! bounded host enumeration, and on success prints the names through
//! `cli::output_device_names_text` on stdout and exits 0 — before settings
//! load, sign-in, or the window. The renderer and the parser are pinned
//! in-process (`src/cli/tests.rs`) and the enumeration machinery by
//! `src/audio/tests/device_switch.rs`; only a child process of the binary
//! can pin that this arm reaches the renderer, lands the names on stdout,
//! stays silent on stderr, and exits 0 — the glue no in-process test
//! reaches. A host with no output devices prints nothing and still exits
//! 0, so the assertions hold on every host the suite runs on.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The binary under test, as cargo builds it for integration tests.
const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

static DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A settings path no test writes or reads: the arm answers before settings
/// load, so the override only keeps the child from resolving the developer's
/// own settings file. Unique per call — the process id and a counter separate
/// concurrent runs, the nanoseconds separate tests within one run.
fn settings_override() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let seq = DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "nostalgia-print-devices-{}-{nanos}-{seq}/settings.ini",
        std::process::id()
    ))
}

/// Runs the binary's `--print-devices` with the settings override pointed at
/// a fresh scratch path, and returns the child's exit status code, stdout,
/// and stderr as strings. The arm exits as soon as the diagnostic renders.
fn run_print_devices() -> (Option<i32>, String, String) {
    let output = Command::new(BINARY)
        .arg("--print-devices")
        .env("NOSTALGIA_SETTINGS_PATH", settings_override())
        .output()
        .expect("the --print-devices child process runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn print_devices_prints_the_device_names_on_stdout_and_exits_0() {
    let (code, stdout, stderr) = run_print_devices();
    // The success path adds nothing to stderr — a refusal, a warning, or a
    // panic report would land here — and exits 0, not the status-2 typed-
    // argument refusal or the status-1 environment failure.
    assert_eq!(
        stderr, "",
        "the success path is silent on stderr: {stderr:?}"
    );
    assert_eq!(code, Some(0), "the arm exits 0 on success: {stderr:?}");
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
