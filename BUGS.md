# Bugs

Known bugs, found by any loop or the review gate. Each bug: symptom, how to
reproduce, suspected cause. Move fixed bugs to Fixed.

Each fix records its **Validation gap** in its Fixed entry. When that gap is
`unclear-invariant`, the reconstructed guarantee belongs in `docs/invariants.md`
(see its "How to use" note) as a named section with its enforcing code and tests,
not only in the Fixed entry.

## Open

The reference-comparison pass of 2026-10-29 captured the running app under
X11/Xwayland at 1:1 scale (`WINIT_X11_SCALE_FACTOR=1`, so the default 1024×768
window's pixels are logical pixels) and sampled it against the ground-truth
captures in `winamp-screenshots/`. Its entries name the app pixel, the reference
file and pixel, and the measured values on both sides; reference sample coordinates
in `winamp-screenshots/winamp-2.x-stack.png` are relative to that file: its main
window occupies y 0..115, the equalizer y 116..231, and the playlist y 232..347.
All eight entries from that pass are in Fixed, so this preamble describes no entry
now open here.

### Streamed audio grows the forward buffer without bound until the player runs out of memory (found by the security role 2026-12-11)

**Symptom.** Playing an open-ended preview URL — the Play URL panel, or an API-supplied
`preview_url` whose response is chunked or typed `audio/mpeg`/`audio/aacp` — keeps every byte it
has read in memory. A long radio stream, or a hostile server that never stops sending, grows the
process RSS for as long as the stream lasts and ends in an OOM kill instead of a reported error.

**Source, sink, and path.** The untrusted source is the preview URL and the response body. The URL
is API-supplied (or typed into Play URL), and `ensure_preview_url_is_valid` /
`preview_url_problem` check only scheme, host, and control characters; the body's length and shape belong to the server.
`fetch_audio_cached` in `src/audio/preview.rs` chooses the streaming branch when `streams_by_shape`
sees no known length plus a streamed-audio shape, and `decode_streaming_audio` wraps the response
body in `BufferingReader` from `src/audio/buffering.rs`. That adapter's `Read::read` appends every
byte handed out to `self.buffer` (`self.buffer.extend_from_slice(&buf[..read])`) and never drops
any, because `Seek` must answer from the bytes already read. The streaming agent deliberately has
no global body timeout (`stream_agent` in the same file), so nothing else stops the growth. The
finite download path is capped at `MAX_PREVIEW_BYTES`; the streaming path has no corresponding
bound on the retained buffer.

**Reproduction.** A chunked `audio/mpeg` response that keeps sending valid MPEG frames is enough;
leave it playing and watch the process RSS rise with the bytes received. A unit-level reproduction
is `BufferingReader::new(std::io::repeat(...))` read in a loop: the private buffer's length equals
the total bytes read and never stops growing. The existing streaming tests cover only short bodies.

**Expected.** Memory should stay bounded while a stream plays: stop retaining bytes once the
decoder no longer needs them (a bounded window for the format probe), spill the retained bytes to
disk, or cap the retained buffer and end the stream with a reported failure. Any of those has to
preserve the documented seek-within-read-bytes behavior or deliberately narrow it for streams.

**Suspected cause / missing check.** `BufferingReader` has no `MAX_STREAM_BUFFER_BYTES` and never
discards consumed bytes; the streaming branch intentionally omits the finite-preview cap, but its
comment assumes the only cost is memory retained for the stream's life. Choose the policy (bounded
window, spill, or a hard cap) and enforce it in the adapter/worker, with a test that reads far more
than the bound.

## Fixed
