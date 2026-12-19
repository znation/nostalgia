//! Cover-art fetching and its process-wide in-memory cache.
//!
//! The File info panel asks for the artwork of the track it names through this
//! module. A fetch runs on its own named thread — `ureq` is synchronous, and
//! iced's executor must not be stalled by a slow image request — through the
//! shared bounded-body seam [`crate::http::read_capped_body`], so a hostile or
//! broken server cannot make the app buffer an unbounded image. The cache is
//! keyed by URL: an artwork URL Apple supplied for one track is also the URL
//! for every other track on that album, so reopening the panel is a cache hit.
//! A permanent failure (an unsafe URL, a 4xx other than a throttled request,
//! or an oversized body) is cached as a miss so a dead URL is not retried on
//! every open. A transient failure (a timeout, a reset connection, a 5xx, or a
//! worker that could not start) is not cached, so reopening the panel fetches
//! the cover again instead of hiding it for the rest of the session. The cache
//! is bounded to [`MAX_ARTWORK_ENTRIES`] covers, oldest first out, so browsing
//! many albums does not retain every image for the life of the process. The
//! fetches themselves are bounded too: at most [`MAX_IN_FLIGHT_FETCHES`]
//! `nostalgia-artwork` helpers may be alive at once, so a resolver call that
//! never returns cannot leave one abandoned thread per File info open.
//!
//! The image-form check itself — which signatures a body may have and what
//! dimensions its own header declares — lives in [`decode`], apart from the
//! fetch and the cache.
//!
//! Successful fetches also persist to a disk store beside the settings file
//! ([`crate::artwork::disk`]): the fetch body consults it before downloading,
//! so a cover a previous launch fetched is served from disk without a network
//! fetch and an offline launch shows the covers it has. Permanent misses stay
//! session-scoped in the in-memory cache; only successful fetches reach the
//! disk store.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use iced::widget::image::Handle;
use ureq::unversioned::transport::DefaultConnector;

use crate::apple_music::{PublicAddressResolver, artwork_url_problem};
use crate::http::{config_builder_with_timeout, read_capped_body};

mod decode;
pub mod disk;

use decode::artwork_dimensions;

/// The largest artwork body a fetch will buffer.
///
/// Apple's fixed-size JPEG is tens of kilobytes; the cap leaves generous room
/// for a larger source image while still bounding a bad response well below
/// the audio preview's multi-megabyte cap.
const MAX_ARTWORK_BYTES: u64 = 8 * 1024 * 1024;

/// How long an artwork fetch may take end to end before it is abandoned.
const ARTWORK_TIMEOUT: Duration = Duration::from_secs(10);

/// The name of the worker thread a fetch runs on, so a panic there is
/// attributed to `nostalgia-artwork` rather than to an unnamed thread.
const ARTWORK_THREAD_NAME: &str = "nostalgia-artwork";

/// The most fetched artworks the cache retains — and the most entries the
/// disk store in [`crate::artwork::disk`] keeps, so the two bounds agree.
///
/// Each entry holds an encoded image (up to [`MAX_ARTWORK_BYTES`]), and a
/// session that opens File info for many albums would otherwise keep every
/// cover for the life of the process. Past this bound the oldest recorded
/// entry is dropped, so the cache stays bounded without forgetting the covers
/// the panel has shown most recently.
pub(crate) const MAX_ARTWORK_ENTRIES: usize = 32;

/// The most artwork fetch threads that may be alive at once.
///
/// A global request timeout bounds a server that stalls while the response is
/// being read, but it cannot interrupt a blocking resolver call that never
/// returns. Each File info open then leaves its `nostalgia-artwork` helper
/// behind; without a bound, repeatedly opening the panel against a wedged
/// resolver accumulates one abandoned thread per open. Past this many live
/// fetches a new one is refused at once and reported as a transient failure,
/// so the next open retries after a slot frees.
const MAX_IN_FLIGHT_FETCHES: usize = 16;

/// How many `nostalgia-artwork` helpers still inside `fetch` are alive.
static IN_FLIGHT_FETCHES: AtomicUsize = AtomicUsize::new(0);

/// The largest width or height of an artwork image the fetch will hand to the
/// decoder.
///
/// The body-byte cap alone does not bound the decoded image: a small, highly
/// compressed PNG or JPEG can declare enormous dimensions, and `image`'s
/// default limit allows up to 512 MiB of decoded pixels with no width or
/// height limit. The panel draws the cover in a fixed 120×120 box, so nothing
/// this app displays needs a huge source; refusing a header past this cap
/// keeps a hostile API-supplied image from exhausting memory or the GPU.
const MAX_ARTWORK_DIMENSION: u32 = 4096;

/// The cached entries plus their recording order: a bounded cache needs both
/// the handles and the order to evict, held under one lock so they stay in
/// step.
#[derive(Default)]
struct CacheState {
    entries: HashMap<String, Option<Handle>>,
    order: VecDeque<String>,
}

