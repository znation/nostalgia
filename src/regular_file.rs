//! Opening a file that another account could have swapped for a FIFO or a
//! device before the caller reads it, and bounding that read.
//!
//! The settings file, the browse cache, and a skin pack are all read on a
//! thread that must not hang: the open is nonblocking on Unix, so a path that
//! names a FIFO cannot wait for a writer, and the metadata comes from the
//! opened handle, so it describes the file that will actually be read rather
//! than a path that changed after it was checked. [`read_bounded`] then caps
//! the read against the caller's own limit.

use std::fs::{File, Metadata};
use std::io::{self, Read};
use std::path::Path;

/// Open `path` for reading and return the file with metadata taken from that
/// opened handle.
///
/// On Unix the open is nonblocking, so a FIFO at `path` cannot block waiting
/// for a writer even if the path or a symlink changes between naming and
/// opening. A path that is not a regular file is rejected with
/// [`io::ErrorKind::InvalidInput`] carrying `not_regular`, which names the
/// caller's kind of file for its report.
pub(crate) fn open_regular_file(path: &Path, not_regular: &str) -> io::Result<(File, Metadata)> {
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, not_regular));
    }
    Ok((file, metadata))
}

/// Read at most `cap` bytes from `reader`, using `reported_len` only as a
/// cheap early refusal.
///
/// The length check and the bounded read both enforce the cap, so a file whose
/// reported length is unreliable (a device may report zero) is still bounded,
/// and at most `cap + 1` bytes are ever buffered. A file over the cap is
/// refused with the error `oversized` builds, which names the caller's own cap.
///
/// `oversized` receives the length the file reported when the early refusal
/// read it, so the caller's report can name the offending size; the
/// bounded-read refusal passes `None`, because the read stopped one byte past
/// the cap and the file's real length is not known.
pub(crate) fn read_bounded(
    reader: impl Read,
    reported_len: u64,
    cap: u64,
    oversized: impl FnOnce(Option<u64>) -> io::Error,
) -> io::Result<Vec<u8>> {
    if reported_len > cap {
        return Err(oversized(Some(reported_len)));
    }
    let mut bytes = Vec::new();
    reader.take(cap.saturating_add(1)).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > cap {
        return Err(oversized(None));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    fn scratch_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is after the epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "nostalgia-regular-file-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("the scratch directory is creatable");
        root
    }

    /// A reader that records whether anything tried to read it and always
    /// fails, so a read the caller should never issue is visible.
    struct NeverRead {
        attempted: Arc<AtomicBool>,
    }

    impl Read for NeverRead {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            self.attempted.store(true, Ordering::SeqCst);
            Err(io::Error::other(
                "read_bounded read past the length refusal",
            ))
        }
    }

    /// A reader that yields `bytes`, then fails with `cause`, so a read error
    /// after partial data exercises the read loop's propagation.
    struct BytesThenError {
        bytes: Vec<u8>,
        position: usize,
        cause: String,
    }

    impl Read for BytesThenError {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.position == self.bytes.len() {
                return Err(io::Error::other(self.cause.clone()));
            }
            let remaining = &self.bytes[self.position..];
            let taken = remaining.len().min(buffer.len());
            buffer[..taken].copy_from_slice(&remaining[..taken]);
            self.position += taken;
            Ok(taken)
        }
    }

    // A regular file opens, and the handle and metadata returned describe the
    // bytes the caller will read: the metadata comes from the opened handle,
    // so its length is that file's own.
    #[test]
    fn open_regular_file_returns_the_opened_file_and_its_metadata() {
        let root = scratch_dir("regular");
        let path = root.join("browse-cache.json");
        let written = "{\"artists\": []}";
        std::fs::write(&path, written).expect("the fixture is writable");

        let (mut file, metadata) =
            open_regular_file(&path, "not expected").expect("a regular file opens");

        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .expect("the returned handle reads the file");
        assert_eq!(contents, written);
        assert!(metadata.is_file());
        assert_eq!(metadata.len(), written.len() as u64);
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }

    // A path that names a directory is not a regular file, and the refusal
    // carries the caller's own text so each surface (settings, cache, skin)
    // keeps the wording its report promises.
    #[test]
    fn open_regular_file_refuses_a_directory_with_the_callers_message() {
        let root = scratch_dir("directory");
        let path = root.join("settings.ini");
        std::fs::create_dir(&path).expect("the fixture directory is creatable");

        let error = open_regular_file(&path, "the cache path is not a regular file")
            .expect_err("a directory must be refused");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(
            error.to_string(),
            "the cache path is not a regular file",
            "the refusal must carry the caller's wording"
        );
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }

    // A missing path is an open failure, not a non-regular refusal: the
    // settings loader treats a missing file as a first run while a refused
    // type is unreadable, so the kinds must stay distinct.
    #[test]
    fn open_regular_file_propagates_a_missing_path() {
        let root = scratch_dir("missing");
        let path = root.join("absent.json");

        let error = open_regular_file(&path, "the cache path is not a regular file")
            .expect_err("a missing path must not open");

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&root).expect("the scratch directory is removable");
    }

    // A reported length over the cap is refused before the reader is touched,
    // so a device that overstates its size costs no read and the error is the
    // caller's own oversized report, not a generic read failure. The report
    // receives the reported length, so it can name the size it refused.
    #[test]
    fn read_bounded_refuses_a_reported_length_over_the_cap_without_reading() {
        let attempted = Arc::new(AtomicBool::new(false));
        let oversized_calls = Arc::new(AtomicUsize::new(0));
        let reader = NeverRead {
            attempted: Arc::clone(&attempted),
        };
        let calls = Arc::clone(&oversized_calls);
        let observed = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&observed);

        let error = read_bounded(reader, 5, 4, move |reported| {
            calls.fetch_add(1, Ordering::SeqCst);
            seen.store(
                usize::try_from(reported.expect("the early refusal knows the length"))
                    .expect("the length fits a usize"),
                Ordering::SeqCst,
            );
            io::Error::new(io::ErrorKind::InvalidData, "cache has more than 4 bytes")
        })
        .expect_err("a reported length over the cap must be refused");

        assert!(
            !attempted.load(Ordering::SeqCst),
            "the reader must not be read"
        );
        assert_eq!(oversized_calls.load(Ordering::SeqCst), 1);
        assert_eq!(observed.load(Ordering::SeqCst), 5);
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "cache has more than 4 bytes");
    }

    // When the reported length looks usable but the read finds more data, the
    // real size is unknown (the read stopped one byte past the cap), so the
    // report must not be handed a number it could misstate.
    #[test]
    fn read_bounded_reports_no_observed_length_when_the_read_finds_the_overflow() {
        let error = read_bounded(io::Cursor::new(vec![b'x'; 5]), 0, 4, |reported| {
            assert_eq!(
                reported, None,
                "the read refusal knows only that the cap passed"
            );
            io::Error::new(io::ErrorKind::InvalidData, "cache has more than 4 bytes")
        })
        .expect_err("a file over the cap must be refused even when its length understated it");

        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    // The cap is inclusive: a reported length equal to it is read whole, and
    // a shorter file beneath the cap reads to end of file.
    #[test]
    fn read_bounded_reads_up_to_the_cap_whole() {
        let at_cap = read_bounded(io::Cursor::new(vec![b'a'; 4]), 4, 4, |_| {
            io::Error::new(io::ErrorKind::InvalidData, "unexpected refusal")
        })
        .expect("a file exactly at the cap is allowed");
        assert_eq!(at_cap, vec![b'a'; 4]);

        let short = read_bounded(io::Cursor::new(vec![b'b'; 2]), 2, 4, |_| {
            io::Error::new(io::ErrorKind::InvalidData, "unexpected refusal")
        })
        .expect("a file under the cap is allowed");
        assert_eq!(short, vec![b'b'; 2]);
    }

    // A read that fails after returning some bytes is reported as that error,
    // not as a short or truncated success, so the caller can tell an
    // unreadable file from a smaller one.
    #[test]
    fn read_bounded_propagates_a_read_error() {
        let reader = BytesThenError {
            bytes: b"ab".to_vec(),
            position: 0,
            cause: "disk failure".to_string(),
        };

        let error = read_bounded(reader, 0, 8, |_| {
            io::Error::new(io::ErrorKind::InvalidData, "unexpected refusal")
        })
        .expect_err("a failing read must not look like a complete one");

        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert_eq!(error.to_string(), "disk failure");
    }
}
