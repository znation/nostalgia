//! Cover-art fetching and its process-wide in-memory cache.
//!
//! The File info panel asks for the current track's artwork through this
//! module. A fetch runs on its own named thread — `ureq` is synchronous, and
//! iced's executor must not be stalled by a slow image request — through the
//! shared bounded-body seam [`crate::http::read_capped_body`], so a hostile or
//! broken server cannot make the app buffer an unbounded image. The cache is
//! keyed by URL: an artwork URL Apple supplied for one track is also the URL
//! for every other track on that album, so reopening the panel is a cache hit.
//! A failed fetch is cached as a miss too, so a dead URL is not retried on
//! every open.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use iced::widget::image::Handle;

use crate::http::{agent_with_timeout, read_capped_body};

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

/// The process-wide cache of fetched artworks, plus the failed URLs that must
/// not be retried. `None` records a URL whose fetch failed or whose body was
/// not a usable image; `Some` holds the encoded bytes the panel draws.
#[derive(Default)]
pub(crate) struct ArtworkCache {
    entries: Mutex<HashMap<String, Option<Handle>>>,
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
        self.lock().get(url).cloned().flatten()
    }

    /// Whether `url` has been looked up already, successfully or not.
    pub(crate) fn contains(&self, url: &str) -> bool {
        self.lock().contains_key(url)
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

    /// Records `handle` (or a failure, as `None`) for `url` and releases any
    /// in-flight claim on it.
    pub(crate) fn record(&self, url: String, handle: Option<Handle>) {
        self.pending_lock().remove(&url);
        self.lock().insert(url, handle);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Option<Handle>>> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn pending_lock(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Fetches `url` on a named worker thread and returns the encoded image as an
/// iced handle, so the caller can await it without blocking iced's executor.
///
/// A thread the OS refuses to start, a thread that ends without a result, a
/// non-success HTTP status, or a body over [`MAX_ARTWORK_BYTES`] is reported as
/// a string the caller caches as a miss and does not show to the user: cover
/// art is supplementary, so a failed fetch leaves the panel's text unchanged.
pub(crate) async fn load(url: String) -> Result<Handle, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name(ARTWORK_THREAD_NAME.to_string())
        .spawn(move || {
            let _ = sender.send(fetch(&url));
        })
        .map_err(|error| format!("could not start the artwork thread: {error}"))?;
    receiver
        .await
        .map_err(|_| "the artwork thread ended without a result".to_string())?
}

/// The blocking body of [`load`]: one bounded GET turned into an image handle.
fn fetch(url: &str) -> Result<Handle, String> {
    let mut response = agent()
        .get(url)
        .call()
        .map_err(|error| format!("artwork request failed: {error}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("artwork request returned HTTP {status}"));
    }
    let bytes = read_capped_body(response.body_mut(), MAX_ARTWORK_BYTES, false)
        .map_err(|error| format!("artwork body could not be read: {error}"))?;
    Ok(Handle::from_bytes(bytes))
}

/// The agent shared by every artwork fetch, bounded by [`ARTWORK_TIMEOUT`].
fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| agent_with_timeout(ARTWORK_TIMEOUT))
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn cache_remembers_a_failed_url_without_returning_a_handle() {
        let cache = ArtworkCache::new();
        cache.record("https://example.test/missing.jpg".to_string(), None);
        assert!(cache.contains("https://example.test/missing.jpg"));
        assert_eq!(cache.get("https://example.test/missing.jpg"), None);
    }
}
