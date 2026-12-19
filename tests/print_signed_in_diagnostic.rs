//! The `--print-signed-in` printer's stream and exit-code contract, end to
//! end through the real binary: the flag runs an arm of `src/cli/dispatch.rs`
//! that loads the settings file read-only through
//! `FileStore::load_from_environment()` and prints `signed in` or
//! `not signed in` on stdout — the two fixed lines are the whole contract,
//! and no part of the saved token ever reaches stdout — then exits 0 before
//! sign-in or the window. The renderer and the parser are pinned
//! in-process (`src/cli/tests.rs`); only a child process of the binary can
//! pin that the arm reads the saved `music_kit_user_token=` line from the
//! file it was pointed at, routes the rendered line to stdout, stays silent
//! on stderr, and exits 0 — the glue no in-process test reaches. The saved
//! case's file also carries `repeat=true` and `shuffle=false`, so an arm
//! that renders another flag's state prints the wrong text and fails.

mod common;

/// A distinctive token value the settings file's `music_kit_user_token=` line
/// carries in the saved case below. The parser is value-blind
/// (`src/settings/text/mod.rs`'s `music_kit_user_token` arm takes any
/// non-empty value verbatim), so any text works; it is distinctive so a leak
/// would be visible, though the exact-output asserts below already exclude
/// every substring of it.
const TOKEN: &str = "e2e-mZ9qR4tKx7V0w2pN8sB6yC3dF1gH5j";

#[test]
fn print_signed_in_prints_signed_in_when_the_saved_file_holds_a_token_and_exits_0() {
    // The saved sign-in case: the file carries the token plus two toggles
    // whose own printers render `repeat on` and `shuffle off` — distinct
    // text from both contract lines — so an arm that renders another flag's
    // state, or reads the wrong field, fails. The expected line is
    // `sign_in_state_text`'s documented contract (src/cli/print.rs): the
    // token is seen only as a presence check through the public accessor, so
    // the render is exactly `signed in` and one newline — the exact match
    // excludes every substring of the token, and the helper's empty-stderr
    // assert excludes a leak there too.
    let dir = common::scratch_dir("signed-in");
    let path = dir.join("settings.ini");
    std::fs::write(
        &path,
        format!("music_kit_user_token={TOKEN}\nrepeat=true\nshuffle=false\n"),
    )
    .expect("the scratch settings file writes");
    let stdout = common::run_success(&["--print-signed-in"], &path);
    assert_eq!(
        stdout, "signed in\n",
        "--print-signed-in prints the saved sign-in: {stdout:?}"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn print_signed_in_prints_not_signed_in_when_the_saved_file_holds_no_token_and_exits_0() {
    // The two file shapes that hold no sign-in: a file with no
    // `music_kit_user_token=` line at all, and a file whose line carries an
    // empty value — the parser's `non_empty` maps the empty value to no
    // token silently, so neither shape reports on stderr. Both render
    // `not signed in`, the renderer's documented no-token case: the default
    // snapshot holds no token, so the next launch resumes signed out.
    let dir = common::scratch_dir("not-signed-in");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "repeat=true\nshuffle=false\n").expect("the settings file writes");
    let stdout = common::run_success(&["--print-signed-in"], &path);
    assert_eq!(
        stdout, "not signed in\n",
        "--print-signed-in prints the no-token-line case: {stdout:?}"
    );
    std::fs::write(&path, "music_kit_user_token=\nrepeat=true\n")
        .expect("the settings file writes");
    let stdout = common::run_success(&["--print-signed-in"], &path);
    assert_eq!(
        stdout, "not signed in\n",
        "--print-signed-in prints the empty-token case: {stdout:?}"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn print_signed_in_prints_not_signed_in_with_no_settings_file_and_exits_0() {
    // A path nothing writes inside a private scratch directory: the loader's
    // missing-file case, the normal first run, which records nothing on
    // stderr. With no settings loaded the default snapshot holds no token,
    // so `not signed in` prints — the renderer's documented `None` case,
    // the `repeat_state_text` no-file shape rather than an empty line.
    let dir = common::scratch_dir("signed-in-missing");
    let path = dir.join("absent.ini");
    let stdout = common::run_success(&["--print-signed-in"], &path);
    assert_eq!(
        stdout, "not signed in\n",
        "--print-signed-in prints the no-file case: {stdout:?}"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}
