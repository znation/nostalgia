//! The shared blocking HTTP agent for the app's outbound `ureq` calls.
//!
//! Both the Apple Music REST client and the audio preview downloader send
//! their requests through an agent built here, so the two share one set of
//! transport choices instead of each pinning its own copy. The capped body
//! read they both need — buffer at most N decoded bytes, refuse anything
//! longer — lives here too.

use std::error::Error;
use std::io::Read;
use std::time::Duration;

/// Builds a `ureq` agent with `timeout` as its end-to-end global bound, no
/// redirect following, and the status-as-error shortcut disabled.
///
/// `ureq` defaults every network timeout to `None`, so without the global
/// bound a server that accepts a connection and then stalls would block the
/// calling thread forever.
///
/// `max_redirects(0)` keeps a request on the single URL its caller built and
/// validated: the REST client sends the `Music-User-Token` credential in a
/// custom header that `ureq` does not strip across a redirect, and the audio
/// downloader validates its preview URL's host once before the fetch, so
/// following a `Location` elsewhere would defeat either check.
///
/// `http_status_as_error(false)` leaves a 4xx/5xx response as `Ok`, so the
/// caller can read its body and report the server's own error detail instead
/// of `ureq`'s bare status error.
pub(crate) fn agent_with_timeout(timeout: Duration) -> ureq::Agent {
    ureq::Agent::new_with_config(config_with_timeout(timeout))
}

/// The [`ureq::Agent`] configuration [`agent_with_timeout`] applies.
pub(crate) fn config_with_timeout(timeout: Duration) -> ureq::config::Config {
    config_builder_with_timeout(timeout).build()
}

/// [`config_with_timeout`]'s settings as an unfinished builder, so a caller
/// that needs one choice different — the audio preview fetch disables the
/// environment proxy so its resolver guard always sees the target — can build
/// its agent on the same transport choices instead of restating them.
pub(crate) fn config_builder_with_timeout(
    timeout: Duration,
) -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .http_status_as_error(false)
}

/// Reads a response body into memory without ever buffering more than `cap`
/// decoded bytes, and without letting a hostile server buffer more than `cap + 1`
/// wire bytes.
///
/// Two bounds do the work, and both are needed:
///
/// - `ureq`'s `limit(cap + 1)` bounds the bytes read off the wire, so a server
///   that streams far more than the cap cannot make the app buffer them.
/// - `take(cap + 1)` bounds the bytes the app buffers, which matters when the
///   wire bytes are compressed or charset-transcoded and so decode to more
///   than they arrive as.
///
/// `take` stops the read cleanly once `cap + 1` bytes have been buffered, so
/// the caller sees a body one byte longer than the cap and reports it as
/// [`CappedBodyReadError::TooLong`] rather than as a read error. Only the first
/// `cap + 1` bytes are ever buffered, however far past the cap the server goes.
///
/// `lossy_utf8` asks `ureq` to replace invalid UTF-8 in a text response
/// instead of failing the read. The REST JSON path wants that (a stray byte in
/// a catalog name must not fail a whole page); a binary download does not.
pub(crate) fn read_capped_body(
    body: &mut ureq::Body,
    cap: u64,
    lossy_utf8: bool,
) -> Result<Vec<u8>, CappedBodyReadError> {
    let limit = cap.saturating_add(1);
    let configured = body.with_config().limit(limit);
    let configured = if lossy_utf8 {
        configured.lossy_utf8(true)
    } else {
        configured
    };
    let mut bytes = Vec::new();
    configured
        .reader()
        .take(limit)
        .read_to_end(&mut bytes)
        .map_err(|error| CappedBodyReadError::Io(error.into()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > cap {
        return Err(CappedBodyReadError::TooLong);
    }
    Ok(bytes)
}

/// Why [`read_capped_body`] refused a response body.
#[derive(Debug)]
pub(crate) enum CappedBodyReadError {
    /// The socket or the wire failed mid-read, or `ureq`'s own wire limit
    /// fired before `take` stopped the read.
    Io(Box<dyn Error + Send + Sync>),
    /// The decoded body is longer than the cap the caller asked for.
    TooLong,
}

impl Error for CappedBodyReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CappedBodyReadError::Io(error) => Some(error.as_ref()),
            CappedBodyReadError::TooLong => None,
        }
    }
}

