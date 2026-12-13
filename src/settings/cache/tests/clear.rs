//! Clearing the cache: the published empty file and the dropped in-memory
//! snapshot, another player's stale snapshot being invalidated, and the clear
//! waiting for a writer's cross-process lock before it publishes.

use super::*;

// A clear publishes an empty file and drops this process's in-memory snapshot:
// a later write must publish only its own level instead of splicing the
// cleared rows back in, which would carry the previous account's rows to the
// new one.
#[test]
fn clear_empties_the_file_and_the_in_memory_levels() {
    let root = scratch_dir("clear");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert!(root.join(CACHE_FILE_NAME).exists());

    cache.clear();
    cache.flush();

    let text = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();
    assert_eq!(text, "{}", "clear published an empty cache file");
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);

    cache.write_level_blocking(LEVEL_SONGS, &songs());
    let text = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();
    assert!(
        !text.contains(LEVEL_ARTISTS),
        "a write after the clear does not splice the cleared level back in"
    );
    assert_eq!(
        cache
            .read_level::<Song>(LEVEL_SONGS)
            .expect("songs written"),
        songs()
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// Two players share the cache file. One signs in as another account and
// clears the cache; the other still holds the levels it read before the clear.
// If the clear removed the file, the other's next write would keep its
// snapshot (a missing file deliberately preserves it) and publish the
// previous account's rows again. The empty file changes the stamp, so the
// other player reloads the cleared file first and writes only its own level.
#[test]
fn a_clear_invalidates_another_players_in_memory_snapshot() {
    let root = scratch_dir("clear-other-player");
    let settings = root.join("settings.ini");
    let signing_in = BrowseCache::beside_settings(Some(&settings));
    let other_player = BrowseCache::beside_settings(Some(&settings));

    signing_in.write_level_blocking(LEVEL_ARTISTS, &artists());
    let mut album = sample_album();
    album.title = "Other".to_string();
    other_player.write_level_blocking(LEVEL_ALBUMS, &[album]);

    signing_in.clear();
    signing_in.flush();
    other_player.write_level_blocking(LEVEL_SONGS, &songs());

    assert_eq!(
        other_player.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "the other player's stale snapshot must not restore the cleared level"
    );
    assert_eq!(
        other_player
            .read_level::<Song>(LEVEL_SONGS)
            .expect("songs written"),
        songs()
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// The clear shares the writers' cross-process lock, so a writer already
// between its snapshot read and its rename cannot publish the old rows after
// the clear. The holder here is that writer: while it holds the lock, the
// clear must not publish the empty file yet.
#[cfg(unix)]
#[test]
fn a_clear_waits_for_the_cache_lock_before_publishing() {
    use super::lock::CacheLock;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let root = scratch_dir("clear-lock");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let cache_path = root.join(CACHE_FILE_NAME);
    let (held, held_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let holder = std::thread::spawn(move || {
        let _lock = CacheLock::acquire(&cache_path, Duration::from_secs(10))
            .expect("the test holder takes the cache lock");
        held.send(()).expect("the test observes the held lock");
        release_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the test releases the lock");
    });
    held_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the holder took the lock");

    let (started, started_rx) = mpsc::channel();
    let clearer = std::thread::spawn(move || {
        cache.clear_with(move || {
            let _ = started.send(());
        });
    });
    started_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the clear reached the lock point");

    let deadline = Instant::now() + Duration::from_millis(100);
    while Instant::now() < deadline {
        let text = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();
        assert!(
            text.contains(LEVEL_ARTISTS),
            "the clear must not publish while a writer holds the lock"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    release.send(()).expect("the holder releases the lock");
    holder.join().unwrap();
    clearer.join().unwrap();
    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the clear publishes after the holder releases"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// The launch clears the cache before it starts the browser sign-in, and that
// clear runs before the UI exists. A filesystem call that never returns (a
// wedged mount) must not keep the player from opening a window: the launch
// gives up at its bound, reports why, and leaves cached reads gated because
// the previous account's rows may still be on disk. The abandoned helper still
// finishes the clear and lowers the gate when its call returns.
#[test]
fn a_startup_clear_that_stalls_is_bounded_and_keeps_cached_reads_off() {
    use std::sync::atomic::Ordering;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let root = scratch_dir("clear-blocking-stall");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let (started, started_rx) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let (reported, reported_rx) = mpsc::channel();

    let entered = Instant::now();
    let cleared = cache.clear_blocking_within(
        Duration::from_millis(100),
        move |_cache| {
            started
                .send(())
                .expect("the test waits for the clear to start");
            let _ = release_rx.recv_timeout(Duration::from_secs(10));
            true
        },
        move |report| {
            let _ = reported.send(report);
        },
    );
    let elapsed = entered.elapsed();

    started_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("the helper reached the injected clear");
    assert!(!cleared, "a stalled clear must not report success");
    assert!(
        elapsed >= Duration::from_millis(80),
        "the launch must give the clear its bound instead of giving up at once: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the launch waited past the injected bound: {elapsed:?}"
    );
    assert_eq!(
        cache.pending_clears.load(Ordering::SeqCst),
        1,
        "an unfinished clear must keep cached reads off the previous account's rows"
    );
    let report = reported_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("the stalled clear is reported");
    assert!(
        report.contains("did not finish within"),
        "the report must name the missed bound, got: {report}"
    );
    assert!(
        report.contains("browser sign-in will not start"),
        "the report must say the sign-in was not started, got: {report}"
    );

    release.send(()).expect("the helper is still waiting");
    let deadline = Instant::now() + Duration::from_secs(5);
    while cache.pending_clears.load(Ordering::SeqCst) != 0 {
        assert!(
            Instant::now() < deadline,
            "a released clear must free the pending-clear gate"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    std::fs::remove_dir_all(&root).unwrap();
}

// A startup clear whose helper finishes but whose empty-file write fails must
// not report success: the previous account's rows are still on disk, so the
// launch has to leave the pending-clear gate raised and skip the browser flow.
#[test]
fn a_startup_clear_whose_write_fails_stays_gated_and_returns_false() {
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    let root = scratch_dir("clear-blocking-write-fails");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let before = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();

    let cleared = cache.clear_blocking_within(
        Duration::from_secs(5),
        |cache| {
            cache.clear_with_write(
                || {},
                |_path, _text| Err(std::io::Error::other("injected clear write failure")),
            )
        },
        |report| panic!("a failed write is reported by the clear, not as a stall: {report}"),
    );

    assert!(
        !cleared,
        "a failed empty-file write must not report success"
    );
    assert_eq!(
        cache.pending_clears.load(Ordering::SeqCst),
        1,
        "a failed clear must keep cached reads off the previous account's rows"
    );
    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "the raised pending-clear gate must answer no cached rows"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        before,
        "a failed clear must leave the previous cache file byte for byte"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A startup clear that finishes before the bound still publishes the empty
// file and returns success, so the browser flow keeps its guarantee that no
// previous account's rows remain when it starts.
#[test]
fn a_startup_clear_that_finishes_publishes_the_empty_file() {
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    let root = scratch_dir("clear-blocking-finishes");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    let cleared = cache.clear_blocking_within(
        Duration::from_secs(5),
        |cache| cache.clear_with(|| {}),
        |report| panic!("a finishing clear must not report a failure: {report}"),
    );

    assert!(cleared, "a finishing clear must report success");
    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the startup clear publishes the empty cache file"
    );
    assert_eq!(
        cache.pending_clears.load(Ordering::SeqCst),
        0,
        "a finished clear lowers the pending-clear gate"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A startup clear whose helper ends without finishing (a panic before it
// publishes the empty file) must not report success: the previous account's
// rows may still be on disk, so the launch has to leave the pending-clear gate
// raised, report why the browser sign-in is skipped, and leave the file alone
// for the abandoned helper's replacement to retry.
#[test]
fn a_startup_clear_that_ends_without_finishing_stays_gated_and_reports_it() {
    use std::sync::atomic::Ordering;
    use std::sync::mpsc;
    use std::time::Duration;

    let root = scratch_dir("clear-blocking-disconnected");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let before = std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap();
    let (reported, reported_rx) = mpsc::channel();

    let cleared = cache.clear_blocking_within(
        Duration::from_secs(5),
        |_cache| panic!("injected startup clear panic"),
        |report| {
            let _ = reported.send(report);
        },
    );

    assert!(
        !cleared,
        "a helper that ended without clearing must not report success"
    );
    assert_eq!(
        cache.pending_clears.load(Ordering::SeqCst),
        1,
        "an unfinished clear must keep cached reads off the previous account's rows"
    );
    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "the raised pending-clear gate must answer no cached rows"
    );
    let report = reported_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("the ended helper is reported");
    assert!(
        report.contains("the clear thread ended without finishing"),
        "the report must name the ended helper, got: {report}"
    );
    assert!(
        report.contains("browser sign-in will not start"),
        "the report must say the sign-in was not started, got: {report}"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        before,
        "an unfinished clear must leave the previous cache file byte for byte"
    );
    std::fs::remove_dir_all(&root).unwrap();
}
