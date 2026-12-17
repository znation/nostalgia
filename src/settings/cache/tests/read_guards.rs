//! Reading guards: an oversized cache file, a non-regular file at the cache
//! path, and a stalled read past its deadline are refused.

use super::super::read::oversized_cache_error;
use super::*;

// Both cache reads run on the UI thread, and the cache can sit in a
// settings directory another account wrote while a legacy install left it
// group-writable, or still hold a file it planted before the directory was
// tightened. Trailing whitespace is valid JSON, so before the cap this file
// parsed and its rows were served; the fix refuses it unread.
#[test]
fn read_level_refuses_a_cache_file_larger_than_the_cap() {
    use std::io::Write;

    let root = scratch_dir("oversized");
    let path = root.join(CACHE_FILE_NAME);
    let mut file = std::fs::File::create(&path).unwrap();
    let valid = format!(
        r#"{{"{}":[{{"id":"artist-1","name":"The Sample Band"}}]}}"#,
        LEVEL_ARTISTS
    );
    file.write_all(valid.as_bytes()).unwrap();
    let padding = (MAX_CACHE_BYTES as usize + 1).saturating_sub(valid.len());
    file.write_all(&vec![b' '; padding]).unwrap();
    drop(file);
    assert!(path.metadata().unwrap().len() > MAX_CACHE_BYTES);

    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// A file can report a length under the cap (`/proc` files report zero) or
// grow after its metadata is read. The read itself must still stop at the
// cap, so the reported-length check cannot be the only bound.
#[test]
fn understated_cache_lengths_still_enforce_the_read_cap() {
    for length in [MAX_CACHE_BYTES - 1, MAX_CACHE_BYTES] {
        let mut reader = std::io::Cursor::new(vec![b'x'; length as usize]);
        assert_eq!(
            crate::regular_file::read_bounded(
                &mut reader,
                0,
                MAX_CACHE_BYTES,
                oversized_cache_error,
            )
            .unwrap()
            .len(),
            length as usize
        );
        assert_eq!(reader.position(), length);
    }

    let mut reader = std::io::Cursor::new(vec![b'x'; (MAX_CACHE_BYTES + 100) as usize]);
    assert_eq!(
        crate::regular_file::read_bounded(&mut reader, 0, MAX_CACHE_BYTES, oversized_cache_error,)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), MAX_CACHE_BYTES + 1);
}

// A FIFO planted at the cache path used to make `read_to_string` wait for a
// writer forever, freezing iced's update thread on the next browse load.
// The read must refuse the non-regular file on the opened handle instead.
// rustix provides `mkfifoat` only off Apple platforms (its own gate is
// `not(apple)`), so this case runs wherever the seam exists.
#[cfg(all(unix, not(target_vendor = "apple")))]
#[test]
fn read_level_refuses_a_non_regular_cache_file_without_blocking() {
    let root = scratch_dir("fifo");
    let path = root.join(CACHE_FILE_NAME);
    // `mkfifo(1)`: rustix's `mkfifoat` is Linux-only and std's `mkfifo` is
    // still unstable, so the FIFO is made through the command both platforms ship.
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success(), "mkfifo should have created the FIFO");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(cache.read_level::<Artist>(LEVEL_ARTISTS).is_none());
    });

    assert_eq!(
        receiver.recv_timeout(std::time::Duration::from_secs(5)),
        Ok(true),
        "a non-regular cache path must be refused without waiting for a writer"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A regular file on a wedged mount can hold the cache's metadata call or read
// forever. `read_level` runs on iced's update thread when a failed fetch falls
// back to the cache, so it must give up at its deadline rather than freeze the
// player, and a helper that cannot be cancelled must keep a bounded number of
// slots. This stalls the read through the test hook and proves both.
#[test]
fn read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    let root = scratch_dir("read-stall");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    let active = Arc::new(AtomicUsize::new(0));
    let (started_sender, started) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let stalled_cache = cache.clone();
    let stalled_active = Arc::clone(&active);
    let stalled = std::thread::spawn(move || {
        stalled_cache.read_level_within::<Artist>(
            LEVEL_ARTISTS,
            Duration::from_millis(20),
            1,
            stalled_active,
            move || {
                let _ = started_sender.send(());
                let _ = released.recv();
            },
        )
    });
    started
        .recv_timeout(Duration::from_secs(5))
        .expect("the stalled read helper starts");
    assert_eq!(
        stalled.join().expect("the bounded read returns"),
        None,
        "a read past its deadline must serve no cached rows"
    );
    assert_eq!(
        active.load(Ordering::SeqCst),
        1,
        "the abandoned helper still holds its slot until its read ends"
    );

    assert_eq!(
        cache.read_level_within::<Artist>(
            LEVEL_ARTISTS,
            Duration::from_secs(5),
            1,
            Arc::clone(&active),
            || panic!("a read at the cap must not start a helper"),
        ),
        None,
        "a read while the only slot is stuck is refused"
    );
    assert_eq!(active.load(Ordering::SeqCst), 1);

    release.send(()).expect("the stalled helper is released");
    let deadline = Instant::now() + Duration::from_secs(5);
    while active.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        active.load(Ordering::SeqCst),
        0,
        "a finished helper frees its slot"
    );

    let rows = cache
        .read_level_within::<Artist>(LEVEL_ARTISTS, Duration::from_secs(5), 1, active, || {})
        .expect("a read after the slot is freed serves the cached rows");
    assert_eq!(rows.len(), 1);
    std::fs::remove_dir_all(&root).unwrap();
}

