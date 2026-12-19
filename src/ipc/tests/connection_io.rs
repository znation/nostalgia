//! Tests for the listener accept loop and the client side of a remote-control connection:
//! message delivery, send and read deadlines, framing, reply caps, failure
//! reports, and the stale-socket launch race.

use super::*;

#[cfg(unix)]
#[test]
fn a_socket_round_trip_delivers_the_mapped_message() {
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");

    send(&path, Command::Next).expect("the listener should accept next");
    let message = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the listener should deliver a message");
    assert!(matches!(message, Message::NextTrack));

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

// The listener writes its reply and closes the connection in one step, so
// the client often arms its read deadline only after the peer is gone. macOS
// refuses a fresh read deadline on a disconnected Unix socket (EINVAL), and
// that must not lose the reply already in the buffer: the read returns it,
// and a peer that closed without answering ends the read at EOF.
#[cfg(unix)]
#[test]
fn a_reply_buffered_before_the_peer_closed_is_still_read() {
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let (mut client, mut peer) = UnixStream::pair().expect("the streams should pair");
    peer.write_all(b"ok next\n")
        .expect("the reply should be written");
    peer.flush().expect("the reply should flush");
    drop(peer);

    let reply = crate::ipc::unix::read_reply_within(&mut client, Duration::from_secs(5))
        .expect("the buffered reply must survive the peer's close");
    assert_eq!(reply, "ok next\n");
}

// A peer that closes without a reply ends the bounded read at EOF with an
// empty reply, which the caller reports as a closed connection rather than
// hanging on a socket nobody will answer.
#[cfg(unix)]
#[test]
fn a_peer_that_closes_without_a_reply_ends_the_read_empty() {
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let (mut client, peer) = UnixStream::pair().expect("the streams should pair");
    drop(peer);

    let reply = crate::ipc::unix::read_reply_within(&mut client, Duration::from_secs(5))
        .expect("a closed peer ends the read, not an error");
    assert!(reply.is_empty(), "the reply should be empty, got {reply:?}");
}

#[cfg(unix)]
#[test]
fn an_accept_failure_reports_once_per_streak_and_pauses_before_retrying() {
    use std::os::unix::net::UnixStream;

    use crate::ipc::unix::serve_connections;

    let (sender, receiver) = std::sync::mpsc::channel();
    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    std::io::Write::write_all(&mut client, b"next\n").expect("the command line should be written");
    let connections = vec![
        Err(io::Error::from(io::ErrorKind::Other)),
        Err(io::Error::from(io::ErrorKind::Interrupted)),
        Err(io::Error::from(io::ErrorKind::Other)),
        Ok(server),
        Err(io::Error::from(io::ErrorKind::Other)),
    ];
    let mut reports = 0;
    let mut pauses = 0;
    serve_connections(connections, &sender, |_| reports += 1, || pauses += 1);
    assert!(matches!(receiver.try_recv(), Ok(Message::NextTrack)));
    // Two failure streaks, separated by the accepted connection: the
    // second error before it and the interrupted call between them are
    // one report, and the error after it starts a new streak.
    assert_eq!(reports, 2);
    // Every failure, interrupted or not, pauses before the next accept,
    // so no accept-error path can spin the listener thread.
    assert_eq!(pauses, 4);
}

#[cfg(unix)]
#[test]
fn a_slow_client_is_bounded_by_one_deadline_for_the_whole_line() {
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    use crate::ipc::unix::read_line_within;

    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    // One byte every 20ms with no newline: each read completes well inside
    // the 100ms deadline, so a per-read timeout would keep resetting and
    // eventually accept the 10-byte line. Only a single deadline for the
    // whole line bounds this client.
    let writer = std::thread::spawn(move || {
        for _ in 0..10 {
            if std::io::Write::write_all(&mut client, b"x").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });

    let started = Instant::now();
    let error = read_line_within(&server, Duration::from_millis(100))
        .expect_err("a client that never finishes its line must time out");
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the whole line must be bounded by its deadline, not by each read"
    );
    writer.join().expect("the slow writer should finish");
}

// The client's reply read is the mirror of the listener's line read: an owner
// of the socket path that answers with a byte just before every per-read
// timeout must not hold a `--flag` invocation past one whole-reply deadline.
// Each byte lands well inside the 100ms budget, so only a single deadline for
// the whole reply bounds this server; a per-read timeout would read the
// ten-byte reply to EOF and report it as a refusal instead.
#[cfg(unix)]
#[test]
fn a_byte_dripping_reply_is_bounded_by_one_client_deadline() {
    use std::io::Write;
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};

    let path = test_socket_path_with_dir_mode(0o700);
    let parent = path.parent().expect("the test path has a directory");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    let writer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the client should connect");
        for _ in 0..10 {
            if stream.write_all(b"x").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });

    let started = Instant::now();
    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(100))
        .expect_err("a server that never finishes its reply must time out");
    match &failure {
        SendFailure::Unanswered(error) => assert_eq!(error.kind(), io::ErrorKind::TimedOut),
        other => panic!("expected a timeout, got {other:?}"),
    }
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the whole reply must be bounded by its deadline, not by each read"
    );
    writer.join().expect("the slow writer should finish");

    let _ = std::fs::remove_dir_all(parent);
}

