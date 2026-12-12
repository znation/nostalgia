//! Preview download and its SSRF guard: the process-wide `ureq` agents, the
//! resolver that refuses internal addresses, the MP4/AAC decode, and the
//! streaming decode for open-ended bodies.

use std::io::{self, Cursor, Read};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

#[cfg(test)]
use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::resolver::Resolver;
use ureq::unversioned::transport::DefaultConnector;

use super::buffering::BufferingReader;

pub(super) use crate::apple_music::PublicAddressResolver;
use crate::http::config_builder_with_timeout;
use crate::music_error::AppleMusicError;

/// The end-to-end bound on one preview download, from DNS lookup through
/// reading the response body. `ureq` defaults every network timeout to `None`,
/// so without this a server that accepts the connection and then stalls would
/// block the audio worker forever; because the worker serves commands one at a
/// time, every later play, pause, stop, and volume command would queue behind
/// it. Matches the REST client's `REQUEST_TIMEOUT` so both of the app's network
/// calls share one bound.
pub(super) const PREVIEW_TIMEOUT: Duration = Duration::from_secs(30);

/// How long a stream's first bytes may take to arrive before the play fails.
///
/// The streaming agent bounds connecting and receiving response headers, but
/// deliberately leaves body reads unbounded so a live stream can play for
/// hours. Without a separate bound on the head read, a server that sends the
/// streaming headers and then never sends its first audio byte would block
/// the audio worker forever, queueing every later play, stop, and volume
/// command behind it. The bound matches [`PREVIEW_TIMEOUT`], the wait the
/// finite preview download already puts on a whole response.
pub(super) const STREAM_HEAD_TIMEOUT: Duration = Duration::from_secs(30);

/// The largest preview body, in both wire and decoded bytes,
/// [`fetch_audio_cached`]'s finite branch accepts.
///
/// `ureq`'s `Body::read_to_vec` cap counts the bytes on the wire, not the
/// bytes its gzip decoder produces: the limiter sits under the decoder, so a
/// small `Content-Encoding: gzip` body can expand without bound and exhaust
/// memory. The download reads through [`crate::http::read_capped_body`], which
/// keeps the wire limit through `Body::with_config` and additionally reads the
/// decoded stream through this cap (see [`fetch_audio_cached`]). Ten
/// mebibytes matches `ureq`'s wire cap and is well above an Apple Music preview
/// (about a mebibyte for 30 seconds of AAC). The shared read sets the wire limit
/// one byte above this cap so a body of exactly the cap reaches EOF instead of
/// tripping the limit on its last byte; its decoded length check still rejects
/// anything above the cap.
pub(super) const MAX_PREVIEW_BYTES: u64 = 10 * 1024 * 1024;

/// The process-wide [`ureq::Agent`] the audio worker downloads previews
/// through, so consecutive plays reuse its pooled connection. It carries
/// [`PREVIEW_TIMEOUT`] as its global timeout, so a stalled server cannot block
/// the worker forever, refuses to follow a redirect, so a preview URL that
/// passed `preview_url_problem`'s one-time host check cannot be bounced to an
/// address that check refused, and resolves through [`PublicAddressResolver`],
/// so a hostname the URL names is refused when it resolves to an internal
/// address rather than only when the URL spells one as a literal. It is built
/// with no proxy, so that resolver always sees the preview host.
pub(super) fn preview_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| preview_agent_with_timeout(PREVIEW_TIMEOUT))
}

/// [`preview_agent`]'s builder, with an injectable bound so a test can build
/// the same guarded agent without waiting out [`PREVIEW_TIMEOUT`].
///
/// The proxy is disabled so `ureq` resolves the preview host itself. With an
/// environment proxy configured (`HTTPS_PROXY`/`ALL_PROXY`), `ureq` sends the
/// target hostname to the proxy and never consults [`PublicAddressResolver`],
/// which would bypass the guard; a proxy that resolves the target differently
/// (DNS rebinding) would also defeat a local pre-check.
pub(super) fn preview_agent_with_timeout(timeout: Duration) -> ureq::Agent {
    ureq::Agent::with_parts(
        config_builder_with_timeout(timeout).proxy(None).build(),
        DefaultConnector::default(),
        PublicAddressResolver::default(),
    )
}

