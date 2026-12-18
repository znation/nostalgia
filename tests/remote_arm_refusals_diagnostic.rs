//! The `Remote` arm's settings-backed pre-socket refusals, end to end through
//! the real binary: `--delete-preset`, `--eq-preset`, `--open-list`,
//! `--play-list`, and the `--add-…-to-list` family each consult the settings
//! file `src/cli/dispatch.rs`'s `Remote` arm loads read-only and refuse a name it
//! proves unknown with the arm's own `cli::*` renderer's two lines on stderr
//! and exit 2 — before the socket path is resolved. The renderers and the
//! match predicates are pinned in-process (`src/cli/tests/`); only a child
//! process of the binary can pin that each arm reads the saved state its flag
//! names, routes that arm's renderer's text to stderr, stays silent on
//! stdout, and exits 2 without contacting a socket — the glue no in-process
//! test reaches. The settings file gives every collection a distinct shape
//! (a saved list and a saved custom curve), so an arm that supplies another
//! collection's names as candidates suggests the wrong name — or none — and
//! fails; the accepted-name case proves the guard passes a name the settings
//! file knows instead of refusing it.

mod common;

/// The settings file every case loads: one saved list and one saved custom
/// curve, the two collections the refused flags' guards read. The rows are
/// the loader's own accepted shapes — `user_playlist=<name>:<ids>` and
/// `eq_custom_preset=<name>:<preamp>,<band>,…,<band>` with one preamp and
/// ten zero band gains (eleven numbers, the loader's field count).
/// A saved list's name and a custom's name are deliberately unrelated, so a
/// guard that offered the other collection's names as suggestion candidates
/// suggests a different name — or none — and fails.
fn settings_content() -> String {
    "user_playlist=Morning Drive:song-1,song-2\n\
     eq_custom_preset=MyMix:0,0,0,0,0,0,0,0,0,0,0\n"
        .to_string()
}

/// Runs the binary with `args` and the settings override pointed at a fresh
/// owner-only scratch directory carrying `settings_content()`, and returns
/// the child's exit status code, stdout, and stderr as strings. Every
/// refusal arm answers before the socket, sign-in, or the window; the
/// accepted-name cases exit when the socket connection fails, also before
/// either. The settings file lives inside the private directory rather than
/// directly in the system temp dir: the loader refuses a settings file whose
/// directory group or other accounts can write, reporting on stderr instead
/// of reading silently.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let dir = common::scratch_dir("remote-refusal");
    let path = dir.join("settings.ini");
    std::fs::write(&path, settings_content()).expect("the scratch settings file writes");
    let result = common::run(args, &path);
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
    result
}

/// `error_text` in `src/cli/errors.rs` wraps every refusal's problem line
/// with the fixed help hint, so each message is exactly two lines; the
/// trailing newline is `refuse`'s own `eprintln!`.
const HELP_HINT: &str = "\nTry 'nostalgia --help' for more information.\n";

/// `--delete-preset` refuses a name no saved custom carries before the socket
/// is resolved, with `delete_preset_unknown_name_text`'s two lines. The typed
/// value is a one-substitution near miss of the file's saved custom, so the
/// refusal's suggestion suffix names that custom: the guard's candidate set
/// is exactly the settings file's saved customs, so an arm that read no
/// settings, read the wrong collection, or skipped the guard entirely fails
/// on the missing suffix, the exit code, or the stream split.
#[test]
fn delete_preset_refuses_an_unknown_name_before_the_socket_and_names_the_nearest_saved_custom() {
    let (code, stdout, stderr) = run(&["--delete-preset", "My Mix"]);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --delete-preset takes a saved preset name, not \"My Mix\"; \
             did you mean \"MyMix\"?{HELP_HINT}"
        ),
        "the refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stderr:?}");
}

/// `--eq-preset` refuses a name the player would apply nothing to — neither
/// a built-in nor a saved custom — with `eq_preset_unknown_name_text`'s two
/// lines. The typed value is a near miss of the file's saved custom rather
/// than of a built-in, so the suffix names that custom: the guard's candidate
/// list is the equalizer's own vocabulary (built-ins then saved customs), so
/// an arm that offered only the built-ins suggests nothing here and fails.
#[test]
fn eq_preset_refuses_an_unaccepted_name_before_the_socket_and_names_the_nearest_preset() {
    let (code, stdout, stderr) = run(&["--eq-preset", "MyMi"]);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --eq-preset takes a built-in or saved preset name, not \"MyMi\"; \
             did you mean \"MyMix\"?{HELP_HINT}"
        ),
        "the refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stderr:?}");
}

