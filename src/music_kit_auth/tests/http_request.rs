use super::*;

/// A connected loopback pair: the server side handed to the request reader
/// and the client side used to send raw bytes.
fn connected_pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback listener");
    let port = listener.local_addr().expect("listener address").port();
    let client = TcpStream::connect(("127.0.0.1", port)).expect("connect to the listener");
    let (server, _) = listener.accept().expect("accept the client");
    (server, client)
}

// The request reader promises a hostile client cannot make the server
// allocate without bound. The flow test in `authorize` covers a
// `Content-Length` that overflows `usize`; these cover the large-but-parseable
// declared body and the never-terminated header, which the `MAX_REQUEST_BYTES`
// guards reject.
#[test]
fn parse_http_request_refuses_a_declared_body_past_the_cap() {
    // The whole declared body is present: a server that refused only after
    // reading it would return the request instead of refusing it.
    let raw = format!(
        "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n{}",
        http::MAX_REQUEST_BYTES + 1,
        "x".repeat(http::MAX_REQUEST_BYTES + 1)
    );

    let error = http::parse_http_request(raw.as_bytes())
        .err()
        .expect("a body past the cap must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        error.to_string(),
        "the declared body is larger than the cap"
    );
}

// The cap's accept side: a request whose headers and body together fill
// `MAX_REQUEST_BYTES` exactly is still served, not refused. The test above and
// the header one below pin only the reject side (`MAX + 1` body, over-cap
// headers), so the `<=` in the cap check (`end <= MAX_REQUEST_BYTES`) has its
// boundary unpinned: a regression to `<` would reject only an exact-fill
// request while every smaller one and every over-cap one still behaved as
// tested. Build the request so its total length is exactly the cap and assert
// the declared body comes back whole.
#[test]
fn parse_http_request_accepts_a_request_filling_the_cap_exactly() {
    // Solve for the body length that makes header + body exactly the cap. The
    // header embeds the length, and its digit count is the only thing that
    // changes as the length changes, so a few iterations converge.
    let header = |length: usize| {
        format!("POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {length}\r\n\r\n")
    };
    let mut body_len = http::MAX_REQUEST_BYTES;
    for _ in 0..4 {
        body_len = http::MAX_REQUEST_BYTES - header(body_len).len();
    }
    assert_eq!(
        header(body_len).len() + body_len,
        http::MAX_REQUEST_BYTES,
        "the fixture must fill the cap exactly"
    );

    let raw = format!("{}{}", header(body_len), "x".repeat(body_len));
    let request = http::parse_http_request(raw.as_bytes())
        .expect("an exact-cap request is not an I/O error")
        .expect("a request filling the cap exactly is accepted");
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/token");
    assert_eq!(
        request.body,
        vec![b'x'; body_len],
        "the exact-cap body must be read whole"
    );
}

#[test]
fn parse_http_request_refuses_headers_past_the_cap() {
    // A header line longer than the cap, with no `\r\n\r\n` terminator: the
    // server must give up as soon as it has buffered the cap instead of
    // waiting out the deadline.
    let raw = format!(
        "GET / HTTP/1.1\r\nX-Fill: {}\r\n",
        "x".repeat(http::MAX_REQUEST_BYTES)
    );

    let error = http::parse_http_request(raw.as_bytes())
        .err()
        .expect("headers past the cap must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        error.to_string(),
        "the request headers are larger than the cap"
    );
}

// A parse failure is an `io::ErrorKind::InvalidData` error, which the sign-in
// server treats like a closed connection: the malformed request is ignored and
// the flow keeps waiting. Each test names the branch that produced it, so a
// parse change that silently accepts a hostile line is caught.

/// Asserts that `raw` is refused as a malformed request: an
/// `io::ErrorKind::InvalidData` error whose message is `expected`. The
/// malformed-request tests below differ only in the bytes and the message, so
/// the assert scaffold lives here once and each test names the branch it
/// pins.
fn assert_request_parse_error(raw: &[u8], expected: &str) {
    let error = http::parse_http_request(raw)
        .err()
        .expect("the malformed request is a parse error");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), expected);
}

#[test]
fn parse_http_request_rejects_non_utf8_headers() {
    assert_request_parse_error(
        b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Bad: \xff\xfe\r\n\r\n",
        "request headers are not UTF-8",
    );
}

#[test]
fn parse_http_request_rejects_a_request_line_without_a_method() {
    assert_request_parse_error(b"\r\n\r\n", "missing method");
}

#[test]
fn parse_http_request_rejects_a_request_line_without_a_target() {
    assert_request_parse_error(b"GET\r\n\r\n", "missing target");
}

