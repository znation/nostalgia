//! Tests for the remote-control failure reports: the messages remote control
//! prints when a command is refused, unanswered, unreachable, unsafe,
//! oversized, or cannot resolve a socket path, and when a second listener
//! refuses a path.

use super::*;

#[test]
fn a_reply_other_than_acceptance_is_reported_as_refused() {
    assert_eq!(
        refusal("error: unknown command \"dance\"\n", &Command::Play),
        Some("unknown command \"dance\"".to_string())
    );
    assert_eq!(
        refusal("", &Command::Play),
        Some("the player closed the connection without a reply".to_string())
    );
    let unexpected = refusal("hello\n", &Command::Play).expect("hello is not an acceptance");
    assert!(unexpected.contains("\"hello\""), "{unexpected}");
}

#[test]
fn a_refusal_reason_escapes_terminal_controls() {
    // The reply comes from whatever owns the socket, which may not be this
    // program's listener. A control or direction-override character in it
    // must read as text instead of reaching the terminal raw.
    let reason = refusal("error: \u{1b}[2Jowned \u{202e}txet\n", &Command::Play)
        .expect("an error reply is not an acceptance");
    assert!(!reason.contains('\u{1b}'), "{reason:?}");
    assert!(!reason.contains('\u{202e}'), "{reason:?}");
    assert!(reason.contains("\\u{1b}"), "{reason:?}");
    assert!(reason.contains("owned"), "{reason:?}");
}

#[test]
fn a_refusal_report_does_not_claim_no_player_answered() {
    let path = Path::new("/run/user/1000/nostalgia.sock");
    let report =
        SendFailure::Refused("the player is not accepting commands".to_string()).report(path);
    assert!(report.contains("did not accept the command"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn an_unsafe_destination_report_does_not_claim_no_player_answered() {
    let path = Path::new("/tmp/shared/nostalgia.sock");
    let report = SendFailure::Unsafe(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "the socket path's directory is writable by another account",
    ))
    .report(path);
    assert!(report.contains("refusing to send a command"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn an_unreachable_report_names_the_socket_and_the_io_error() {
    let path = Path::new("/run/user/1000/nostalgia.sock");
    let report = SendFailure::Unreachable(std::io::Error::new(
        std::io::ErrorKind::ConnectionRefused,
        "connection refused",
    ))
    .report(path);
    assert!(report.contains("no running player answered"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(report.contains("connection refused"), "{report}");
}

#[test]
fn an_unanswered_report_names_the_socket_and_says_the_command_may_have_run() {
    let path = Path::new("/run/user/1000/nostalgia.sock");
    let report = SendFailure::Unanswered(std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "the player did not finish its reply within 5s",
    ))
    .report(path);
    assert!(
        report.contains("did not acknowledge the command"),
        "{report}"
    );
    assert!(report.contains("may still have been applied"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
    assert!(!report.contains("did not accept"), "{report}");
}

#[test]
fn a_client_failure_report_escapes_terminal_controls_in_the_socket_path() {
    let path = Path::new("/run/user/1000/nostalgia\u{1b}[31m\n.sock");
    let failures = [
        SendFailure::Unreachable(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "connection refused",
        )),
        SendFailure::Unanswered(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "the player did not finish its reply within 5s",
        )),
        SendFailure::Refused("the player is not accepting commands".to_string()),
        SendFailure::Unsafe(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "the socket directory is writable by another account",
        )),
        SendFailure::Oversized {
            bytes: MAX_COMMAND_BYTES + 1,
        },
    ];

    for failure in failures {
        let report = failure.report(path);
        assert!(!report.contains('\u{1b}'), "{report:?}");
        assert!(!report.contains('\n'), "{report:?}");
        assert!(report.contains("\\u{1b}[31m\\n"), "{report:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_duplicate_listener_error_escapes_terminal_controls_in_the_socket_path() {
    let path = test_socket_path().with_file_name("nostalgia\u{1b}[31m\n.sock");
    let receiver = spawn_listener(&path).expect("the test listener should start");

    let error = spawn_listener(&path).expect_err("a second listener must be refused");

    let report = error.to_string();
    assert!(!report.contains('\u{1b}'), "{report:?}");
    assert!(!report.contains('\n'), "{report:?}");
    assert!(report.contains("\\u{1b}[31m\\n"), "{report:?}");
    let _ = std::fs::remove_dir_all(path.parent().expect("a test socket has a parent"));
    drop(receiver);
}

#[test]
fn the_unresolved_socket_path_report_names_the_variables_that_resolve_one() {
    let report = unresolved_socket_path_report();
    assert!(
        report.contains("no remote-control socket path could be resolved"),
        "{report}"
    );
    for variable in [
        "XDG_RUNTIME_DIR",
        "NOSTALGIA_SETTINGS_PATH",
        "XDG_CONFIG_HOME",
        "HOME",
    ] {
        assert!(report.contains(variable), "{report}");
    }
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn the_listener_unresolved_socket_path_report_names_the_same_variables() {
    let report = listener_unresolved_socket_path_report();
    assert!(report.starts_with("remote control is off:"), "{report}");
    assert!(report.contains("then restart"), "{report}");
    for variable in [
        "XDG_RUNTIME_DIR",
        "NOSTALGIA_SETTINGS_PATH",
        "XDG_CONFIG_HOME",
        "HOME",
    ] {
        assert!(report.contains(variable), "{report}");
    }
    assert!(!report.contains("no player is reachable"), "{report}");
    assert!(!report.contains("no running player"), "{report}");
}