// A reply that arrives but is not UTF-8 is a reply the client cannot classify,
// so it must not be reported as a player that never answered: the command was
// written and may have been applied.
#[cfg(unix)]
#[test]
fn an_unreadable_reply_is_reported_as_unanswered_not_as_no_player() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path_with_dir_mode(0o700);
    let parent = path.parent().expect("the test path has a directory");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    let writer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the client should connect");
        let mut command = vec![0u8; Command::Play.line().len() + 1];
        stream
            .read_exact(&mut command)
            .expect("the command line should be read");
        stream
            .write_all(b"\xff\n")
            .expect("the unreadable reply should be written");
    });

    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(500))
        .expect_err("a non-UTF-8 reply cannot be accepted");
    match &failure {
        SendFailure::Unanswered(error) => {
            assert_eq!(error.kind(), io::ErrorKind::InvalidData)
        }
        other => panic!("expected an unanswered failure, got {other:?}"),
    }
    let report = failure.report(&path);
    assert!(
        report.contains("did not acknowledge the command"),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
    writer.join().expect("the fake player should finish");

    let _ = std::fs::remove_dir_all(parent);
}

// The protocol's reply is one newline-terminated line, and the cap leaves
// room for the longest acceptance. A reply that fills the whole cap without
// ending is therefore cut off, not the player's whole answer: the client must
// report it as unanswered and name the cap instead of printing the truncated
// buffer back as a refusal.
#[cfg(unix)]
#[test]
fn a_reply_that_fills_the_cap_without_a_newline_is_unanswered() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path_with_dir_mode(0o700);
    let parent = path.parent().expect("the test path has a directory");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    let writer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the client should connect");
        let mut command = vec![0u8; Command::Play.line().len() + 1];
        stream
            .read_exact(&mut command)
            .expect("the command line should be read");
        stream
            .write_all(&vec![b'x'; MAX_REPLY_BYTES as usize])
            .expect("the over-cap reply should be written");
    });

    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(500))
        .expect_err("a reply that fills the cap without a newline is not whole");
    match &failure {
        SendFailure::Unanswered(error) => assert_eq!(error.kind(), io::ErrorKind::InvalidData),
        other => panic!("expected an unanswered failure, got {other:?}"),
    }
    let report = failure.report(&path);
    assert!(
        report.contains(&MAX_REPLY_BYTES.to_string()),
        "the report should name the cap: {report}"
    );
    assert!(
        !report.contains("did not accept the command"),
        "a cut-off reply is not a refusal: {report}"
    );
    writer.join().expect("the fake player should finish");

    let _ = std::fs::remove_dir_all(parent);
}

