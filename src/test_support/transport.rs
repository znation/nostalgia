//! The recording `HttpTransport` stub shared by the Apple Music and `ui` tests.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::apple_music::AppleMusicError;
use crate::apple_music::rest::HttpTransport;
use crate::music_kit_auth::MusicKitSession;

use super::rest_session;

/// A REST response body with an empty `data` list, the shape of a library or
/// catalog request that matched nothing.
pub(crate) const EMPTY_DATA_BODY: &str = r#"{"data":[]}"#;

/// A create-playlist reply naming the created playlist `p.1`, the shape the
/// write's success path parses an id out of. Read requests never answer with
/// it, so tests that stub only the POST use it for the whole transport.
pub(crate) const CREATED_PLAYLIST_BODY: &str = r#"{"data":[{"id":"p.1"}]}"#;

/// A transport stub shared by the `apple_music` service tests, the
/// `apple_music::rest` client tests, and the `ui` player-construction helpers:
/// it records every `(url, session)` it is handed and answers with its canned
/// result. Cloning it shares the recording and the queued responses, so a test
/// keeps a handle after the service or
/// [`RestLibrary`](crate::apple_music::rest::RestLibrary) boxes the clone.
/// All three suites need this stub; defining it independently would put the
/// recording contract in more than one place, so it lives here once and is
/// compiled only for tests.
#[derive(Clone)]
pub(crate) struct StubTransport {
    /// The response repeated once [`Self::queue`] is exhausted.
    result: Result<String, AppleMusicError>,
    /// The responses served in order, front first, before `result` takes over.
    /// Empty for the single-response stubs, so they answer every call with
    /// `result`; `returning_bodies` fills it for a paginated fetch.
    queue: Arc<Mutex<VecDeque<Result<String, AppleMusicError>>>>,
    calls: Arc<Mutex<Vec<(String, MusicKitSession)>>>,
    /// The POST requests recorded so far, `(url, body, session)` oldest
    /// first, separate from [`Self::calls`] so a GET-recording assertion
    /// (`assert_call_urls`, say) never counts a POST a test did not expect.
    posts: Arc<Mutex<Vec<(String, String, MusicKitSession)>>>,
    /// The DELETE requests recorded so far, `(url, session)` oldest first,
    /// kept apart from both [`Self::calls`] and [`Self::posts`] so each verb's
    /// recording can be asserted without counting the others.
    deletes: Arc<Mutex<Vec<(String, MusicKitSession)>>>,
    /// The PATCH requests recorded so far, `(url, body, session)` oldest
    /// first, kept apart from the other verbs' recordings so a rename test can
    /// prove its one edit and its body without counting a create or delete.
    patches: Arc<Mutex<Vec<(String, String, MusicKitSession)>>>,
}

impl StubTransport {
    /// A stub that answers every request with `body`.
    pub(crate) fn returning(body: &str) -> Self {
        Self::with_result(Ok(body.to_string()))
    }

    /// A stub that fails every request with `message`.
    pub(crate) fn failing(message: &str) -> Self {
        Self::with_result(Err(AppleMusicError::new(message)))
    }

    /// A stub that answers the first calls with `bodies` in order and then
    /// repeats the last body for every later call. `returning` is the
    /// single-body case; this is the multi-response case a paginated fetch
    /// needs.
    pub(crate) fn returning_bodies(bodies: &[&str]) -> Self {
        let responses: Vec<Result<String, AppleMusicError>> =
            bodies.iter().map(|body| Ok((*body).to_string())).collect();
        Self::returning_results(&responses)
    }

