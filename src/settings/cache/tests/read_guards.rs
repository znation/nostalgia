//! Reading guards: an oversized cache file, a non-regular file at the cache
//! path, and a stalled read past its deadline are refused.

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

// A FIFO planted at the cache path used to make `read_to_string` wait for a
// writer forever, freezing iced's update thread on the next browse load.
// The read must refuse the non-regular file on the opened handle instead.
#[cfg(unix)]
#[test]
fn read_level_refuses_a_non_regular_cache_file_without_blocking() {
    let root = scratch_dir("fifo");
    let path = root.join(CACHE_FILE_NAME);
    rustix::fs::mkfifoat(
        rustix::fs::CWD,
        &path,
        rustix::fs::Mode::from_raw_mode(0o600),
    )
    .unwrap();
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
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    let root = scratch_dir("read-stall");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    let active: &'static AtomicUsize = Box::leak(Box::new(AtomicUsize::new(0)));
    let (started_sender, started) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let stalled_cache = cache.clone();
    let stalled = std::thread::spawn(move || {
        stalled_cache.read_level_within::<Artist>(
            LEVEL_ARTISTS,
            Duration::from_millis(20),
            1,
            active,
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
            active,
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
