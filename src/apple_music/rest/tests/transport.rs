use super::*;
use crate::test_support::CapturedRequest;

// `ureq` defaults every network timeout to `None`, so a server that accepts
// the connection and never sends a response used to block `UreqTransport::get`
// forever — the UI's own fetch timeout only abandons the detached `off_thread`
// thread, it does not stop it. The bound is asserted from a worker thread with
// `recv_timeout`, so an unbounded transport fails this test at 5s instead of
// hanging the suite.
#[test]
fn a_stalled_server_is_bounded_by_the_request_timeout() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let transport = UreqTransport::with_timeout(std::time::Duration::from_millis(200));
    let url = format!("http://{addr}/stalled");
    let (sender, receiver) = std::sync::mpsc::channel();
    let started = std::time::Instant::now();
    std::thread::spawn(move || {
        let _ = sender.send(transport.get(&url, &rest_session()));
    });
    let result = receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the transport must return within its bound");
    assert!(result.is_err(), "{result:?}");
    // A connect failure would also return `Err`, instantly; require that the
    // call actually waited for the bound, so this test only passes because the
    // stalled response was timed out.
    assert!(
        started.elapsed() >= std::time::Duration::from_millis(100),
        "returned before the 200ms bound: {:?}",
        started.elapsed()
    );
}

// The agent's global bound is not the only one that matters: a paginated fetch
// shares one deadline across its pages, so a single request must also honor a
// deadline shorter than the agent's. The shared agent carries 30 seconds, so
// without the per-request override this call would block for the full agent
// bound; the 200ms deadline is what makes it return.
#[test]
fn a_request_is_bounded_by_its_deadline_not_only_the_agent_timeout() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let transport = UreqTransport::new();
    let url = format!("http://{addr}/stalled");
    let deadline = Instant::now() + std::time::Duration::from_millis(200);
    let (sender, receiver) = std::sync::mpsc::channel();
    let started = Instant::now();
    std::thread::spawn(move || {
        let _ = sender.send(transport.get_within(&url, &rest_session(), deadline));
    });
    let result = receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the transport must return within its deadline");
    assert!(result.is_err(), "{result:?}");
    assert!(
        started.elapsed() >= std::time::Duration::from_millis(100),
        "returned before the 200ms deadline: {:?}",
        started.elapsed()
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(2),
        "the 30s agent bound leaked through instead of the 200ms deadline: {:?}",
        started.elapsed()
    );
}

// A fetch whose shared deadline has already passed must fail immediately
// without opening a connection, so a later page cannot start a fresh request
// after the UI has stopped waiting.
#[test]
fn an_expired_deadline_fails_without_opening_a_connection() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let transport = UreqTransport::new();
    let url = format!("http://{addr}/never");

    let error = transport
        .get_within(&url, &rest_session(), Instant::now())
        .unwrap_err()
        .to_string();

    assert!(error.contains("deadline"), "{error}");
    assert!(
        matches!(
            listener.accept(),
            Err(ref error) if error.kind() == std::io::ErrorKind::WouldBlock
        ),
        "the transport opened a connection after its deadline had passed"
    );
}

/// Formats a complete HTTP/1.1 response around `body`: the `status_line` (e.g. `"200 OK"`), the
/// `Content-Type` header, and the exact `Content-Length`, closed with `Connection: close`. The
/// loopback tests either hand the result to [`serve_one_response`] or write it from a
/// request-capturing thread, so the framing lives here rather than being rebuilt at each site.
pub(super) fn http_response(status_line: &str, content_type: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status_line}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Receives the request a capturing one-shot test server sent and returns it
/// with an ASCII-lowercased copy, so header assertions match
/// case-insensitively while a failure still reports the captured bytes
/// verbatim.
fn captured_request(receiver: std::sync::mpsc::Receiver<CapturedRequest>) -> (String, String) {
    let request = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the server captured the request")
        .request;
    let lower = request.to_ascii_lowercase();
    (request, lower)
}

/// Asserts the two credentials a signed transport request carries: the
/// developer token as `Authorization: Bearer` and the `MusicKit` user token as
/// `Music-User-Token`. `request` is the captured bytes for the failure
/// message; `lower` is its lowercased copy for the header match.
fn assert_signed_request(request: &str, lower: &str) {
    assert!(
        lower.contains("authorization: bearer developer-token\r\n"),
        "{request:?}"
    );
    assert!(
        lower.contains("music-user-token: user-token\r\n"),
        "{request:?}"
    );
}

