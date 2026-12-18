#![cfg(unix)]

//! The `--now-playing` query arm's stream-and-exit glue, end to end through
//! the real binary: `src/cli/dispatch.rs`'s `Remote` arm answers a query
//! (`ipc::Command::is_query`, which names `NowPlaying` alone) by printing the
//! player's payload line to stdout and exiting 0, and reports a contact
//! failure on stderr and exiting 1. The ipc layer's own answer path and reply
//! classification are pinned in-process (`src/ipc/tests/query.rs`), the
//! player-side payload text in `src/ui/tests/remote_now_playing_tests.rs`,
//! and the flag's parse in `src/cli/tests/remote_flags.rs`; only a child
//! process of the binary can pin that the query flag reaches that query
//! branch — that the payload lands on stdout and not stderr, that the query
//! rides the wire as its own command line, and that both exit codes are the
//! arm's — the glue no in-process test reaches.
//!
//! The answered case stands up a fake listener at the socket path the binary
//! resolves (`$XDG_RUNTIME_DIR` joined with `nostalgia.sock`,
//! `src/ipc/socket_path.rs`) and answers it with one distinctive payload
//! line, so a client that composed its own now-playing text, sent the payload
//! to stderr, queued the query as an action instead of answering it, or
//! exited with any other status fails on the stdout text, the stream split,
//! or the exit code. The unanswered case binds nothing, so the connect fails
//! and the arm's failure report — the one `SendFailure::report` shapes,
//! naming the socket path — is the only thing on stderr.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

/// The socket file name the binary resolves under an absolute
/// `XDG_RUNTIME_DIR` (`src/ipc/socket_path.rs`'s `SOCKET_FILE_NAME`; the
/// integration tests cannot import the binary crate, so the wire contract is
/// restated here — a resolution change fails these tests, which is the point).
const SOCKET_FILE_NAME: &str = "nostalgia.sock";

/// The payload the fake listener answers with: one distinctive line in the
/// player's own shape, which the client must echo verbatim. Its text is the
/// test's own, so nothing the client builds could match it by accident.
const PAYLOAD: &str = "playing: 3. E2E Payload Artist - E2E Payload Track 00:42/03:30";

static SOCKET_DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A fresh, owner-only directory for one test's socket, named from the
/// process id and a counter rather than the shared harness's longer tag: a
/// Unix socket path is capped at ~104 bytes on macOS (`sun_path`), and this
/// host's per-run `$TMPDIR` alone is 68 characters — `common::scratch_dir`'s
/// name would push the socket path past the cap and the bind would fail
/// before the arm is ever reached.
fn socket_dir() -> PathBuf {
    let seq = SOCKET_DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("nq-{}-{seq}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the socket directory creates");
    std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .expect("the socket directory permissions set");
    dir
}

/// Runs the binary with `args`, the runtime directory pointed at `dir` (so
/// the socket resolves to `dir/nostalgia.sock`) and the settings override at
/// a path inside it that nothing creates — the query arm loads no settings,
/// so the override only keeps the resolution deterministic. Returns the
/// child's exit status code, stdout, and stderr as strings.
fn run(args: &[&str], dir: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(common::BINARY)
        .args(args)
        .env("XDG_RUNTIME_DIR", dir)
        .env("NOSTALGIA_SETTINGS_PATH", dir.join("absent.ini"))
        .output()
        .expect("the diagnostic child process runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Binds `socket_path` before returning — so the child the test runs next
/// cannot connect before the socket exists — answers the first connection's
/// one line with `PAYLOAD` on a responder thread, and returns a receiver
/// carrying the line the client sent. A read or accept that never completes
/// would block the thread, so the receiver is polled with a timeout at the
/// call site.
fn spawn_answer_listener(socket_path: &Path) -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    let listener = UnixListener::bind(socket_path).unwrap_or_else(|error| {
        panic!("the fake listener binds {}: {error}", socket_path.display())
    });
    std::thread::spawn(move || {
        let (mut stream, _) = listener
            .accept()
            .expect("the query client connects to the bound socket");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("the accepted stream's read timeout sets");
        let mut line = String::new();
        BufReader::new(stream.try_clone().expect("the stream clones for reading"))
            .read_line(&mut line)
            .expect("the query's wire line reads");
        writeln!(stream, "{PAYLOAD}").expect("the payload writes to the query client");
        stream.flush().expect("the payload flushes");
        sender
            .send(line)
            .expect("the test still waits for the wire line");
    });
    receiver
}

/// `--now-playing` through a listener that answers: the child prints the
/// listener's payload line on stdout verbatim, says nothing on stderr, and
/// exits 0 — and the query reached the listener as its own wire line, not as
/// an action queue and not as some other command's line.
#[test]
fn now_playing_prints_the_answered_payload_line_on_stdout_and_exits_0() {
    let dir = socket_dir();
    let receiver = spawn_answer_listener(&dir.join(SOCKET_FILE_NAME));

    let (code, stdout, stderr) = run(&["--now-playing"], &dir);

    let wire = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the listener should receive the query's wire line");
    assert_eq!(
        code,
        Some(0),
        "--now-playing exits 0 when the player answers: {stderr:?}"
    );
    assert_eq!(
        stdout,
        format!("{PAYLOAD}\n"),
        "the answered payload prints on stdout verbatim: {stdout:?}"
    );
    assert!(
        stderr.is_empty(),
        "--now-playing is silent on stderr when answered: {stderr:?}"
    );
    assert_eq!(
        wire, "now-playing\n",
        "the query rides the wire as its own command line"
    );

    std::fs::remove_dir_all(&dir).expect("the socket directory removes");
}

/// `--now-playing` with nothing bound at the resolved socket path: the
/// connect fails, the child reports the client's unreachable line — naming
/// the socket path — on stderr, keeps stdout empty, and exits 1.
#[test]
fn now_playing_with_no_player_answers_its_report_on_stderr_and_exits_1() {
    let dir = socket_dir();
    let socket_path = dir.join(SOCKET_FILE_NAME);

    let (code, stdout, stderr) = run(&["--now-playing"], &dir);

    assert_eq!(
        code,
        Some(1),
        "--now-playing exits 1 when no player answers: {stderr:?}"
    );
    assert!(
        stdout.is_empty(),
        "the failure report stays off stdout: {stdout:?}"
    );
    assert!(
        stderr.contains("nostalgia: no running player answered at"),
        "the failure is the client's unreachable report: {stderr:?}"
    );
    assert!(
        stderr.contains(&socket_path.display().to_string()),
        "the report names the socket path it could not reach: {stderr:?}"
    );

    std::fs::remove_dir_all(&dir).expect("the socket directory removes");
}