/// The agent the audio worker streams open-ended bodies through.
///
/// [`preview_agent`]'s [`PREVIEW_TIMEOUT`] global bound is end-to-end — it
/// would cut an open-ended radio body thirty seconds into the stream, mid
/// playback. This agent therefore carries no global timeout, so the stream
/// reads are unbounded, while everything before the body keeps its guard:
/// the connect and response-header phases are bounded at [`PREVIEW_TIMEOUT`]
/// each, so a server that accepts the connection or accepts the request and
/// then stalls cannot block the worker forever (the body itself is only ever
/// reached after [`open_preview`]'s status check, on a response whose headers
/// already arrived). Like [`preview_agent`] it follows no redirect, refuses
/// to resolve an internal address through [`PublicAddressResolver`], and
/// disables the proxy so that resolver always sees the target host.
pub(super) fn stream_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| stream_agent_with_timeout(PREVIEW_TIMEOUT))
}

/// [`stream_agent`]'s builder, with an injectable bound so a test can build
/// the same guarded agent without waiting out [`PREVIEW_TIMEOUT`].
pub(super) fn stream_agent_with_timeout(bound: Duration) -> ureq::Agent {
    stream_agent_with(bound, PublicAddressResolver::default())
}

/// [`stream_agent_with_timeout`]'s parts, with the resolver a parameter so a
/// test can swap in the default resolver: loopback fixtures serve the bodies
/// the guard exists to refuse in production, and the guard itself is pinned
/// directly on [`stream_agent`] by the resolver tests.
#[cfg(test)]
pub(super) fn stream_agent_for_tests(bound: Duration) -> ureq::Agent {
    stream_agent_with(bound, DefaultResolver::default())
}

fn stream_agent_with(bound: Duration, resolver: impl Resolver + 'static) -> ureq::Agent {
    ureq::Agent::with_parts(
        config_builder_with_timeout(bound)
            .timeout_global(None)
            .timeout_connect(Some(bound))
            .timeout_recv_response(Some(bound))
            .proxy(None)
            .build(),
        DefaultConnector::default(),
        resolver,
    )
}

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
/// URL replaces it, so the cache stays bounded by [`MAX_PREVIEW_BYTES`] and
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
/// [`MAX_PREVIEW_BYTES`], so neither a large wire body nor a compressed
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
/// it streams, with no [`MAX_PREVIEW_BYTES`] cap: a live stream has no end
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
/// or is larger than [`MAX_PREVIEW_BYTES`] on the wire or after decoding, a
/// body does not decode, or a stream's first bytes are not mp3 (see
/// [`decode_streaming_audio`]).
pub(super) fn fetch_audio_cached(
    cache: &PreviewCache,
    agent: &ureq::Agent,
    stream_agent: &ureq::Agent,
    url: &str,
) -> Result<FetchedAudio, AppleMusicError> {
    if let Some(body) = cache.get(url) {
        return decode_preview(url, body).map(FetchedAudio::Decoded);
    }
    let mut response = open_preview(agent, url)?;
    if !streams_by_shape(&mut response) {
        let bytes = read_capped_preview_body(response.body_mut(), url)?;
        let preview = decode_preview(url, Arc::from(bytes))?;
        cache.store(url, Arc::clone(&preview.body));
        return Ok(FetchedAudio::Decoded(preview));
    }
    drop(response);
    let response = open_preview(stream_agent, url)?;
    decode_streaming_audio(response, url).map(FetchedAudio::Streaming)
}

/// Whether the response's shape says its body may never end: no known length
/// (chunked, close-delimited, or hidden by transparent decompression) plus a
/// streamed-audio shape — a chunked transfer encoding, or a Shoutcast-style
/// media type (`audio/mpeg`, `audio/aacp`). Every other response — a known
/// length, a preview media type, anything unrecognizable — plays through the
/// capped download, exactly as every response did before streaming existed.
fn streams_by_shape(response: &mut ureq::http::Response<ureq::Body>) -> bool {
    if response.body_mut().content_length().is_some() {
        return false;
    }
    let chunked = response
        .headers()
        .get(ureq::http::header::TRANSFER_ENCODING)
        .is_some();
    let streamed_media_type = response
        .headers()
        .get(ureq::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|media_type| {
            let media_type = media_type
                .split(';')
                .next()
                .unwrap_or(media_type)
                .trim()
                .to_ascii_lowercase();
            media_type == "audio/mpeg" || media_type == "audio/aacp"
        });
    chunked || streamed_media_type
}