// A request line is `method SP target SP HTTP-version`; a line missing the
// version, naming one this HTTP/1.1 server does not speak, or carrying a
// fourth token is malformed rather than an older or newer dialect. Refusing it
// keeps the parser from accepting a line whose fields it only guessed at.
//
// The accept side of that check: `HTTP/1.0` is a dialect this server can
// answer, so it must stay accepted alongside `HTTP/1.1`. The tests below pin
// only the reject side, so narrowing the check to `HTTP/1.1` alone would pass
// the whole suite while dropping a working client (a hand-written request or
// an older browser sends `HTTP/1.0`).
#[test]
fn parse_http_request_accepts_an_http_1_0_request_line() {
    let request = http::parse_http_request(
        b"POST /token HTTP/1.0\r\nHost: 127.0.0.1\r\nContent-Length: 4\r\n\r\nabcd",
    )
    .expect("an HTTP/1.0 request is not an I/O error")
    .expect("an HTTP/1.0 request line is accepted");
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/token");
    assert_eq!(request.host.as_deref(), Some("127.0.0.1"));
    assert_eq!(request.body, b"abcd");
}

#[test]
fn parse_http_request_rejects_a_request_line_without_an_http_version() {
    assert_request_parse_error(b"GET /\r\n\r\n", "missing HTTP version");
}

#[test]
fn parse_http_request_rejects_an_unsupported_http_version() {
    assert_request_parse_error(b"GET / HTTP/2.0\r\n\r\n", "unsupported HTTP version");
}

#[test]
fn parse_http_request_rejects_text_after_the_http_version() {
    assert_request_parse_error(
        b"GET / HTTP/1.1 extra\r\n\r\n",
        "unexpected text after the HTTP version",
    );
}

// A malformed `Content-Length` is rejected explicitly, rather than silently
// treating a request with an ambiguous body boundary as bodyless.
#[test]
fn parse_http_request_rejects_a_malformed_content_length() {
    let raw =
        b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: not-a-number\r\n\r\nbody";

    let error = http::parse_http_request(raw)
        .err()
        .expect("a malformed Content-Length must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "the Content-Length is not a number");
}

// RFC 7230's `Content-Length` value is `1*DIGIT`, but Rust's integer parser
// accepts a leading sign. A signed value must be refused as malformed rather
// than parsed into a body boundary the sender did not write.
#[test]
fn parse_http_request_rejects_a_signed_content_length() {
    for length in ["+4", "-1"] {
        let raw = format!(
            "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {length}\r\n\r\nbody"
        );

        let error = http::parse_http_request(raw.as_bytes())
            .err()
            .unwrap_or_else(|| panic!("a signed Content-Length {length:?} must be refused"));
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "the Content-Length is not a number");
    }
}

