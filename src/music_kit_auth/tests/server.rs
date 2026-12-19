use super::*;

#[test]
fn authorize_times_out_without_a_callback_and_names_the_bound() {
    let opener = |_url: &str| Ok(());

    let error = authorize_with_timeout(SAMPLE_DEVELOPER_TOKEN, &opener, Duration::from_millis(120))
        .expect_err("no callback times out");
    // The report names the bound that expired, like the fetch and play
    // timeout reports in `ui::loading`, so the message says how long the
    // flow waited, not just that it gave up.
    assert_eq!(
        error.to_string(),
        "timed out waiting for the Apple Music sign-in callback after 120ms"
    );
}

#[test]
fn authorize_deadline_bounds_a_stalled_connection() {
    // A client that connects and sends a partial request, then stalls,
    // must not outlive the flow's deadline: `AUTH_TIMEOUT` bounds the
    // whole flow, not just the accept loop. Before the read timeout was
    // capped by the deadline, this waited out `CONNECTION_READ_TIMEOUT`
    // (five seconds) despite the much shorter injected deadline.
    let (opener, handles) = background(|port, _state| {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        // A header that never completes: no `\r\n\r\n`, then hold.
        stream
            .write_all(b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\n")
            .expect("write a partial request");
        // Block until the server gives up and closes the connection.
        let mut sink = [0u8; 64];
        let _ = stream.read(&mut sink);
    });

    let start = Instant::now();
    let error = authorize_with_timeout(SAMPLE_DEVELOPER_TOKEN, &opener, Duration::from_millis(150))
        .expect_err("a stalled connection still times out");
    let elapsed = start.elapsed();
    join_all(&handles);

    assert!(error.to_string().contains("timed out"));
    assert!(
        elapsed < Duration::from_secs(1),
        "the flow waited {elapsed:?} for a stalled connection"
    );
}

#[test]
fn authorize_serves_the_callback_after_a_stalled_connection_is_dropped() {
    // A local client can reach the loopback port without the nonce and open a
    // connection that never completes its request. The accepted connections
    // are read together, so that stalled connection does not hold the accept
    // loop for the whole flow: the per-connection budget drops it, and the
    // real browser callback on a later connection is then served. Before the
    // budget, the stalled connection held the loop past the flow deadline and
    // the callback was starved, so this test failed with a timeout.
    let (opener, handles) = background(|port, state| {
        let mut stalled = TcpStream::connect(("127.0.0.1", port)).expect("connect the stall");
        // A header that never completes: no `\r\n\r\n`.
        stalled
            .write_all(b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\n")
            .expect("write a partial request");
        // Let the server accept the stalled connection before the callback
        // arrives, so the test exercises the accept loop with a stalled
        // connection pending.
        thread::sleep(Duration::from_millis(50));
        let response = request(port, &token_request(&state, SAMPLE_USER_TOKEN));
        assert!(
            response.starts_with("HTTP/1.1 200"),
            "the callback should be served once the stalled connection is dropped, got: {response}"
        );
        drop(stalled);
    });

    let session = authorize_with_bounds(
        SAMPLE_DEVELOPER_TOKEN,
        &opener,
        Duration::from_millis(500),
        Duration::from_millis(100),
    )
    .expect("a stalled connection does not starve the callback");
    join_all(&handles);

    assert_eq!(session.user_token, SAMPLE_USER_TOKEN);
}

#[test]
fn a_stalled_connection_is_dropped_when_its_budget_is_spent() {
    // Each connection is bounded by the per-connection budget from the moment
    // it is accepted, so a client that opens a connection and never finishes
    // its request is dropped when that budget is spent — long before the
    // flow's own deadline. The elapsed time is what pins the budget: without
    // the deadline check the connection is held until the flow gives up, and
    // the stalled client then sees it close at the flow's deadline instead.
    const BUDGET: Duration = Duration::from_millis(100);
    const FLOW: Duration = Duration::from_millis(600);
    let (opener, handles) = background(|port, _state| {
        let mut stalled = TcpStream::connect(("127.0.0.1", port)).expect("connect the stall");
        stalled
            .write_all(b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\n")
            .expect("write a partial request");
        // The read ends when the server drops the connection, which it does
        // when the connection's budget is spent.
        let started = Instant::now();
        let mut sink = [0u8; 64];
        let read = stalled.read(&mut sink);
        let elapsed = started.elapsed();
        assert!(
            matches!(read, Ok(0) | Err(_)),
            "the stalled connection should be closed, read {read:?}"
        );
        assert!(
            elapsed >= BUDGET / 2,
            "the stalled connection was dropped after {elapsed:?}, before its {BUDGET:?} budget was spent"
        );
        assert!(
            elapsed < FLOW - Duration::from_millis(150),
            "the stalled connection was held for {elapsed:?}, past its {BUDGET:?} budget"
        );
    });

    let error = authorize_with_bounds(SAMPLE_DEVELOPER_TOKEN, &opener, FLOW, BUDGET)
        .expect_err("no callback arrives");
    join_all(&handles);

    assert!(error.to_string().contains("timed out"));
}

#[test]
fn authorize_serves_the_callback_after_repeated_stalled_connections() {
    // One stalled connection is bounded by the per-connection budget, but the
    // cost of each stall used to be *serialized* behind the previous one:
    // connections were served one at a time, so ten stalled connections cost
    // ten budgets and the browser's callback, queued behind them, was never
    // served. The pending connections are read together now, so the callback
    // is served as soon as it arrives however many stalls are held open.
    const STALLS: usize = 10;
    let (opener, handles) = background(|port, state| {
        let mut stalled = Vec::new();
        for _ in 0..STALLS {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect the stall");
            // A header that never completes: no `\r\n\r\n`.
            stream
                .write_all(b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\n")
                .expect("write a partial request");
            stalled.push(stream);
        }
        // Let the server accept the stalled connections before the callback
        // arrives, so the callback is queued behind them.
        thread::sleep(Duration::from_millis(50));
        let response = request(port, &token_request(&state, SAMPLE_USER_TOKEN));
        assert!(
            response.starts_with("HTTP/1.1 200"),
            "the callback should be served after the stalls, got: {response}"
        );
        drop(stalled);
    });

    let started = Instant::now();
    let session = authorize_with_bounds(
        SAMPLE_DEVELOPER_TOKEN,
        &opener,
        Duration::from_millis(600),
        Duration::from_millis(100),
    )
    .expect("repeated stalled connections do not starve the callback");
    let elapsed = started.elapsed();
    join_all(&handles);

    assert_eq!(session.user_token, SAMPLE_USER_TOKEN);
    // Ten stalls at a hundred milliseconds each are a second of serialized
    // waiting, past the six-hundred-millisecond flow deadline.
    assert!(
        elapsed < Duration::from_millis(500),
        "the flow waited {elapsed:?} for the callback behind the stalls"
    );
}

// The server reads a bounded number of connections at once, so a flood of
// connections cannot grow the server's share of the process's file descriptors
// without bound. The cap is behavior, not a comment: the pending list never
// grows past `MAX_PENDING_CONNECTIONS`, and a connection already accepted is
// never displaced by a newer one — the extra connections wait in the kernel's
// accept queue until a pending connection is served or its budget is spent.
#[test]
fn the_pending_list_is_capped_without_displacing_an_accepted_connection() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind the listener");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    listener.set_nonblocking(true).expect("poll the listener");
    // One client more than the pending list can hold.
    let mut clients = Vec::new();
    for _ in 0..=MAX_PENDING_CONNECTIONS {
        clients.push(TcpStream::connect(("127.0.0.1", port)).expect("connect a client"));
    }
    // The client's ephemeral port tells the connections apart.
    let ports: Vec<u16> = clients
        .iter()
        .map(|client| {
            client
                .local_addr()
                .expect("the client has an address")
                .port()
        })
        .collect();

    let mut pending = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    // Take on every client that fits; each pass takes on at most
    // `MAX_ACCEPTS_PER_PASS`.
    while pending.len() < MAX_PENDING_CONNECTIONS {
        accept_pending(&listener, &mut pending, deadline, Duration::from_secs(5))
            .expect("accept the waiting connections");
    }
    // The list is full, so this pass takes on nothing and the extra client
    // stays in the kernel's accept queue.
    accept_pending(&listener, &mut pending, deadline, Duration::from_secs(5))
        .expect("a full pending list accepts no more connections");

    assert_eq!(
        pending.len(),
        MAX_PENDING_CONNECTIONS,
        "the pending list must not grow past its cap"
    );
    // The oldest connection was not displaced: the first pending connection
    // is still the first client.
    let oldest_kept = pending[0]
        .reader
        .stream()
        .peer_addr()
        .expect("the pending connection has a peer")
        .port();
    assert_eq!(
        oldest_kept, ports[0],
        "an accepted connection must not be displaced by a newer one"
    );

    // Free one slot the way serving that connection does, then the extra
    // client that was waiting in the kernel is taken on. The wait takes
    // passes until the list is full again: one non-blocking pass can end
    // empty when the kernel has not queued the extra connection yet, which
    // is what the load-dependent failure hit under full-suite load.
    pending.remove(0);
    accept_until_pending(
        || listener.accept(),
        &mut pending,
        deadline,
        Duration::from_secs(5),
        MAX_PENDING_CONNECTIONS,
    );
    let pending_ports: Vec<u16> = pending
        .iter_mut()
        .map(|connection| {
            connection
                .reader
                .stream()
                .peer_addr()
                .expect("the pending connection has a peer")
                .port()
        })
        .collect();
    assert_eq!(pending.len(), MAX_PENDING_CONNECTIONS);
    assert!(
        pending_ports.contains(&ports[MAX_PENDING_CONNECTIONS]),
        "the extra connection must be accepted after a slot frees"
    );
}

// One pass of the accept loop takes on a bounded number of connections, so a
// flood cannot fill the pending list in one pass: the browser's callback is
// read on a later pass.
#[test]
fn one_pass_takes_on_a_bounded_number_of_connections() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind the listener");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    listener.set_nonblocking(true).expect("poll the listener");
    let mut clients = Vec::new();
    for _ in 0..2 * MAX_ACCEPTS_PER_PASS {
        clients.push(TcpStream::connect(("127.0.0.1", port)).expect("connect a client"));
    }

    let mut pending = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    accept_pending(&listener, &mut pending, deadline, Duration::from_secs(5))
        .expect("accept the waiting connections");

    assert_eq!(
        pending.len(),
        MAX_ACCEPTS_PER_PASS,
        "one pass must take on at most {MAX_ACCEPTS_PER_PASS} connections"
    );
    accept_pending(&listener, &mut pending, deadline, Duration::from_secs(5))
        .expect("accept the waiting connections");
    assert_eq!(
        pending.len(),
        2 * MAX_ACCEPTS_PER_PASS,
        "the next pass must take on the connections the first one left"
    );
}

/// Takes accept passes until the pending list holds `expected` connections
/// or the flow's deadline expires.
///
/// A single non-blocking pass never waits: a client the kernel has not
/// queued yet leaves the pass with `pending` short, so a wait that runs one
/// pass assumes the first try saw the connection. The production loop takes
/// passes the same way — it serves and re-accepts every round
/// (`music_kit_auth.rs`) — and this is that re-taking, bounded by the
/// deadline. The accept call is injected, as in [`accept_pending_with`], so
/// a test can drive a pass that ends empty without relying on the OS to
/// produce one.
fn accept_until_pending(
    mut accept: impl FnMut() -> io::Result<(TcpStream, std::net::SocketAddr)>,
    pending: &mut Vec<PendingConnection>,
    deadline: Instant,
    connection_budget: Duration,
    expected: usize,
) {
    while pending.len() < expected {
        accept_pending_with(&mut accept, pending, deadline, connection_budget)
            .expect("the listener must not fail during the wait");
        if pending.len() >= expected || Instant::now() >= deadline {
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
}

// A connection's budget is a hard bound, not a limit on how long it may stall
// before finishing: one whose complete request arrived after its deadline was
// spent must still be dropped, never routed. The callback here carries the
// right nonce and a malformed user token, so serving it would end the flow
// with `Rejected`; an expired connection must answer `Continue` with the
// pending list emptied instead.
#[test]
fn an_expired_connection_is_dropped_even_when_its_request_has_arrived() {
    const NONCE: &str = "0123456789abcdef";
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind the listener");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    listener.set_nonblocking(true).expect("poll the listener");
    let mut client = TcpStream::connect(("127.0.0.1", port)).expect("connect a client");
    let body = format!("state={NONCE}&userToken=bad");
    let request = format!(
        "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    client
        .write_all(request.as_bytes())
        .expect("write a complete callback");

    let mut pending = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    // A zero per-connection budget makes this connection's deadline its
    // acceptance instant, so the sleep below puts it past that bound. The
    // wait takes passes until the connection arrives: one non-blocking pass
    // can end empty when the kernel has not queued the connection yet, which
    // is what the load-dependent failure hit under full-suite load.
    accept_until_pending(
        || listener.accept(),
        &mut pending,
        deadline,
        Duration::ZERO,
        1,
    );
    assert_eq!(
        pending.len(),
        1,
        "the connection must be taken before the deadline"
    );
    thread::sleep(Duration::from_millis(1));

    let outcome = serve_pending(&mut pending, SAMPLE_DEVELOPER_TOKEN, NONCE);

    assert!(
        matches!(outcome, Connection::Continue),
        "an expired connection must not be routed, so its malformed callback cannot end the flow"
    );
    assert!(
        pending.is_empty(),
        "the expired connection must be dropped from the pending list"
    );
}

// The wait must not end on the first pass: under load the kernel can leave a
// just-connected client unqueued, so the first non-blocking pass returns with
// `pending` empty — the failure this wait replaces fired on exactly that.
// The injected accept reproduces it deterministically: the first call reports
// the queue empty and the second hands over a connected stream, so the wait
// must take a second pass and end with the connection pending.
#[test]
fn the_accept_wait_takes_passes_until_a_connection_arrives() {
    // A connected pair the injected accept can hand over: the client side
    // stays open for the length of the test.
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind the listener");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    let _client = TcpStream::connect(("127.0.0.1", port)).expect("connect a client");
    let (stream, address) = listener.accept().expect("take the client");
    let mut handover = Some((stream, address));

    let mut pending = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut calls = 0;
    accept_until_pending(
        || {
            calls += 1;
            if calls == 1 {
                // The kernel has not queued the connection yet: the first
                // pass must end empty, as the load-dependent failure saw.
                Err(io::Error::from(io::ErrorKind::WouldBlock))
            } else if calls == 2 {
                // The connection is queued now: hand it over.
                Ok(handover.take().expect("the pair is handed over once"))
            } else {
                // The queue is empty again, so the second pass ends after
                // the one acceptance.
                Err(io::Error::from(io::ErrorKind::WouldBlock))
            }
        },
        &mut pending,
        deadline,
        Duration::from_secs(5),
        1,
    );

    assert_eq!(
        pending.len(),
        1,
        "the wait must keep taking passes until the connection arrives"
    );
    assert_eq!(
        calls, 3,
        "the first pass must end empty, and the second must take the connection and find the queue empty again"
    );
}

// The wait that takes on the extra connection after a slot frees must keep
// going until the list holds the expected count, not stop at the first
// non-empty pass: under load the kernel can leave the just-queued extra
// connection invisible, so a wait that ends early leaves the list one short
// of the cap — the failure the capped-list test hit under full-suite load.
// The injected accept reproduces the invisibility deterministically: every
// pass starts with an empty report and a handover lands only on the second
// and fourth calls, so a wait that stops at the first connection ends one
// short of the count it was asked for.
#[test]
fn the_cap_wait_takes_passes_until_the_expected_count_arrives() {
    // Two connected pairs the injected accept can hand over; the client
    // sides stay open for the length of the test.
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind the listener");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    let mut handovers = Vec::new();
    for _ in 0..2 {
        let _client = TcpStream::connect(("127.0.0.1", port)).expect("connect a client");
        let (stream, address) = listener.accept().expect("take the client");
        handovers.push((stream, address));
    }

    let mut pending = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut calls = 0;
    accept_until_pending(
        || {
            calls += 1;
            match calls {
                // The kernel has not queued anything yet: the first pass
                // must end with the list empty, as the load-dependent
                // failure saw.
                1 => Err(io::Error::from(io::ErrorKind::WouldBlock)),
                // The first connection is queued: hand it over, then the
                // pass finds the queue empty again.
                2 => Ok(handovers.remove(0)),
                3 => Err(io::Error::from(io::ErrorKind::WouldBlock)),
                // The second connection is queued: a wait that stopped at
                // the first connection would never reach it.
                4 => Ok(handovers.remove(0)),
                _ => Err(io::Error::from(io::ErrorKind::WouldBlock)),
            }
        },
        &mut pending,
        deadline,
        Duration::from_secs(5),
        2,
    );

    assert_eq!(
        pending.len(),
        2,
        "the wait must keep taking passes until the list holds the expected count"
    );
    assert_eq!(
        calls, 5,
        "each pass must end on an empty report, and the count must only be reached on the last pass"
    );
}

// A transient `accept` failure does not end the sign-in: a signal can
// interrupt the call, and a client that connects and resets before it is
// accepted makes `accept` report `ConnectionAborted` on some platforms and
// `ConnectionReset` on Windows. Any used to be returned as a fatal error, so
// one local client could abort a sign-in the user was still completing. For
// each kind, the injected accept call fails once and then reports an empty
// queue, proving the failure is retried rather than returned.
#[test]
fn a_transient_accept_failure_is_retried_instead_of_ending_the_flow() {
    for kind in [
        io::ErrorKind::Interrupted,
        io::ErrorKind::ConnectionAborted,
        io::ErrorKind::ConnectionReset,
    ] {
        let mut pending = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut calls = 0;
        let result = accept_pending_with(
            || {
                calls += 1;
                if calls == 1 {
                    Err(io::Error::from(kind))
                } else {
                    Err(io::Error::from(io::ErrorKind::WouldBlock))
                }
            },
            &mut pending,
            deadline,
            Duration::from_secs(5),
        );

        assert!(
            result.is_ok(),
            "an {kind:?} accept failure must not end the flow, got: {result:?}"
        );
        assert_eq!(
            calls, 2,
            "the accept call must be retried after an {kind:?} failure"
        );
        assert!(
            pending.is_empty(),
            "a failed accept must not add a connection to the pending list"
        );
    }
}

// The retry covers only the three transient kinds. A failure of the listener
// itself still ends the flow: retrying it would spin until the flow's deadline
// and hide the broken listener behind a timeout. The injected accept fails
// once with a non-transient kind, and the call must return that exact error
// after a single attempt instead of retrying it.
#[test]
fn a_listener_failure_is_returned_instead_of_being_retried() {
    let mut pending = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut calls = 0;
    let result = accept_pending_with(
        || {
            calls += 1;
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "accept denied",
            ))
        },
        &mut pending,
        deadline,
        Duration::from_secs(5),
    );

    let error = result.expect_err("a listener failure must end the flow");
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(error.to_string(), "accept denied");
    assert_eq!(calls, 1, "a listener failure must not be retried");
    assert!(
        pending.is_empty(),
        "a failed accept must not add a connection to the pending list"
    );
}