/// Why an artwork fetch failed, and whether a later panel open may try again.
///
/// A transient failure says nothing about the URL itself, so caching it as a
/// miss would suppress the cover for the rest of the session after one network
/// blip. Only a permanent failure is remembered as a cache miss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArtworkFailure {
    message: String,
    retryable: bool,
}

impl ArtworkFailure {
    /// A failure another open may retry: a network error, timeout, server
    /// error, or a worker that could not run.
    pub(crate) fn transient(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retryable: true,
        }
    }

    /// A failure another open cannot fix: a refused URL, a non-retryable
    /// status, or an oversized body.
    pub(crate) fn permanent(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retryable: false,
        }
    }

    /// Whether the panel may fetch this URL again on its next open.
    pub(crate) fn is_retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Display for ArtworkFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

/// The process-wide cache of fetched artworks, plus the failed URLs that must
/// not be retried. `None` records a URL whose fetch failed permanently or
/// whose body was not a usable image; `Some` holds the encoded bytes the panel
/// draws.
#[derive(Default)]
pub(crate) struct ArtworkCache {
    state: Mutex<CacheState>,
    /// The URLs whose fetch is in flight. A second open while one runs must
    /// not start another request for the same image.
    pending: Mutex<HashSet<String>>,
}

impl ArtworkCache {
    /// Builds an empty cache.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The cached handle for `url`, or `None` when the URL is absent or its
    /// fetch failed. A failed URL stays known through [`Self::contains`], so
    /// the panel can skip re-fetching it.
    pub(crate) fn get(&self, url: &str) -> Option<Handle> {
        self.lock().entries.get(url).cloned().flatten()
    }

    /// Whether `url` has been looked up already, successfully or not.
    pub(crate) fn contains(&self, url: &str) -> bool {
        self.lock().entries.contains_key(url)
    }

    /// Claims `url` for a fetch, returning `false` when it is already cached
    /// or already in flight. A `true` claim must be settled through
    /// [`Self::record`], which also releases it from the in-flight set.
    pub(crate) fn begin(&self, url: &str) -> bool {
        if self.contains(url) {
            return false;
        }
        self.pending_lock().insert(url.to_string())
    }

    /// Releases an in-flight claim on `url` without recording anything, so a
    /// transient failure leaves the URL fetchable on the panel's next open.
    pub(crate) fn release(&self, url: &str) {
        self.pending_lock().remove(url);
    }

    /// Records `handle` (or a permanent failure, as `None`) for `url` and
    /// releases any in-flight claim on it.
    pub(crate) fn record(&self, url: String, handle: Option<Handle>) {
        self.release(&url);
        let mut state = self.lock();
        if state.entries.insert(url.clone(), handle).is_none() {
            state.order.push_back(url);
        }
        while state.order.len() > MAX_ARTWORK_ENTRIES {
            let Some(oldest) = state.order.pop_front() else {
                break;
            };
            state.entries.remove(&oldest);
        }
    }

