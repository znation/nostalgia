//! The streaming branch of the worker's fetch: an open-ended body — no
//! `Content-Length`, chunked, never closing — decodes as mp3 and reaches the
//! player, without the cap and without the finite agent's global bound.

use super::*;
use std::io::Write;
use std::net::SocketAddr;

/// The streaming agent's documented transport choices: no global timeout (a
/// thirty-second end-to-end bound would cut an open-ended stream mid
/// playback), bounded connect and response-header phases (a server that
/// stalls before the body cannot block the worker forever), no redirects
/// followed, status-as-error off, and no proxy so the internal-address
/// resolver always sees the target host.
#[test]
fn the_stream_agent_carries_the_documented_transport_settings() {
    let config = stream_agent().config();
    let timeouts = config.timeouts();
    assert_eq!(timeouts.global, None);
    assert_eq!(timeouts.connect, Some(PREVIEW_TIMEOUT));
    assert_eq!(timeouts.recv_response, Some(PREVIEW_TIMEOUT));
    assert_eq!(config.max_redirects(), 0);
    assert!(!config.http_status_as_error());
    assert!(
        config.proxy().is_none(),
        "the stream fetch must be direct, like the preview fetch"
    );
}

/// The injected-bound builder keeps the same shape with a short bound, so a
/// test can drive the guarded agent without waiting out `PREVIEW_TIMEOUT`.
#[test]
fn the_stream_agent_builder_takes_an_injectable_bound() {
    let agent = stream_agent_with_timeout(Duration::from_secs(2));
    let config = agent.config();
    let timeouts = config.timeouts();
    assert_eq!(timeouts.global, None);
    assert_eq!(timeouts.connect, Some(Duration::from_secs(2)));
    assert_eq!(timeouts.recv_response, Some(Duration::from_secs(2)));
}

// The stream agent carries the same internal-address guard as the preview
// agent: a hostname resolving to loopback (`localhost`) must be refused at
// resolution (`HostNotFound`) instead of connected to.
#[test]
fn the_stream_agent_refuses_a_hostname_that_resolves_to_loopback() {
    let (listener, address) = loopback_listener();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _ = read_some_request(&mut stream);
        }
    });
    let url = format!("http://localhost:{}/radio.mp3", address.port());

    let error = stream_agent()
        .get(&url)
        .call()
        .expect_err("a loopback-resolving hostname must not connect");
    assert!(
        matches!(error, ureq::Error::HostNotFound),
        "the guarded resolver must refuse the name, got: {error:?}"
    );
}

// A server that sends the streaming response headers and then stalls before
// the first audio byte must not hold the audio worker forever: the streaming
// agent deliberately leaves body reads unbounded, so the head read carries
// its own bound and the stalled play fails instead of queueing every later
// command behind a read that may never return.
#[test]
fn a_stream_that_sends_headers_then_stalls_misses_the_head_bound() {
    let (listener, address) = loopback_listener();
    let (release_sender, release) = mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _ = read_some_request(&mut stream);
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nTransfer-Encoding: chunked\r\n\r\n",
            );
            // Send no chunk and hold the connection open, so the body read
            // has nothing to return until the test releases the server.
            let _ = release.recv_timeout(Duration::from_secs(10));
        }
    });
    let url = format!("http://{address}/radio.mp3");
    let agent = stream_agent_for_tests(Duration::from_secs(2));
    let response = agent
        .get(&url)
        .call()
        .expect("the stalled server must still send its headers");

    let started = Instant::now();
    let error = decode_streaming_audio_with_timeout(response, &url, Duration::from_millis(100))
        .err()
        .expect("a stalled stream body must miss the head bound, not hang the worker");
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(5),
        "the head bound must end the wait, took {elapsed:?}"
    );
    let message = error.to_string();
    assert!(
        message.contains("reading the stream from") && message.contains(&url),
        "a stalled stream must name the read and the URL, got: {message}"
    );

    // Release the stalled connection so the abandoned head thread can finish.
    let _ = release_sender.send(());
    server.join().expect("the server thread must not panic");
}

/// A fake player that records the audio a play installs, so a test can pull
/// samples out of the appended source the way the output device would.
#[derive(Default)]
struct AppendedSource {
    appended: Arc<Mutex<Option<FetchedAudio>>>,
}

impl WorkerPlayer for AppendedSource {
    type Preview = FetchedAudio;

