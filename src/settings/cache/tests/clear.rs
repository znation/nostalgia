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
