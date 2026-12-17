//! The free-text argument refusal arms' stream and exit-code contract, end
//! to end through the real binary: `src/main.rs`'s `VolumeArgument`,
//! `BalanceArgument`, `Unrecognized`, and `ExtraArgument` arms each build
//! their own `cli::*_text` renderer's two-line message and hand it to
//! `refuse`, which prints it on stderr and exits 2. The renderers and the
//! parser are pinned in-process (`src/cli`), and the `--print-list` arm's
//! glue by `tests/print_list_diagnostic.rs`; only a child process of the
//! binary can pin that each of these arms reaches `refuse` with its own
//! renderer's text — a swapped or crossed arm compiles and passes every
//! in-process test — plus the empty stdout and exit status no in-process
//! test reaches.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The binary under test, as cargo builds it for integration tests.
const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

static DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A settings path no test writes or reads: the refusal arms answer before
/// settings load, so the override only keeps the child from resolving the
/// developer's own settings file. Unique per call — the process id and a
/// counter separate concurrent runs, the nanoseconds separate tests within
/// one run.
fn settings_override() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let seq = DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "nostalgia-refusal-{}-{nanos}-{seq}/settings.ini",
        std::process::id()
    ))
}

/// Runs the binary with `args` and the settings override pointed at a fresh
/// scratch path, and returns the child's exit status code, stdout, and
/// stderr as strings. Every refusal arm exits before settings load,
/// sign-in, or the window, so the child exits as soon as it refuses.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(BINARY)
        .args(args)
        .env("NOSTALGIA_SETTINGS_PATH", settings_override())
        .output()
        .expect("the refusal child process runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// `error_text` in `src/cli/errors.rs` wraps every refusal's problem line
/// with the fixed help hint, so each message is exactly two lines; the
/// trailing newline is `refuse`'s own `eprintln!`.
const HELP_HINT: &str = "\nTry 'nostalgia --help' for more information.\n";

/// `--volume 101` is a level outside 0 to 100, so the parser hands the
/// typed value to the `VolumeArgument` arm, whose renderer's `Some` form
/// names the rule and Debug-escapes the value. The arm must refuse — not
/// route the level to the player — printing that text on stderr, leaving
/// stdout empty, and exiting 2.
#[test]
fn volume_out_of_range_refusal_prints_the_volume_rule_on_stderr_and_exits_2() {
    let (code, stdout, stderr) = run(&["--volume", "101"]);
    assert_eq!(
        stderr,
        format!("nostalgia: --volume takes a whole number from 0 to 100, not \"101\"{HELP_HINT}")
    );
    assert_eq!(stdout, "");
    assert_eq!(code, Some(2));
}

/// `--balance 101` parses exactly as `--volume` parses it, so its refusal
/// carries the same shape of message with `--balance`'s own name: this test
/// paired with the volume one is what catches an arm crossed onto the
/// other flag's renderer, the one mistake the in-process tests cannot see.
#[test]
fn balance_out_of_range_refusal_prints_the_balance_rule_on_stderr_and_exits_2() {
    let (code, stdout, stderr) = run(&["--balance", "101"]);
    assert_eq!(
        stderr,
        format!("nostalgia: --balance takes a whole number from 0 to 100, not \"101\"{HELP_HINT}")
    );
    assert_eq!(stdout, "");
    assert_eq!(code, Some(2));
}

/// `--volume` with no level at all reaches the arm as `None`, and the
/// renderer's `None` form states the rule without a typed value — the arm
/// must pass the missing value through, not treat it as a level.
#[test]
fn volume_without_a_value_refusal_prints_the_needs_rule_on_stderr_and_exits_2() {
    let (code, stdout, stderr) = run(&["--volume"]);
    assert_eq!(
        stderr,
        format!("nostalgia: --volume needs a whole number from 0 to 100{HELP_HINT}")
    );
    assert_eq!(stdout, "");
    assert_eq!(code, Some(2));
}

/// `--bogus` is not a flag the parser accepts and not a near miss of one
/// (pinned by `unrecognized_text_suggests_nothing_for_a_different_word`),
/// so the `Unrecognized` arm prints the plain two-line message echoing the
/// argument Debug-escaped — no suggestion line — on stderr, and exits 2.
#[test]
fn unrecognized_argument_refusal_prints_the_plain_rule_on_stderr_and_exits_2() {
    let (code, stdout, stderr) = run(&["--bogus"]);
    assert_eq!(
        stderr,
        format!("nostalgia: unrecognized argument \"--bogus\"{HELP_HINT}")
    );
    assert!(
        !stderr.contains("did you mean"),
        "--bogus is not a near miss, so it gets no suggestion: {stderr:?}"
    );
    assert_eq!(stdout, "");
    assert_eq!(code, Some(2));
}

/// `-V extra`: the parser recognizes `-V` and reports the token after it as
/// an extra argument, never as an unrecognized one (HELP_TEXT lists the
/// word as a flag, so calling it unrecognized sends the reader to fix the
/// wrong argument). The `ExtraArgument` arm names both the extra argument
/// and the flag, Debug-escaped, on stderr, and exits 2.
#[test]
fn extra_argument_refusal_names_the_flag_and_the_extra_on_stderr_and_exits_2() {
    let (code, stdout, stderr) = run(&["-V", "extra"]);
    assert_eq!(
        stderr,
        format!("nostalgia: unexpected argument \"extra\" after \"-V\"{HELP_HINT}")
    );
    assert!(
        !stderr.contains("unrecognized"),
        "an extra argument is never reported as unrecognized: {stderr:?}"
    );
    assert_eq!(stdout, "");
    assert_eq!(code, Some(2));
}
