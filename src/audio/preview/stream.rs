//! The open-ended stream half of preview playback: the shape check that routes
//! a body to streaming, the mp3 frame-header gate, and the bounded head read
//! that keeps a stalled stream from wedging the audio worker.

use std::io::{self, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::super::buffering::BufferingReader;
use super::StreamingAudio;
use super::download::escaped_url;
use crate::music_error::AppleMusicError;

/// How long a stream's first bytes may take to arrive before the play fails.
///
/// The streaming agent bounds connecting and receiving response headers, but
/// deliberately leaves body reads unbounded so a live stream can play for
/// hours. Without a separate bound on the head read, a server that sends the
/// streaming headers and then never sends its first audio byte would block
/// the audio worker forever, queueing every later play, stop, and volume
/// command behind it. The bound matches [`super::PREVIEW_TIMEOUT`], the wait the
/// finite preview download already puts on a whole response.
pub(super) const STREAM_HEAD_TIMEOUT: Duration = Duration::from_secs(30);

/// The most stream head reads that may be in flight at once.
///
/// A head read still blocked at [`STREAM_HEAD_TIMEOUT`] cannot be cancelled:
/// its helper thread stays in `Read` until the peer sends data or closes,
/// holding the connection. A server that answers every streaming Play with
/// headers and then silence would leave one such thread and connection behind
/// per attempt, so the process would accumulate them without bound. The cap
/// makes the next streaming Play fail with a named error instead of starting
/// yet another thread; a slot is freed when an abandoned read finally ends.
const MAX_STREAM_HEAD_READERS: usize = 16;

/// The process-wide count of head-read helper threads that have not ended.
static STREAM_HEAD_READERS: AtomicUsize = AtomicUsize::new(0);

/// Whether the response's shape says its body may never end: no known length
/// (chunked, close-delimited, or hidden by transparent decompression) plus a
/// streamed-audio shape — a chunked transfer encoding, or a Shoutcast-style
/// media type (`audio/mpeg`, `audio/aacp`). Every other response — a known
/// length, a preview media type, anything unrecognizable — plays through the
/// capped download, exactly as every response did before streaming existed.
pub(super) fn streams_by_shape(response: &mut ureq::http::Response<ureq::Body>) -> bool {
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
pub(super) fn decode_streaming_audio(
    response: ureq::http::Response<ureq::Body>,
    url: &str,
) -> Result<StreamingAudio, AppleMusicError> {
    decode_streaming_audio_with_timeout(response, url, STREAM_HEAD_TIMEOUT)
}

/// [`decode_streaming_audio`] with an injectable head bound, so a test can
/// prove a stalled body returns without waiting out [`STREAM_HEAD_TIMEOUT`].
pub(in crate::audio) fn decode_streaming_audio_with_timeout(
    response: ureq::http::Response<ureq::Body>,
    url: &str,
    head_timeout: Duration,
) -> Result<StreamingAudio, AppleMusicError> {
    let reader = BufferingReader::new(response.into_body().into_reader());
    let (mut reader, head) = read_stream_head(reader, head_timeout).map_err(|error| {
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
    // The frame check consumed the bytes it inspected. Rewind to the start of
    // the stream before the decoder opens, or it would begin reading after
    // the probe and skip the first frames (an ID3 tag or Xing header, say) —
    // or, when the whole stream fits in the checked prefix, find nothing to
    // decode. The buffer already holds these bytes, so this rewind never
    // touches the network.
    reader.seek(SeekFrom::Start(0)).map_err(|error| {
        AppleMusicError::new(format!(
            "rewinding the stream from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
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
///
/// At most [`MAX_STREAM_HEAD_READERS`] reads may be outstanding, so a server
/// that stalls repeated Plays cannot accumulate threads and connections
/// forever; once the cap is spent, the next read is refused at once with an
/// [`io::ErrorKind::WouldBlock`] error naming the limit.
fn read_stream_head<R: Read + Send + 'static>(
    reader: BufferingReader<R>,
    timeout: Duration,
) -> io::Result<(BufferingReader<R>, Vec<u8>)> {
    read_stream_head_with_cap(
        reader,
        timeout,
        MAX_STREAM_HEAD_READERS,
        &STREAM_HEAD_READERS,
    )
}

/// Frees one [`STREAM_HEAD_READERS`] slot when its helper thread ends, whether
/// it returns its result, fails, or unwinds. The spawn-failure path drops the
/// closure before any thread runs, and this guard with it.
struct StreamHeadSlot(&'static AtomicUsize);

impl Drop for StreamHeadSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// [`read_stream_head`] with an injectable cap and counter, so a test can
/// drive the refusal without leaving [`MAX_STREAM_HEAD_READERS`] threads
/// blocked.
fn read_stream_head_with_cap<R: Read + Send + 'static>(
    reader: BufferingReader<R>,
    timeout: Duration,
    cap: usize,
    active: &'static AtomicUsize,
) -> io::Result<(BufferingReader<R>, Vec<u8>)> {
    if active.fetch_add(1, Ordering::SeqCst) >= cap {
        active.fetch_sub(1, Ordering::SeqCst);
        return Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            format!(
                "all {cap} stream head reads are still stalled; refusing another until one ends"
            ),
        ));
    }
    let slot = StreamHeadSlot(active);
    let (sender, receiver) = std::sync::mpsc::channel();
    let work = Box::new(move || {
        let _slot = slot;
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

#[cfg(test)]
mod tests {
    use std::io::{self, Read};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use super::starts_with_mpeg_audio_frame;
    use super::{MPEG_SYNC_SEARCH_BYTES, read_stream_head, read_stream_head_with_cap};
    use crate::audio::buffering::BufferingReader;

    /// One scripted result of a [`ScriptedReader`] read.
    enum Step {
        Bytes(Vec<u8>),
        Interrupted,
        Error(io::Error),
        Eof,
    }

    /// A `Read` that returns exactly the steps it was built with, so the head
    /// reader's retry, failure, and end-of-stream arms can be driven without a
    /// network or a live server.
    struct ScriptedReader {
        steps: std::collections::VecDeque<Step>,
        pending: Vec<u8>,
    }

    impl ScriptedReader {
        fn new(steps: Vec<Step>) -> Self {
            Self {
                steps: steps.into(),
                pending: Vec::new(),
            }
        }

        /// A source that yields `bytes` in as many reads as the caller's
        /// buffer requires, then end-of-file.
        fn bytes(bytes: &[u8]) -> Self {
            Self::new(vec![Step::Bytes(bytes.to_vec()), Step::Eof])
        }
    }

    impl Read for ScriptedReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pending.is_empty() {
                match self.steps.pop_front() {
                    Some(Step::Bytes(bytes)) => self.pending = bytes,
                    Some(Step::Interrupted) => {
                        return Err(io::Error::from(io::ErrorKind::Interrupted));
                    }
                    Some(Step::Error(error)) => return Err(error),
                    Some(Step::Eof) | None => return Ok(0),
                }
            }
            let take = self.pending.len().min(buf.len());
            buf[..take].copy_from_slice(&self.pending[..take]);
            self.pending.drain(..take);
            Ok(take)
        }
    }

    fn head_of(reader: ScriptedReader) -> io::Result<(BufferingReader<ScriptedReader>, Vec<u8>)> {
        read_stream_head(BufferingReader::new(reader), Duration::from_secs(5))
    }

    // The reader is the mp3 decoder's source, so the head must stop exactly at
    // the window the frame check inspects: one byte more would consume audio
    // the decoder can no longer read, one byte fewer would shrink the check.
    #[test]
    fn read_stream_head_reads_exactly_the_sync_search_window() {
        let data: Vec<u8> = (0..(MPEG_SYNC_SEARCH_BYTES + 512))
            .map(|offset| (offset % 251) as u8)
            .collect();
        let (mut reader, head) =
            head_of(ScriptedReader::bytes(&data)).expect("a readable stream must produce a head");

        assert_eq!(head.len(), MPEG_SYNC_SEARCH_BYTES);
        assert_eq!(head, data[..MPEG_SYNC_SEARCH_BYTES]);

        let mut rest = Vec::new();
        reader
            .read_to_end(&mut rest)
            .expect("the same reader must continue the stream");
        assert_eq!(rest, data[MPEG_SYNC_SEARCH_BYTES..]);
    }

    // A stream shorter than the search window ends before the window fills; that
    // is a whole short head for the caller's frame check to refuse, not a read
    // error and not a reason to wait for the bound.
    #[test]
    fn read_stream_head_returns_a_short_stream_at_eof() {
        let data = [0xAAu8; 100];
        let (mut reader, head) = head_of(ScriptedReader::bytes(&data))
            .expect("a stream that ends before the window is a short head, not a failure");

        assert_eq!(head, data);
        let mut rest = Vec::new();
        reader
            .read_to_end(&mut rest)
            .expect("the exhausted reader must report end-of-file");
        assert!(
            rest.is_empty(),
            "the whole stream was consumed into the head"
        );
    }

    // A signal interrupted the read before any byte arrived; the head reader
    // must retry rather than report the signal as a failed stream.
    #[test]
    fn read_stream_head_retries_an_interrupted_read() {
        let reader = ScriptedReader::new(vec![
            Step::Interrupted,
            Step::Bytes(b"abc".to_vec()),
            Step::Eof,
        ]);
        let (_, head) = head_of(reader).expect("an interrupted read must be retried");

        assert_eq!(head, b"abc");
    }

    // A failure partway through the head must surface as that failure, not as
    // the short-head success above: the two reach the user as different reports
    // (a read failure versus no mp3 frame in the first bytes).
    #[test]
    fn read_stream_head_propagates_a_mid_read_error() {
        let reader = ScriptedReader::new(vec![
            Step::Bytes(b"ab".to_vec()),
            Step::Error(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "connection reset by peer",
            )),
        ]);
        let error = match head_of(reader) {
            Ok(_) => panic!("a mid-read failure must not look like a short head"),
            Err(error) => error,
        };

        assert_eq!(error.kind(), io::ErrorKind::ConnectionReset);
        assert_eq!(error.to_string(), "connection reset by peer");
    }

    // The doc defines a plausible frame as the 11 sync bits plus a defined
    // MPEG version, layer, bitrate, and sample rate. Each undefined field on
    // its own must refuse an otherwise valid header, and the whole head is
    // scanned, so a frame after leading bytes still counts; a head shorter
    // than the four-byte header carries no frame to find.
    #[test]
    fn starts_with_mpeg_audio_frame_requires_every_defined_field() {
        let valid = [0xFFu8, 0xFB, 0x90, 0xC0];
        assert!(
            starts_with_mpeg_audio_frame(&valid),
            "a defined MPEG-1 Layer III header must read as a frame"
        );
        assert!(
            starts_with_mpeg_audio_frame(&[&[0x00, 0x00][..], &valid].concat()),
            "the scan must find a frame after leading bytes inside the head"
        );
        assert!(
            !starts_with_mpeg_audio_frame(&valid[..3]),
            "fewer than four bytes carry no frame header"
        );

        let refused: [(&str, [u8; 4]); 7] = [
            ("the 0xFF sync byte", [0xFE, 0xFB, 0x90, 0xC0]),
            ("the three sync bits", [0xFF, 0xDB, 0x90, 0xC0]),
            ("a reserved MPEG version", [0xFF, 0xEB, 0x90, 0xC0]),
            ("a reserved layer", [0xFF, 0xF9, 0x90, 0xC0]),
            ("a free bitrate", [0xFF, 0xFB, 0x00, 0xC0]),
            ("the bad bitrate index", [0xFF, 0xFB, 0xF0, 0xC0]),
            ("a reserved sample rate", [0xFF, 0xFB, 0x9C, 0xC0]),
        ];
        for (field, header) in refused {
            assert!(
                !starts_with_mpeg_audio_frame(&header),
                "{field} must not read as a defined frame: {header:02X?}"
            );
        }
    }

    // A head read that misses its bound keeps its helper thread and connection
    // until the peer sends or closes. Without a cap, a server that stalls one
    // streaming Play after another would accumulate those threads without
    // bound, so a later Play must be refused loudly rather than start another;
    // once the stalled read ends, its slot must be reusable.
    #[test]
    fn read_stream_head_refuses_another_read_when_the_cap_is_spent_on_stalls() {
        static ACTIVE: AtomicUsize = AtomicUsize::new(0);

        struct BlockedReader(mpsc::Receiver<()>);

        impl Read for BlockedReader {
            fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
                let _ = self.0.recv();
                Ok(0)
            }
        }

        let (release, blocked) = mpsc::channel();
        let error = read_stream_head_with_cap(
            BufferingReader::new(BlockedReader(blocked)),
            Duration::from_millis(10),
            1,
            &ACTIVE,
        )
        .err()
        .expect("a stalled head read must hit the bound");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);

        let (_second_release, second) = mpsc::channel();
        let error = read_stream_head_with_cap(
            BufferingReader::new(BlockedReader(second)),
            Duration::from_secs(5),
            1,
            &ACTIVE,
        )
        .err()
        .expect("a spent cap must refuse a new head read");
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
        assert_eq!(
            error.to_string(),
            "all 1 stream head reads are still stalled; refusing another until one ends"
        );

        release
            .send(())
            .expect("the stalled reader must still wait");
        let deadline = Instant::now() + Duration::from_secs(5);
        while ACTIVE.load(Ordering::SeqCst) != 0 {
            assert!(
                Instant::now() < deadline,
                "a released head read must free its slot"
            );
            std::thread::sleep(Duration::from_millis(5));
        }

        let (_, head) = read_stream_head_with_cap(
            BufferingReader::new(ScriptedReader::bytes(b"abc")),
            Duration::from_secs(5),
            1,
            &ACTIVE,
        )
        .expect("a freed slot must admit the next head read");
        assert_eq!(head, b"abc");
    }
}