    /// A stub that answers the first calls with `responses` in order and then
    /// repeats the last for every later call. [`Self::returning_bodies`] is
    /// the all-success shorthand; this is the mixed case a test needs when an
    /// earlier page of a paginated fetch succeeds and a later one fails, so
    /// the queue can carry an error rather than only bodies.
    pub(crate) fn returning_results(responses: &[Result<String, AppleMusicError>]) -> Self {
        let responses: VecDeque<Result<String, AppleMusicError>> =
            responses.iter().cloned().collect();
        let last = responses
            .back()
            .cloned()
            .unwrap_or_else(|| Ok(String::new()));
        Self {
            result: last,
            queue: Arc::new(Mutex::new(responses)),
            calls: Arc::new(Mutex::new(Vec::new())),
            posts: Arc::new(Mutex::new(Vec::new())),
            deletes: Arc::new(Mutex::new(Vec::new())),
            patches: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// A stub with an empty queue, so `result` answers every call.
    fn with_result(result: Result<String, AppleMusicError>) -> Self {
        Self {
            result,
            queue: Arc::new(Mutex::new(VecDeque::new())),
            calls: Arc::new(Mutex::new(Vec::new())),
            posts: Arc::new(Mutex::new(Vec::new())),
            deletes: Arc::new(Mutex::new(Vec::new())),
            patches: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// The requests recorded so far, oldest first.
    pub(crate) fn calls(&self) -> Vec<(String, MusicKitSession)> {
        self.calls.lock().unwrap().clone()
    }

    /// The POST requests recorded so far, `(url, body, session)` oldest
    /// first. The create-playlist tests read the body here, the one place a
    /// request carries a payload this stub sees verbatim.
    pub(crate) fn posts(&self) -> Vec<(String, String, MusicKitSession)> {
        self.posts.lock().unwrap().clone()
    }

    /// The DELETE requests recorded so far, `(url, session)` oldest first.
    /// The save-sync tests read these to prove the old remote copy was removed
    /// exactly once, and only after a successful replacement create.
    pub(crate) fn deletes(&self) -> Vec<(String, MusicKitSession)> {
        self.deletes.lock().unwrap().clone()
    }

    /// The PATCH requests recorded so far, `(url, body, session)` oldest
    /// first. The rename tests read the encoded id from the URL and the new
    /// name from the body here.
    pub(crate) fn patches(&self) -> Vec<(String, String, MusicKitSession)> {
        self.patches.lock().unwrap().clone()
    }
}

impl HttpTransport for StubTransport {
    fn get(&self, url: &str, session: &MusicKitSession) -> Result<String, AppleMusicError> {
        self.calls
            .lock()
            .unwrap()
            .push((url.to_string(), session.clone()));
        self.queue
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| self.result.clone())
    }

    fn post(
        &self,
        url: &str,
        body: &str,
        session: &MusicKitSession,
    ) -> Result<String, AppleMusicError> {
        self.posts
            .lock()
            .unwrap()
            .push((url.to_string(), body.to_string(), session.clone()));
        self.queue
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| self.result.clone())
    }

    fn delete(&self, url: &str, session: &MusicKitSession) -> Result<String, AppleMusicError> {
        self.deletes
            .lock()
            .unwrap()
            .push((url.to_string(), session.clone()));
        self.queue
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| self.result.clone())
    }

    fn patch(
        &self,
        url: &str,
        body: &str,
        session: &MusicKitSession,
    ) -> Result<String, AppleMusicError> {
        self.patches
            .lock()
            .unwrap()
            .push((url.to_string(), body.to_string(), session.clone()));
        self.queue
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| self.result.clone())
    }
}

/// Asserts the stub saw exactly the requests to `expected_urls`, in order.
/// The two-request browse loads (artists then albums, albums then songs)
/// pin both endpoints this way; the session is not checked.
pub(crate) fn assert_call_urls(stub: &StubTransport, expected_urls: &[&str]) {
    let urls: Vec<String> = stub.calls().into_iter().map(|call| call.0).collect();
    assert_eq!(urls, expected_urls);
}

/// Asserts the stub saw exactly one request, to `expected_url` with the
/// [`rest_session`] the browse tests store. The `apple_music` service tests
/// and the `apple_music::rest` client tests both need this same
/// len-and-two-fields check, so it lives here once.
pub(crate) fn assert_single_call(stub: &StubTransport, expected_url: &str) {
    assert_single_call_with_session(stub, expected_url, &rest_session());
}

/// [`assert_single_call`] for a query whose stored session is not
/// [`rest_session`]: the catalog search tests store a session whose user
/// token is a real JWT, and the request must carry exactly that one.
pub(crate) fn assert_single_call_with_session(
    stub: &StubTransport,
    expected_url: &str,
    session: &MusicKitSession,
) {
    let calls = stub.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, expected_url);
    assert_eq!(&calls[0].1, session);
}
