//! The forward-buffering `Read + Seek` adapter that lets a non-seekable
//! network stream stand in for the decoder's required seekable source.

use std::io::{Read, Seek, SeekFrom};

/// A reader that keeps every byte it has handed out, so seeks into the bytes
/// already read succeed without touching the source again.
///
/// `rodio::Decoder` is generic over `Read + Seek`, and its format probe seeks
/// back over the bytes it reads at open, so a bare response reader cannot be
/// a decoder source. This adapter wraps one: `Read` pulls from `inner` and
/// appends what arrives to an in-memory buffer, and `Seek` resolves only
/// within the already-read bytes — a seek past them is refused without
/// reading `inner` again, and `SeekFrom::End` is refused outright because a
/// stream has no known end.
///
/// The buffer grows with the stream: a live radio body read for hours keeps
/// everything it played in memory. That is the price of exposing a stream
/// through the seekable-source seam; `SeekFrom::End` and beyond-buffer seeks
/// stay refused so nothing ever asks the adapter for a position it cannot
/// answer from what it has.
pub(in crate::audio) struct BufferingReader<R> {
    inner: R,
    /// Every byte read from `inner`, in arrival order.
    buffer: Vec<u8>,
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
            pos: 0,
            eof: false,
        }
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
        Ok(read)
    }
}

impl<R> Seek for BufferingReader<R> {
    fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
        let target = match position {
            SeekFrom::Start(offset) => Some(i128::from(offset)),
            SeekFrom::Current(offset) => {
                let pos = u64::try_from(self.pos).unwrap_or(u64::MAX);
                Some(i128::from(pos) + i128::from(offset))
            }
            // A stream has no known end, so there is no end-relative position
            // to resolve.
            SeekFrom::End(_) => None,
        };
        let buffered = u64::try_from(self.buffer.len()).unwrap_or(u64::MAX);
        match target {
            Some(target) if target >= 0 && target <= i128::from(buffered) => {
                let target = target as u64;
                self.pos = target as usize;
                Ok(target)
            }
            _ => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "cannot seek past the bytes already read",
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
}