    fn set_volume(&self, _volume: f32) {}
    fn set_balance(&self, _balance: f32) {}
    fn position(&self) -> Duration {
        Duration::ZERO
    }
    fn seek_by(&self, _offset_secs: i64) {}
    fn seek_to(&self, _position: Duration) {}
    fn set_equalizer(&self, _equalizer: EqSnapshot) {}
    fn pause(&self) {}
    fn play(&self) {}
    fn stop(&self) {}

    fn append(&self, preview: Self::Preview) {
        *self.appended.lock().unwrap() = Some(preview);
    }
}

/// MPEG-1 Layer III mono silent frames at 128 kbps / 44.1 kHz: a four-byte
/// header (`0xFF 0xFB 0x90 0xC0`) followed by all-zero side info and main
/// data, which decode to silence. 417 bytes per frame (`144 × 128000 / 44100`,
/// no padding), so a fixture stream is just this frame repeated.
fn silent_mp3_frame() -> Vec<u8> {
    let mut frame = vec![0xFF, 0xFB, 0x90, 0xC0];
    frame.resize(417, 0);
    frame
}

/// Serves `connections` HTTP responses on one loopback listener, each an
/// open-ended chunked body carrying `body` with no `Content-Length` and no
/// terminating chunk. Each connection is read, answered, and then held open
/// for `hold`, so the body never ends on its own within the test. Returns the
/// address and how many connections arrived — one for the finite agent's
/// probe and one for the streaming re-open per play of the URL.
fn serve_open_ended_stream(
    connections: usize,
    hold: Duration,
    body: Vec<u8>,
) -> (SocketAddr, Arc<AtomicUsize>) {
    let (listener, address) = loopback_listener();
    let accepted = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&accepted);
    std::thread::spawn(move || {
        for _ in 0..connections {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            counter.fetch_add(1, Ordering::SeqCst);
            // One handler per connection, so an already-served connection held
            // open never blocks the next accept.
            let body = body.clone();
            std::thread::spawn(move || {
                let _ = read_some_request(&mut stream);
                let mut response = String::from(
                    "HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nTransfer-Encoding: chunked\r\n\r\n",
                );
                for chunk in body.chunks(8192) {
                    response.push_str(&format!("{}\r\n", chunk.len()));
                    let _ = stream.write_all(response.as_bytes());
                    let _ = stream.write_all(chunk);
                    let _ = stream.write_all(b"\r\n");
                    response.clear();
                }
                // No terminating chunk: the body never ends. Hold the
                // connection so it also does not end by closing within the
                // test.
                std::thread::sleep(hold);
            });
        }
    });
    (address, accepted)
}

/// Serves `connections` close-delimited responses — no `Content-Length` and no
/// `Transfer-Encoding`, the Shoutcast-style shape — each carrying `body` with
/// an `audio/mpeg` media type and then closing. Unlike
/// [`serve_open_ended_stream`], nothing marks the body chunked, so only the
/// media-type arm of `streams_by_shape` can route it to the streaming decode.
fn serve_close_delimited_audio(
    connections: usize,
    body: Vec<u8>,
) -> (SocketAddr, Arc<AtomicUsize>) {
    let (listener, address) = loopback_listener();
    let accepted = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&accepted);
    std::thread::spawn(move || {
        for _ in 0..connections {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            counter.fetch_add(1, Ordering::SeqCst);
            let body = body.clone();
            std::thread::spawn(move || {
                let _ = read_some_request(&mut stream);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nConnection: close\r\n\r\n",
                );
                let _ = stream.write_all(&body);
            });
        }
    });
    (address, accepted)
}

// A Shoutcast-style response carries no length and no chunked encoding: its
// body ends only when the server closes. The media type is the only sign it
// is a stream, so the `audio/mpeg` arm of `streams_by_shape` must route it to
// the streaming decode — the open-ended test below sends `Transfer-Encoding:
// chunked` as well, so it cannot tell that arm from the chunked one. The
// finite fallback would read the whole body and hand it to the preview
// decoder, returning `Decoded` rather than `Streaming`, so the variant
// assertion below is what pins the arm (the mp3 frames do decode through
// `decode_preview`, whose `audio/mp4` mime type is only a hint).
#[test]
fn a_close_delimited_audio_mpeg_body_streams_by_its_media_type() {
    let body: Vec<u8> = std::iter::repeat_n(silent_mp3_frame(), 300)
        .flatten()
        .collect();
    let (address, accepted) = serve_close_delimited_audio(2, body);
    let agent = agent_with_timeout(Duration::from_secs(2));
    let stream_agent = stream_agent_for_tests(Duration::from_secs(2));
    let url = format!("http://{address}/radio.mp3");

    let fetched = fetch_audio_cached(&PreviewCache::default(), &agent, &stream_agent, &url)
        .expect("a close-delimited audio/mpeg body must play through the streaming path");
    assert!(
        matches!(fetched, FetchedAudio::Streaming(_)),
        "the audio/mpeg media type must select the streaming decode"
    );
    assert_eq!(
        accepted.load(Ordering::SeqCst),
        2,
        "the play must probe and then stream, one connection each"
    );
}

