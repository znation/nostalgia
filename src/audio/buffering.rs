//! The forward-buffering `Read + Seek` adapter that lets a non-seekable
//! network stream stand in for the decoder's required seekable source.

use std::io::{Read, Seek, SeekFrom};

/// The most bytes the adapter retains for a stream: past this, the oldest
/// already-consumed bytes are dropped so a live body cannot grow the process.
const MAX_BUFFERED_STREAM_BYTES: usize = 1024 * 1024;

/// How much of the newest data stays seekable when the buffer crosses
/// [`MAX_BUFFERED_STREAM_BYTES`]. Trimming to well below the cap in one pass
/// amortizes the copy that `Vec::drain` performs instead of moving the whole
/// window on every read.
const RETAINED_STREAM_WINDOW_BYTES: usize = MAX_BUFFERED_STREAM_BYTES / 2;

/// A reader that keeps a bounded window of the bytes it has handed out, so a
/// seek into that window succeeds without touching the source again.
///
/// `rodio::Decoder` is generic over `Read + Seek`, and its format probe seeks
/// back over the bytes it reads at open, so a bare response reader cannot be
/// a decoder source. This adapter wraps one: `Read` pulls from `inner` and
/// appends what arrives to an in-memory buffer, and `Seek` resolves only
/// within the retained window — a target before the window, past the bytes
/// read, or relative to the end is refused without reading `inner` again.
///
/// A live radio body may be read for hours, so the buffer cannot keep every
/// byte it has played. Once it crosses [`MAX_BUFFERED_STREAM_BYTES`] the
/// oldest already-consumed bytes are dropped, leaving the newest
/// [`RETAINED_STREAM_WINDOW_BYTES`] seekable; the decoder only seeks back over
/// its format probe at open, which happens before that cap is reached.
/// `SeekFrom::End` and beyond-window seeks stay refused so nothing ever asks
/// the adapter for a position it cannot answer from what it has.
pub(in crate::audio) struct BufferingReader<R> {
    inner: R,
    /// The retained bytes read from `inner`, in arrival order.
    buffer: Vec<u8>,
    /// The absolute stream offset of `buffer[0]`; bytes before it were read
    /// and then dropped to keep the buffer bounded.
    base: u64,
    /// The logical cursor into `buffer`; reads ahead of it append to `buffer`.
    pos: usize,
    /// Whether `inner` has reported end-of-source, so reads at the end answer
    /// from this flag instead of reading `inner` again.
    eof: bool,
}

impl<R> BufferingReader<R> {
    /// Wraps `inner`, starting with nothing buffered.
    pub(in crate::audio) fn new(inner: R) -> Self {
        Self {
            inner,
            buffer: Vec::new(),
            base: 0,
            pos: 0,
            eof: false,
        }
    }

    /// Drops the oldest consumed bytes once the buffer crosses its cap,
    /// keeping the newest window. Only a fresh read from `inner` calls this,
    /// and it leaves the cursor at the buffer's end, so no unread byte is
    /// ever dropped.
    fn trim_to_window(&mut self) {
        if self.buffer.len() <= MAX_BUFFERED_STREAM_BYTES {
            return;
        }
        let drop = self.buffer.len() - RETAINED_STREAM_WINDOW_BYTES;
        debug_assert!(drop <= self.pos, "only consumed bytes may be dropped");
        self.buffer.drain(..drop);
        self.pos -= drop;
        self.base += drop as u64;
    }
}

impl<R: Read> Read for BufferingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        // Serve the cursor's span from the buffer first; only a cursor at the
        // end reaches `inner`, and what it returns is buffered for later
        // seeks. An EOF read leaves the buffer and cursor alone, so repeated
        // reads at the end keep reporting end-of-source.
        if self.pos < self.buffer.len() {
            let available = self.buffer.len() - self.pos;
            let take = available.min(buf.len());
            buf[..take].copy_from_slice(&self.buffer[self.pos..self.pos + take]);
            self.pos += take;
            return Ok(take);
        }
        if self.eof {
            return Ok(0);
        }
        let read = self.inner.read(buf)?;
        self.eof = read == 0;
        self.buffer.extend_from_slice(&buf[..read]);
        self.pos += read;
        self.trim_to_window();
        Ok(read)
    }
}

impl<R> Seek for BufferingReader<R> {
    fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
        let current = u64::try_from(self.pos)
            .unwrap_or(u64::MAX)
            .saturating_add(self.base);
        let target = match position {
            SeekFrom::Start(offset) => Some(i128::from(offset)),
            SeekFrom::Current(offset) => Some(i128::from(current) + i128::from(offset)),
            // A stream has no known end, so there is no end-relative position
            // to resolve.
            SeekFrom::End(_) => None,
        };
        let start = i128::from(self.base);
        let end = start + i128::from(u64::try_from(self.buffer.len()).unwrap_or(u64::MAX));
        match target {
            Some(target) if target >= start && target <= end => {
                let target = target as u64;
                self.pos = (target - self.base) as usize;
                Ok(target)
            }
            _ => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "cannot seek outside the retained bytes",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// A reader that answers `data` once and then counts how often it is read
    /// again, so a test can assert a seek was resolved from the buffer rather
    /// than by reading the source a second time.
    struct CountingReader {
        data: Cursor<Vec<u8>>,
        reads: std::cell::Cell<usize>,
    }

    impl CountingReader {
        fn new(data: &[u8]) -> Self {
            Self {
                data: Cursor::new(data.to_vec()),
                reads: std::cell::Cell::new(0),
            }
        }

        fn reads(&self) -> usize {
            self.reads.get()
        }
    }

    impl Read for CountingReader {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.reads.set(self.reads.get() + 1);
            self.data.read(buf)
        }
    }

