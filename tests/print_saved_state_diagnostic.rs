//! The saved-state printers' stream and exit-code contract, end to end
//! through the real binary: `--print-lists`, `--print-bookmarks`,
//! `--print-notes`, `--print-keys`, and `--print-eq` each run an arm of
//! `src/main.rs` that loads the settings file read-only through
//! `FileStore::load_from_environment()` and prints the saved state — or the
//! family's empty case — on stdout, then exits 0 before sign-in or the
//! window. The renderers and the parser are pinned in-process
//! (`src/cli/tests.rs`); only a child process of the binary can pin that
//! each arm reads the state its flag names, routes the text to stdout, stays
//! silent on stderr, and exits 0 — the glue no in-process test reaches. The
//! saved-content case gives every collection and the eq state a distinct
//! shape, so an arm that renders another flag's state prints the wrong text
//! and fails.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The binary under test, as cargo builds it for integration tests.
const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

static FILE_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A unique scratch settings path under the system temp dir. Unique per call
/// — the process id and a counter separate concurrent runs, the nanoseconds
/// separate tests within one run.
fn scratch_settings_path(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let seq = FILE_SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "nostalgia-print-state-{tag}-{}-{nanos}-{seq}.ini",
        std::process::id()
    ))
}

/// Writes `content` to a fresh scratch settings file and returns its path.
fn write_settings(tag: &str, content: &str) -> PathBuf {
    let path = scratch_settings_path(tag);
    std::fs::write(&path, content).expect("the scratch settings file writes");
    path
}

/// Runs the binary with one flag, the settings override pointed at `path`,
/// and returns the child's exit status code, stdout, and stderr as strings.
/// Each arm answers as soon as it renders, before sign-in or the window.
fn run_flag(flag: &str, path: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(BINARY)
        .arg(flag)
        .env("NOSTALGIA_SETTINGS_PATH", path)
        .output()
        .expect("the diagnostic child process runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The eq state `--print-eq` renders for the bands and preamp the saved case
/// below stores: `eq on`, `auto off`, `preset Rock`, `preamp 3.5 dB`, then
/// the ten `band <n> <g> dB` lines numbered 1–10, band *n* showing the
/// file's 0-based `eq_band_{n-1}` gain in the f32 `Display` format the
/// writer's lines use (`eq_state_text`'s documented contract, pinned
/// in-process by `eq_state_text_renders_the_saved_eq_state`).
fn saved_eq_text() -> String {
    let mut text = String::from("eq on\nauto off\npreset Rock\npreamp 3.5 dB\n");
    for band in 1..=10 {
        text.push_str(&format!("band {band} {} dB\n", band - 1));
    }
    text
}

/// The eq state `--print-eq` renders with no settings loaded: the defaults
/// the next launch resumes with — `eq off`, `auto off`, `preset none`,
/// `preamp 0 dB`, every band `0 dB` (`eq_state_text`'s documented `None`
/// case).
fn default_eq_text() -> String {
    let mut text = String::from("eq off\nauto off\npreset none\npreamp 0 dB\n");
    for band in 1..=10 {
        text.push_str(&format!("band {band} 0 dB\n"));
    }
    text
}

#[test]
fn the_saved_state_printers_print_the_saved_content_on_stdout_and_exit_0() {
    // Every collection and the eq state carry distinct, recognizable
    // content, so an arm that renders another flag's state — or reads the
    // wrong field — prints the wrong text and fails. The file's rows are
    // the loader's own accepted shapes: `user_playlist=<name>:<ids>`,
    // `bookmark=<url>`, `note-<song-id>=<note>`, `key-<action>=<keysym>`
    // (an empty value the explicit unbind), and the `eq_` keys. The
    // expected text is each renderer's documented contract: list names and
    // bookmark URLs one per line in stored order; notes as `<song-id>:
    // <note>` in the loaded map's `BTreeMap` id order, so `song-10`
    // precedes `song-2` in byte order; key overrides as `<action>
    // <keysym>` in action-name order with the keysym in canonical form
    // (`key-play=CTRL+alt+p` prints `play ctrl+alt+p`, `key-shuffle=`
    // prints `shuffle unbound`); the eq state as `saved_eq_text` builds it.
    let path = write_settings(
        "saved",
        "user_playlist=Morning Drive:song-1,song-2\n\
         user_playlist=Late Night:song-3\n\
         bookmark=https://one.example/live\n\
         bookmark=https://two.example/stream\n\
         note-song-2=Buy this one\n\
         note-song-10=Second note\n\
         key-play=CTRL+alt+p\n\
         key-shuffle=\n\
         eq_enabled=true\n\
         eq_auto=false\n\
         eq_preamp=3.5\n\
         eq_band_0=0\neq_band_1=1\neq_band_2=2\neq_band_3=3\neq_band_4=4\n\
         eq_band_5=5\neq_band_6=6\neq_band_7=7\neq_band_8=8\neq_band_9=9\n\
         eq_preset=Rock\n",
    );
    let cases = [
        ("--print-lists", "Morning Drive\nLate Night\n".to_string()),
        (
            "--print-bookmarks",
            "https://one.example/live\nhttps://two.example/stream\n".to_string(),
        ),
        (
            "--print-notes",
            "song-10: Second note\nsong-2: Buy this one\n".to_string(),
        ),
        (
            "--print-keys",
            "play ctrl+alt+p\nshuffle unbound\n".to_string(),
        ),
        ("--print-eq", saved_eq_text()),
    ];
    for (flag, expected) in cases {
        let (code, stdout, stderr) = run_flag(flag, &path);
        // A refusal, a warning, or a panic report would land on stderr; a
        // window/sign-in failure or a non-print arm would show as a non-zero
        // exit code.
        assert_eq!(stderr, "", "{flag} is silent on stderr: {stderr:?}");
        assert_eq!(code, Some(0), "{flag} exits 0: {stderr:?}");
        assert_eq!(stdout, expected, "{flag} prints its own saved state");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn the_saved_state_printers_with_no_settings_file_print_the_empty_cases_and_eq_defaults_and_exit_0()
{
    // A path nothing writes: the loader's missing-file case, the normal
    // first run, which records nothing on stderr.
    let path = scratch_settings_path("missing");
    // The four collection printers' empty case: `None` renders nothing —
    // the family's empty case, not a refusal and not an empty line.
    for flag in [
        "--print-lists",
        "--print-bookmarks",
        "--print-notes",
        "--print-keys",
    ] {
        let (code, stdout, stderr) = run_flag(flag, &path);
        assert_eq!(stderr, "", "{flag} is silent on stderr: {stderr:?}");
        assert_eq!(code, Some(0), "{flag} exits 0: {stderr:?}");
        assert_eq!(
            stdout, "",
            "{flag} prints nothing with no settings file: {stdout:?}"
        );
    }
    // `--print-eq` always prints a state: a missing file falls back to the
    // defaults the next launch resumes with — `eq_state_text`'s documented
    // `None` case, the same text the in-process test pins.
    let (code, stdout, stderr) = run_flag("--print-eq", &path);
    assert_eq!(stderr, "", "--print-eq is silent on stderr: {stderr:?}");
    assert_eq!(code, Some(0), "--print-eq exits 0: {stderr:?}");
    assert_eq!(
        stdout,
        default_eq_text(),
        "--print-eq prints the default state: {stdout:?}"
    );
}