// A length-less response that is not a stream — a preview media type, as a
// close-delimited MP4 body — must keep the capped download-and-decode from
// before streaming existed. Were the media-type check widened to any audio
// type, this body would be routed to the streaming decode instead: the probe
// response would be dropped and the body re-opened as a stream, so the error
// would come from that re-open rather than the preview decoder asserted here.
#[test]
fn a_lengthless_mp4_preview_stays_on_the_capped_download() {
    let address = serve_one_response(
        "HTTP/1.1 200 OK\r\nContent-Type: audio/mp4\r\nConnection: close\r\n\r\nJUNK",
    );
    let agent = agent_with_timeout(Duration::from_secs(5));
    let url = format!("http://{address}/preview.m4a");

    let error = fetch_audio_cached(&PreviewCache::default(), &agent, &agent, &url)
        .err()
        .expect("garbage bytes must not decode as an MP4 preview");
    let message = error.to_string();
    assert!(
        message.contains("decoding the preview from") && message.contains(&url),
        "a length-less preview must reach the finite decoder, got: {message}"
    );
}

// An open-ended body — chunked, no `Content-Length`, never closing — must
// play: the fetch takes the streaming path (the probe sees no length and
// re-opens the body through the streaming agent, two connections for one
// play), the decoded mp3 reaches the player as a source that yields real
// samples, and the install does not wait out any global bound.
#[test]
fn an_open_ended_stream_plays_through_the_worker() {
    let body: Vec<u8> = std::iter::repeat_n(silent_mp3_frame(), 300)
        .flatten()
        .collect();
    let (address, accepted) = serve_open_ended_stream(2, Duration::from_secs(30), body);
    let agent = agent_with_timeout(Duration::from_secs(2));
    let stream_agent = stream_agent_for_tests(Duration::from_secs(2));
    let url = format!("http://{address}/radio.mp3");
    let cache = PreviewCache::default();

    let (sender, receiver) = mpsc::channel();
    let appended = Arc::new(Mutex::new(None));
    let installed = Arc::clone(&appended);
    let started = Instant::now();
    let worker = std::thread::spawn(move || {
        serve_commands(
            receiver,
            move || AppendedSource {
                appended: Arc::clone(&appended),
            },
            move |url| fetch_audio_cached(&cache, &agent, &stream_agent, url),
        );
    });

    sender.send(Command::Play(url.clone())).unwrap();
    drop(sender);
    worker.join().expect("the worker thread must not panic");
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "an open-ended stream must install without waiting out a bound, took {:?}",
        started.elapsed()
    );

    // One play, two connections: the bounded agent's probe (dropped unread)
    // and the streaming re-open. Anything else — a capped read of the probe
    // body, a third connection — is not the documented branch.
    assert_eq!(
        accepted.load(Ordering::SeqCst),
        2,
        "the play must probe and then stream, one connection each"
    );

    let appended = installed
        .lock()
        .unwrap()
        .take()
        .expect("the play must install the stream");
    let FetchedAudio::Streaming(mut stream) = appended else {
        panic!("a body without a Content-Length must play through the streaming path");
    };
    assert_eq!(stream.source.sample_rate().get(), 44_100);
    assert_eq!(stream.source.channels().get(), 1);
    let samples: Vec<f32> = std::iter::from_fn(|| stream.source.next())
        .take(1152)
        .collect();
    assert_eq!(
        samples.len(),
        1152,
        "the stream must decode a whole mp3 frame"
    );
    assert!(
        samples.iter().all(|sample| *sample == 0.0),
        "the silent fixture must decode to silence, got {:?}",
        &samples[..samples.len().min(8)]
    );
}