/// Decodes an open-ended response body as an mp3 stream.
///
/// The body reader is wrapped in a [`BufferingReader`] — rodio's decoders
/// require a `Read + Seek` source, and the format probe seeks back over the
/// bytes it reads at open, which the buffer answers without touching the
/// network again because that probe runs before the stream reaches the
/// adapter's bounded window. Before the decoder is built, the first bytes are checked
/// for an MPEG audio frame header: the mp3 demuxer hunts for a sync word
/// through the whole body when it opens, and on an endless body that is not
/// mp3 that hunt would never end (no cap bounds a stream), so a stream whose
/// first 4 KiB carries no plausible frame header is refused here instead.
/// That head read is bounded by [`STREAM_HEAD_TIMEOUT`] (see
/// [`read_stream_head`]), so a server that sends the streaming headers and
/// then stalls cannot hold the audio worker.
fn decode_streaming_audio(
    response: ureq::http::Response<ureq::Body>,
    url: &str,
) -> Result<StreamingAudio, AppleMusicError> {
    decode_streaming_audio_with_timeout(response, url, STREAM_HEAD_TIMEOUT)
}

/// [`decode_streaming_audio`] with an injectable head bound, so a test can
/// prove a stalled body returns without waiting out [`STREAM_HEAD_TIMEOUT`].
pub(super) fn decode_streaming_audio_with_timeout(
    response: ureq::http::Response<ureq::Body>,
    url: &str,
    head_timeout: Duration,
) -> Result<StreamingAudio, AppleMusicError> {
    let reader = BufferingReader::new(response.into_body().into_reader());
    let (reader, head) = read_stream_head(reader, head_timeout).map_err(|error| {
        AppleMusicError::new(format!(
            "reading the stream from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
    if !starts_with_mpeg_audio_frame(&head) {
        return Err(AppleMusicError::new(format!(
            "decoding the stream from {} failed: no mp3 frame in the first \
             {MPEG_SYNC_SEARCH_BYTES} bytes",
            escaped_url(url)
        )));
    }
    let source = rodio::Decoder::new_mp3(reader).map_err(|error| {
        AppleMusicError::new(format!(
            "decoding the stream from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
    Ok(StreamingAudio { source })
}

/// Reads the first [`MPEG_SYNC_SEARCH_BYTES`] from `reader` on a helper
/// thread, returning the reader and those bytes, or a timeout when no result
/// arrives within `timeout`.
///
/// A blocking `Read` has no deadline, and `ureq`'s streaming body must stay
/// unbounded so a live stream can play for hours. The head read therefore
/// runs on a named helper thread and the worker waits for it with a bound. A
/// read still blocked at the deadline is abandoned: that thread, and the
/// connection it holds, end when the peer sends data or closes, because a
/// blocked read cannot be cancelled. The worker is free meanwhile, so a hung
/// stream costs one idle thread instead of wedging every later command.
fn read_stream_head<R: Read + Send + 'static>(
    reader: BufferingReader<R>,
    timeout: Duration,
) -> io::Result<(BufferingReader<R>, Vec<u8>)> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let work = Box::new(move || {
        let mut reader = reader;
        let mut head = Vec::new();
        let mut chunk = [0u8; 1024];
        let result = loop {
            if head.len() >= MPEG_SYNC_SEARCH_BYTES {
                break Ok(());
            }
            match reader.read(&mut chunk) {
                Ok(0) => break Ok(()),
                Ok(read) => head.extend_from_slice(&chunk[..read]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => break Err(error),
            }
        };
        let _ = sender.send((reader, head, result));
    });
    crate::threads::spawn_named("nostalgia-stream-head", work).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("could not start the stream head reader thread: {error}"),
        )
    })?;
    match receiver.recv_timeout(timeout) {
        Ok((reader, head, Ok(()))) => Ok((reader, head)),
        Ok((_, _, Err(error))) => Err(error),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("no audio data arrived within {timeout:?}"),
        )),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::other(
            "the stream head reader thread ended without a result",
        )),
    }
}

/// How far into an open-ended body the mp3 frame-header check looks before
/// refusing, in bytes: a live mp3 stream carries a frame header (417 bytes
/// apart at 128 kbps / 44.1 kHz) within a few hundred bytes of its start.
const MPEG_SYNC_SEARCH_BYTES: usize = 4096;

/// Whether the bytes carry a plausible MPEG audio frame header: the 11 sync
/// bits, a defined MPEG version and layer, and a defined bitrate and sample
/// rate — the same shape the mp3 demuxer syncs on, checked here so a
/// non-mp3 endless body is refused instead of hunted through forever.
fn starts_with_mpeg_audio_frame(bytes: &[u8]) -> bool {
    bytes.windows(4).any(|window| {
        let (a, b, c) = (window[0], window[1], window[2]);
        a == 0xFF
            && (b & 0xE0) == 0xE0
            && (b >> 3) & 0x03 != 0x01
            && (b >> 1) & 0x03 != 0x00
            && (c >> 4) & 0x0F != 0x00
            && (c >> 4) & 0x0F != 0x0F
            && (c >> 2) & 0x03 != 0x03
    })
}

/// Sends the preview request through `agent` and checks its status, so every
/// fetch starts from a success response or a named failure.
///
/// Every failure names `url`, so a failed play's stderr report says which
/// asset did not download rather than only that a download failed. `url` is
/// escaped (see [`escaped_url`]): it is API-supplied text, and the seam's
/// `preview_url_problem` rejects only the Cc control category, so a Unicode
/// format character would otherwise reach the report raw. This is the only
/// place a request is sent, so [`fetch_audio_cached`]'s two agents — and the
/// two requests an open-ended body costs — report the same failures.
fn open_preview(
    agent: &ureq::Agent,
    url: &str,
) -> Result<ureq::http::Response<ureq::Body>, AppleMusicError> {
    let response = agent.get(url).call().map_err(|error| {
        AppleMusicError::new(format!(
            "downloading the preview from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(AppleMusicError::new(format!(
            "the preview download from {} returned HTTP {status}",
            escaped_url(url)
        )));
    }
    Ok(response)
}

/// The preview URL as a failure message carries it: debug-escaped, so a
/// Unicode format character such as the right-to-left override cannot reach
/// the terminal raw. The seam's `preview_url_problem` rejects `char::is_control`
/// characters, which is only the Cc category, so a Cf character passes it;
/// escaping here closes every failure message at the sink instead. Ordinary
/// URL text (letters, digits, punctuation) is unchanged, so a plain failure
/// still reads naturally.
fn escaped_url(url: &str) -> impl std::fmt::Display + '_ {
    url.escape_debug()
}

