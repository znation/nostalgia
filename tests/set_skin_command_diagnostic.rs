//! The remote `--set-skin` arm's pre-socket glue, end to end through the real
//! binary: `src/cli/dispatch.rs`'s `Remote` arm routes `Command::SetSkin` through
//! `canonical_skin_command`, which canonicalizes and loads the pack in the
//! command process — a pack that cannot be read or decoded is refused with the
//! `cli::set_skin_pack_text` two-line message on stderr and exit 2 before the
//! socket path resolves, and a readable pack replaces the typed path with the
//! canonical absolute path before the `set-skin <path>` wire line is sent.
//!
//! The parser (`src/cli/tests.rs`), the refusal renderer, and
//! `skin::canonical_pack_path` (`src/skin/tests.rs`) are each pinned
//! in-process, and the wire protocol and the player-side handler are pinned in
//! `src/ipc` and `src/ui` tests; only a child process of the binary can pin
//! that the arm reaches the canonicalizer at all, that its refusal exits 2
//! without contacting a player, and that the line on the wire carries the
//! canonical absolute path rather than the text typed — an arm that skipped
//! the canonicalizer, or sent the typed path, would pass every in-process
//! test.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// The binary under test, as cargo builds it for integration tests.
const BINARY: &str = env!("CARGO_BIN_EXE_nostalgia");

/// The socket file the client resolves under `XDG_RUNTIME_DIR`
/// (`ipc::socket_path`'s `SOCKET_FILE_NAME`).
const SOCKET_FILE_NAME: &str = "nostalgia.sock";

static DIR_SEQ: AtomicUsize = AtomicUsize::new(0);

/// A fresh scratch directory path: the process id and a counter separate
/// concurrent runs, and the name stays short (`np-sc-<pid>-<counter>`): the
/// socket test binds `$dir/nostalgia.sock`, and this host's per-run `$TMPDIR`
/// is deep enough that a longer name pushes the path past the platform's
/// `sun_path` bind limit (the trap `src/ipc/tests.rs`'s
/// `the_test_socket_path_fits_the_platform_socket_path_limit` pins).
fn scratch_dir(label: &str) -> PathBuf {
    let seq = DIR_SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("{label}-{}-{seq}", std::process::id()))
}

/// Creates `dir` owner-only (`0o700`): the client trusts a socket destination
/// only when its directory is owned by this account and not writable or
/// searchable by group or other (`trusted_socket_destination`), so a
/// world-readable scratch directory would be refused before the connect.
fn create_private_dir(dir: &Path) {
    std::fs::create_dir_all(dir).expect("the scratch directory is created");
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
        .expect("the scratch directory is made owner-only");
}

/// A minimal pack the skin loader accepts: a zip holding one `main.bmp`, a
/// 1×1 bottom-up 8bpp BMP with a one-color palette — the smallest entry
/// `Skin::load` decodes (only `main.bmp` is required). The header mirrors
/// what `src/skin/tests.rs`'s `bmp_8` writes: `BM`, the file length, the
/// pixel offset (54 + one palette row), the 40-byte info header, width and
/// height 1, one plane, 8 bpp, BI_RGB compression, the pixel-data size, and
/// the palette count.
fn minimal_pack_bytes() -> Vec<u8> {
    let mut bmp = vec![0u8; 62];
    bmp[0..2].copy_from_slice(b"BM");
    bmp[2..6].copy_from_slice(&62u32.to_le_bytes()); // file size
    bmp[10..14].copy_from_slice(&58u32.to_le_bytes()); // pixel offset
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes()); // info header size
    bmp[18..22].copy_from_slice(&1i32.to_le_bytes()); // width
    bmp[22..26].copy_from_slice(&1i32.to_le_bytes()); // height (positive: bottom-up)
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes()); // planes
    bmp[28..30].copy_from_slice(&8u16.to_le_bytes()); // bits per pixel
    // bytes 30..34 stay zero: BI_RGB, the only supported compression.
    bmp[34..38].copy_from_slice(&4u32.to_le_bytes()); // pixel data size (stride × rows)
    bmp[46..50].copy_from_slice(&1u32.to_le_bytes()); // palette colors
    // bytes 54..58 stay zero: the one palette entry; byte 58 stays zero: the
    // single pixel's palette index.

    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("main.bmp", options)
        .expect("the entry starts");
    zip.write_all(&bmp).expect("the entry writes");
    zip.finish().expect("the zip finishes").into_inner()
}