impl std::fmt::Display for CappedBodyReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // The callers that report this already name what they were reading
            // and prefix their own wording, so this only carries the cause.
            CappedBodyReadError::Io(error) => write!(f, "{error}"),
            CappedBodyReadError::TooLong => {
                write!(f, "response body is larger than the configured cap")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn agent_carries_timeout_max_redirects_and_status_as_ok() {
        let agent = agent_with_timeout(Duration::from_secs(7));
        let config = agent.config();
        assert_eq!(config.timeouts().global, Some(Duration::from_secs(7)));
        assert_eq!(config.max_redirects(), 0);
        assert!(!config.http_status_as_error());
    }

    /// A `ureq` response body of exactly `body` bytes, so a test can drive the
    /// shared cap at an exact decoded length. `Content-Type` is set because the
    /// read only consults the response's own body metadata.
    fn body_of(body: &[u8]) -> ureq::Body {
        ureq::Body::builder()
            .mime_type("application/octet-stream")
            .data(body.to_vec())
    }

    #[test]
    fn read_capped_body_accepts_up_to_cap_bytes() {
        // A body of exactly cap bytes must be accepted, and one byte shorter as
        // well: an off-by-one in the comparison against cap would reject the
        // exact-length case.
        let mut exact = body_of(b"abcd");
        assert_eq!(read_capped_body(&mut exact, 4, false).unwrap(), b"abcd");
        let mut shorter = body_of(b"abc");
        assert_eq!(read_capped_body(&mut shorter, 4, false).unwrap(), b"abc");
    }

    #[test]
    fn read_capped_body_refuses_a_body_one_byte_over_cap() {
        // cap + 1 bytes must be refused, and refused as TooLong rather than as a
        // wire-limit failure: if `take` did not stop the read first, `ureq`'s
        // limit error would surface here instead.
        let mut over = body_of(b"abcde");
        let error = read_capped_body(&mut over, 4, false).unwrap_err();
        assert!(matches!(error, CappedBodyReadError::TooLong));
        assert_eq!(
            format!("{error}"),
            "response body is larger than the configured cap"
        );
    }

    #[test]
    fn builder_matches_config() {
        let builder = config_builder_with_timeout(Duration::from_secs(3));
        let config = builder.build();
        assert_eq!(config.timeouts().global, Some(Duration::from_secs(3)));
        assert_eq!(config.max_redirects(), 0);
        assert!(!config.http_status_as_error());
    }
}

#[cfg(test)]
mod lossy_utf8_tests {
    use super::*;

    /// A text response body whose invalid bytes should be replaced with `?`,
    /// since the REST transport reads with `lossy_utf8 = true`.
    fn text_body(body: &[u8]) -> ureq::Body {
        ureq::Body::builder()
            .mime_type("text/html")
            .data(body.to_vec())
    }

    /// With `lossy_utf8`, a text response whose bytes are not valid UTF-8 is
    /// accepted with the bad run replaced by `?` bytes, instead of failing the
    /// read — the REST transport relies on this so one stray byte cannot fail
    /// a whole page.
    #[test]
    fn read_capped_body_replaces_invalid_utf8_in_a_text_response() {
        let mut body = text_body(b"ok \xff\xfe broken");
        let bytes = read_capped_body(&mut body, 64, true).unwrap();
        assert_eq!(bytes, b"ok ?? broken");
    }

    /// Without `lossy_utf8`, the same bytes pass through unchanged — the
    /// reader is byte-based, so the preview downloader (a binary body) gets a
    /// byte-for-byte copy rather than a mangled one, and it is the decoder
    /// downstream that reports a failure.
    #[test]
    fn read_capped_body_without_lossy_passes_invalid_utf8_through() {
        let mut body = text_body(b"ok \xff\xfe broken");
        let bytes = read_capped_body(&mut body, 64, false).unwrap();
        assert_eq!(bytes, b"ok \xff\xfe broken");
    }

    /// The lossy path only applies to text responses; a binary (non-text) body
    /// is passed through untouched even when asked to be lossy.
    #[test]
    fn read_capped_body_ignores_lossy_for_a_non_text_response() {
        let mut body = ureq::Body::builder()
            .mime_type("application/octet-stream")
            .data(b"ok \xff\xfe broken".to_vec());
        let bytes = read_capped_body(&mut body, 64, true).unwrap();
        assert_eq!(bytes, b"ok \xff\xfe broken");
    }
}