/// Reads a finite response body through the capped download (see
/// [`MAX_PREVIEW_BYTES`] for the wire and decoded caps), naming `url` on every
/// failure the read can raise.
fn read_capped_preview_body(body: &mut ureq::Body, url: &str) -> Result<Vec<u8>, AppleMusicError> {
    crate::http::read_capped_body(body, MAX_PREVIEW_BYTES, false).map_err(|error| {
        if matches!(error, crate::http::CappedBodyReadError::TooLong) {
            return AppleMusicError::new(format!(
                "the downloaded preview from {} is larger than the {} MiB cap",
                escaped_url(url),
                MAX_PREVIEW_BYTES / (1024 * 1024)
            ));
        }
        AppleMusicError::new(format!(
            "reading the preview from {} failed: {error}",
            escaped_url(url)
        ))
    })
}

/// Decodes an encoded preview body, recording its length for the bitrate
/// readout.
///
/// `url` names the asset the body came from, so a decode failure names it too —
/// including a replay's cached body, whose URL is the only hint at which track's
/// preview would not decode (see [`PreviewCache`]). Like [`open_preview`]'s
/// failures, the message escapes `url` with [`escaped_url`] so a Unicode
/// format character in it cannot reach the terminal raw.
fn decode_preview(url: &str, body: Arc<[u8]>) -> Result<DecodedPreview, AppleMusicError> {
    let encoded_bytes = u64::try_from(body.len()).unwrap_or(u64::MAX);
    let source = rodio::Decoder::new_mp4(Cursor::new(Arc::clone(&body))).map_err(|error| {
        AppleMusicError::new(format!(
            "decoding the preview from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
    Ok(DecodedPreview {
        source,
        encoded_bytes,
        body,
    })
}
