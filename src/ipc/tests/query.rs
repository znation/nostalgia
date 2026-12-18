//! Tests for the read-only `now-playing` query: the listener's answer path
//! (payload, absent-UI refusal, and the unchanged action `ok` order) and the
//! client's reply classification.

use super::*;

#[cfg(unix)]
#[test]
fn a_query_is_answered_with_the_payload_line_the_ui_sends() {
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    use crate::ipc::unix::serve_connections;

    let (sender, receiver) = std::sync::mpsc::channel();
    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    std::io::Write::write_all(&mut client, b"now-playing\n")
        .expect("the query line should be written");

    // The UI side answers from its own thread: the listener queues the query
    // and waits on the message's reply channel, so the payload may only be
    // sent once the query message has arrived.
    let responder = std::thread::spawn(move || {
        let message = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("the query should arrive");
        let Message::RemoteNowPlaying(reply) = message else {
            panic!("the query message should carry its reply channel");
        };
        let payload = "playing: 1. The Sample Band - Opening 00:00/3:30".to_string();
        reply
            .send(payload.clone())
            .expect("the listener should still be waiting");
        payload
    });

    serve_connections([Ok(server)], &sender, |_| {}, || {});
    let expected = responder
        .join()
        .expect("the responder thread should finish");

    let mut reply = String::new();
    std::io::Read::read_to_string(&mut client, &mut reply).expect("the reply should be readable");
    assert_eq!(reply, format!("{expected}\n"));
}

#[cfg(unix)]
#[test]
fn a_query_with_no_ui_answers_the_existing_refusal_line() {
    use std::os::unix::net::UnixStream;

    use crate::ipc::unix::serve_connections;

    // The UI's subscription is gone: the listener's channel has no receiver,
    // so queueing the query fails and the existing refusal line is the reply —
    // a refusal, never an absent player.
    let (sender, receiver) = std::sync::mpsc::channel();
    drop(receiver);
    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    std::io::Write::write_all(&mut client, b"now-playing\n")
        .expect("the query line should be written");

    serve_connections([Ok(server)], &sender, |_| {}, || {});

    let mut reply = String::new();
    std::io::Read::read_to_string(&mut client, &mut reply).expect("the reply should be readable");
    assert_eq!(reply, "error: the player is not accepting commands\n");
}

#[cfg(unix)]
#[test]
fn an_action_command_still_answers_ok_after_queueing() {
    use std::os::unix::net::UnixStream;

    use crate::ipc::unix::serve_connections;

    // The query's answer path leaves the action contract alone: `play` is
    // still queued first and answered `ok play`, in that order.
    let (sender, receiver) = std::sync::mpsc::channel();
    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    std::io::Write::write_all(&mut client, b"play\n").expect("the command line should be written");

    serve_connections([Ok(server)], &sender, |_| {}, || {});
    assert!(matches!(receiver.try_recv(), Ok(Message::Play)));

    let mut reply = String::new();
    std::io::Read::read_to_string(&mut client, &mut reply).expect("the reply should be readable");
    assert_eq!(reply, "ok play\n");
}

#[cfg(unix)]
#[test]
fn a_query_reply_is_the_payload_or_the_escaped_refusal_reason() {
    use crate::ipc::unix::query_reply_payload;

    // The payload line reaches the client verbatim, minus its newline.
    assert_eq!(
        query_reply_payload("playing: 1. The Band - Song 00:00/3:30\n").expect("the payload"),
        "playing: 1. The Band - Song 00:00/3:30"
    );
    // An `error:` reply is a refusal carrying its reason.
    match query_reply_payload("error: the player is not accepting commands\n") {
        Err(SendFailure::Refused(reason)) => {
            assert_eq!(reason, "the player is not accepting commands");
        }
        other => panic!("the refusal should carry the reason, got {other:?}"),
    }
    // A control character in the reason cannot reach the terminal raw.
    match query_reply_payload("error: bad\u{1b}[31m\n") {
        Err(SendFailure::Refused(reason)) => {
            assert_eq!(reason, "bad\\u{1b}[31m");
        }
        other => panic!("the refusal should carry the reason, got {other:?}"),
    }
    // A closed connection and an empty error are both refusals.
    match query_reply_payload("") {
        Err(SendFailure::Refused(reason)) => {
            assert!(reason.contains("without a reply"), "{reason}");
        }
        other => panic!("an empty reply should be a refusal, got {other:?}"),
    }
    match query_reply_payload("error:\n") {
        Err(SendFailure::Refused(reason)) => {
            assert!(reason.contains("empty error reply"), "{reason}");
        }
        other => panic!("an empty error should be a refusal, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn a_query_the_ui_never_answers_reports_the_refusal_line_after_the_deadline() {
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    use crate::ipc::unix::serve_connections;

    let (sender, receiver) = std::sync::mpsc::channel();
    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    std::io::Write::write_all(&mut client, b"now-playing\n")
        .expect("the query line should be written");

    // The UI receives the query but holds its reply channel open without
    // answering, so the listener's own deadline is the only ending.
    let holder = std::thread::spawn(move || {
        let message = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("the query should arrive");
        let Message::RemoteNowPlaying(reply) = message else {
            panic!("the query message should carry its reply channel");
        };
        std::thread::sleep(Duration::from_millis(2500));
        drop(reply);
    });

    let started = Instant::now();
    serve_connections([Ok(server)], &sender, |_| {}, || {});
    let waited = started.elapsed();
    holder.join().expect("the holder thread should finish");

    assert!(
        waited >= Duration::from_millis(1950),
        "the listener should wait its full deadline, waited {waited:?}"
    );
    let mut reply = String::new();
    std::io::Read::read_to_string(&mut client, &mut reply).expect("the reply should be readable");
    assert_eq!(reply, "error: the player is not accepting commands\n");
}