// The listener refuses to bind in a directory another account can write or
// search, but a client started with a different `XDG_RUNTIME_DIR` could still
// connect to a socket bound there and hand its command to that account. The
// client must apply the listener's directory rule before it connects: refuse
// the destination and leave the foreign listener's accept queue empty. The
// nonblocking accept is what proves no connection was made, so a check that
// ran after `connect` (too late) would fail here.
#[cfg(unix)]
#[test]
fn a_client_refuses_a_socket_in_a_directory_another_account_can_control() {
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path_with_dir_mode(0o777);
    let parent = path.parent().expect("the test path has a directory");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    listener
        .set_nonblocking(true)
        .expect("the fake player should poll for connections");

    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(100))
        .expect_err("a socket in a shared directory must be refused");
    match &failure {
        SendFailure::Unsafe(error) => assert_eq!(error.kind(), io::ErrorKind::PermissionDenied),
        other => panic!("expected an unsafe-destination refusal, got {other:?}"),
    }
    match listener.accept() {
        Err(error) => assert_eq!(
            error.kind(),
            io::ErrorKind::WouldBlock,
            "the shared listener must see no connection"
        ),
        Ok(_) => panic!("the client must not connect to a socket in a shared directory"),
    }

    let _ = std::fs::remove_dir_all(parent);
}

// The trust check refuses a symlink at the socket path itself, before it
// connects: `bind` never creates one, so a planted link must not receive the
// command even when it points at a live socket this account could otherwise
// legitimately reach. The nonblocking accept is what proves the check ran
// before `connect`; a check that followed the link instead (plain `metadata`)
// would fail here, because the target is a real socket owned by this account
// and the foreign-owner check would pass on it.
#[cfg(unix)]
#[test]
fn a_client_refuses_a_socket_path_that_is_a_symlink() {
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path_with_dir_mode(0o700);
    let parent = path.parent().expect("the test path has a directory");
    let target = parent.join("target.sock");
    let listener = UnixListener::bind(&target).expect("the target socket should bind");
    listener
        .set_nonblocking(true)
        .expect("the fake listener should poll for connections");
    symlink(&target, &path).expect("the planted link should be created");

    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(100))
        .expect_err("a symlinked socket path must be refused");
    match &failure {
        SendFailure::Unsafe(error) => {
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
            assert!(
                error.to_string().contains("symbolic link"),
                "the refusal should name the symlink, got {error}"
            );
        }
        other => panic!("expected an unsafe-destination refusal, got {other:?}"),
    }
    match listener.accept() {
        Err(error) => assert_eq!(
            error.kind(),
            io::ErrorKind::WouldBlock,
            "the target listener must see no connection"
        ),
        Ok(_) => panic!("the client must not connect through the symlink"),
    }

    let _ = std::fs::remove_dir_all(parent);
}

// The directory rule passes for a directory this account owns that no other
// account can write or search, but the socket file's own owner is checked as
// well: a file another account bound before the directory was tightened must
// not receive the command even though its directory passed, because its `ok`
// reply would be forged. The nonblocking accept is what proves the check ran
// before `connect`. A test cannot bind a socket as a second account on a
// shared host, so the sender's effective user is injected.
#[cfg(unix)]
#[test]
fn a_client_refuses_a_socket_file_owned_by_another_account() {
    use std::os::unix::fs::MetadataExt;
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path_with_dir_mode(0o700);
    let parent = path.parent().expect("the test path has a directory");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    listener
        .set_nonblocking(true)
        .expect("the fake player should poll for connections");
    let owner = std::fs::symlink_metadata(&path)
        .expect("the bound socket should have metadata")
        .uid();

    let failure = crate::ipc::unix::send_within_as(
        &path,
        Command::Play,
        Duration::from_millis(100),
        owner.wrapping_add(1),
    )
    .expect_err("a socket file owned by another account must be refused");
    match &failure {
        SendFailure::Unsafe(error) => {
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
            assert!(
                error.to_string().contains("owned by another account"),
                "the refusal should name the foreign owner, got {error}"
            );
        }
        other => panic!("expected an unsafe-destination refusal, got {other:?}"),
    }
    match listener.accept() {
        Err(error) => assert_eq!(
            error.kind(),
            io::ErrorKind::WouldBlock,
            "the foreign socket must see no connection"
        ),
        Ok(_) => panic!("the client must not connect to a socket file it does not own"),
    }

    // The same destination is not refused for its owner: the check pins a
    // mismatch, not sockets. The send proceeds to the listener, which never
    // answers, so the bounded read ends it as Unanswered — and the connection
    // that send made is what the owner's accept now sees.
    let failure =
        crate::ipc::unix::send_within_as(&path, Command::Play, Duration::from_millis(100), owner)
            .expect_err("the owner's own socket must not be refused as foreign");
    assert!(
        matches!(failure, SendFailure::Unanswered(_)),
        "the owner's send must reach the listener and end on its deadline, got {failure:?}"
    );
    match listener.accept() {
        Ok(_) => {}
        Err(error) => panic!("the owner's own socket must accept a connection, got {error}"),
    }

    let _ = std::fs::remove_dir_all(parent);
}