/// `--open-list` refuses a name the settings file proves unknown with
/// `open_list_unknown_name_text`'s two lines. The typed value is a near miss
/// of the file's saved list, so the suffix names that list: the guard's
/// candidate set is exactly the saved lists, so an arm that offered the
/// custom curve's names (or nothing) fails on the suffix.
#[test]
fn open_list_refuses_an_unknown_name_before_the_socket_and_names_the_nearest_saved_list() {
    let (code, stdout, stderr) = run(&["--open-list", "Morning Driv"]);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --open-list takes a saved list name, not \"Morning Driv\"; \
             did you mean \"Morning Drive\"?{HELP_HINT}"
        ),
        "the refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stderr:?}");
}

/// `--play-list` refuses a name no saved list carries with
/// `play_list_unknown_name_text`'s two lines — a different arm and a
/// different renderer than `--open-list`'s, crossed for nothing in-process.
/// The same near miss of the saved list names it in the suffix.
#[test]
fn play_list_refuses_an_unknown_name_before_the_socket_and_names_the_nearest_saved_list() {
    let (code, stdout, stderr) = run(&["--play-list", "Morning Driv"]);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --play-list takes a saved list name, not \"Morning Driv\"; \
             did you mean \"Morning Drive\"?{HELP_HINT}"
        ),
        "the refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stderr:?}");
}

/// The `--add-…-to-list` family refuses an unknown name through
/// `add_to_list_refusal`, and the refusal names the flag as typed: the two
/// flags below share one arm and one renderer, distinguished only by the
/// flag each arm was given, so an arm that hardcoded one flag's name fails
/// the other's line. Both near-miss the saved list.
#[test]
fn add_to_list_family_refuses_an_unknown_name_naming_the_flag_it_was_given() {
    for flag in ["--add-to-list", "--add-album-to-list"] {
        let (code, stdout, stderr) = run(&[flag, "Morning Driv"]);
        assert_eq!(
            stderr,
            format!(
                "nostalgia: {flag} takes a saved list name, not \"Morning Driv\"; \
                 did you mean \"Morning Drive\"?{HELP_HINT}"
            ),
            "{flag}'s refusal's exact two lines: {stderr:?}"
        );
        assert_eq!(stdout, "", "{flag} prints nothing on stdout: {stdout:?}");
        assert_eq!(code, Some(2), "{flag} exits 2: {stderr:?}");
    }
}

/// The guards' other side: a name the settings file knows passes the
/// pre-socket guard and rides the wire, so with no player listening the
/// child exits 1 with the socket-failure report — never the refusal's 2.
/// Each case names a saved state the file carries in the rule the guard
/// itself uses: a saved custom's exact name, a built-in preset name, a saved
/// list's exact name, the same list in another ASCII case (the server's own
/// `eq_ignore_ascii_case` rule), and the list name for an append. An inverted
/// or case-sensitive guard refuses one of these and fails on the exit code.
#[test]
fn names_the_settings_file_knows_pass_the_guard_and_reach_the_socket() {
    let cases = [
        vec!["--delete-preset", "MyMix"],
        vec!["--eq-preset", "Rock"],
        vec!["--open-list", "Morning Drive"],
        vec!["--play-list", "MORNING DRIVE"],
        vec!["--add-to-list", "Morning Drive"],
    ];
    for args in cases {
        let (code, stdout, stderr) = run(&args);
        // A refusal exits 2; the socket-failure report exits 1. Either way
        // nothing reaches stdout: the query path is not one of these flags.
        assert_eq!(
            code,
            Some(1),
            "{args:?} passes the guard and fails at the socket, exiting 1 \
             (a refusal would exit 2): stderr {stderr:?}"
        );
        assert_eq!(stdout, "", "{args:?} prints nothing on stdout: {stdout:?}");
        assert!(
            !stderr.contains("did you mean"),
            "{args:?} draws no suggestion suffix: {stderr:?}"
        );
    }
}
