//! The child-process harness shared by this directory's binary e2e tests:
//! each test file is its own crate, so the binary path, the unique scratch
//! settings paths, and the run-and-capture plumbing live here once instead
//! of in a copy per file.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The binary under test, as cargo builds it for integration tests.
pub const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

/// The fixed second line of every CLI refusal's two-line message, and the
/// newline `refuse`'s `eprintln!` adds after it: `error_text` in
/// `src/cli/errors.rs` wraps every refusal's problem line with this hint.
// Not every test crate uses every helper: a diagnostic that never asserts a
// refusal leaves this unused.
#[allow(dead_code)]
pub const HELP_HINT: &str = "\nTry 'nostalgia --help' for more information.\n";

static DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A unique path under the system temp directory, not created: tests that
/// want a file at it write one, tests that want a directory pass it to
/// [`scratch_dir`]. Unique per call — the process id and a counter separate
/// concurrent runs, the nanoseconds separate tests within one run.
pub fn unique_temp_path(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let seq = DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "nostalgia-{label}-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

/// A settings path unique per call under the system temp directory, never
/// created: the diagnostic arms that answer before settings load (the
/// `--print-*` family and the refusal arms) point
/// `NOSTALGIA_SETTINGS_PATH` at it, so the child never resolves the
/// developer's own settings file and the loader never reads it.
// Not every test crate uses every helper: arms that do load settings use
// [`scratch_dir`] and write the file themselves.
#[allow(dead_code)]
pub fn settings_override(label: &str) -> PathBuf {
    unique_temp_path(label).join("settings.ini")
}

/// A fresh owner-only scratch directory with a settings file named
/// `settings.ini` inside it, written with `content`, returned as the
/// directory guard and the file's path: the diagnostics that load a settings
/// file share this shape — a unique tag per call, the owner-only directory
/// the loader reads from (see [`scratch_dir`]), and the file written before
/// the child runs. The caller must keep the [`ScratchDir`] alive until the
/// child has run — bind it, or bind it as `_dir` when nothing else reads it:
/// dropping the guard removes the directory and the file with it.
// Not every test crate uses every helper: the arms that answer before
// settings load point the override at a never-created path and never write a
// settings file.
#[allow(dead_code)]
pub fn settings_file(tag: &str, content: &str) -> (ScratchDir, PathBuf) {
    let dir = scratch_dir(tag);
    let path = dir.join("settings.ini");
    std::fs::write(&path, content).expect("the scratch settings file writes");
    (dir, path)
}

/// A scratch directory that removes itself when dropped.
///
/// [`scratch_dir`] and [`short_scratch_dir`] hand one of these out, so the
/// directory is cleaned up on the way out — panics included — and no call
/// site carries a manual `remove_dir_all` line (the same contract
/// `src/test_support/fs.rs`'s guard holds for the in-process tests). Deref
/// (and `AsRef`) give the inner [`Path`], so `dir.join(..)`, `&dir`, and
/// friends keep working.
pub struct ScratchDir(PathBuf);

impl Drop for ScratchDir {
    fn drop(&mut self) {
        // Test hygiene, not a contract: a removal that fails leaks a temp
        // directory, but must never panic — least of all while unwinding.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

/// A fresh scratch directory under the system temp directory, unique per
/// call and owner-only on unix: the settings loader refuses a settings file
/// whose parent directory another account can write or does not own,
/// reporting on stderr instead of reading silently, so each test's settings
/// live inside a directory only its owner can write, regardless of the
/// umask. The [`ScratchDir`] removes the directory when it drops.
// Not every test crate uses every helper: the arms that answer before
// settings load (print_devices, refusal_arms) point the override at a
// never-created path and never build a scratch directory.
#[allow(dead_code)]
pub fn scratch_dir(tag: &str) -> ScratchDir {
    let dir = unique_temp_path(tag);
    std::fs::create_dir_all(&dir).expect("the scratch directory creates");
    #[cfg(unix)]
    std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .expect("the scratch directory permissions set");
    ScratchDir(dir)
}

/// A fresh, owner-only scratch directory under the system temp directory
/// whose name stays short — `label`, the process id, and a counter — for
/// tests that bind a Unix socket inside it: a socket path is capped at the
/// platform's `sun_path` limit (~104 bytes on macOS), and this host's
/// per-run `$TMPDIR` alone is deep enough that [`unique_temp_path`]'s longer
/// name would push `$dir/nostalgia.sock` past the cap and fail the bind
/// before the arm under test is ever reached (the trap
/// `src/ipc/tests.rs`'s `the_test_socket_path_fits_the_platform_socket_path_limit`
/// pins). The directory is owner-only because the IPC client trusts a socket
/// destination only when its directory is owned by this account and not
/// group- or other-writable (`trusted_socket_destination`): a world-readable
/// scratch directory would be refused before the connect.
// Not every test crate uses every helper: only the socket-binding
// diagnostics reach it.
#[allow(dead_code)]
pub fn short_scratch_dir(label: &str) -> ScratchDir {
    let seq = DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("{label}-{}-{seq}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the scratch directory is created");
    #[cfg(unix)]
    std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .expect("the scratch directory is made owner-only");
    ScratchDir(dir)
}

/// Runs the binary with `args` and the settings override pointed at `path`,
/// and returns the child's exit status code, stdout, and stderr as strings.
// Not every test crate reaches it: a test that needs another environment
// variable set for the child (the socket-resolving `XDG_RUNTIME_DIR`, say)
// builds its own `Command` over `BINARY` instead.
#[allow(dead_code)]
pub fn run(args: &[&str], path: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(BINARY)
        .args(args)
        .env("NOSTALGIA_SETTINGS_PATH", path)
        .output()
        .expect("the diagnostic child process runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Runs the binary with `args` and the settings override pointed at `path`,
/// pinning the success shape the `--print-*` family's arms share — exit code
/// 0, empty stderr, the rendered text on stdout — and returns stdout for the
/// caller's content assert. A refusal, a loader warning, or a panic report
/// would land on stderr or show as a non-zero exit code and fail here, with
/// the args in the message. Tests that expect a report on stderr (the
/// loader's unusable-line reports) or a refusal (exit 2) use [`run`] and
/// assert the tuple themselves.
// Not every test crate uses every helper: the refusal families (exit 2,
// exact stderr) use `run` alone.
#[allow(dead_code)]
pub fn run_success(args: &[&str], path: &Path) -> String {
    let (code, stdout, stderr) = run(args, path);
    assert_eq!(code, Some(0), "{args:?} exits 0: {stderr:?}");
    assert_eq!(stderr, "", "{args:?} is silent on stderr: {stderr:?}");
    stdout
}