#[cfg(unix)]
#[test]
fn a_garbled_line_gets_an_error_reply_and_delivers_nothing() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");

    let mut stream = UnixStream::connect(&path).expect("the listener should be reachable");
    stream
        .write_all(b"dance\n")
        .expect("the command line should be written");
    let mut reply = String::new();
    stream
        .read_to_string(&mut reply)
        .expect("the listener should reply");
    assert!(reply.starts_with("error:"), "{reply:?}");
    assert!(
        receiver.recv_timeout(Duration::from_millis(200)).is_err(),
        "a refused line must not deliver a message"
    );

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

#[cfg(unix)]
#[test]
fn a_refusal_from_a_running_player_is_not_reported_as_no_player() {
    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");
    // Dropping the channel leaves the listener running with nowhere to
    // deliver the command, so its next reply is a refusal.
    drop(receiver);

    let failure = send(&path, Command::Play).expect_err("the listener should refuse");
    match &failure {
        SendFailure::Refused(reason) => {
            assert!(reason.contains("not accepting commands"), "{reason}");
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(!failure.report(&path).contains("no running player"));

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

#[cfg(unix)]
#[test]
fn sending_with_no_listener_is_an_error() {
    let path = test_socket_path();
    let failure = send(&path, Command::Play).expect_err("no listener should fail");
    assert!(matches!(failure, SendFailure::Unreachable(_)));
}

// Two launches starting while a dead player's socket is still on disk both
// probe it as stale. Without serialization, the second removes the socket the
// first has just bound, so the first player listens on an unlinked path and no
// client can reach it. Both launches are driven to the replacement point; the
// one that loses must report a live player, and the surviving path must still
// accept a connection.
#[cfg(unix)]
#[test]
fn two_launches_replacing_the_same_stale_socket_leave_one_live_listener() {
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::{Arc, Barrier};
    use std::time::Duration;

    let path = test_socket_path_with_dir_mode(0o700);
    let stale = UnixListener::bind(&path).expect("the stale socket should bind");
    // Dropping the listener closes it but leaves the socket file behind, as a
    // player that exited without cleaning up does.
    drop(stale);

    let replacement_point = Arc::new(Barrier::new(2));
    let launch = |barrier: Arc<Barrier>, delay: Duration| {
        let path = path.clone();
        std::thread::spawn(move || {
            crate::ipc::unix::bind_with_hook(&path, || {
                barrier.wait();
                // Let the other launch finish the old probe-remove-bind first,
                // so the unlocked replacement removes its freshly bound socket
                // every run instead of only when the scheduler interleaves them.
                std::thread::sleep(delay);
            })
        })
    };
    let first = launch(Arc::clone(&replacement_point), Duration::ZERO);
    let second = launch(replacement_point, Duration::from_millis(500));
    let results = [
        first.join().expect("the first launch should finish"),
        second.join().expect("the second launch should finish"),
    ];

    let mut winners = Vec::new();
    let mut failures = Vec::new();
    for result in results {
        match result {
            Ok(listener) => winners.push(listener),
            Err(error) => failures.push(error.to_string()),
        }
    }
    assert_eq!(
        winners.len(),
        1,
        "exactly one launch must keep a listening socket; losses: {failures:?}"
    );
    assert_eq!(failures.len(), 1, "one launch must lose: {failures:?}");
    assert!(
        failures[0].contains("another player is already listening at"),
        "the losing launch must refuse because a live player owns the socket: {failures:?}"
    );
    assert!(
        UnixStream::connect(&path).is_ok(),
        "the socket path must reach the launch that kept its listener"
    );
    drop(winners.pop());
    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}