// A digit-only value too large for the platform's `usize` is malformed in a
// different way from a non-number, so the report says which instead of calling
// a numeric length "not a number".
#[test]
fn parse_http_request_reports_an_unrepresentable_content_length() {
    let raw = b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 999999999999999999999999999999999999999999\r\n\r\n";

    let error = http::parse_http_request(raw)
        .err()
        .expect("an unrepresentable Content-Length must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "the Content-Length is too large");
}

#[test]
fn parse_http_request_rejects_conflicting_content_lengths() {
    let raw = b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 4\r\nContent-Length: 5\r\n\r\nhello";

    let error = http::parse_http_request(raw)
        .err()
        .expect("conflicting body lengths must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "conflicting Content-Length headers");
}

#[test]
fn parse_http_request_accepts_identical_repeated_content_lengths() {
    let raw = b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 5\r\nContent-Length: 5 \r\n\r\nhello";
    let request = http::parse_http_request(raw)
        .expect("identical Content-Length fields are valid")
        .expect("the declared body is complete");

    assert_eq!(request.body, b"hello");
}

#[test]
fn parse_http_request_rejects_conflicting_host_headers() {
    let raw = b"GET / HTTP/1.1\r\nHost: attacker.example\r\nHost: 127.0.0.1\r\n\r\n";

    let error = http::parse_http_request(raw)
        .err()
        .expect("conflicting Host headers must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "conflicting Host headers");
}

#[test]
fn parse_http_request_accepts_identical_repeated_hosts() {
    let raw = b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nHost: 127.0.0.1 \r\n\r\n";
    let request = http::parse_http_request(raw)
        .expect("identical Host fields are valid")
        .expect("the request is complete");

    assert_eq!(request.host.as_deref(), Some("127.0.0.1"));
}

#[test]
fn parse_http_request_accepts_repeated_headers_with_matching_values() {
    let raw = b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nHost:  127.0.0.1 \r\nContent-Length: 4\r\nContent-Length:  4 \r\n\r\ntest";

    let request = http::parse_http_request(raw)
        .expect("matching repeated headers are valid")
        .expect("the declared request body is complete");

    assert_eq!(request.host.as_deref(), Some("127.0.0.1"));
    assert_eq!(request.body, b"test");
}

#[test]
fn parse_http_request_rejects_transfer_encoding() {
    let raw = b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nTransfer-Encoding: chunked\r\nContent-Length: 4\r\n\r\n0\r\n\r\n";

    assert_request_parse_error(raw, "Transfer-Encoding is not supported");
}

// A request that has not arrived whole is *incomplete*, not refused: the
// reader reports it as such so the sign-in server can keep the connection and
// read the rest of it later. This is what lets one stalled client sit in the
// server's pending list without holding the browser's callback behind it, so
// the branch is pinned here: an error or a served request here would drop the
// connection instead of waiting for the rest of it.
#[test]
fn the_reader_reports_a_partial_request_as_incomplete() {
    let (server, mut client) = connected_pair();
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");

    client
        .write_all(b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\n")
        .expect("write a partial request");

    assert!(
        reader
            .poll()
            .expect("a partial request is not an I/O error")
            .is_none(),
        "a request that has not arrived whole must be reported as incomplete"
    );
}

#[test]
fn the_reader_preserves_a_partial_body_between_polls() {
    let (server, mut client) = connected_pair();
    client
        .write_all(b"POST /token?nonce=test HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 11\r\n\r\nhello")
        .expect("write headers and the first body fragment");
    server
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("bound the readiness check");
    // Ensure the first poll has bytes to consume, rather than merely polling
    // an empty socket before both fragments arrive together.
    assert_eq!(
        server.peek(&mut [0u8; 1]).expect("first fragment arrived"),
        1
    );
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");
    assert!(reader.poll().expect("read the first fragment").is_none());
    assert!(
        reader
            .poll()
            .expect("poll the stalled body again")
            .is_none()
    );

    client.write_all(b" world").expect("finish the body");
    let deadline = Instant::now() + Duration::from_secs(2);
    let request = loop {
        if let Some(request) = reader.poll().expect("resume the partial request") {
            break request;
        }
        assert!(Instant::now() < deadline, "the completed request was lost");
        thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/token");
    assert_eq!(request.query.as_deref(), Some("nonce=test"));
    assert_eq!(request.host.as_deref(), Some("127.0.0.1"));
    assert_eq!(request.body, b"hello world");
}

// The blank line ending the headers can arrive split across reads. The reader
// keeps its buffer between polls, so the terminator is found once its last
// byte lands, and a request with no body is then served.
#[test]
fn the_reader_finds_a_header_terminator_split_across_polls() {
    let (server, mut client) = connected_pair();
    client
        .write_all(b"GET /callback?a=1 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r")
        .expect("write the headers up to half the terminator");
    server
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("bound the readiness check");
    assert!(server.peek(&mut [0u8; 1]).expect("first part arrived") > 0);
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");
    assert!(
        reader
            .poll()
            .expect("read the unfinished headers")
            .is_none()
    );

    client.write_all(b"\n").expect("finish the terminator");
    let deadline = Instant::now() + Duration::from_secs(2);
    let request = loop {
        if let Some(request) = reader.poll().expect("resume the partial headers") {
            break request;
        }
        assert!(Instant::now() < deadline, "the completed request was lost");
        thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/callback");
    assert_eq!(request.query.as_deref(), Some("a=1"));
    assert!(request.body.is_empty());
}

// A request whose headers declare a `Content-Length` but whose body closes
// before that many bytes arrive must be ignored, not returned with the bytes
// that did arrive. `authorize_survives_a_connection_that_closes_early` pins
// the same EOF on the header loop; this is the body loop's own read, which
// only a client that sends headers, sends part of the declared body, and then
// hangs up reaches. Returning the partial request would hand the callback
// parser a truncated body it would read as the fields the attacker did send.
#[test]
fn the_reader_drops_a_body_that_closes_before_its_declared_length() {
    let (server, mut client) = connected_pair();
    // Declare 100 body bytes, send five, then close the write half so the
    // reader sees EOF while it still wants 95 more.
    client
        .write_all(b"POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 100\r\n\r\nshort")
        .expect("write a truncated body");
    client
        .shutdown(std::net::Shutdown::Write)
        .expect("close the write half");
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");

    // The hang-up is not one guaranteed read: loopback delivery can leave the
    // peer's close unseen at the first poll, and the non-blocking read then
    // reports the request as incomplete (`Ok(None)`), exactly as the cap
    // tests' helper documents. Drive `poll` to its refusal under a deadline
    // instead of assuming one poll sees the whole sequence.
    let deadline = Instant::now() + Duration::from_secs(2);
    let error = loop {
        match reader.poll() {
            Err(error) => break error,
            Ok(None) => {
                assert!(
                    Instant::now() < deadline,
                    "the reader never refused the truncated body"
                );
                thread::sleep(Duration::from_millis(1));
            }
            Ok(Some(_)) => panic!("the reader served the truncated body as a whole request"),
        }
    };
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(error.to_string(), "the peer closed the connection");
}

/// Drives `poll` until it reports an error, failing the test if it never does.
///
/// Loopback delivery is not one guaranteed read, so `poll` may report the
/// request as incomplete until every byte has landed. The deadline bounds the
/// wait: a reader that never refused would otherwise spin on a socket with
/// nothing left to read.
fn poll_until_refused(reader: &mut http::RequestReader) -> io::Error {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match reader.poll() {
            Err(error) => return error,
            Ok(None) => {
                assert!(
                    Instant::now() < deadline,
                    "the reader never refused the request"
                );
                thread::sleep(Duration::from_millis(1));
            }
            Ok(Some(_)) => panic!("the reader served a request past the cap"),
        }
    }
}

// The cap has two guards: the parser's check on the bytes it is handed and the
// reader's own "no room left in the buffer" check. Every test above reaches
// the parser's guard by handing it a complete buffer; nothing sent cap-sized
// bytes over a socket, where the reader must refuse instead of serving the
// request, waiting on it, or reporting a hang-up (`Ok(0)` from the read is the
// peer-closed arm, and a reader that filled its buffer with `read(&mut [])`
// would take it). These cap-sized bytes carry no header terminator, so the
// request can never parse and the only way out is a refusal.
#[test]
fn the_reader_refuses_headers_past_the_cap_on_the_socket() {
    let (server, mut client) = connected_pair();
    // A truncated request line and filler, totalling exactly the cap: no
    // header terminator is ever sent, so the request cannot parse and the only
    // way out is a refusal.
    let request = format!(
        "GET / H{}",
        "x".repeat(http::MAX_REQUEST_BYTES - "GET / H".len())
    );
    assert_eq!(
        request.len(),
        http::MAX_REQUEST_BYTES,
        "the fixture must fill the cap exactly"
    );
    client
        .write_all(request.as_bytes())
        .expect("write a request that fills the cap");
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");

    let error = poll_until_refused(&mut reader);

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        error.to_string(),
        "the request headers are larger than the cap"
    );
}

// The declared-size rule must refuse an oversized body *before* reading it, so
// a hostile client cannot make the sign-in server buffer the body first. The
// existing declared-body test sends the whole body, so it cannot tell "refused
// on the declared size" from "refused after buffering the body": both report
// the same message. With only the headers on the wire and the client holding
// the connection open, a check made after the read would keep reporting the
// request as incomplete instead of refusing, and the reader would sit in the
// server's pending list for the whole read deadline.
#[test]
fn the_reader_refuses_an_oversized_declared_body_before_reading_it() {
    let (server, mut client) = connected_pair();
    let headers = format!(
        "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n",
        http::MAX_REQUEST_BYTES + 1
    );
    client
        .write_all(headers.as_bytes())
        .expect("write headers declaring a body past the cap");
    // `client` stays open (never shut down), so the body is merely absent, not
    // closed: only the declared size can end this connection.
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");

    let error = poll_until_refused(&mut reader);

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(
        error.to_string(),
        "the declared body is larger than the cap"
    );
    drop(client);
}

// A declared body larger than one 1024-byte read chunk arrives over several
// socket reads, so the reader's buffer runs more than once. The small
// callback body usually arrives in the same read as the headers, so it never
// enters this loop at all; a real MusicKit user token is a multi-kilobyte
// JWT, so the server must reassemble the body byte-for-byte instead of
// truncating or misaligning it at a chunk boundary.
#[test]
fn the_reader_reads_a_body_across_multiple_reads() {
    let (server, mut client) = connected_pair();
    // 4000 bytes is more than one read can deliver even after the header read
    // already buffered part of the body, so the reader runs at least twice.
    let body: String = (0..4000)
        .map(|i| char::from(b'a' + (i % 26) as u8))
        .collect();
    let raw = format!(
        "POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let writer = std::thread::spawn(move || {
        let _ = client.write_all(raw.as_bytes());
        let _ = client.shutdown(std::net::Shutdown::Write);
    });
    let mut reader = http::RequestReader::new(server).expect("wrap the server side");

    // The reader never blocks, so it is polled until the whole request has
    // arrived.
    let request = loop {
        match reader
            .poll()
            .expect("a multi-chunk body is not an I/O error")
        {
            Some(request) => break request,
            None => thread::sleep(Duration::from_millis(1)),
        }
    };

    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/token");
    assert_eq!(
        request.body,
        body.as_bytes(),
        "the body must be reassembled byte-for-byte across reads"
    );
    let _ = writer.join();
}
