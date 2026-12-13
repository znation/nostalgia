//! Writer-queue tests: the handoff that keeps cache file work off iced's
//! update thread, its per-level collapse, no-writer fallback, and panic
//! containment.

use super::*;

// A browse level's write used to take the cross-process lock on iced's update
// thread, so another player holding it froze the UI for the whole wait. The
// call must hand the level to the writer and return at once, even while the
// lock stays held past the production wait.
#[cfg(unix)]
#[test]
fn a_queued_write_returns_before_the_worker_can_take_a_held_cache_lock() {
    use super::lock::CacheLock;
    use std::time::{Duration, Instant};

    let root = scratch_dir("queued-lock-wait");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));
    let cache_path = root.join(CACHE_FILE_NAME);
    let held = CacheLock::acquire(&cache_path, Duration::from_secs(10))
        .expect("the test holder takes the cache lock");

    let started = Instant::now();
    cache.write_level(LEVEL_ARTISTS, &artists());
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_millis(200),
        "queueing a write waited {elapsed:?} on the held cache lock"
    );

    drop(held);
    cache.flush();
    let read: Vec<Artist> = cache
        .read_level(LEVEL_ARTISTS)
        .expect("the worker writes the level once the lock is free");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

// A sign-in clear used to wait for every queued write before it ran, so a
// write wedged in its fsync froze the update thread. The clear must queue
// behind the write and return at once, and a cached read must answer nothing
// until the empty file lands, so the previous account's rows are never served
// in the meantime.
#[test]
fn a_queued_clear_returns_while_the_worker_is_blocked_and_reads_no_rows() {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let root = scratch_dir("queued-clear-slow-write");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let (started, started_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();

    cache.write_level_with_writer(LEVEL_ARTISTS, &artists(), move |path, text| {
        let _ = started.send(());
        let _ = release_rx.recv_timeout(Duration::from_secs(10));
        std::fs::write(path, text)
    });
    started_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the worker reached the injected write");

    let entered = Instant::now();
    cache.clear();
    let elapsed = entered.elapsed();
    assert!(
        elapsed < Duration::from_millis(200),
        "queueing a clear waited {elapsed:?} for the blocked writer"
    );
    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "a queued clear must not serve the previous account's rows while it is pending"
    );

    release.send(()).expect("release the worker's write");
    cache.flush();
    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the queued clear publishes the empty file after the blocked write"
    );
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// The other half of the freeze: even with no lock contention, the write's
// fsyncs ran on the update thread and a stalled mount could hold it forever.
// With the worker, the calling thread returns while the worker is still
// inside its file write.
#[test]
fn a_queued_write_returns_while_its_worker_stays_inside_the_file_write() {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let root = scratch_dir("queued-slow-write");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let (started, started_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();

    let entered = Instant::now();
    cache.write_level_with_writer(LEVEL_ARTISTS, &artists(), move |path, text| {
        let _ = started.send(());
        let _ = release_rx.recv_timeout(Duration::from_secs(10));
        std::fs::write(path, text)
    });
    let elapsed = entered.elapsed();
    started_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the worker reached the injected write");
    assert!(
        elapsed < Duration::from_millis(200),
        "queueing a write waited {elapsed:?} for the blocking writer"
    );

    release.send(()).expect("release the worker's write");
    cache.flush();
    let read: Vec<Artist> = cache
        .read_level(LEVEL_ARTISTS)
        .expect("the worker's write published the level");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

// A burst of navigations can queue several updates before the writer takes
// one. Only the newest rows for a level matter, so a second update for the
// same level replaces the pending one; a different level's pending update
// must stay queued instead of being dropped by that collapse, and the newest
// rows must be what finally reaches the file.
#[test]
fn a_burst_for_one_level_queues_only_its_newest_rows_and_keeps_other_levels() {
    use std::sync::mpsc;
    use std::time::Duration;

    let root = scratch_dir("queued-burst");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let (started_sender, started) = mpsc::channel();
    let (release_sender, release) = mpsc::channel();
    let album = sample_album();

    let before = cache.write_count();
    cache.write_level_with_writer(
        LEVEL_ALBUMS,
        std::slice::from_ref(&album),
        move |path, text| {
            started_sender
                .send(())
                .expect("the test waits for the first write to start");
            release.recv().expect("the test releases the first write");
            std::fs::write(path, text)
        },
    );
    started
        .recv_timeout(Duration::from_secs(10))
        .expect("the worker must start the first write before the burst is queued");

    let stale = sample_artist();
    let mut newest = sample_artist();
    newest.name = "Newest Artist".to_string();
    cache.write_level(LEVEL_ARTISTS, &[stale]);
    cache.write_level(LEVEL_SONGS, &songs());
    cache.write_level(LEVEL_ARTISTS, &[newest]);

    release_sender
        .send(())
        .expect("the worker is waiting for the first write's release");
    cache.flush();

    assert_eq!(
        cache.write_count() - before,
        3,
        "one write for the blocked level plus one per distinct level: the same-level burst collapses"
    );
    let read: Vec<Artist> = cache
        .read_level(LEVEL_ARTISTS)
        .expect("the burst's newest artists rows are cached");
    assert_eq!(
        read.iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>(),
        ["Newest Artist"]
    );
    assert_eq!(cache.read_level::<Song>(LEVEL_SONGS), Some(songs()));
    let read: Vec<Album> = cache
        .read_level(LEVEL_ALBUMS)
        .expect("the write the burst queued behind is still published");
    assert_eq!(
        read.iter()
            .map(|album| album.title.as_str())
            .collect::<Vec<_>>(),
        [album.title.as_str()]
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache whose background writer could not start keeps `writer: None`
// (`with_path` reports the refusal and returns the cache). A later update is
// dropped rather than written on the caller: the caller is iced's update
// thread, and a wedged filesystem there must not freeze the player. The
// spawn failure was reported when the cache was built, so the skipped write
// is not silent. `worker_driver` is exactly that shape: the same path and
// snapshot with no writer attached.
#[test]
fn a_cache_without_a_writer_skips_cache_updates_without_blocking_the_caller() {
    let root = scratch_dir("no-writer-write");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini"))).worker_driver();

    cache.write_level(LEVEL_ARTISTS, &artists());

    assert_eq!(
        cache.write_count(),
        0,
        "a cache without a writer must not run the write on the calling thread"
    );
    assert!(
        !root.join(CACHE_FILE_NAME).exists(),
        "the skipped update must leave the cache file absent"
    );
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// The clear's fallback: with no writer to queue it on, `clear` publishes the
// empty file on the caller's thread and finishes, so reads consult the file
// again and find nothing.
#[test]
fn a_cache_without_a_writer_still_clears_on_the_calling_thread() {
    let root = scratch_dir("no-writer-clear");
    let seeded = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    seeded.write_level_blocking(LEVEL_ARTISTS, &artists());
    let cache = seeded.worker_driver();

    assert!(
        cache.read_level::<Artist>(LEVEL_ARTISTS).is_some(),
        "the seeded level must be on disk before the clear"
    );
    cache.clear();

    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    let bytes = std::fs::read(root.join(CACHE_FILE_NAME)).unwrap();
    let file: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        file,
        serde_json::json!({}),
        "the fallback clear publishes an empty cache file"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A panicking write used to unwind the writer loop and kill the worker, so
// every job queued behind it was stranded: a sign-in clear never published
// the empty file and its pending-clear count gated cached reads for the rest
// of the process. The panic must stay contained to that write, the queued
// clear must run, and later updates must still reach the file.
#[test]
fn a_panicking_cache_write_does_not_strand_a_queued_clear() {
    let root = scratch_dir("writer-panic-clear");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let writer = cache
        .writer
        .as_ref()
        .expect("a path-backed cache has a writer");

    let (started_sender, started) = std::sync::mpsc::channel();
    let (release_sender, release) = std::sync::mpsc::channel();
    cache.write_level_with_writer(LEVEL_SONGS, &songs(), move |_path, _text| {
        started_sender
            .send(())
            .expect("the test is waiting for the write to start");
        release
            .recv()
            .expect("the test releases the panicking write");
        panic!("injected cache writer panic");
    });
    started
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the injected write must start before the clear is queued");
    cache.clear();
    release_sender
        .send(())
        .expect("the worker is waiting for the injected write");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while cache
        .pending_clears
        .load(std::sync::atomic::Ordering::SeqCst)
        != 0
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the clear queued behind the panicking write never finished"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    assert!(
        !writer.worker_finished(),
        "a panicking write must not end the cache writer"
    );
    let text = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();
    assert_eq!(text, "{}", "the queued clear must publish an empty cache");
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);

    // The writer keeps serving updates after the contained panic.
    cache.write_level_blocking(LEVEL_SONGS, &songs());
    assert_eq!(cache.read_level::<Song>(LEVEL_SONGS), Some(songs()));
    std::fs::remove_dir_all(&root).unwrap();
}

// A clear that panics before publishing the empty file must not kill the
// writer: before the panic was contained, the worker unwound and every later
// update was dropped silently. The unfinished clear must also keep cached
// reads gated, because the previous account's rows may still be on disk.
#[test]
fn a_panicking_cache_clear_keeps_the_writer_running_and_reads_gated() {
    let root = scratch_dir("writer-clear-panic");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let writer = cache
        .writer
        .as_ref()
        .expect("a path-backed cache has a writer");

    let (panicked_sender, panicked) = std::sync::mpsc::channel();
    cache
        .pending_clears
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    assert!(
        writer.enqueue(super::writer::Job::Clear(Box::new(move |cache| {
            cache.clear_with_write(
                || {},
                move |_path, _text| {
                    panicked_sender
                        .send(())
                        .expect("the test is waiting for the injected clear");
                    panic!("injected cache clear panic");
                },
            )
        }))),
        "the writer must accept the queued clear"
    );
    panicked
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the injected clear must run");

    // A later update is still written, so the contained panic did not strand
    // it behind a dead worker.
    cache.write_level(LEVEL_SONGS, &songs());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut text = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap_or_default();
    while !text.contains("\"songs\"") && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(5));
        text = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap_or_default();
    }

    assert!(
        !writer.worker_finished(),
        "a panicking clear must not end the cache writer"
    );
    assert_eq!(
        cache
            .pending_clears
            .load(std::sync::atomic::Ordering::SeqCst),
        1,
        "an unfinished clear must keep cached reads gated"
    );
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        file[LEVEL_SONGS],
        serde_json::to_value(songs()).unwrap(),
        "the update queued after the panicking clear must still reach the file"
    );
    assert_eq!(cache.read_level::<Song>(LEVEL_SONGS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// A clear whose empty-file write fails must not lower the pending-clear gate:
// the previous account's rows are still on disk, so a later cached read would
// serve them to the account signing in. The failure is reported by the clear,
// the file is left alone, and the writer keeps running for later updates.
#[test]
fn a_queued_clear_whose_write_fails_keeps_reads_gated() {
    let root = scratch_dir("writer-clear-write-fail");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let before = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();
    let writer = cache
        .writer
        .as_ref()
        .expect("a path-backed cache has a writer");

    cache
        .pending_clears
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    assert!(
        writer.enqueue(super::writer::Job::Clear(Box::new(move |cache| {
            cache.clear_with_write(
                || {},
                |_path, _text| Err(std::io::Error::other("injected clear write failure")),
            )
        }))),
        "the writer must accept the queued clear"
    );
    // A flush queued behind the clear proves the clear job ran to completion.
    cache.flush();

    assert_eq!(
        cache
            .pending_clears
            .load(std::sync::atomic::Ordering::SeqCst),
        1,
        "a failed clear must keep cached reads gated"
    );
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        before,
        "a failed clear must leave the previous cache file byte for byte"
    );
    assert!(!writer.worker_finished(), "the writer must keep running");
    std::fs::remove_dir_all(&root).unwrap();
}

// Dropping the cache must not keep a quit waiting on a worker wedged in a
// file operation, but it must still give that worker its bounded chance to
// finish what is queued. The production bound is five seconds; the injected
// one proves the same wait-then-give-up behavior without that delay. The
// worker is left running by the timed-out drop, so it must still finish the
// wedged job once it is released.
#[test]
fn dropping_a_wedged_cache_writer_returns_at_its_bound() {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let cache = BrowseCache::disabled();
    // The queued clear's completion decrements this gate; raise it so the
    // disabled cache's counter lands back at zero instead of wrapping.
    cache
        .pending_clears
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let writer = super::writer::CacheWriter::new_with_close_wait(
        cache.worker_driver(),
        Duration::from_millis(100),
    )
    .expect("the cache writer thread must start");

    let (started_sender, started) = mpsc::channel();
    let (release_sender, release) = mpsc::channel();
    let (finished_sender, finished) = mpsc::channel();
    assert!(
        writer.enqueue(super::writer::Job::Clear(Box::new(move |_cache| {
            started_sender
                .send(())
                .expect("the test waits for the clear to start");
            release.recv().expect("the test releases the wedged clear");
            finished_sender
                .send(())
                .expect("the test waits for the clear to finish");
            true
        }))),
        "the writer must accept the wedged clear"
    );
    started
        .recv_timeout(Duration::from_secs(5))
        .expect("the wedged clear must start");

    let (done_sender, done) = mpsc::channel();
    let started_at = Instant::now();
    let dropper = std::thread::spawn(move || {
        drop(writer);
        done_sender.send(()).expect("the test receiver is open");
    });
    let returned = done.recv_timeout(Duration::from_secs(2)).is_ok();
    let elapsed = started_at.elapsed();

    // Release the worker either way, so even a drop that wrongly waited out a
    // longer bound ends with the worker exiting instead of leaking.
    release_sender
        .send(())
        .expect("the wedged clear is still waiting");
    dropper.join().expect("the dropping thread finishes");

    assert!(
        returned,
        "dropping a wedged cache writer must not wait forever"
    );
    assert!(
        elapsed >= Duration::from_millis(80),
        "the drop must give the queued job its bound instead of abandoning it at once: {elapsed:?}"
    );
    finished
        .recv_timeout(Duration::from_secs(2))
        .expect("the worker the drop left running must finish the wedged job");
}

// A flush must not wait forever for a write wedged in a filesystem call. The
// launch's sign-in clear flushes queued writes before publishing its empty
// file; without a bound its helper thread stays blocked after the launch has
// already given up. The wedged write here is released before the test ends so
// the worker can finish and be dropped cleanly.
#[test]
fn a_flush_past_a_wedged_cache_write_returns_false_at_its_bound() {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let root = scratch_dir("wedged-flush");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let (started_sender, started) = mpsc::channel();
    let (release_sender, release) = mpsc::channel();
    cache.write_level_with_writer(LEVEL_ARTISTS, &artists(), move |_path, _text| {
        started_sender
            .send(())
            .expect("the test waits for the write to start");
        release
            .recv_timeout(Duration::from_secs(10))
            .expect("the test releases the wedged write");
        Ok(())
    });
    started
        .recv_timeout(Duration::from_secs(5))
        .expect("the wedged write must start");

    let writer = cache.writer.as_ref().expect("the cache has a writer");
    let started_at = Instant::now();
    let flushed = writer.flush_within(Duration::from_millis(100));
    let elapsed = started_at.elapsed();
    assert!(!flushed, "a wedged write must time out, not report success");
    assert!(
        elapsed < Duration::from_secs(2),
        "the flush must return at its bound, waited {elapsed:?}"
    );

    release_sender
        .send(())
        .expect("the wedged write is still waiting");
    assert!(
        writer.flush_within(Duration::from_secs(5)),
        "the flush must succeed once the write finishes"
    );
    drop(cache);
    std::fs::remove_dir_all(&root).unwrap();
}
