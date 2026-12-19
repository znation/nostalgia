//! The list-file remotes' wire contract, end to end through the real binary:
//! `--export-list <path>` and `--import-list <path>` put the typed path —
//! inner spaces intact, nothing canonicalized — on the wire as
//! `export-list <path>` / `import-list <path>`, and their argument refusals
//! print the shared free-text rule's two-line message on stderr and exit 2
//! without contacting a player.
//!
//! The parser (`src/cli/tests.rs`), the refusal renderer, the wire protocol
//! (`src/ipc`), and the player-side handlers (`src/ui`) are each pinned
//! in-process; only a child process of the binary can pin that the arms reach
//! the socket at all, that the wire line carries the typed path rather than a
//! canonicalized or split form, and that a refusal exits 2 before the socket
//! path resolves — an arm that skipped the send, or sent a mangled path, would
//! pass every in-process test.

#![cfg(unix)]

mod common;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::HELP_HINT;

/// The socket file the client resolves under `XDG_RUNTIME_DIR`
/// (`ipc::socket_path`'s `SOCKET_FILE_NAME`).
const SOCKET_FILE_NAME: &str = "nostalgia.sock";

/// Runs the binary with `args` against a stand-in listener at the socket the
/// client resolves, answers the acceptance the client's classifier requires
/// (`ok <line>`), and returns the one wire line the client wrote, after
/// pinning that the answered command exits 0 with empty stdout and stderr.
fn sent_wire_line(label: &str, args: &[&str]) -> String {
    let dir = common::short_scratch_dir(label);
    let socket = dir.join(SOCKET_FILE_NAME);
    let listener = UnixListener::bind(&socket).expect("the stand-in socket binds");
    listener
        .set_nonblocking(true)
        .expect("the stand-in socket is polled");

    let child = Command::new(common::BINARY)
        .args(args)
        .env("XDG_RUNTIME_DIR", &*dir)
        .env("NOSTALGIA_SETTINGS_PATH", dir.join("settings.ini"))
        .current_dir(&dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the child process starts");

    // Wait for the connect, bounded: a child that never connects (a refusal,
    // say) fails here with its own output, not by hanging.
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    let output = child.wait_with_output().expect("the child is reaped");
                    panic!(
                        "no connection to the stand-in socket; the child exited {:?} with \
                         stderr: {}",
                        output.status.code(),
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("the stand-in socket accepts: {error}"),
        }
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("the stand-in socket reads on a deadline");

    // Read the one wire line the client wrote: `<command> <path>` plus its
    // newline (the client's `writeln!`).
    let mut line = String::new();
    BufReader::new(&mut stream)
        .read_line(&mut line)
        .expect("the wire line reads");

    // Answer the acceptance the client's classifier requires, then reap.
    let command_line = line.trim_end_matches('\n');
    stream
        .write_all(format!("ok {command_line}\n").as_bytes())
        .expect("the acceptance writes");
    stream.flush().expect("the acceptance flushes");
    drop(stream);
    drop(listener);

    let output = child.wait_with_output().expect("the child is reaped");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the answered command exits 0"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "a sent action prints nothing on stdout"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "",
        "a sent action prints nothing on stderr"
    );
    let _ = std::fs::remove_file(&socket);
    line
}

/// `--export-list` with no value: the arm's refusal prints the shared
/// free-text rule's `--export-list needs a list file path` message on stderr,
/// leaves stdout empty, and exits 2 — the scratch directory holds no socket,
/// so a child that contacted a player would fail differently.
#[test]
fn export_list_without_a_value_is_refused_before_the_socket_and_exits_2() {
    let dir = common::short_scratch_dir("np-lf-e-refuse");
    let output = Command::new(common::BINARY)
        .args(["--export-list"])
        .env("XDG_RUNTIME_DIR", &*dir)
        .env("NOSTALGIA_SETTINGS_PATH", dir.join("settings.ini"))
        .output()
        .expect("the child process runs");

    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        stderr,
        format!("nostalgia: --export-list needs a list file path{HELP_HINT}"),
        "the refusal must name the flag and its rule"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "a refusal prints nothing on stdout"
    );
    assert_eq!(output.status.code(), Some(2), "a refused flag exits 2");
}

/// `--import-list` with no value: the same refusal shape as `--export-list`'s,
/// with the flag's own name in the message.
#[test]
fn import_list_without_a_value_is_refused_before_the_socket_and_exits_2() {
    let dir = common::short_scratch_dir("np-lf-i-refuse");
    let output = Command::new(common::BINARY)
        .args(["--import-list"])
        .env("XDG_RUNTIME_DIR", &*dir)
        .env("NOSTALGIA_SETTINGS_PATH", dir.join("settings.ini"))
        .output()
        .expect("the child process runs");

    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        stderr,
        format!("nostalgia: --import-list needs a list file path{HELP_HINT}"),
        "the refusal must name the flag and its rule"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "a refusal prints nothing on stdout"
    );
    assert_eq!(output.status.code(), Some(2), "a refused flag exits 2");
}

/// `--export-list "my list.txt"` typed from the scratch directory, with a
/// listener standing in for the player: the wire line must carry the typed
/// path — inner spaces intact, relative text uncanonicalized, unlike
/// `--set-skin` — because the player writes the file against its own current
/// directory.
#[test]
fn export_list_sends_the_typed_path_with_inner_spaces_intact() {
    let line = sent_wire_line("np-lf-e", &["--export-list", "my list.txt"]);
    assert_eq!(
        line, "export-list my list.txt\n",
        "the wire line must carry the typed path, spaces and all"
    );
}

/// `--import-list "my list.txt"`: the same remainder shape as `--export-list`'s
/// — the typed path rides the wire as the command's whole remainder, inner
/// spaces intact.
#[test]
fn import_list_sends_the_typed_path_with_inner_spaces_intact() {
    let line = sent_wire_line("np-lf-i", &["--import-list", "my list.txt"]);
    assert_eq!(
        line, "import-list my list.txt\n",
        "the wire line must carry the typed path, spaces and all"
    );
}