// A streamed body is never cached: the replay cache holds decoded finite
// bodies keyed by URL, and a stream has no end to store, so a second play of
// the same stream URL fetches it again — two more connections.
#[test]
fn a_streamed_url_is_never_cached() {
    let body: Vec<u8> = std::iter::repeat_n(silent_mp3_frame(), 300)
        .flatten()
        .collect();
    let (address, accepted) = serve_open_ended_stream(4, Duration::from_secs(10), body);
    let agent = agent_with_timeout(Duration::from_secs(2));
    let stream_agent = stream_agent_for_tests(Duration::from_secs(2));
    let url = format!("http://{address}/radio.mp3");
    let cache = PreviewCache::default();

    let (sender, receiver) = mpsc::channel();
    let appended = Arc::new(Mutex::new(None));
    let installed = Arc::clone(&appended);
    let worker = std::thread::spawn(move || {
        serve_commands(
            receiver,
            move || AppendedSource {
                appended: Arc::clone(&appended),
            },
            move |url| fetch_audio_cached(&cache, &agent, &stream_agent, url),
        );
    });

    sender.send(Command::Play(url.clone())).unwrap();
    // A query blocks until the worker has handled every earlier command, so
    // its reply says the first play is installed before the second is sent.
    let (spectrum_reply, spectrum_replies) = mpsc::channel();
    sender.send(Command::Spectrum(spectrum_reply)).unwrap();
    spectrum_replies
        .recv()
        .expect("the worker must answer after the first play");

    sender.send(Command::Play(url.clone())).unwrap();
    drop(sender);
    worker.join().expect("the worker thread must not panic");

    assert!(
        installed.lock().unwrap().is_some(),
        "the second play must install the stream again"
    );
    assert_eq!(
        accepted.load(Ordering::SeqCst),
        4,
        "each play must fetch the stream again: a probe and a streaming re-open"
    );
}

// A streamed body that is not mp3 has no end for the mp3 demuxer to sync on,
// so the frame-header gate must refuse it after the bounded head read instead
// of opening the decoder on an endless body it would hunt through forever.
#[test]
fn a_stream_without_an_mp3_frame_is_refused_before_the_decoder_opens() {
    let body: Vec<u8> = b"this is not an mp3 stream\n".repeat(400);
    assert!(
        body.len() > 4096,
        "the fixture must fill the whole head window the gate inspects"
    );
    let (address, _accepted) = serve_close_delimited_audio(1, body);
    let agent = agent_with_timeout(Duration::from_secs(2));
    let url = format!("http://{address}/radio.mp3");
    let response = agent
        .get(&url)
        .call()
        .expect("the test server must answer the stream request");

    let error = decode_streaming_audio_with_timeout(response, &url, Duration::from_secs(2))
        .err()
        .expect("a head with no mp3 frame must be refused");

    let message = error.to_string();
    assert!(
        message.contains("no mp3 frame") && message.contains(&url),
        "a non-mp3 stream must name the missing frame and the URL, got: {message}"
    );
}

// The frame-header check reads the stream's first bytes before the decoder is
// built, so the decoder must be rewound to the first frame before it opens.
// A stream whose frames all sit inside the checked prefix would otherwise
// start decoding at the prefix's end, after the audio (and after an ID3 or
// Xing tag), and fail or lose its opening. This body carries two frames and
// then zero filler; a decoder left at the end of the 4 KiB probe sees no
// frame at all and cannot open the stream.
#[test]
fn a_stream_decodes_from_its_first_frame_after_the_frame_check() {
    let mut body = silent_mp3_frame();
    body.extend_from_slice(&silent_mp3_frame());
    body.resize(8192, 0);
    let (address, accepted) = serve_open_ended_stream(2, Duration::from_secs(0), body);
    let agent = agent_with_timeout(Duration::from_secs(2));
    let stream_agent = stream_agent_for_tests(Duration::from_secs(2));
    let url = format!("http://{address}/radio.mp3");

    let FetchedAudio::Streaming(stream) =
        fetch_audio_cached(&PreviewCache::default(), &agent, &stream_agent, &url)
            .expect("the stream's opening frames must decode")
    else {
        panic!("a body without a Content-Length must play through the streaming path");
    };
    assert_eq!(
        accepted.load(Ordering::SeqCst),
        2,
        "the fetch must probe and then stream, one connection each"
    );
    assert_eq!(stream.source.sample_rate().get(), 44_100);

    // Route the decoded stream through the production append path too: a
    // streamed append must load the player while reporting no format and no
    // length, and its samples must reach the queue.
    let (player, mut queue) = RodioPlayer::without_device(Arc::new(SpectrumMeter::default()));
    player.append(FetchedAudio::Streaming(stream));
    assert_eq!(player.playback_format(), None, "a stream reports no format");
    assert_eq!(player.duration(), None, "a stream reports no length");
    assert!(
        !player.is_finished(),
        "a freshly appended stream has not finished"
    );
    let samples: Vec<f32> = queue.by_ref().take(1152).collect();
    assert_eq!(
        samples.len(),
        1152,
        "the decoder must use the frames before the probe's end"
    );
}