// The API requests carry the user token in the custom `Music-User-Token`
// header, and `ureq` follows redirects by default while stripping only
// `Authorization`, `Cookie`, and `Content-Length` from the redirected request
// — a custom header survives. A response whose `Location` names another host
// would therefore re-send the user token there. Pin the guard at the
// transport: a redirect is not followed, so the token never leaves the URL the
// client built.
#[test]
fn a_redirect_is_not_followed_so_the_user_token_cannot_leak() {
    let (foreign, foreign_addr) = loopback_listener();

    // The redirecting server answers the one request with a 302 pointing at
    // the "foreign" server, exactly what a hostile or compromised API reply
    // could return. `serve_one_response` binds, accepts, reads, and writes the
    // reply, so the redirecting server is the same one-shot loopback server
    // the response tests use.
    let redirector_addr = serve_one_response(&format!(
        "HTTP/1.1 302 Found\r\nLocation: http://{foreign_addr}/leak\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    ));

    // The foreign server records whether any redirected request arrived; the
    // shared recorder polls for one second, so "no request" is a bounded,
    // observable result rather than a hang.
    let foreign_thread = record_first_request(foreign);

    let transport = UreqTransport::with_timeout(std::time::Duration::from_secs(2));
    let url = format!("http://{redirector_addr}/redirect");
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(transport.get(&url, &rest_session()));
    });
    let _ = receiver.recv_timeout(std::time::Duration::from_secs(5));

    let leaked = foreign_thread.join().unwrap().request;
    assert!(
        leaked.is_none(),
        "the user token reached the redirect target: {leaked:?}"
    );
}

// The production transport is the one that carries real credentials, and it
// uses the process-wide `shared_agent` rather than the test-only
// `with_timeout` path. The stalled-server and redirect tests construct their
// transport with `with_timeout`, so they pin `agent_with_timeout` but would
// stay green if `shared_agent` stopped calling it; the non-success-status
// tests go through `UreqTransport::new()` and so cover the status policy
// behaviorally. Pin the shared agent's three transport choices directly: a
// regression rebuilding it from `ureq`'s defaults — no global timeout,
// redirects followed, status-as-error on — could otherwise block the detached
// browse thread forever, send the `Music-User-Token` past a redirect, or
// discard Apple's error body.
#[test]
fn the_shared_agent_carries_the_documented_transport_settings() {
    assert_eq!(REQUEST_TIMEOUT, Duration::from_secs(30));
    let config = shared_agent().config();
    assert_eq!(config.timeouts().global, Some(REQUEST_TIMEOUT));
    assert_eq!(config.max_redirects(), 0);
    assert!(!config.http_status_as_error());
}

// The transport's success arm. The failure paths sit beside it: a non-2xx
// status and a body that cannot be read whole are pinned in
// `response_handling.rs` (the truncated-body test there returns 200 but fails
// while reading the body, so it never reaches the status check), and the
// stalled-server and redirect tests are above. This pins that a 2xx whose body
// reads whole is returned verbatim rather than being treated as an error: the
// one path the browse methods depend on.
#[test]
fn a_successful_response_returns_its_body() {
    let body = r#"{"data":[]}"#;
    let addr = serve_one_response(&http_response("200 OK", "application/json", body));

    let url = format!("http://{addr}/me/library/artists");
    let got = UreqTransport::new().get(&url, &rest_session()).unwrap();

    assert_eq!(got, body);
}

// The transport authenticates every browse request with two headers: the
// developer token as `Authorization: Bearer <token>` and the MusicKit user
// token as `Music-User-Token: <token>`. Apple Music rejects a request without
// them, but the reply-handling tests in `response_handling.rs` assert only the
// reply, so a refactor that dropped either `.header(..)` call would leave every
// browse query unauthenticated with the suite still green. Capture the request
// the real transport sends and pin both credentials (and the URL path).
#[test]
fn a_request_carries_the_developer_and_user_tokens() {
    let body = r#"{"data":[]}"#;
    let (address, receiver) =
        serve_one_response_capturing_request(&http_response("200 OK", "application/json", body));

    let url = format!("http://{address}/me/library/artists");
    UreqTransport::new()
        .get(&url, &rest_session())
        .expect("a 200 with an empty collection succeeds");

    let (request, lower) = captured_request(receiver);

    assert!(
        lower.starts_with("get /me/library/artists http/1.1\r\n"),
        "{request:?}"
    );
    assert_signed_request(&request, &lower);
}

