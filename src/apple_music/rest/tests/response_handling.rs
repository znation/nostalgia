//! What `UreqTransport::get` does with a reply short of success: how a non-success status is
//! classified, how `Retry-After` is echoed, how a body-read or send failure is reported, and how
//! the response-size cap rejects oversize replies.

use super::*;

use super::transport::http_response;
use crate::music_error::AppleMusicErrorKind;

// `ureq` turns a 4xx/5xx into a bare `Error::StatusCode` unless
// `http_status_as_error(false)` is set, which discards Apple's error body —
// the part that names the cause. `UreqTransport` now checks the status where
// the body is available and surfaces the envelope's `detail`, so a rejected
// token reads as "Invalid developer token" rather than just "401".
#[test]
fn a_non_success_status_surfaces_the_api_error_detail() {
    let body = r#"{"errors":[{"title":"Unauthorized","detail":"Invalid developer token"}]}"#;
    let addr = serve_one_response(&http_response("401 Unauthorized", "application/json", body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "HTTP 401 Unauthorized: Invalid developer token"
    );
}

// A 401 whose error envelope carries only blank fields is the `None` arm at
// the transport: there is nothing to append, so the message is the bare
// status rather than a status with a dangling colon.
#[test]
fn a_non_success_status_with_a_blank_api_error_detail_reports_just_the_status() {
    let body = r#"{"errors":[{"title":"","detail":"  "}]}"#;
    let addr = serve_one_response(&http_response("401 Unauthorized", "application/json", body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.to_string(), "HTTP 401 Unauthorized");
}

// A 404 whose body is not the documented error envelope has no cause to add,
// so the message names only the status. It is classified `NotFound` — the
// missing resource is gone, not the request failed — which lets a saved-list
// id walk drop that row without failing the whole list.
#[test]
fn a_404_without_an_api_error_body_is_classified_as_not_found() {
    let body = "Not found";
    let addr = serve_one_response(&http_response("404 Not Found", "text/plain", body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.to_string(), "HTTP 404 Not Found");
    assert_eq!(error.kind(), AppleMusicErrorKind::NotFound);
}

// A 401 reply is Apple Music rejecting the request's authorization — a stale
// or revoked MusicKit user token, an expired developer token — so the error
// is classified `Auth` while the message stays byte-identical to today's
// `HTTP <status>: <detail>` pin (the report above keeps it readable).
#[test]
fn an_http_401_reply_is_classified_as_an_auth_error_with_todays_message() {
    let body = r#"{"errors":[{"title":"Unauthorized","detail":"Invalid developer token"}]}"#;
    let addr = serve_one_response(&http_response("401 Unauthorized", "application/json", body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.kind(), AppleMusicErrorKind::Auth);
    assert_eq!(
        error.to_string(),
        "HTTP 401 Unauthorized: Invalid developer token"
    );
}

// The 403 twin: a revoked token is the same recovery (sign in again), so it
// classifies `Auth` too, message unchanged.
#[test]
fn an_http_403_reply_is_classified_as_an_auth_error_with_todays_message() {
    let body = r#"{"errors":[{"title":"Forbidden","detail":"User token was revoked"}]}"#;
    let addr = serve_one_response(&http_response("403 Forbidden", "application/json", body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.kind(), AppleMusicErrorKind::Auth);
    assert_eq!(
        error.to_string(),
        "HTTP 403 Forbidden: User token was revoked"
    );
}

// A 500 is not an auth rejection — the recovery is not signing in again — so
// it stays `Other` even though it is a non-success status.
#[test]
fn an_http_500_reply_classifies_as_other() {
    let body = r#"{"errors":[{"title":"Internal","detail":"try later"}]}"#;
    let addr = serve_one_response(&http_response(
        "500 Internal Server Error",
        "application/json",
        body,
    ));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.kind(), AppleMusicErrorKind::Other);
    assert_eq!(
        error.to_string(),
        "HTTP 500 Internal Server Error: try later"
    );
}

// [`http_response`] with a `Retry-After` header spliced in before the
// `Content-Length`, for the 429 pins the rate-limit classification needs;
// `None` omits the header entirely, pinning the no-header message.
fn http_response_with_retry_after(retry_after: Option<&str>, body: &str) -> String {
    let header = retry_after
        .map(|value| format!("Retry-After: {value}\r\n"))
        .unwrap_or_default();
    format!(
        "HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\n{header}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

// A 429 is Apple Music counting too many requests from this token — a
// transient failure the user can clear by waiting and retrying, not by
// signing in again. It is classified `Throttled` so the report can point at
// the panel's Retry button, and a whole-number-of-seconds `Retry-After` is
// echoed into the message so the report names how long to wait.
#[test]
fn an_http_429_reply_is_classified_as_throttled_with_the_retry_after() {
    let body = r#"{"errors":[{"title":"Too Many Requests","detail":"Rate limit exceeded"}]}"#;
    let addr = serve_one_response(&http_response_with_retry_after(Some("5"), body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.kind(), AppleMusicErrorKind::Throttled);
    assert_eq!(
        error.to_string(),
        "HTTP 429 Too Many Requests: Rate limit exceeded (retry after 5 s)"
    );
}

// A 429 whose reply names no `Retry-After` still classifies `Throttled`,
// with the message byte-identical to what a plain failure would carry — the
// parenthetical appears only when the header parsed.
#[test]
fn an_http_429_without_a_retry_after_classifies_as_throttled_without_the_parenthetical() {
    let body = r#"{"errors":[{"title":"Too Many Requests","detail":"Rate limit exceeded"}]}"#;
    let addr = serve_one_response(&http_response_with_retry_after(None, body));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.kind(), AppleMusicErrorKind::Throttled);
    assert_eq!(
        error.to_string(),
        "HTTP 429 Too Many Requests: Rate limit exceeded"
    );
}

// A `Retry-After` this client cannot parse as a whole number of seconds —
// HTTP dates are the other documented form — is ignored rather than echoed,
// so the message never carries a value the transport itself cannot
// interpret.
#[test]
fn a_malformed_retry_after_is_not_echoed_into_the_message() {
    let body = r#"{"errors":[{"title":"Too Many Requests","detail":"Rate limit exceeded"}]}"#;
    let addr = serve_one_response(&http_response_with_retry_after(
        Some("Fri, 31 Dec 2100 23:59:59 GMT"),
        body,
    ));

    let url = format!("http://{addr}/me/library/artists");
    let error = UreqTransport::new().get(&url, &rest_session()).unwrap_err();
    assert_eq!(error.kind(), AppleMusicErrorKind::Throttled);
    assert_eq!(
        error.to_string(),
        "HTTP 429 Too Many Requests: Rate limit exceeded"
    );
}

// `UreqTransport::get` has a second failure path the stalled-server test does
// not reach: a response whose headers arrive but whose body cannot be read
// whole. A server that declares a `Content-Length` and then closes the
// connection before sending that many bytes makes `read_to_string` fail; this
// pins that the read error is reported as a body-read failure rather than
// surfacing as a truncated body or a panic.
#[test]
fn a_truncated_response_body_reports_a_read_error() {
    // Declare 100 bytes but send only five, then close the connection.
    let addr = serve_one_response(
        "HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nshort",
    );
    let transport = UreqTransport::with_timeout(std::time::Duration::from_secs(5));
    let url = format!("http://{addr}/truncated");

    let error = transport
        .get(&url, &rest_session())
        .unwrap_err()
        .to_string();

    assert!(
        error.starts_with("reading the response body from"),
        "{error}"
    );
    assert!(
        error.contains(&url),
        "the body-read report must name the request URL: {error}"
    );
}

// A reply that is not `text/*` never takes `ureq`'s lossy UTF-8 replacement
// (that path is gated on the mime type), so a lone invalid byte in a JSON body
// reaches `String::from_utf8` and fails there. That failure is a third
// post-header path, distinct from a wire or decode read error, and it must name
// the request URL like the other two.
#[test]
fn a_non_utf8_response_body_reports_the_url_in_its_read_error() {
    let mut response = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 1\r\nConnection: close\r\n\r\n"
        .to_vec();
    response.push(0xff);
    let addr = serve_one_response_bytes(&response);
    let transport = UreqTransport::with_timeout(std::time::Duration::from_secs(5));
    let url = format!("http://{addr}/me/library/artists");

    let error = transport
        .get(&url, &rest_session())
        .unwrap_err()
        .to_string();

    assert!(
        error.starts_with("reading the response body from"),
        "{error}"
    );
    assert!(
        error.contains("invalid utf-8"),
        "the report must carry the UTF-8 failure: {error}"
    );
    assert!(
        error.contains(&url),
        "the body-read report must name the request URL: {error}"
    );
}

// `ureq`'s send-failure messages ("io: connection refused", "host not found")
// name no target, so the transport prefixes the failed request's URL: the
// UI's report names the fetch, not the endpoint, so an unnamed failure could
// not be traced to the request that made it. A port bound and then released
// gives a connect that is reliably refused.
#[test]
fn a_failed_request_names_the_url_it_was_sending_to() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let transport = UreqTransport::new();
    let url = format!("http://{addr}/albums");

    let error = transport
        .get(&url, &rest_session())
        .unwrap_err()
        .to_string();

    assert!(error.contains(&url), "{error}");
    assert!(error.contains("failed"), "{error}");
}

// A followed `next` path is server-controlled — only its leading `/` is
// checked — so the URL in a send-failure report is `escape_debug`-escaped:
// a control character in the path renders as `\u{..}` instead of reaching
// the terminal raw, matching the paging notices' rule for
// server-controlled text.
#[test]
fn a_control_character_in_a_failed_url_is_escaped_not_sent_raw() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let transport = UreqTransport::new();
    let url = format!("http://{addr}/\u{1b}next");

    let error = transport
        .get(&url, &rest_session())
        .unwrap_err()
        .to_string();

    assert!(error.contains("\\u{1b}"), "{error}");
    assert!(!error.contains('\u{1b}'), "{error}");
}

// A REST reply is server-controlled data, and the REST agent deliberately
// honors the environment proxy, so a hostile or compromised endpoint or proxy
// can answer a query. `ureq`'s reader limit sits under its gzip decoder, so a
// small `Content-Encoding: gzip` body can expand past the wire cap. This body
// is a fixed-Huffman stream that decodes to just over `MAX_RESPONSE_BYTES`; a
// wire-only cap reads the small compressed body whole and yields a decoded
// body over the cap, while the decoded-byte take rejects it before it becomes
// a `String`.
#[test]
fn a_compressed_response_larger_than_the_cap_is_rejected() {
    let cap = usize::try_from(MAX_RESPONSE_BYTES).expect("the cap fits a usize");
    let body = gzip_zeros(cap / 258 + 1);
    assert!(
        body.len() < cap,
        "the compressed body must stay under the wire cap, got {}",
        body.len()
    );
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(&body);
    let address = serve_one_response_bytes(&response);
    let transport = UreqTransport::with_timeout(Duration::from_secs(10));
    let url = format!("http://{address}/me/library/artists");

    let error = transport
        .get(&url, &rest_session())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("larger than the 8 MiB cap"),
        "unexpected error: {error}"
    );
    assert!(
        error.contains(&url),
        "the cap report must name the request URL: {error}"
    );
}

// The decoded-byte cap alone would leave the transport willing to read an
// arbitrarily large compressed body that decodes to little: an empty stored
// block costs five wire bytes and produces no output. This body puts more than
// the cap on the wire while decoding to zero bytes, so only `ureq`'s wire-byte
// limit can reject it; without that limit the read succeeds and the transport
// returns an empty body for a truncated download.
#[test]
fn a_response_with_more_wire_bytes_than_the_cap_is_rejected() {
    let cap = usize::try_from(MAX_RESPONSE_BYTES).expect("the cap fits a usize");
    let body = gzip_empty_stored_blocks(cap / 5 + 1);
    assert!(
        body.len() > cap,
        "the compressed body must exceed the wire cap, got {}",
        body.len()
    );
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    response.extend_from_slice(&body);
    let address = serve_one_response_bytes(&response);
    let transport = UreqTransport::with_timeout(Duration::from_secs(10));
    let url = format!("http://{address}/me/library/artists");

    let error = transport
        .get(&url, &rest_session())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("reading the response body from"),
        "unexpected error: {error}"
    );
    assert!(
        error.contains(&url),
        "the body-read report must name the request URL: {error}"
    );
}

// A body of exactly the cap is legal: the reader limit sits one byte above the
// cap precisely so the read past an exactly-at-cap body reaches EOF instead of
// `ureq`'s limit error. A limit of `MAX_RESPONSE_BYTES` would reject this body
// even though nothing exceeds the cap.
#[test]
fn a_response_of_exactly_the_cap_is_accepted() {
    let cap = usize::try_from(MAX_RESPONSE_BYTES).expect("the cap fits a usize");
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {cap}\r\nConnection: close\r\n\r\n"
    )
    .into_bytes();
    response.resize(response.len() + cap, b' ');
    let address = serve_one_response_bytes(&response);
    let transport = UreqTransport::with_timeout(Duration::from_secs(10));
    let url = format!("http://{address}/me/library/artists");

    let body = transport
        .get(&url, &rest_session())
        .expect("a body of exactly the cap must be accepted");
    assert_eq!(body.len(), cap);
}

// The old `Body::read_to_string()` configured ureq's lossy UTF-8 replacement
// for `text/*` responses; the transport reads through `.reader()` instead, so
// it must keep that setting. Without `lossy_utf8(true)`, this lone invalid
// byte fails `String::from_utf8` and turns the reply into a read error.
#[test]
fn a_text_response_with_invalid_utf8_keeps_the_lossy_replacement() {
    let mut response =
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 1\r\nConnection: close\r\n\r\n"
            .to_vec();
    response.push(0xff);
    let address = serve_one_response_bytes(&response);
    let transport = UreqTransport::with_timeout(Duration::from_secs(10));
    let url = format!("http://{address}/me/library/artists");

    let body = transport
        .get(&url, &rest_session())
        .expect("a text body with invalid UTF-8 must keep the lossy replacement");
    assert_eq!(body, "?");
}
