//! The stderr diagnostics for a cache update or read that was skipped.

use std::io;
use std::path::Path;

use crate::report_text::report_path;

/// The diagnostic for a cache update that could not take the cross-process
/// lock: names the file, the level whose rows were being written, the OS
/// error, and what the skip costs, so a cache that stops refreshing while
/// another player holds the lock is diagnosable.
pub(super) fn cache_lock_failure_report(path: &Path, level: &str, error: &io::Error) -> String {
    format!(
        "could not lock the offline browse cache at {}: {error}; the {level} rows were not \
         cached, so a later failed fetch of that level may show older rows (close any other \
         player using the same settings directory, or check that the cache directory is \
         writable, then try again)",
        report_path(path)
    )
}

/// The diagnostic for a cache update whose rows could not be serialized:
/// names the level and the serializer's cause, and what the skip costs, so a
/// cache that stops refreshing says why even though the cache file itself was
/// never touched. Serialization happens before any cache path is read or
/// written, so there is no path to name.
pub(super) fn cache_serialize_failure_report(level: &str, error: &serde_json::Error) -> String {
    format!(
        "could not serialize the {level} rows for the offline browse cache: {error}; the {level} \
         rows were not cached, so a later failed fetch of that level may show older rows"
    )
}

/// The diagnostic for a cache update that failed for any reason other than a
/// link guard: names the file, the level whose rows were being written, the
/// OS error, what the failure costs — that level's rows may still be the older
/// cached ones — and where to look, so a cache that silently stops refreshing
/// is diagnosable.
pub(super) fn cache_write_failure_report(path: &Path, level: &str, error: &io::Error) -> String {
    format!(
        "could not update the offline browse cache at {}: {error}; the {level} rows may not \
         have been cached, so a later failed fetch of that level may show older rows (check that \
         the cache file and its directory are writable and that the disk has space)",
        report_path(path)
    )
}

/// The diagnostic for a cache write job that panicked: names the file and says
/// the writer continues with the jobs queued behind it, so the contained panic
/// is not mistaken for a dead cache writer. The panic itself already reached
/// stderr through the panic hook.
pub(super) fn cache_write_panic_report(path: &Path) -> String {
    format!(
        "the offline browse cache writer caught a panic while updating {}; the update may not \
         have been cached, the writer continues with the jobs queued behind it, and the next \
         update re-reads the cache file",
        report_path(path)
    )
}

/// The diagnostic for a cache clear job that panicked: names the file and says
/// the writer continues with the jobs queued behind it. Cached reads stay off
/// because the empty file was not published, so the previous account's rows
/// cannot be served; the panic itself already reached stderr through the panic
/// hook.
pub(super) fn cache_clear_panic_report(path: &Path) -> String {
    format!(
        "the offline browse cache writer caught a panic while clearing {}; the previous \
         account's rows may still be on disk, so cached reads stay off, and the writer continues \
         with the jobs queued behind it",
        report_path(path)
    )
}

/// The diagnostic for a cache update skipped because the existing file could
/// not be read at all: names the file, the level whose rows were being
/// written, the OS error, and what the skip preserves — the file is left
/// unchanged, so the levels it still holds are not dropped — and the recovery,
/// so a cache that stops updating because of one bad file is diagnosable.
pub(super) fn cache_read_failure_report(path: &Path, level: &str, error: &io::Error) -> String {
    format!(
        "could not read the offline browse cache at {} before updating it: {error}; the {level} \
         rows were not cached and the cache file was left unchanged, so the levels it already \
         holds are not dropped (check that the cache file is readable, or remove it to rebuild \
         the cache)",
        report_path(path)
    )
}

/// The diagnostic for a cache update whose merged text would exceed the read
/// cap: names the file, the level whose rows were being written, the size it
/// would have reached, the cap, and what the skip costs. Publishing a file
/// over the cap would make every level unreadable, so the previous file is
/// left in place instead; the report says which level was not cached.
pub(super) fn cache_oversized_write_report(
    path: &Path,
    level: &str,
    size: usize,
    cap: u64,
) -> String {
    format!(
        "could not update the offline browse cache at {}: the merged file would be {size} bytes, \
         over the {cap}-byte read cap; the {level} rows were not cached, so a later failed fetch \
         of that level may show older rows",
        report_path(path)
    )
}

/// The diagnostic for the launch's browse-cache clear that did not finish:
/// names the file, why it gave up, and that the browser sign-in is not started
/// so the previous account's rows cannot be served to a new account.
pub(super) fn cache_clear_stall_report(
    path: &Path,
    timeout: std::time::Duration,
    cause: &str,
) -> String {
    format!(
        "could not clear the offline browse cache at {} before the Apple Music sign-in: {cause} \
         (the launch waited at most {timeout:?}); the previous account's cached rows may still be \
         on disk, so the browser sign-in will not start (the filesystem may be unresponsive; try \
         again later, or quit and relaunch)",
        report_path(path)
    )
}