/// The two-line refusal's fixed second line and the newline `refuse`'s
/// `eprintln!` adds — the same shape `tests/refusal_arms.rs` pins.
const HELP_HINT: &str = "\nTry 'nostalgia --help' for more information.\n";

/// `--set-skin` naming a path no pack exists at: the arm's canonicalizer
/// fails before the socket path resolves, so the child prints the
/// `set_skin_pack_text` refusal — the typed path Debug-quoted, then the
/// canonicalizer's own `could not read` reason naming the typed path — on
/// stderr, leaves stdout empty, and exits 2 without contacting any player.
#[test]
fn set_skin_with_a_pack_that_cannot_be_read_is_refused_before_the_socket_and_exits_2() {
    let dir = scratch_dir("np-sc-m");
    create_private_dir(&dir);
    let typed = dir.join("no-such-pack.wsz");
    let typed_text = typed.display().to_string();

    let output = Command::new(BINARY)
        .args(["--set-skin", typed_text.as_str()])
        .env("XDG_RUNTIME_DIR", &dir)
        .env("NOSTALGIA_SETTINGS_PATH", dir.join("settings.ini"))
        .output()
        .expect("the set-skin child process runs");

    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --set-skin cannot use {typed_text:?}: skin pack: could not read \
             {typed_text}: No such file or directory (os error 2){HELP_HINT}"
        ),
        "the refusal must name the typed path and the canonicalizer's reason"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "a refusal prints nothing on stdout"
    );
    assert_eq!(output.status.code(), Some(2), "a refused pack exits 2");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `--set-skin packs/classic.wsz` typed from the pack's own directory, with a
/// listener standing in for the player at the socket the client resolves: the
/// wire line must carry the canonical absolute path the command process read
/// and decoded — not the relative text typed — so the running player saves a
/// path the next launch can reopen from any directory. The listener answers
/// the acceptance the client's `refusal` classifier requires (`ok <line>`),
/// and the child then exits 0 with empty stdout and stderr.
#[test]
fn set_skin_sends_the_canonical_absolute_path_the_command_process_read() {
    let dir = scratch_dir("np-sc-c");
    create_private_dir(&dir);
    let packs = dir.join("packs");
    std::fs::create_dir(&packs).expect("the packs directory is created");
    let pack = packs.join("classic.wsz");
    std::fs::write(&pack, minimal_pack_bytes()).expect("the pack is written");
    let canonical = pack.canonicalize().expect("the pack canonicalizes");

    let socket = dir.join(SOCKET_FILE_NAME);
    let listener = UnixListener::bind(&socket).expect("the stand-in socket binds");
    listener
        .set_nonblocking(true)
        .expect("the stand-in socket is polled");

    let child = Command::new(BINARY)
        .args(["--set-skin", "packs/classic.wsz"])
        .env("XDG_RUNTIME_DIR", &dir)
        .env("NOSTALGIA_SETTINGS_PATH", dir.join("settings.ini"))
        .current_dir(&dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the set-skin child process starts");

    // Wait for the connect, bounded: a child that never connects (a refused
    // canonicalization, say) fails here with its own output, not by hanging.
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    let output = child.wait_with_output().expect("the child is reaped");
                    panic!(
                        "no connection to the stand-in socket; the child exited {:?} with \
                         stderr: {}",
                        output.status.code(),
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("the stand-in socket accepts: {error}"),
        }
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("the stand-in socket reads on a deadline");

    // Read the one wire line the client wrote: `set-skin <path>` plus its
    // newline (the client's `writeln!`).
    let mut line = String::new();
    BufReader::new(&mut stream)
        .read_line(&mut line)
        .expect("the wire line reads");
    assert_eq!(
        line,
        format!("set-skin {}\n", canonical.display()),
        "the wire line must carry the canonical absolute path, not the typed text"
    );

    // Answer the acceptance the client's classifier requires, then reap.
    let command_line = line.trim_end_matches('\n');
    stream
        .write_all(format!("ok {command_line}\n").as_bytes())
        .expect("the acceptance writes");
    stream.flush().expect("the acceptance flushes");
    drop(stream);
    drop(listener);

    let output = child.wait_with_output().expect("the child is reaped");
    assert_eq!(
        output.status.code(),
        Some(0),
        "the answered command exits 0"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "a sent action prints nothing on stdout"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "",
        "a sent action prints nothing on stderr"
    );
    let _ = std::fs::remove_file(&socket);
    let _ = std::fs::remove_dir_all(&dir);
}