// The read cap belongs to one cache file, not the whole process: a wedged
// file must not spend the read capacity of a cache whose own filesystem is
// healthy. (The cap used to be process-wide, so independent caches reading in
// parallel — a second player, or the test suite — could refuse each other's
// reads.)
#[test]
fn a_stalled_read_does_not_spend_another_caches_read_cap() {
    use std::sync::atomic::Ordering;
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use super::super::read::MAX_CACHE_READ_THREADS;

    let wedged_root = scratch_dir("cap-wedged");
    let healthy_root = scratch_dir("cap-healthy");
    let wedged = BrowseCache::beside_settings(Some(&wedged_root.join("settings.ini")));
    let healthy = BrowseCache::beside_settings(Some(&healthy_root.join("settings.ini")));
    wedged.write_level_blocking(LEVEL_ARTISTS, &artists());
    healthy.write_level_blocking(LEVEL_ARTISTS, &artists());

    // Fill the wedged cache's cap with helpers that stay blocked past their
    // callers' deadlines, all held behind one gate until the healthy read.
    let active = wedged.read_cap_counter();
    let (started_sender, started) = std::sync::mpsc::channel();
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    for _ in 0..4 {
        let cache = wedged.clone();
        let started_sender = started_sender.clone();
        let gate = Arc::clone(&gate);
        assert_eq!(
            cache.read_level_within::<Artist>(
                LEVEL_ARTISTS,
                Duration::from_millis(20),
                MAX_CACHE_READ_THREADS,
                Arc::clone(&active),
                move || {
                    let _ = started_sender.send(());
                    let (open, cvar) = &*gate;
                    let mut open = open.lock().unwrap();
                    while !*open {
                        open = cvar.wait(open).unwrap();
                    }
                },
            ),
            None,
            "a read past its deadline serves no cached rows"
        );
        started
            .recv_timeout(Duration::from_secs(5))
            .expect("the stalled helper starts before its caller's deadline");
    }
    assert_eq!(
        active.load(Ordering::SeqCst),
        MAX_CACHE_READ_THREADS,
        "the wedged cache's abandoned helpers hold its whole cap"
    );

    let rows = healthy
        .read_level::<Artist>(LEVEL_ARTISTS)
        .expect("another cache's healthy filesystem still serves its rows");
    assert_eq!(rows.len(), 1);

    {
        let (open, cvar) = &*gate;
        *open.lock().unwrap() = true;
        cvar.notify_all();
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while active.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        active.load(Ordering::SeqCst),
        0,
        "every released helper frees its slot"
    );
    std::fs::remove_dir_all(&wedged_root).unwrap();
    std::fs::remove_dir_all(&healthy_root).unwrap();
}

// A regular cache file owned by another account is the one link-chain check
// the directory walk cannot make: a legacy group-writable settings directory
// let another account create `browse-cache.json` before it was tightened, and
// a `0600` file has no group or world bit for a later save to tighten. Serving
// its rows would show that account's chosen library as this account's cache,
// so the opened file's owner must be this process's effective user.
#[cfg(unix)]
#[test]
fn a_cache_file_owned_by_another_account_is_refused() {
    use std::os::unix::fs::MetadataExt;

    let root = scratch_dir("foreign-owner");
    let path = root.join(CACHE_FILE_NAME);
    let planted = format!(
        r#"{{"{}":{}}}"#,
        LEVEL_ARTISTS,
        serde_json::to_string(&artists()).unwrap()
    );
    std::fs::write(&path, &planted).unwrap();
    let owner = path.metadata().unwrap().uid();

    let (bytes, _) = super::super::read::read_cache_file_with(&path, owner)
        .expect("the fixture is a readable cache file for its owner");
    assert_eq!(bytes, planted.as_bytes());

    let error = match super::super::read::read_cache_file_with(&path, owner.wrapping_add(1)) {
        Ok(_) => panic!("a cache file owned by another account must be refused"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    std::fs::remove_dir_all(&root).unwrap();
}
