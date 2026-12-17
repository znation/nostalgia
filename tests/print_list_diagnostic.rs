//! The `--print-list` arm's stream and exit-code contract, end to end through
//! the real binary: `print_text_or_exit` in `src/main.rs` prints a matched
//! list's ids on stdout and exits 0, and prints a refusal on stderr and exits
//! 2. The pure renderers in `src/cli` pin the text; only a child process of
//! the binary can pin which stream each outcome lands on and the exit status,
//! the arm's glue that no in-process test reaches.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The binary under test, as cargo builds it for integration tests.
const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

static DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A fresh scratch directory under the system temp dir, unique per call: the
/// process id and a counter separate concurrent runs, the nanoseconds separate
/// tests within one run.
fn scratch_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let seq = DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "nostalgia-{tag}-{}-{nanos}-{seq}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("the scratch directory creates");
    dir
}

/// Runs the binary's `--print-list NAME` with the settings override pointed
/// at `settings_path`, and returns the child's exit status code, stdout, and
/// stderr as strings. The arm answers before settings load, sign-in, or the
/// window, so the child exits as soon as the diagnostic renders.
fn run_print_list(settings_path: &Path, name: &str) -> (Option<i32>, String, String) {
    let output = Command::new(BINARY)
        .arg("--print-list")
        .arg(name)
        .env("NOSTALGIA_SETTINGS_PATH", settings_path)
        .output()
        .expect("the diagnostic child process runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// A settings file whose saved list `MyMix` carries `song-1` and `song-2` in
/// that order — the `user_playlist=<name>:<id>,<id>` line the writer emits —
/// owner-only on unix, so the loader's load-time permission tightening has no
/// group or world bit to clear and the read stays silent.
fn write_settings_with_one_list(dir: &Path) -> PathBuf {
    let settings = dir.join("settings.ini");
    std::fs::write(&settings, "user_playlist=MyMix:song-1,song-2\n")
        .expect("the settings file writes");
    #[cfg(unix)]
    std::fs::set_permissions(
        &settings,
        std::os::unix::fs::PermissionsExt::from_mode(0o600),
    )
    .expect("the settings file permissions set");
    settings
}

#[test]
fn print_list_match_prints_the_ids_on_stdout_and_exits_0() {
    let dir = scratch_dir("print-list-match");
    let settings = write_settings_with_one_list(&dir);
    let (code, stdout, stderr) = run_print_list(&settings, "MyMix");
    // The matched list's ids, one per line in stored order, on stdout — and
    // nothing on stderr: the read-only load of a well-formed file reports
    // nothing, and the resolved settings path means no persistence report.
    assert_eq!(stdout, "song-1\nsong-2\n");
    assert_eq!(stderr, "");
    assert_eq!(code, Some(0));
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn print_list_unknown_name_prints_the_refusal_on_stderr_and_exits_2() {
    let dir = scratch_dir("print-list-refusal");
    // A settings path that resolves to a missing file: the loader's normal
    // first-run case, so no settings load and the refusal carries no
    // candidates.
    let settings = dir.join("settings.ini");
    let (code, stdout, stderr) = run_print_list(&settings, "NoSuchList");
    // The refusal is `print_list_unknown_name_text`'s two lines on stderr —
    // the flag's rule and the typed value Debug-escaped — and nothing on
    // stdout; the arm exits 2.
    assert_eq!(stdout, "");
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 2, "the refusal is two lines: {stderr:?}");
    assert!(
        lines[0].contains("--print-list") && lines[0].contains("\"NoSuchList\""),
        "the first line names the flag and the Debug-escaped typed value: {stderr:?}"
    );
    assert_eq!(code, Some(2));
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}
