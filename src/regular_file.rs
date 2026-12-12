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
pub(crate) fn read_bounded(
    reader: impl Read,
    reported_len: u64,
    cap: u64,
    oversized: impl Fn() -> io::Error,
) -> io::Result<Vec<u8>> {
    if reported_len > cap {
        return Err(oversized());
    }
    let mut bytes = Vec::new();
    reader.take(cap.saturating_add(1)).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > cap {
        return Err(oversized());
    }
    Ok(bytes)
}