    #[test]
    fn a_read_serves_new_bytes_and_then_the_buffer_without_rereading() {
        let counting = CountingReader::new(b"abcd");
        let mut reader = BufferingReader::new(counting);

        let mut out = [0u8; 3];
        assert_eq!(reader.read(&mut out).unwrap(), 3);
        assert_eq!(&out, b"abc");

        // The cursor sits at the buffer's end, so the next read pulls the
        // one remaining source byte — and buffers it for later seeks.
        let mut out = [0u8; 3];
        assert_eq!(reader.read(&mut out).unwrap(), 1);
        assert_eq!(&out[..1], b"d");
        assert_eq!(
            reader.inner.reads(),
            2,
            "one source read per new-byte request"
        );

        // Past the buffered end the source reports EOF, and stays there: the
        // second read at the end answers from the remembered EOF without
        // reading the source again.
        let mut out = [0u8; 4];
        assert_eq!(reader.read(&mut out).unwrap(), 0);
        assert_eq!(reader.read(&mut out).unwrap(), 0);
        assert_eq!(reader.inner.reads(), 3, "EOF comes from the source once");
    }

    #[test]
    fn a_seek_into_the_read_bytes_rereads_from_the_buffer() {
        let counting = CountingReader::new(b"abcd");
        let mut reader = BufferingReader::new(counting);
        let mut out = [0u8; 4];
        reader.read_exact(&mut out).unwrap();

        reader.seek(SeekFrom::Start(1)).unwrap();
        let mut out = [0u8; 3];
        reader.read_exact(&mut out).unwrap();
        assert_eq!(&out, b"bcd");

        reader.seek(SeekFrom::Current(-3)).unwrap();
        let mut out = [0u8; 3];
        reader.read_exact(&mut out).unwrap();
        assert_eq!(&out, b"bcd");

        let counting = reader.inner;
        assert_eq!(counting.reads(), 1, "rewinds are served from the buffer");
    }

    #[test]
    fn a_long_stream_drops_old_bytes_so_the_buffer_stays_bounded() {
        // An endless source: before the bound, every read below appends
        // another chunk and nothing is ever released.
        let mut reader = BufferingReader::new(std::io::repeat(0xAA));
        let mut chunk = [0u8; 64 * 1024];
        let mut total = 0usize;
        let target = MAX_BUFFERED_STREAM_BYTES * 3;
        while total < target {
            let read = reader.read(&mut chunk).unwrap();
            assert!(read > 0);
            total += read;
        }

        assert!(
            reader.buffer.len() <= MAX_BUFFERED_STREAM_BYTES,
            "a stream of {total} bytes kept {} buffered",
            reader.buffer.len()
        );

        // The newest bytes stay readable and seekable within the window.
        reader.seek(SeekFrom::Current(-1)).unwrap();
        let mut last = [0u8; 1];
        reader.read_exact(&mut last).unwrap();
        assert_eq!(last[0], 0xAA);

        // A seek to the dropped prefix is refused rather than answered from
        // bytes the adapter no longer holds.
        let error = reader
            .seek(SeekFrom::Start(0))
            .expect_err("bytes dropped from the front must not be seekable");
        assert!(matches!(error.kind(), std::io::ErrorKind::Unsupported));
    }

    #[test]
    fn a_seek_past_the_read_bytes_is_refused_without_reading_the_source() {
        let counting = CountingReader::new(b"abc");
        let mut reader = BufferingReader::new(counting);
        let mut out = [0u8; 1];
        reader.read_exact(&mut out).unwrap();

        let error = reader
            .seek(SeekFrom::Start(2))
            .expect_err("a seek past the buffered bytes must be refused");
        assert!(matches!(error.kind(), std::io::ErrorKind::Unsupported));

        let error = reader
            .seek(SeekFrom::Current(5))
            .expect_err("a seek ahead of the buffered bytes must be refused");
        assert!(matches!(error.kind(), std::io::ErrorKind::Unsupported));

        let error = reader
            .seek(SeekFrom::End(-1))
            .expect_err("an end-relative seek must be refused on a stream");
        assert!(matches!(error.kind(), std::io::ErrorKind::Unsupported));

        assert_eq!(
            reader.inner.reads(),
            1,
            "a refused seek must not read the source again"
        );
        // The refused seeks left the cursor alone, so the next read continues
        // from byte two of the buffer.
        reader.read_exact(&mut out).unwrap();
        assert_eq!(out[0], b'b');
    }

    #[test]
    fn an_empty_read_answers_zero_without_touching_the_source_or_eof() {
        let counting = CountingReader::new(b"abcd");
        let mut reader = BufferingReader::new(counting);

        let mut empty = [];
        assert_eq!(reader.read(&mut empty).unwrap(), 0);
        assert_eq!(
            reader.inner.reads(),
            0,
            "an empty read must not read the source"
        );
        // A zero-length read is not end-of-source: pretending it is would
        // make every later read report EOF with the stream untouched.
        assert!(!reader.eof, "an empty read must not claim end-of-source");
        assert!(reader.buffer.is_empty());
        assert_eq!(reader.pos, 0);

        let mut out = [0u8; 2];
        assert_eq!(reader.read(&mut out).unwrap(), 2);
        assert_eq!(&out, b"ab");
    }
}