    /// Empties the cache: every remembered URL — its handle or its remembered
    /// permanent failure — is forgotten, and every in-flight claim is released,
    /// so the next open of any track claims its cover again and fetches it.
    /// A fetch already running when the clear lands may still record its cover
    /// afterwards: a stored cover is always the cover of its own URL, so
    /// nothing stale can be served, and a later clear removes it again.
    pub(crate) fn clear(&self) {
        let mut state = self.lock();
        state.entries.clear();
        // The recording order lives under the same lock so the two stay in
        // step; clearing the entries without it would leave stale URLs the
        // eviction walk pops from a map that no longer holds them.
        state.order.clear();
        drop(state);
        self.pending_lock().clear();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, CacheState> {
        crate::mutex::lock(&self.state)
    }

    fn pending_lock(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        crate::mutex::lock(&self.pending)
    }
}

/// Fetches `url` on a named worker thread and returns the encoded image as an
/// iced handle, so the caller can await it without blocking iced's executor.
/// At most [`MAX_IN_FLIGHT_FETCHES`] fetches may be alive; past that this
/// returns a transient failure instead of starting another helper thread.
///
/// A thread the OS refuses to start, a thread that ends without a result, a
/// non-success HTTP status, or a body over [`MAX_ARTWORK_BYTES`] is reported as
/// a failure the caller either caches as a miss (permanent) or releases for a
/// later retry (transient); neither is shown to the user: cover art is
/// supplementary, so a failed fetch leaves the panel's text unchanged.
pub(crate) async fn load(url: String) -> Result<Handle, ArtworkFailure> {
    load_with_cap(
        url,
        MAX_IN_FLIGHT_FETCHES,
        &IN_FLIGHT_FETCHES,
        fetch,
        spawn_artwork,
    )
    .await
}

/// Starts an artwork-fetch helper through the shared fallible named spawner.
fn spawn_artwork(work: Box<dyn FnOnce() + Send>) -> std::io::Result<()> {
    crate::threads::spawn_named(ARTWORK_THREAD_NAME, work)
}

/// [`load`] with its cap, counter, blocking fetch, and spawner injected, so a
/// test can prove a stalled fetch spends a slot, a spent cap refuses the next
/// fetch, and a refused spawn or a helper that ends without a result frees the
/// slot it took. The slot is taken before the spawn, so a refused spawn cannot
/// leak it, and the guard inside the closure frees it when the fetch returns or
/// unwinds.
async fn load_with_cap(
    url: String,
    cap: usize,
    in_flight: &'static AtomicUsize,
    fetch: impl Fn(&str) -> Result<Handle, ArtworkFailure> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
) -> Result<Handle, ArtworkFailure> {
    if in_flight.fetch_add(1, Ordering::SeqCst) >= cap {
        in_flight.fetch_sub(1, Ordering::SeqCst);
        return Err(ArtworkFailure::transient(format!(
            "all {cap} artwork fetches are still in flight; refusing another until one ends"
        )));
    }
    let slot = InFlightFetch(in_flight);
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let work = Box::new(move || {
        let _slot = slot;
        let _ = sender.send(fetch(&url));
    });
    spawn(work).map_err(|error| {
        ArtworkFailure::transient(format!("could not start the artwork thread: {error}"))
    })?;
    receiver.await.map_err(|_| {
        ArtworkFailure::transient("the artwork thread ended without a result".to_string())
    })?
}

/// Frees one [`IN_FLIGHT_FETCHES`] slot when its helper thread returns, fails,
/// or unwinds.
struct InFlightFetch(&'static AtomicUsize);

impl Drop for InFlightFetch {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The blocking body of [`load`]: one bounded GET turned into an image handle,
/// served from the disk store when it already holds the cover.
///
/// The URL guard runs before the disk consult: a refused URL is a failure no
/// store can answer for. A disk hit decodes the stored bytes and returns
/// without running the download; a miss downloads, decodes, and stores the
/// bytes beside the settings file only when the decode accepts them, so a
/// refused body is never persisted and the next open downloads again. Both
/// paths decode through [`accept_artwork_body`], so a stored body still passes
/// the image-form and dimension checks.
fn fetch(url: &str) -> Result<Handle, ArtworkFailure> {
    fetch_with(url, crate::artwork::disk::global(), download_body)
}

/// [`fetch`]'s body with the disk store and the download injected, so a test
/// can prove a disk hit never downloads and a miss persists what the download
/// returned. The URL guard, the disk consult, the store, and the decode all
/// run as they do in [`fetch`]; a failed store is reported inside the store
/// and never fails the fetch.
pub(crate) fn fetch_with(
    url: &str,
    disk: &crate::artwork::disk::ArtworkDisk,
    download: impl FnOnce(&str) -> Result<Vec<u8>, ArtworkFailure>,
) -> Result<Handle, ArtworkFailure> {
    if let Some(problem) = artwork_url_problem(url) {
        return Err(ArtworkFailure::permanent(format!("artwork URL {problem}")));
    }
    if let Some(bytes) = disk.get(url) {
        return accept_artwork_body(bytes);
    }
    let bytes = download(url)?;
    // Decode before storing: a body the image guard refuses is not a
    // successful fetch, and persisting it would pin the URL to the refused
    // body on every later launch (the disk hit would fail the same check
    // again) until eviction. Only accepted bytes reach the disk store.
    let handle = accept_artwork_body(bytes.clone())?;
    disk.store(url, &bytes);
    Ok(handle)
}

/// The default download behind [`fetch`]: one bounded GET through the artwork
/// agent, turned into the raw cover bytes the fetch body stores and decodes.
///
/// An artwork URL arrives in an Apple Music API response, so it is untrusted
/// input at a network sink: [`artwork_url_problem`] refuses a non-`https` URL,
/// an internal address literal, and the legacy numeric forms before any
/// request, and [`agent`]'s resolver refuses a hostname that resolves to an
/// internal address.
fn download_body(url: &str) -> Result<Vec<u8>, ArtworkFailure> {
    let mut response = agent()
        .get(url)
        .call()
        .map_err(|error| ArtworkFailure::transient(format!("artwork request failed: {error}")))?;
    let status = response.status();
    if !status.is_success() {
        let message = format!("artwork request returned HTTP {status}");
        return Err(if retryable_http_status(status.as_u16()) {
            ArtworkFailure::transient(message)
        } else {
            ArtworkFailure::permanent(message)
        });
    }
    read_artwork_body(response.body_mut())
}

/// Reads the cover-art body through the shared bounded download, naming the
/// byte cap when the body is oversized.
///
/// [`read_capped_body`]'s own wording names no limit, and the File info
/// panel's report is the only notice a missing cover gets, so this seam states
/// the cap the way the REST and preview downloads do. A body past
/// [`MAX_ARTWORK_BYTES`] is permanent — another open would only fetch the same
/// oversized image again — while a failed read stays transient.
fn read_artwork_body(body: &mut ureq::Body) -> Result<Vec<u8>, ArtworkFailure> {
    read_capped_body(body, MAX_ARTWORK_BYTES, false).map_err(|error| match error {
        crate::http::CappedBodyReadError::TooLong => ArtworkFailure::permanent(format!(
            "artwork body is larger than the {} MiB cap",
            MAX_ARTWORK_BYTES / (1024 * 1024)
        )),
        crate::http::CappedBodyReadError::Io(error) => {
            ArtworkFailure::transient(format!("artwork body could not be read: {error}"))
        }
    })
}

/// Accepts a bounded artwork body only when its own header names a JPEG or PNG
/// image no larger than [`MAX_ARTWORK_DIMENSION`] on either side.
///
/// The body is server-controlled data. Checking its dimensions here, before
/// `Handle::from_bytes` queues it for decoding on the render thread, keeps an
/// image whose compressed bytes fit [`MAX_ARTWORK_BYTES`] but whose decoded
/// pixel buffer does not from being decoded at all. Apple's artwork is JPEG,
/// and PNG is accepted as the other common cover-art form; any other format is
/// refused rather than handed to a decoder whose own dimensional limits are
/// this app's to enforce. A malformed header is refused the same way, so a
/// body that cannot name its dimensions is never decoded.
fn accept_artwork_body(bytes: Vec<u8>) -> Result<Handle, ArtworkFailure> {
    let (width, height) = artwork_dimensions(&bytes)
        .map_err(|problem| ArtworkFailure::permanent(format!("artwork image {problem}")))?;
    if width > MAX_ARTWORK_DIMENSION || height > MAX_ARTWORK_DIMENSION {
        return Err(ArtworkFailure::permanent(format!(
            "artwork image is {width}x{height}, over the {MAX_ARTWORK_DIMENSION} pixel per-side cap"
        )));
    }
    Ok(Handle::from_bytes(bytes))
}

/// Whether an HTTP status is worth another open: a timeout, a throttled
/// request, or a server-side failure may clear, while another 4xx (a missing
/// asset, a refused request) will not.
fn retryable_http_status(status: u16) -> bool {
    status == 408 || status == 429 || (500..=599).contains(&status)
}

/// The agent shared by every artwork fetch, bounded by [`ARTWORK_TIMEOUT`].
///
/// [`config_builder_with_timeout`] carries the global bound, refuses to follow
/// a redirect (so a URL that passed [`artwork_url_problem`] cannot be bounced
/// to a refused address), and leaves a non-success status readable. The proxy
/// is disabled and [`PublicAddressResolver`] is installed so the
/// resolve-time internal-address guard always runs: with an environment proxy
/// set, `ureq` would let the proxy resolve the host and never consult the
/// guard, and a name resolving after the URL check could otherwise reach the
/// local machine.
fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::with_parts(
            config_builder_with_timeout(ARTWORK_TIMEOUT)
                .proxy(None)
                .build(),
            DefaultConnector::default(),
            PublicAddressResolver::default(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::decode::{jpeg_header, png_header};
    use super::*;

    fn handle() -> Handle {
        Handle::from_bytes(vec![1_u8, 2, 3])
    }

    #[test]
    fn cache_returns_the_handle_recorded_for_the_url() {
        let cache = ArtworkCache::new();
        let handle = handle();
        cache.record(
            "https://example.test/art.jpg".to_string(),
            Some(handle.clone()),
        );
        assert_eq!(cache.get("https://example.test/art.jpg"), Some(handle));
        assert_eq!(cache.get("https://example.test/other.jpg"), None);
    }

    #[test]
    fn begin_claims_a_url_once_until_it_is_recorded() {
        let cache = ArtworkCache::new();
        assert!(cache.begin("https://example.test/art.jpg"));
        assert!(!cache.begin("https://example.test/art.jpg"));
        cache.record("https://example.test/art.jpg".to_string(), Some(handle()));
        assert!(!cache.begin("https://example.test/art.jpg"));
    }

    // The remote clear-cache's in-memory leg: the clear empties the entries
    // and the in-flight claims together, so every URL — a cached handle, a
    // remembered permanent failure, or a claimed fetch — is forgotten and
    // claimable again, and the next open fetches the cover anew.
    #[test]
    fn clear_empties_the_entries_and_the_in_flight_claims() {
        let cache = ArtworkCache::new();
        cache.record("https://example.test/art.jpg".to_string(), Some(handle()));
        cache.record("https://example.test/dead.jpg".to_string(), None);
        assert!(cache.begin("https://example.test/live.jpg"));

        cache.clear();

        assert!(
            cache.lock().entries.is_empty(),
            "the cleared cache must hold no entries"
        );
        assert!(
            cache.lock().order.is_empty(),
            "the recording order must not outlive the entries"
        );
        assert_eq!(
            cache.get("https://example.test/art.jpg"),
            None,
            "a cleared URL must answer None"
        );
        assert!(
            !cache.contains("https://example.test/dead.jpg"),
            "a remembered permanent failure must not survive the clear"
        );
        assert!(
            cache.begin("https://example.test/live.jpg"),
            "a released in-flight claim must be claimable again"
        );
        assert!(
            cache.begin("https://example.test/art.jpg"),
            "the next open must fetch a cleared cover again"
        );
    }

    // A session that opens File info for many albums otherwise pins every
    // cover's encoded bytes in the process-wide cache until the app exits.
    #[test]
    fn the_cache_keeps_at_most_the_cap_and_evicts_the_oldest() {
        let cache = ArtworkCache::new();
        for index in 0..=32 {
            cache.record(format!("https://example.test/{index}.jpg"), Some(handle()));
        }
        assert_eq!(cache.lock().entries.len(), 32);
        assert!(!cache.contains("https://example.test/0.jpg"));
        assert!(cache.contains("https://example.test/32.jpg"));
    }

    // A fetch that never returns holds its slot forever: the cap must refuse
    // the next open at once instead of spawning another abandoned helper, and
    // the slot must free when the stalled fetch finally returns.
    #[test]
    fn a_fetch_refuses_another_when_the_cap_is_spent_on_a_stalled_fetch() {
        static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
        let (started_sender, started_receiver) = std::sync::mpsc::channel();
        let (release_sender, release_receiver) = std::sync::mpsc::channel::<()>();
        let first = std::thread::spawn(move || {
            futures::executor::block_on(load_with_cap(
                "https://example.test/first.jpg".to_string(),
                1,
                &IN_FLIGHT,
                move |_| {
                    started_sender
                        .send(())
                        .expect("the test observes the stalled fetch start");
                    release_receiver
                        .recv()
                        .expect("the test releases the stalled fetch");
                    Ok(handle())
                },
                spawn_artwork,
            ))
        });
        started_receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("the first fetch should start");

        let second_fetch_ran = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ran = std::sync::Arc::clone(&second_fetch_ran);
        let error = futures::executor::block_on(load_with_cap(
            "https://example.test/second.jpg".to_string(),
            1,
            &IN_FLIGHT,
            move |_| {
                ran.store(true, Ordering::SeqCst);
                Ok(handle())
            },
            spawn_artwork,
        ))
        .expect_err("a spent cap must refuse a new fetch");
        assert!(
            !second_fetch_ran.load(Ordering::SeqCst),
            "a refused fetch must not run its fetch closure"
        );
        assert!(error.is_retryable(), "a cap refusal must be retried later");
        assert_eq!(
            error.to_string(),
            "all 1 artwork fetches are still in flight; refusing another until one ends"
        );

        release_sender
            .send(())
            .expect("the test releases the stalled fetch");
        first
            .join()
            .expect("the first fetch thread should not panic")
            .expect("the released fetch should record its handle");
        // The slot frees when the helper thread's closure ends, which is
        // after the result is sent: the join above only synchronizes with
        // the thread that awaited the result. Wait for the counter the cap
        // actually reads, as the unwinding-fetch test below does, so a
        // loaded runner cannot send the third fetch into a slot the helper
        // has not yet dropped.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while IN_FLIGHT.load(Ordering::SeqCst) != 0 {
            assert!(
                std::time::Instant::now() < deadline,
                "the stalled fetch must free its slot once released"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let third = futures::executor::block_on(load_with_cap(
            "https://example.test/third.jpg".to_string(),
            1,
            &IN_FLIGHT,
            |_| Ok(handle()),
            spawn_artwork,
        ));
        assert!(third.is_ok(), "the freed slot must accept the next fetch");
    }

    // A helper that unwinds never sends a result: the caller must get the named
    // retryable failure instead of waiting on a channel that can never answer,
    // and the slot taken before the spawn must free for the next open.
    #[test]
    fn a_fetch_that_ends_without_a_result_reports_it_and_frees_its_slot() {
        static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
        let error = futures::executor::block_on(load_with_cap(
            "https://example.test/panics.jpg".to_string(),
            1,
            &IN_FLIGHT,
            |_| panic!("the fetch ends without a result"),
            spawn_artwork,
        ))
        .unwrap_err();
        assert!(
            error.is_retryable(),
            "a helper that ends without a result must be retried later"
        );
        assert_eq!(
            error.to_string(),
            "the artwork thread ended without a result"
        );
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while IN_FLIGHT.load(Ordering::SeqCst) != 0 {
            assert!(
                std::time::Instant::now() < deadline,
                "a fetch that ends without a result must free its slot"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let next = futures::executor::block_on(load_with_cap(
            "https://example.test/after-panic.jpg".to_string(),
            1,
            &IN_FLIGHT,
            |_| Ok(handle()),
            spawn_artwork,
        ));
        assert!(next.is_ok(), "the freed slot must accept the next fetch");
    }

    // A spawn the OS refuses must report a retryable failure and free the slot
    // taken before it, so one refused thread cannot leave the cap one slot
    // smaller for every later File info open.
    #[test]
    fn a_refused_fetch_spawn_reports_it_and_frees_its_slot() {
        static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
        let error = futures::executor::block_on(load_with_cap(
            "https://example.test/unspawned.jpg".to_string(),
            1,
            &IN_FLIGHT,
            |_| Ok(handle()),
            |_| Err(std::io::Error::other("no threads")),
        ))
        .unwrap_err();
        assert!(
            error.is_retryable(),
            "a refused spawn must be retried later"
        );
        assert_eq!(
            error.to_string(),
            "could not start the artwork thread: no threads"
        );
        assert_eq!(
            IN_FLIGHT.load(Ordering::SeqCst),
            0,
            "a refused spawn must not spend one of the cap's slots"
        );
        let served = futures::executor::block_on(load_with_cap(
            "https://example.test/after-refusal.jpg".to_string(),
            1,
            &IN_FLIGHT,
            |_| Ok(handle()),
            spawn_artwork,
        ));
        assert!(
            served.is_ok(),
            "the fetch after a refused spawn is served, not refused for a slot the spawn never used"
        );
    }

    #[test]
    fn read_artwork_body_names_the_cap_when_the_body_is_oversized() {
        let cap = usize::try_from(MAX_ARTWORK_BYTES).expect("the cap fits a usize");
        let mut body = ureq::Body::builder()
            .mime_type("application/octet-stream")
            .data(vec![0_u8; cap + 1]);
        let error =
            read_artwork_body(&mut body).expect_err("a body one byte over the cap is refused");
        assert!(
            !error.is_retryable(),
            "an oversized body is a permanent miss"
        );
        assert_eq!(
            error.to_string(),
            "artwork body is larger than the 8 MiB cap"
        );
    }

    #[test]
    fn only_a_server_error_timeout_or_throttled_status_is_retryable() {
        for status in [408, 429, 500, 503, 599] {
            assert!(retryable_http_status(status), "HTTP {status} should retry");
        }
        for status in [400, 401, 403, 404, 410, 418, 499] {
            assert!(
                !retryable_http_status(status),
                "HTTP {status} should be cached as a permanent miss"
            );
        }
    }

    #[test]
    fn a_transient_failure_can_be_claimed_again_while_a_permanent_one_stays_known() {
        let cache = ArtworkCache::new();
        let url = "https://example.test/art.jpg";
        assert!(cache.begin(url));
        cache.release(url);
        assert!(!cache.contains(url));
        assert!(cache.begin(url), "a released claim must be available again");

        cache.record(url.to_string(), None);
        assert!(cache.contains(url));
        assert!(!cache.begin(url), "a permanent miss must not be retried");
    }

    #[test]
    fn cache_remembers_a_failed_url_without_returning_a_handle() {
        let cache = ArtworkCache::new();
        cache.record("https://example.test/missing.jpg".to_string(), None);
        assert!(cache.contains("https://example.test/missing.jpg"));
        assert_eq!(cache.get("https://example.test/missing.jpg"), None);
    }

    // A server can answer with a tiny compressed image whose header declares
    // huge dimensions. The body-byte cap passes it, so the dimension guard is
    // what keeps the decoder from allocating the full pixel buffer.
    #[test]
    fn accept_artwork_body_refuses_an_image_over_the_dimension_cap() {
        for (label, bytes) in [
            ("jpeg", jpeg_header((MAX_ARTWORK_DIMENSION + 1) as u16, 10)),
            ("png", png_header(10, MAX_ARTWORK_DIMENSION + 1)),
        ] {
            let error =
                accept_artwork_body(bytes).expect_err("an oversized header must be refused");
            assert!(
                error.to_string().contains("pixel per-side cap"),
                "the {label} refusal must name the dimension cap, got: {error}"
            );
            assert!(
                !error.is_retryable(),
                "an oversized {label} must be cached as a permanent miss"
            );
        }
    }

    // The decoder accepts more formats than Apple's JPEG artwork. A body in one
    // of those could carry dimensions the guard never reads, so the fetch
    // allowlists the forms whose headers it checks.
    #[test]
    fn accept_artwork_body_refuses_a_format_whose_dimensions_it_cannot_check() {
        let error = accept_artwork_body(b"GIF89a\x10\x00\x10\x00".to_vec())
            .expect_err("a GIF body must be refused before decoding");
        assert!(
            error.to_string().contains("not a JPEG or PNG"),
            "the refusal must name the accepted formats, got: {error}"
        );
        assert!(
            error.to_string().contains("47 49 46 38 39 61"),
            "the refusal must name the body's leading bytes, got: {error}"
        );
        assert!(
            !error.is_retryable(),
            "an unsupported format must be cached as a permanent miss"
        );
    }

    #[test]
    fn accept_artwork_body_accepts_jpeg_and_png_at_the_cap() {
        for (label, bytes) in [
            ("jpeg", jpeg_header(MAX_ARTWORK_DIMENSION as u16, 1)),
            ("png", png_header(1, MAX_ARTWORK_DIMENSION)),
        ] {
            accept_artwork_body(bytes).unwrap_or_else(|error| {
                panic!("a {label} at the dimension cap must pass: {error}")
            });
        }
    }

    // The disk tier: a cover the cache file already holds is served from disk
    // and the download never runs — the counting download fails the test if it
    // is called, so the pass proves the hit came from disk with no network at
    // all. A hit also leaves the file untouched: the store ages the file into
    // the past, and a rewrite would move its modification time to now.
    #[test]
    fn a_disk_hit_serves_the_cover_without_running_the_download() {
        let root = crate::test_support::scratch_dir("artwork-disk-hit");
        let disk =
            crate::artwork::disk::ArtworkDisk::beside_settings(Some(&root.join("settings.ini")));
        let stored = jpeg_header(10, 10);
        disk.store(DISK_TEST_URL, &stored);
        let file = root.join(crate::artwork::disk::CACHE_FILE_NAME);
        crate::test_support::age_file(&file, 60);

        // The download counts itself and fails the fetch if it runs; a disk
        // hit must leave it untouched, so the fetch succeeds and the count
        // stays zero.
        let downloads = AtomicUsize::new(0);
        fetch_with(DISK_TEST_URL, &disk, |_| {
            downloads.fetch_add(1, Ordering::SeqCst);
            Err(ArtworkFailure::transient("the download must never run"))
        })
        .expect("the disk hit must serve the stored cover");
        assert_eq!(
            downloads.load(Ordering::SeqCst),
            0,
            "a disk hit must never run the download"
        );

        let modified = file
            .metadata()
            .expect("the cache file must exist")
            .modified()
            .expect("the cache file's modification time must be readable");
        let age = std::time::SystemTime::now()
            .duration_since(modified)
            .expect("an untouched file keeps its aged modification time");
        assert!(
            age >= std::time::Duration::from_secs(30),
            "a disk hit must not rewrite the cache file, but its modification time moved: {age:?}"
        );
    }

    // The persist-after-miss path: with no cache entry, a successful fetch
    // writes the downloaded bytes to the cache file, and a later fetch for the
    // same URL is served from disk without the download.
    #[test]
    fn a_miss_persists_the_downloaded_bytes_and_a_later_read_returns_them() {
        let root = crate::test_support::scratch_dir("artwork-disk-persist");
        let settings = root.join("settings.ini");
        let disk = crate::artwork::disk::ArtworkDisk::beside_settings(Some(&settings));
        let cover = png_header(10, 10);
        let downloaded = cover.clone();

        fetch_with(DISK_TEST_URL, &disk, move |_| Ok(downloaded))
            .expect("a successful download must decode into a handle");

        let reopened = crate::artwork::disk::ArtworkDisk::beside_settings(Some(&settings));
        assert_eq!(
            reopened.get(DISK_TEST_URL).as_deref(),
            Some(&cover[..]),
            "the fetched bytes must be persisted to the cache file"
        );

        // The next open is a disk hit: the download fails the test if called.
        fetch_with(DISK_TEST_URL, &reopened, |_| {
            panic!("a persisted cover must be served from disk without a download")
        })
        .expect("the persisted cover must decode");
    }

    // A malformed cache file yields no cover from the disk tier, the fetch
    // falls through to the download, and the successful fetch repopulates the
    // file for later launches.
    #[test]
    fn a_malformed_cache_file_reads_as_a_miss_and_the_next_fetch_repopulates_it() {
        let root = crate::test_support::scratch_dir("artwork-disk-malformed");
        let settings = root.join("settings.ini");
        let disk = crate::artwork::disk::ArtworkDisk::beside_settings(Some(&settings));
        std::fs::write(
            root.join(crate::artwork::disk::CACHE_FILE_NAME),
            b"not a cache file at all",
        )
        .expect("the malformed file is writable");

        let cover = jpeg_header(10, 10);
        let downloaded = cover.clone();
        fetch_with(DISK_TEST_URL, &disk, move |_| Ok(downloaded))
            .expect("the fetch must succeed despite the malformed file");
        assert_eq!(
            disk.get(DISK_TEST_URL).as_deref(),
            Some(&cover[..]),
            "the successful fetch must repopulate the cache file"
        );
    }

    // A download whose body the image guard refuses is not a successful fetch:
    // its bytes must never reach the disk store, so the next open downloads
    // again instead of being pinned to the refused body on every later launch.
    #[test]
    fn a_refused_body_is_never_persisted_to_the_disk_store() {
        let root = crate::test_support::scratch_dir("artwork-disk-refused");
        let disk =
            crate::artwork::disk::ArtworkDisk::beside_settings(Some(&root.join("settings.ini")));

        let error = fetch_with(DISK_TEST_URL, &disk, |_| {
            Ok(b"GIF89a\x10\x00\x10\x00".to_vec())
        })
        .expect_err("a GIF body must be refused by the image guard");
        assert!(
            error.to_string().contains("not a JPEG or PNG"),
            "the refusal must name the accepted formats, got: {error}"
        );
        assert_eq!(
            disk.get(DISK_TEST_URL),
            None,
            "a refused body must never be stored, or every later launch is pinned to it"
        );

        // The next open retries the download: with nothing stored, the fetch
        // runs the download again and persists the accepted cover.
        let cover = png_header(10, 10);
        let downloaded = cover.clone();
        fetch_with(DISK_TEST_URL, &disk, move |_| Ok(downloaded))
            .expect("the next fetch must retry the download and succeed");
        assert_eq!(
            disk.get(DISK_TEST_URL).as_deref(),
            Some(&cover[..]),
            "the accepted cover must be stored after the retry"
        );
    }

    // A URL the fetch body consults the disk store with; the store keys on the
    // string, and the URL guard only requires the https scheme and a public
    // host, which this placeholder names.
    const DISK_TEST_URL: &str = "https://example.test/disk-test.jpg";

    // An artwork URL comes from the Apple Music API reply, so it must be held
    // to the same network-sink rule as a preview URL. Each case below is
    // refused before the agent is asked to connect, so the test needs no
    // server; a plaintext or internal URL passing through would be a request
    // the hostile reply chose.
    #[test]
    fn fetch_refuses_an_unsafe_artwork_url_before_any_request() {
        for (url, problem) in [
            ("http://example.test/art.jpg", "must use the https scheme"),
            (
                "https://127.0.0.1/art.jpg",
                "must not target an internal address",
            ),
            (
                "https://localhost/art.jpg",
                "must not target the local host",
            ),
            (
                "https://2130706433/art.jpg",
                "must not be a numeric address",
            ),
            (
                "https://[fe80::1%25lo]/art.jpg",
                "must not carry a zone identifier",
            ),
        ] {
            let Err(error) = fetch(url) else {
                panic!("fetch({url:?}) must refuse the URL");
            };
            assert!(
                error.to_string().contains(problem),
                "fetch({url:?}) returned {error:?}, which does not name {problem:?}"
            );
            assert!(
                !error.is_retryable(),
                "a refused URL must be cached as a permanent miss, not retried"
            );
        }
    }

    // The URL guard rejects an internal address *literal*, but an API reply can
    // name a hostname that resolves internally; that lookup happens at connect
    // time, so the agent's resolver must refuse it before any connection. The
    // fetch is made through the agent directly so the pure URL guard does not
    // short-circuit the resolve-time guard this test pins.
    #[test]
    fn the_artwork_agent_refuses_a_hostname_that_resolves_to_loopback() {
        let (listener, address) = crate::test_support::loopback_listener();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = crate::test_support::read_some_request(&mut stream);
            }
        });
        let url = format!("http://localhost:{}/art.jpg", address.port());

        let error = agent()
            .get(&url)
            .call()
            .expect_err("a loopback-resolving hostname must not connect");
        assert!(
            matches!(error, ureq::Error::HostNotFound),
            "the artwork resolver must refuse the name, got: {error:?}"
        );

        // Prove `localhost` actually resolves on this host. Without this
        // unguarded request, the guarded refusal above could be a vacuous
        // `HostNotFound` from the name failing to resolve at all, and the test
        // would stay green even with the resolver guard removed.
        let unguarded = crate::http::agent_with_timeout(std::time::Duration::from_secs(2));
        let error = unguarded
            .get(&url)
            .call()
            .expect_err("the unguarded fetch must fail on the closed connection");
        assert!(
            !matches!(error, ureq::Error::HostNotFound),
            "`localhost` must resolve for the guarded case to prove anything, got: {error:?}"
        );
    }

    // A CONNECT proxy resolves the target itself, so an environment proxy would
    // bypass the resolver guard. The assertion runs in a child process because
    // the proxy variables are process-global and setting them here would race
    // every other test that builds an agent.
    #[test]
    fn the_artwork_agent_ignores_a_configured_proxy() {
        let child =
            std::process::Command::new(std::env::current_exe().expect("the test executable path"))
                .args([
                    "--exact",
                    "artwork::tests::with_a_proxy_set_the_artwork_agent_stays_direct",
                ])
                .env("HTTPS_PROXY", "http://127.0.0.1:9")
                .env("ALL_PROXY", "http://127.0.0.1:9")
                .output()
                .expect("run the child test process");
        let stdout = String::from_utf8_lossy(&child.stdout);
        assert!(
            child.status.success() && stdout.contains("1 passed"),
            "the child test must run and pass; stdout:\n{stdout}\nstderr:\n{}",
            String::from_utf8_lossy(&child.stderr)
        );
    }

    // Runs only in the child process `the_artwork_agent_ignores_a_configured_proxy`
    // spawns with the proxy variables set: the ordinary suite leaves them unset,
    // and this returns without asserting rather than racing to set them.
    #[test]
    fn with_a_proxy_set_the_artwork_agent_stays_direct() {
        if std::env::var_os("HTTPS_PROXY").is_none() && std::env::var_os("ALL_PROXY").is_none() {
            return;
        }
        let config = agent().config();
        assert_eq!(config.timeouts().global, Some(ARTWORK_TIMEOUT));
        assert_eq!(config.max_redirects(), 0);
        assert!(!config.http_status_as_error());
        assert!(
            config.proxy().is_none(),
            "the artwork fetch must be direct even when a proxy is configured"
        );
        // Show the variables are visible to `ureq` in this process, so the
        // assertion above is not vacuously true because the proxy was ignored
        // by the environment rather than by the artwork agent.
        assert!(
            crate::http::agent_with_timeout(ARTWORK_TIMEOUT)
                .config()
                .proxy()
                .is_some(),
            "the environment proxy must reach a normal agent's config"
        );
    }
}
