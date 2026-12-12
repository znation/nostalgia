//! Opening a file that another account could have swapped for a FIFO or a
//! device before the caller reads it.
//!
//! The settings file, the browse cache, and a skin pack are all read on a
//! thread that must not hang: the open is nonblocking on Unix, so a path that
//! names a FIFO cannot wait for a writer, and the metadata comes from the
//! opened handle, so it describes the file that will actually be read rather
//! than a path that changed after it was checked.

use std::fs::{File, Metadata};
use std::io;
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
