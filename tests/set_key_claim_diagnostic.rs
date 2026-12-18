//! The `--set-key` claim check's pre-socket glue, end to end through the real
//! binary: `src/cli/dispatch.rs`'s `Remote` arm loads the settings file
//! `NOSTALGIA_SETTINGS_PATH` points at and hands it to
//! `cli::set_key_refusal`, which refuses — before the socket is resolved — a
//! chord another action's saved override already claims, naming the claiming
//! action. The decision table itself is pinned in-process
//! (`src/cli/tests/flag_argument_text.rs`), and the pair-shape, action, and
//! keysym refusals by `tests/refusal_arms.rs` — whose settings path never
//! loads, so the claim check there has nothing to check against. Only a child
//! process of the binary with a real settings file can pin that the arm's
//! load reaches the claim rule, that the holder is the saved override's own
//! action name, and that the three edges where nothing is claimed (the
//! claiming action's own pair, a different chord, an unbound action) ride the
//! wire and exit 1 at the dead socket instead of 2.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The binary under test, as cargo builds it for integration tests.
const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

static FILE_SEQ: AtomicUsize = AtomicUsize::new(0);

/// Writes `content` to a fresh unique scratch settings file and returns its
/// path. Unique per call — the process id and a counter separate concurrent
/// runs, the nanoseconds separate tests within one run.
fn write_settings(tag: &str, content: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let seq = FILE_SEQ.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "nostalgia-set-key-claim-{tag}-{}-{nanos}-{seq}.ini",
        std::process::id()
    ));
    std::fs::write(&path, content).expect("the scratch settings file writes");
    path
}

/// Runs the binary with `args` and the settings override pointed at a fresh
/// scratch file carrying `content`, and returns the child's exit status code,
/// stdout, and stderr as strings. The refusal case answers before the socket;
/// the pass-through cases exit 1 when the socket connection fails — the exit
/// code is the discriminator (refusal 2, pass-through 1).
fn run(tag: &str, content: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let path = write_settings(tag, content);
    let output = Command::new(BINARY)
        .args(args)
        .env("NOSTALGIA_SETTINGS_PATH", &path)
        .output()
        .expect("the set-key claim child process runs");
    let result = (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    );
    let _ = std::fs::remove_file(&path);
    result
}

/// `error_text` in `src/cli/errors.rs` wraps every refusal's problem line
/// with the fixed help hint, so each message is exactly two lines; the
/// trailing newline is `refuse`'s own `eprintln!`.
const HELP_HINT: &str = "\nTry 'nostalgia --help' for more information.\n";

/// The settings file the claim cases load: `play` holds the chord `j`, the
/// shape the settings encoder writes for a saved override
/// (`key-<action>=<keysym>`).
const PLAY_HOLDS_J: &str = "key-play=j\n";

/// `--set-key next=j` refuses before the socket is resolved when the loaded
/// settings file proves `play`'s saved override already claims `j`: the exact
/// two lines of `set_key_claimed_text` on stderr — the typed pair and the
/// claiming action both `Debug`-escaped, the holder the saved override's own
/// action name — nothing on stdout, exit 2. An arm that passed no settings to
/// the check (or skipped it) rides the wire and exits 1 instead, failing the
/// exit-code assert; one that named the wrong holder fails the text.
#[test]
fn set_key_refuses_a_chord_a_saved_override_already_claims_before_the_socket() {
    let (code, stdout, stderr) = run("claimed", PLAY_HOLDS_J, &["--set-key", "next=j"]);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --set-key takes a keysym no saved override claims; \
             \"next\"=\"j\" is already claimed by the \"play\" override{HELP_HINT}"
        ),
        "the refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stderr:?}");
}

/// The claim's first edge, through the glue: the claiming action's own pair
/// (`play=j` while `play` holds `j`) is no claim against itself, so it rides
/// the wire — with no player listening the child exits 1 at the dead socket,
/// never the refusal's 2. A check that dropped the "another action" condition
/// refuses this and fails on the exit code.
#[test]
fn the_claiming_actions_own_pair_rides_the_wire() {
    let (code, stdout, stderr) = run("self", PLAY_HOLDS_J, &["--set-key", "play=j"]);
    assert_eq!(
        code,
        Some(1),
        "the self-pair passes the claim check and fails at the socket, exiting 1 \
         (a refusal would exit 2): stderr {stderr:?}"
    );
    assert_eq!(stdout, "", "nothing reaches stdout: {stdout:?}");
    assert!(
        !stderr.contains("already claimed"),
        "the self-pair draws no claim refusal: {stderr:?}"
    );
}

/// The claim's second edge: a different chord claims nothing even while
/// another action holds one (`next=k` while `play` holds `j`), so it rides
/// the wire and exits 1. A check that compared only the holder, not the
/// chord, refuses this and fails on the exit code.
#[test]
fn a_different_chord_rides_the_wire_even_when_another_action_holds_one() {
    let (code, stdout, stderr) = run("other-chord", PLAY_HOLDS_J, &["--set-key", "next=k"]);
    assert_eq!(
        code,
        Some(1),
        "the different chord passes the claim check and fails at the socket, \
         exiting 1 (a refusal would exit 2): stderr {stderr:?}"
    );
    assert_eq!(stdout, "", "nothing reaches stdout: {stdout:?}");
    assert!(
        !stderr.contains("already claimed"),
        "the different chord draws no claim refusal: {stderr:?}"
    );
}

/// The claim's third edge: an unbound action holds no chord to claim
/// (`key-play=` is the saved shape of a cleared override), so `next=j` rides
/// the wire and exits 1. A check that treated an empty override as holding
/// something refuses this and fails on the exit code.
#[test]
fn an_unbound_action_holds_no_chord_to_claim() {
    let (code, stdout, stderr) = run("unbound", "key-play=\n", &["--set-key", "next=j"]);
    assert_eq!(
        code,
        Some(1),
        "the unbound action passes the claim check and fails at the socket, \
         exiting 1 (a refusal would exit 2): stderr {stderr:?}"
    );
    assert_eq!(stdout, "", "nothing reaches stdout: {stdout:?}");
    assert!(
        !stderr.contains("already claimed"),
        "the unbound action draws no claim refusal: {stderr:?}"
    );
}