// The POST verb signs like the GET verb — the developer token in
// `Authorization` and the MusicKit user token in `Music-User-Token` — and
// declares the JSON body with `Content-Type`. The reply-handling tests in
// `response_handling.rs` never see a POST, so a refactor that dropped a header
// or the method would leave the create-playlist write unauthenticated with the
// suite green. Capture the request the real transport sends and pin the
// method, the path, all three headers, and the body.
#[test]
fn a_post_carries_the_tokens_the_json_content_type_and_the_body() {
    let (address, receiver) = serve_one_response_capturing_request(&http_response(
        "200 OK",
        "application/json",
        r#"{"data":[{"id":"p.1"}]}"#,
    ));

    let url = format!("http://{address}/me/library/playlists");
    UreqTransport::new()
        .post(
            &url,
            r#"{"attributes":{"name":"Road trip"}}"#,
            &rest_session(),
        )
        .expect("a 200 reply maps to its body");

    let (request, lower) = captured_request(receiver);

    assert!(
        lower.starts_with("post /me/library/playlists http/1.1\r\n"),
        "{request:?}"
    );
    assert_signed_request(&request, &lower);
    assert!(
        lower.contains("content-type: application/json\r\n"),
        "{request:?}"
    );
    // The one-shot helper reads the request's headers only, so the body is
    // pinned through the `Content-Length` it declares — 35 bytes, the length
    // of the JSON document above — rather than byte-for-byte.
    assert!(lower.contains("content-length: 35\r\n"), "{request:?}");
}

// The DELETE verb the replacement save's cleanup uses signs like GET and POST
// but declares no body: the same two credentials, the playlist's path, and no
// `Content-Type`. The reply-handling tests in `response_handling.rs` never see
// a DELETE, so a refactor that routed it through POST or dropped a header would
// leave the old copy's removal unauthenticated with the suite green.
#[test]
fn a_delete_carries_the_tokens_and_no_body() {
    let (address, receiver) = serve_one_response_capturing_request(&http_response(
        "200 OK",
        "application/json",
        r#"{"data":[]}"#,
    ));

    let url = format!("http://{address}/me/library/playlists/p.1");
    UreqTransport::new()
        .delete(&url, &rest_session())
        .expect("a 200 reply maps to its body");

    let (request, lower) = captured_request(receiver);

    assert!(
        lower.starts_with("delete /me/library/playlists/p.1 http/1.1\r\n"),
        "{request:?}"
    );
    assert_signed_request(&request, &lower);
    assert!(
        !lower.contains("content-type:"),
        "a DELETE must not declare a JSON body: {request:?}"
    );
}

// The PATCH verb the rename write uses signs like POST and declares the same
// JSON content type, reaching the playlist's own path. The reply-handling tests
// in `response_handling.rs` never see a PATCH, so a refactor that routed it
// through another verb or dropped a header would leave the rename
// unauthenticated or misdirected with the suite green. Capture the request and
// pin the method, the path, the headers, and the declared body length.
#[test]
fn a_patch_carries_the_tokens_the_json_content_type_and_the_body() {
    let (address, receiver) =
        serve_one_response_capturing_request(&http_response("200 OK", "application/json", ""));

    let url = format!("http://{address}/me/library/playlists/p.1");
    UreqTransport::new()
        .patch(
            &url,
            r#"{"attributes":{"name":"New name"}}"#,
            &rest_session(),
        )
        .expect("a 200 reply maps to its body");

    let (request, lower) = captured_request(receiver);

    assert!(
        lower.starts_with("patch /me/library/playlists/p.1 http/1.1\r\n"),
        "{request:?}"
    );
    assert_signed_request(&request, &lower);
    assert!(
        lower.contains("content-type: application/json\r\n"),
        "{request:?}"
    );
    // The one-shot helper captures the request's headers; the body is pinned
    // through the `Content-Length` it declares — 34 bytes, the length of the
    // JSON document above.
    assert!(lower.contains("content-length: 34\r\n"), "{request:?}");
}

// A POST rejected with 401 must arrive as the `Auth` kind exactly as a GET
// does — the create-playlist UI reports that kind as "sign in again" — and
// Apple's error body must still be read, since the status handling is
// shared with the GET path.
#[test]
fn a_post_401_is_the_auth_kind_and_carries_the_api_error_cause() {
    let (address, _receiver) = serve_one_response_capturing_request(&http_response(
        "401 Unauthorized",
        "application/json",
        r#"{"errors":[{"title":"Invalid developer token"}]}"#,
    ));

    let error = UreqTransport::new()
        .post(
            &format!("http://{address}/me/library/playlists"),
            "{}",
            &rest_session(),
        )
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "HTTP 401 Unauthorized: Invalid developer token"
    );
    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Auth);
}
