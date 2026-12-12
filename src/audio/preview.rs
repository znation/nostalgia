//! Preview download and its SSRF guard, split by concern: the process-wide
//! `ureq` agents that resolve through the internal-address guard live in
//! `agents`, the capped MP4/AAC download and decode in `download`, and the
//! streaming decode for open-ended bodies in `stream`. This parent keeps the
//! replay cache and the fetch that chooses between those paths.

use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::buffering::BufferingReader;
pub(super) use crate::apple_music::PublicAddressResolver;
use crate::music_error::AppleMusicError;

mod agents;
mod download;
mod stream;

pub(super) use self::agents::{preview_agent, stream_agent};
#[cfg(test)]
pub(super) use self::agents::{
    preview_agent_with_timeout, stream_agent_for_tests, stream_agent_with_timeout,
};
#[cfg(test)]
pub(super) use self::download::MAX_PREVIEW_BYTES;
#[cfg(test)]
pub(super) use self::stream::decode_streaming_audio_with_timeout;

/// The end-to-end bound on one preview download, from DNS lookup through
/// reading the response body. `ureq` defaults every network timeout to `None`,
/// so without this a server that accepts the connection and then stalls would
/// block the audio worker forever; because the worker serves commands one at a
/// time, every later play, pause, stop, and volume command would queue behind
/// it. Matches the REST client's `REQUEST_TIMEOUT` so both of the app's network
/// calls share one bound.
pub(super) const PREVIEW_TIMEOUT: Duration = Duration::from_secs(30);

/// A downloaded preview, its encoded body, and the body's length, which is
/// what the LCD's bitrate readout divides by the source's duration.
pub(super) struct DecodedPreview {
    /// The decoded audio source.
    pub source: rodio::Decoder<Cursor<Arc<[u8]>>>,
    /// The number of bytes downloaded, before decoding.
    pub encoded_bytes: u64,
    /// The encoded body the source decodes. The worker keeps it for a replay
    /// when the next play names the same URL (see [`PreviewCache`]).
    pub body: Arc<[u8]>,
}

/// The last successfully decoded preview body, keyed by its URL, so replaying
/// the same preview does not download it again.
///
/// A replay happens after a Stop (Play restarts the remembered preview URL) and
/// when Repeat replays a one-song list, so the worker otherwise re-reads an
/// unchanged asset the user has just heard. Only one body is kept: a different
/// URL replaces it, so the cache stays bounded by [`download::MAX_PREVIEW_BYTES`] and
/// never grows with the tracks played.
#[derive(Debug, Default)]
pub(super) struct PreviewCache {
    last: Mutex<Option<(String, Arc<[u8]>)>>,
}

impl PreviewCache {
    /// The cached body for `url`, or `None` when the last stored preview is a
    /// different URL.
    fn get(&self, url: &str) -> Option<Arc<[u8]>> {
        let last = self
            .last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        last.as_ref()
            .and_then(|(cached_url, body)| (cached_url == url).then(|| Arc::clone(body)))
    }

    /// Stores `body` as the preview for `url`, replacing any earlier body.
    /// Called by [`fetch_audio_cached`] only after a body decoded, so a body
    /// that does not decode is never replayed from memory and the next play
    /// tries again.
    fn store(&self, url: &str, body: Arc<[u8]>) {
        *self
            .last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((url.to_owned(), body));
    }
}

/// Audio fetched for one play: a finite body downloaded whole and decoded,
/// or an open-ended body decoded while it streams.
pub(super) enum FetchedAudio {
    /// A finite preview: the whole body is in memory, so the worker's replay
    /// cache can hold it and the decoder can seek inside it.
    Decoded(DecodedPreview),
    /// An open-ended stream: the decoder reads through the network as it
    /// plays, and there is no body to replay from memory.
    Streaming(StreamingAudio),
}

/// A decoded open-ended stream. A stream has no encoded length to report and
/// no body to cache, so it carries the source and nothing else.
pub(super) struct StreamingAudio {
    /// The decoded audio source, reading through the network as it plays.
    pub source: rodio::Decoder<BufferingReader<ureq::BodyReader<'static>>>,
}

/// The audio worker's fetch: the replay cache first, then the capped download
/// for a body with a known length, and the streaming decode for an open-ended
/// body — chunked or connection-close, a Shoutcast-style live stream that
/// never ends.
///
/// A finite body is downloaded whole and decoded as an `MP4`/`AAC` preview:
/// the Apple Music preview is an `M4A` (AAC in an `MP4` container), and the
/// whole asset is buffered in memory before decoding because the decoder
/// needs a `Seek` source. The download keeps `ureq`'s wire-byte limit (one
/// byte above the cap, so an exactly-at-cap body reaches EOF rather than
/// failing that limit) and also reads the *decoded* body through
/// [`download::MAX_PREVIEW_BYTES`], so neither a large wire body nor a compressed
/// response can expand past the cap (see that constant). The returned
/// [`DecodedPreview`] carries the encoded body's length, so the player can
/// compute the preview's average bitrate.
///
/// The branch is decided on the response, so the first request goes out
/// through `agent` (the bounded, guarded preview agent) and only its headers
/// are read. A body whose length is known plays from that response through
/// the capped download. Without a known length the body cannot play under
/// that agent's global bound, so the response is dropped unread and the body
/// is re-opened through `stream_agent`, whose body reads are unbounded — the
/// open-ended body is then decoded as mp3 through [`BufferingReader`] while
/// it streams, with no [`download::MAX_PREVIEW_BYTES`] cap: a live stream has no end
/// to bound, though the adapter retains only a bounded window of the bytes it
/// has played. A finite body keeps the whole capped download-and-decode from
/// the first request. A streamed body is never cached: there is no end to
/// store, so the next play of the URL fetches it again.
///
/// Because the branch is observable, it stays conservative: a response that
/// only *might* be an open-ended stream — chunked, or a stream media type —
/// streams, and every other length-less response plays through the capped
/// download as before. `ureq` hides a compressed body's `Content-Length`
/// (RFC 9110 §8.7: it no longer matches the decoded size), so the media type
/// is what separates a gzipped preview (finite, capped) from a radio stream.
///
/// # Errors
///
/// Returns an [`AppleMusicError`] when a download fails (including its
/// timeout), a response is not a success status, a finite body cannot be read
/// or is larger than [`download::MAX_PREVIEW_BYTES`] on the wire or after decoding, a
/// body does not decode, or a stream's first bytes are not mp3 (see
/// [`stream::decode_streaming_audio`]).
pub(super) fn fetch_audio_cached(
    cache: &PreviewCache,
    agent: &ureq::Agent,
    stream_agent: &ureq::Agent,
    url: &str,
) -> Result<FetchedAudio, AppleMusicError> {
    if let Some(body) = cache.get(url) {
        return download::decode_preview(url, body).map(FetchedAudio::Decoded);
    }
    let mut response = download::open_preview(agent, url)?;
    if !stream::streams_by_shape(&mut response) {
        let bytes = download::read_capped_preview_body(response.body_mut(), url)?;
        let preview = download::decode_preview(url, Arc::from(bytes))?;
        cache.store(url, Arc::clone(&preview.body));
        return Ok(FetchedAudio::Decoded(preview));
    }
    drop(response);
    let response = download::open_preview(stream_agent, url)?;
    stream::decode_streaming_audio(response, url).map(FetchedAudio::Streaming)
}