/// The diagnostic for a cache clear that could not take the cross-process
/// lock: names the file, the OS error, and what the un-serialized clear costs
/// — another player that is already writing may rename the rows it read before
/// the clear back over the empty file — so a sign-in that cannot rely on the
/// clear is diagnosable. The empty file is still written, because keeping the
/// previous account's rows is the worse outcome.
pub(super) fn cache_clear_lock_failure_report(path: &Path, error: &io::Error) -> String {
    format!(
        "could not lock the offline browse cache at {} while clearing it: {error}; the clear \
         still published an empty cache, but another player that was already writing may restore \
         the rows it read before the clear, so a level whose fetch fails may still show rows \
         cached under the previous Apple Music account",
        report_path(path)
    )
}

/// The diagnostic for a cache clear (run when a sign-in starts with no
/// session stored) that could not write the empty file: names the file, the OS
/// error, and what the failure costs — rows the previous account cached may
/// still be served to the account signing in when one of its fetches fails —
/// so a cache that keeps another account's rows is diagnosable.
pub(super) fn cache_clear_failure_report(path: &Path, error: &io::Error) -> String {
    format!(
        "could not clear the offline browse cache at {}: {error}; a level whose fetch fails may \
         still show rows cached under the previous Apple Music account (check that the cache file \
         and its directory are writable)",
        report_path(path)
    )
}

/// The diagnostic for a cache read whose helper did not finish within the
/// deadline: names the file, the wait, and that this level serves no cached
/// rows, so a cache that stops falling back on a wedged mount is diagnosable.
pub(super) fn cache_read_timeout_report(path: &Path, timeout: std::time::Duration) -> String {
    format!(
        "could not read the offline browse cache at {} within {timeout:?}; no cached rows were \
         served for this level (the filesystem may be unresponsive)",
        report_path(path)
    )
}

/// The diagnostic for a cache read refused because the concurrent read cap is
/// spent on helpers still blocked on the filesystem: names the file, the cap,
/// and that this level serves no cached rows, so repeated hangs cannot
/// accumulate helper threads silently.
pub(super) fn cache_read_busy_report(path: &Path, cap: usize) -> String {
    format!(
        "could not read the offline browse cache at {}: all {cap} cache read threads are still \
         blocked on the filesystem; no cached rows were served for this level",
        report_path(path)
    )
}

/// The diagnostic for a cache read helper that could not be started or ended
/// without a result: names the file, the cause, and that this level serves no
/// cached rows.
pub(super) fn cache_read_thread_failure_report(
    path: &Path,
    error: &impl std::fmt::Display,
) -> String {
    format!(
        "could not read the offline browse cache at {}: {error}; no cached rows were served for \
         this level",
        report_path(path)
    )
}

/// The diagnostic for a cache read or update refused because the settings
/// directory is writable by group or other accounts: names the directory, why
/// the read or update stopped, and the mode fix, so a cache that stops being
/// used says what to change instead of failing silently.
pub(super) fn unsafe_cache_dir_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to use the offline browse cache {}: its directory {} is writable by group or \
         other accounts, which could replace the cache file with a link and feed the player \
         another file's rows or overwrite the file that link names; make that directory \
         owner-only (for example chmod 700 {}) and restart to use the cache again",
        report_path(path),
        report_path(directory),
        report_path(directory)
    )
}

/// The diagnostic for a cache read or update refused because the cache path is
/// a symlink some other account created: names the link, why the read or
/// update stopped, and the recovery, so a planted link left behind after its
/// directory was tightened cannot redirect the cache read or write.
pub(super) fn foreign_cache_symlink_report(path: &Path) -> String {
    format!(
        "refusing to use the offline browse cache {}: it is a symbolic link created by another \
         account, which could feed the player another file's rows or make the cache overwrite a \
         file that account chose; remove that link (the next cache update then writes a regular \
         file) and restart to use the cache again",
        report_path(path)
    )
}

/// The line for a cache whose writer thread could not start: it names the
/// cause and the fallback, including that later browse-cache writes can block
/// the UI on the calling thread.
pub(super) fn cache_writer_spawn_failure_report(error: &impl std::fmt::Display) -> String {
    format!(
        "starting the offline browse cache writer thread failed: {error}; later cache updates \
         will run on the calling thread and can block the UI"
    )
}

/// The line for a cache flush that did not drain queued writes within its
/// bound: the clear it preceded is skipped rather than publishing the empty
/// file over a write still in flight, so the previous account's rows may
/// remain on disk.
pub(super) fn cache_writer_flush_timeout_report(wait: std::time::Duration) -> String {
    format!(
        "the offline browse cache writer did not finish its queued writes within {wait:?}; a \
         sign-in clear will not publish over a write still in flight, so the previous account's \
         cached rows may remain on disk"
    )
}

/// The line for a cache writer still writing past the drop's bound: it names
/// the wait and that the newest queued levels may not reach the file. A hung
/// mount must not turn a quit into a process that never exits.
pub(super) fn cache_writer_close_timeout_report(wait: std::time::Duration) -> String {
    format!(
        "the offline browse cache writer was still writing after {wait:?} at shutdown; exiting \
         without waiting for it, so the newest cached levels may not have been written"
    )
}
