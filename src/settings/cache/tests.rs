mod read_guards;

use super::lock::CACHE_LOCK_WAIT;
use super::read::oversized_cache_error;
use super::reports::{
    cache_clear_lock_failure_report, cache_lock_failure_report, cache_oversized_write_report,
    cache_read_failure_report, cache_serialize_failure_report, cache_write_failure_report,
    cache_writer_close_timeout_report, cache_writer_spawn_failure_report,
    foreign_cache_symlink_report, unsafe_cache_dir_report,
};
use super::*;
use crate::library::{Album, Artist, Song};
#[cfg(unix)]
use crate::test_support::set_mode;
use crate::test_support::{age_file, sample_album, sample_artist, sample_song, scratch_dir};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

fn artists() -> Vec<Artist> {
    vec![sample_artist()]
}

// `Artist::album_count` is derived display data serde skips, so a cached
// row reads back with it zeroed: the cache keeps the library's shape, and
// the serving handler recomposes the labels from that shape.
fn uncached_artist_count() -> Artist {
    Artist {
        album_count: 0,
        ..sample_artist()
    }
}

fn songs() -> Vec<Song> {
    vec![sample_song()]
}

#[test]
fn a_written_level_reads_back_through_the_same_key() {
    let root = scratch_dir("roundtrip");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    cache.write_level_blocking(LEVEL_SONGS, &songs());

    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read, vec![uncached_artist_count()]);
    let read: Vec<Song> = cache.read_level(LEVEL_SONGS).expect("songs cached");
    assert_eq!(read, songs());
    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ALBUMS),
        None,
        "a level never written reads as no cache"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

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

#[test]
fn the_cache_file_sits_beside_the_settings_file_and_carries_every_level() {
    let root = scratch_dir("path");
    let settings = root.join("settings.ini");
    let cache = BrowseCache::beside_settings(Some(&settings));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert_eq!(
        std::fs::read_to_string(root.join(CACHE_FILE_NAME)).unwrap(),
        format!(
            r#"{{"{}":[{{"id":"artist-1","name":"The Sample Band"}}]}}"#,
            LEVEL_ARTISTS
        ),
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// The reader refuses a file over `MAX_CACHE_BYTES`, so a write must not
// publish one: the previous file would become unreadable and another
// process's next write would see an empty snapshot and drop the levels it
// already held. The cap is injected small so the same check runs without a
// 16 MiB fixture.
#[test]
fn a_write_over_the_read_cap_is_refused_and_keeps_the_previous_file() {
    let root = scratch_dir("write-cap");
    let path = root.join(CACHE_FILE_NAME);
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let before = std::fs::read_to_string(&path).unwrap();

    cache.write_level_within(LEVEL_SONGS, &songs(), 16, || {});

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        before,
        "the refused write must leave the previous cache file intact"
    );
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read, vec![uncached_artist_count()]);
    assert_eq!(
        cache.read_level::<Song>(LEVEL_SONGS),
        None,
        "the refused level must not be in the snapshot"
    );

    // A later ordinary write still succeeds and does not splice in the
    // refused oversized text from the in-memory snapshot.
    let mut album = sample_album();
    album.title = "Second".to_string();
    cache.write_level_blocking(LEVEL_ALBUMS, &[album]);
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read, vec![uncached_artist_count()]);
    assert_eq!(cache.read_level::<Song>(LEVEL_SONGS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// An existing cache file the reader refuses (over the read cap, unreadable,
// or an I/O error) used to load as an empty snapshot. A write then replaced
// the whole file with only its own level, silently dropping every other
// cached level. The write must skip and leave the file unchanged.
#[test]
fn a_write_over_an_unreadable_cache_file_keeps_the_levels_it_holds() {
    use std::io::Write;

    let root = scratch_dir("unreadable-existing");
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
    let before = std::fs::read(&path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));

    let before_writes = cache.write_count();
    cache.write_level_blocking(LEVEL_SONGS, &songs());

    assert_eq!(
        cache.write_count(),
        before_writes,
        "a write must not replace an existing cache file it could not read"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the unreadable cache file must be left unchanged"
    );
    assert_eq!(cache.read_level::<Song>(LEVEL_SONGS), None);

    // Removing the bad file lets the next write start a fresh cache instead
    // of wedging every later update on the saved read error.
    std::fs::remove_file(&path).unwrap();
    cache.write_level_blocking(LEVEL_SONGS, &songs());
    assert_eq!(
        cache.read_level::<Song>(LEVEL_SONGS).expect("songs cached"),
        songs()
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn cache_read_failure_report_names_the_file_the_level_and_the_kept_file() {
    let report = cache_read_failure_report(
        Path::new("/cfg/nostalgia/browse-cache.json"),
        LEVEL_SONGS,
        &io::Error::other("the cache file is larger than the cap"),
    );
    assert!(
        report.contains("/cfg/nostalgia/browse-cache.json"),
        "{report}"
    );
    assert!(report.contains(LEVEL_SONGS), "{report}");
    assert!(report.contains("larger than the cap"), "{report}");
    assert!(report.contains("left unchanged"), "{report}");
    assert!(report.contains("not dropped"), "{report}");
}

#[test]
fn writing_one_level_preserves_the_others() {
    let root = scratch_dir("preserve");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    let mut album = sample_album();
    album.title = "Second".to_string();
    cache.write_level_blocking(LEVEL_ALBUMS, &[album]);

    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read, vec![uncached_artist_count()]);
    let read: Vec<Album> = cache.read_level(LEVEL_ALBUMS).expect("albums written");
    assert_eq!(
        read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
        ["Second"]
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A browse level is fetched again on every navigation, and the library
// usually answers with the rows the cache already holds. Rewriting the whole
// file (and syncing it) for that answer made a warm cache pay the file's
// size on iced's update thread; an unchanged level must leave the file alone.
#[test]
fn an_unchanged_level_does_not_rewrite_the_cache() {
    let root = scratch_dir("unchanged-level");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));

    let before = cache.write_count();
    let before_serialize = cache.serialize_count();
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(
        cache.write_count() - before,
        1,
        "the first write publishes the level"
    );
    assert_eq!(
        cache.serialize_count() - before_serialize,
        1,
        "the first write serializes the level"
    );

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(
        cache.write_count() - before,
        1,
        "rows the file already holds must not rewrite it"
    );
    assert_eq!(
        cache.serialize_count() - before_serialize,
        1,
        "rows this process already rendered must not serialize again"
    );

    let mut renamed = sample_artist();
    renamed.name = "Another Artist".to_string();
    cache.write_level_blocking(LEVEL_ARTISTS, &[renamed]);
    assert_eq!(
        cache.write_count() - before,
        2,
        "changed rows must still be published"
    );
    assert_eq!(
        cache.serialize_count() - before_serialize,
        2,
        "changed rows must be serialized"
    );

    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].name, "Another Artist");
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache that has only read the file has the level's text but not the typed
// rows' fingerprint. Its first unchanged write serializes once to compare, and
// then records the fingerprint so the next identical write skips serializing:
// the same warm-cache navigation the in-process path already skips.
#[test]
fn an_unchanged_level_is_not_serialized_again_after_a_reload() {
    let root = scratch_dir("unchanged-level-reload");
    let settings = root.join("settings.ini");
    BrowseCache::beside_settings(Some(&settings)).write_level_blocking(LEVEL_ARTISTS, &artists());

    let reloaded = BrowseCache::beside_settings(Some(&settings));
    let before_serialize = reloaded.serialize_count();
    reloaded.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(
        reloaded.serialize_count() - before_serialize,
        1,
        "the first write after a reload serializes once to compare the text"
    );
    reloaded.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(
        reloaded.serialize_count() - before_serialize,
        1,
        "the matched rows must be fingerprinted so the next write skips serializing"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// The first write reads the existing file's levels to preserve them while it
// splices its own level in. Reading them as raw text keeps every other level's
// bytes exactly as they are on disk; parsing them into `serde_json::Value` and
// rendering them again would normalize whitespace and number spellings in
// every level the writer is not touching.
#[test]
fn a_first_write_preserves_another_levels_raw_text() {
    let root = scratch_dir("first-write-raw-text");
    let path = root.join(CACHE_FILE_NAME);
    std::fs::create_dir_all(&root).unwrap();
    let raw_artists = r#"[ { "id" : "artist-raw" , "name" : "Raw Artist" } ]"#;
    std::fs::write(&path, format!(r#"{{"{LEVEL_ARTISTS}":{raw_artists}}}"#)).unwrap();

    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_SONGS, &songs());

    let written = std::fs::read_to_string(&path).unwrap();
    assert!(
        written.contains(raw_artists),
        "the untouched level's text must be carried through byte for byte: {written}"
    );
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read[0].id, "artist-raw");
    std::fs::remove_dir_all(&root).unwrap();
}

// The in-memory snapshot alone cannot justify a skip: a file removed after
// the snapshot was loaded no longer holds the level, so the next write must
// recreate it rather than leave the cache absent.
#[test]
fn an_unchanged_level_is_rewritten_when_the_file_is_gone() {
    let root = scratch_dir("unchanged-level-gone");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    std::fs::remove_file(root.join(CACHE_FILE_NAME)).unwrap();

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert!(
        root.join(CACHE_FILE_NAME).is_file(),
        "the level the snapshot still holds must be written back into a removed cache file"
    );
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

// A failed write may have published part of the file or nothing; the snapshot
// must not let the next identical write skip against text the file never took.
#[test]
fn a_failed_write_is_retried_for_the_same_level() {
    let root = scratch_dir("failed-write");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let attempted = std::cell::Cell::new(false);
    cache.write_level_using(
        LEVEL_ARTISTS,
        &artists(),
        MAX_CACHE_BYTES,
        CACHE_LOCK_WAIT,
        || {},
        |_, _| {
            attempted.set(true);
            Err(io::Error::other("disk full"))
        },
    );
    assert!(attempted.get(), "the injected write must run");

    let before = cache.write_count();
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(
        cache.write_count() - before,
        1,
        "the level the failed write never published must be written again"
    );
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

// Every write used to read and re-serialize the whole file, so a small
// level update paid for every other level's rows. The cache keeps the
// serialized levels from its first write: deleting the file in between
// must not lose the level that first write stored.
#[test]
fn a_later_write_keeps_the_levels_an_earlier_write_stored() {
    let root = scratch_dir("in-memory-levels");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    std::fs::remove_file(root.join(CACHE_FILE_NAME)).unwrap();

    let mut album = sample_album();
    album.title = "Second".to_string();
    cache.write_level_blocking(LEVEL_ALBUMS, &[album]);

    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read, vec![uncached_artist_count()]);
    let read: Vec<Album> = cache.read_level(LEVEL_ALBUMS).expect("albums written");
    assert_eq!(
        read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
        ["Second"]
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// Two players can run against one settings directory: the second's
// remote-control bind fails, but it still browses and caches. Each cache
// loads the file once and keeps its snapshot, so the first writer used to
// clobber the level the second stored. A file rewritten since the
// snapshot was loaded must be re-read before the new level is spliced in.
#[test]
fn a_write_after_another_cache_rewrote_the_file_keeps_its_levels() {
    let root = scratch_dir("two-writers");
    let settings = root.join("settings.ini");
    let first = BrowseCache::beside_settings(Some(&settings));
    let second = BrowseCache::beside_settings(Some(&settings));

    first.write_level_blocking(LEVEL_ARTISTS, &artists());

    let mut album = sample_album();
    album.title = "Second".to_string();
    second.write_level_blocking(LEVEL_ALBUMS, &[album]);

    first.write_level_blocking(LEVEL_SONGS, &songs());

    let read: Vec<Album> = first.read_level(LEVEL_ALBUMS).expect("albums kept");
    assert_eq!(
        read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
        ["Second"]
    );
    let read: Vec<Artist> = first.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read, vec![uncached_artist_count()]);
    let read: Vec<Song> = first.read_level(LEVEL_SONGS).expect("songs written");
    assert_eq!(read, songs());
    std::fs::remove_dir_all(&root).unwrap();
}

// Two players can write the cache at the same instant: the stamp check
// only notices a rewrite that already finished, so the first writer's
// snapshot could be published over the second's level. The write holds a
// cross-process lock from the snapshot read through the rename, so the
// second writer waits and then merges the first's level instead.
//
// The second writer waits with a test-injected budget, not the product's
// `CACHE_LOCK_WAIT`: the first writer deliberately holds the lock longer than
// the production wait, and a loaded host must not turn that hold into the
// failure. The first writer sleeps past `CACHE_LOCK_WAIT`, so a second writer
// still bounded by it is guaranteed to drop the albums level.
#[cfg(unix)]
#[test]
fn a_write_racing_another_cache_keeps_both_levels() {
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    const RACING_WAIT: Duration = Duration::from_secs(10);
    const HOLD_PAST_PRODUCTION_WAIT: Duration = Duration::from_millis(700);

    let root = scratch_dir("racing-writers");
    let settings = root.join("settings.ini");
    let first = BrowseCache::beside_settings(Some(&settings));
    let second = Arc::new(BrowseCache::beside_settings(Some(&settings)));
    let writer = Arc::new(Mutex::new(None));
    let (started, started_rx) = mpsc::channel();
    let writer_for_hook = Arc::clone(&writer);

    first.write_level_with(LEVEL_ARTISTS, &artists(), move || {
        // The second writer starts only once the first holds the lock.
        // Without the lock it loads its own (empty or complete) snapshot
        // and publishes before the first's rename lands, then the first
        // overwrites that with its stale snapshot and drops the albums
        // level; with the lock it waits out the hold and merges the first's
        // artists level.
        let second = Arc::clone(&second);
        let handle = std::thread::spawn(move || {
            let _ = started.send(());
            let mut album = sample_album();
            album.title = "Second".to_string();
            second.write_level_waiting(LEVEL_ALBUMS, &[album], RACING_WAIT, || {});
        });
        *writer_for_hook.lock().unwrap() = Some(handle);
        // Wait for the second writer to start, then hold the lock past the
        // production wait so the test pins the widened budget, not a lucky
        // schedule.
        let _ = started_rx.recv_timeout(Duration::from_secs(10));
        std::thread::sleep(HOLD_PAST_PRODUCTION_WAIT);
    });
    let writer = writer.lock().unwrap().take().expect("the hook ran");
    writer.join().unwrap();

    let read: Vec<Artist> = first.read_level(LEVEL_ARTISTS).expect("artists kept");
    assert_eq!(read, vec![uncached_artist_count()]);
    let read: Vec<Album> = first.read_level(LEVEL_ALBUMS).expect("albums kept");
    assert_eq!(
        read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
        ["Second"]
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write() {
    let root = scratch_dir("corrupt");
    let path = root.join(CACHE_FILE_NAME);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(&path, "not json at all").unwrap();
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));

    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("rewritten");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

// A first launch's boot fetch can land — and write the cache — before
// the first settings save runs, so the tree the cache builds is the one
// that will hold the later token-bearing settings file. It must be the
// same owner-only tree the save builds: the save leaves an existing
// directory's mode alone, so a umask-permissive directory here would
// never be tightened.
#[cfg(unix)]
#[test]
fn a_first_launch_cache_write_creates_the_settings_tree_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let root = scratch_dir("owner-only");
    let cache = BrowseCache::beside_settings(Some(&root.join("a/b/settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    for component in ["a", "a/b"] {
        let mode = std::fs::metadata(root.join(component))
            .expect("the cache built the settings tree")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o077,
            0,
            "group/world bits set on {component}: {mode:o}"
        );
    }
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache write killed between staging and its rename leaves its hidden
// sibling behind. The next write sweeps that debris once it is old enough,
// while leaving a fresh temp (which may belong to a write still in flight)
// and another file's temp alone.
#[test]
fn a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write() {
    let root = scratch_dir("stale-temp");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let stale = root.join(format!(".{CACHE_FILE_NAME}.tmp-999999-0"));
    let fresh = root.join(format!(".{CACHE_FILE_NAME}.tmp-999999-1"));
    let unrelated = root.join(".other.json.tmp-999999-0");
    std::fs::write(&stale, "partial").unwrap();
    std::fs::write(&fresh, "in flight").unwrap();
    std::fs::write(&unrelated, "other file's temp").unwrap();
    age_file(&stale, 1200);

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert!(
        !stale.exists(),
        "a cache write must sweep the stale temp a killed write left"
    );
    assert!(
        fresh.exists(),
        "a fresh temp may belong to an in-flight write"
    );
    assert!(
        unrelated.exists(),
        "another file's temp is not the cache's to remove"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A legacy group-writable settings directory is not safe for the cache
// file either: another account with those rights can plant a
// `browse-cache.json` symlink to a file it can read, and a cache write
// that followed the link would replace that file with cache JSON. The
// cache must refuse the directory and leave the link's target alone.
#[cfg(unix)]
#[test]
fn a_group_writable_settings_directory_refuses_a_planted_cache_symlink() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-dir");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    set_mode(&config, 0o775);
    let target = root.join("user-file.json");
    std::fs::write(&target, "user bytes\n").unwrap();
    let path = config.join(CACHE_FILE_NAME);
    symlink(&target, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert_eq!(std::fs::read_to_string(&target).unwrap(), "user bytes\n");
    let mut entries: Vec<_> = std::fs::read_dir(&config)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from(CACHE_FILE_NAME)],
        "the refused cache write must leave only the planted link"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache read must apply the write path's location guards too: a legacy
// group-writable settings directory lets another account plant a
// `browse-cache.json` symlink, and following it would serve that account's
// rows from a file of its choosing. The read must refuse the link and
// leave both the target and the link alone.
#[cfg(unix)]
#[test]
fn a_group_writable_settings_directory_refuses_a_planted_cache_symlink_on_read() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-read");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    set_mode(&config, 0o775);
    let target = root.join("attacker-cache.json");
    let planted = format!(
        r#"{{"{}":{}}}"#,
        LEVEL_ARTISTS,
        serde_json::to_string(&artists()).unwrap()
    );
    std::fs::write(&target, &planted).unwrap();
    let path = config.join(CACHE_FILE_NAME);
    symlink(&target, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "a cache link planted in a group-writable directory must not be read"
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), planted);
    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache link this account owns can point into a directory another account
// can write, which can plant the target (or a link to a private file it wants
// replaced with cache JSON). The cache must refuse the link out of the private
// tree on both its read and write paths and leave the target alone.
#[cfg(unix)]
#[test]
fn a_cache_link_into_a_group_writable_target_directory_is_refused() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-target-dir");
    let config = root.join("config");
    let shared = root.join("shared");
    let victim = root.join("victim");
    for directory in [&config, &victim] {
        std::fs::create_dir_all(directory).unwrap();
        set_mode(directory, 0o700);
    }
    std::fs::create_dir_all(&shared).unwrap();
    set_mode(&shared, 0o775);

    let target = victim.join("cache.json");
    std::fs::write(&target, "user bytes\n").unwrap();
    let planted = shared.join(CACHE_FILE_NAME);
    symlink(&target, &planted).unwrap();
    let path = config.join(CACHE_FILE_NAME);
    symlink(&planted, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&config.join("settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "user bytes\n",
        "a cache write through a writable target directory must leave the target alone"
    );
    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// The guard must not reject the supported case: a cache file symlinked by
// its owner in a private directory is still written through to its target.
#[cfg(unix)]
#[test]
fn a_cache_symlink_its_owner_created_in_a_private_directory_is_still_followed() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("owned-symlink");
    let private = root.join("config");
    std::fs::create_dir_all(&private).unwrap();
    set_mode(&private, 0o700);
    let target = root.join("cache.json");
    std::fs::write(&target, "{}").unwrap();
    let path = private.join(CACHE_FILE_NAME);
    symlink(&target, &path).unwrap();
    let cache = BrowseCache::beside_settings(Some(&private.join("settings.ini")));

    cache.write_level_blocking(LEVEL_ARTISTS, &artists());

    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    let read: Vec<Artist> = cache.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read, vec![uncached_artist_count()]);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn cache_clear_lock_failure_report_names_the_file_the_cost_and_the_still_clear() {
    let report = cache_clear_lock_failure_report(
        Path::new("/cfg/nostalgia/browse-cache.json"),
        &io::Error::other("another process holds the cache lock"),
    );
    assert!(
        report.contains("/cfg/nostalgia/browse-cache.json"),
        "{report}"
    );
    assert!(
        report.contains("another process holds the cache lock"),
        "{report}"
    );
    assert!(
        report.contains("still published an empty cache"),
        "{report}"
    );
    assert!(report.contains("previous Apple Music account"), "{report}");
}

#[test]
fn cache_lock_failure_report_names_the_file_the_level_and_the_loss() {
    let report = cache_lock_failure_report(
        Path::new("/cfg/nostalgia/browse-cache.json"),
        LEVEL_SONGS,
        &io::Error::other("another process holds the cache lock"),
    );
    assert!(
        report.contains("/cfg/nostalgia/browse-cache.json"),
        "{report}"
    );
    assert!(report.contains(LEVEL_SONGS), "{report}");
    assert!(
        report.contains("another process holds the cache lock"),
        "{report}"
    );
    assert!(report.contains("were not cached"), "{report}");
    assert!(report.contains("may show older rows"), "{report}");
    assert!(report.contains("close any other player"), "{report}");
}

#[test]
fn cache_serialize_failure_report_names_the_level_the_cause_and_the_loss() {
    let mut map = BTreeMap::new();
    map.insert(vec![1_u8], 1_u8);
    let error = serde_json::to_string(&map).expect_err("a byte-vector key is not JSON");
    let report = cache_serialize_failure_report(LEVEL_SONGS, &error);
    assert!(report.contains(LEVEL_SONGS), "{report}");
    assert!(report.contains(&error.to_string()), "{report}");
    assert!(report.contains("were not cached"), "{report}");
    assert!(report.contains("may show older rows"), "{report}");
}

#[test]
fn cache_write_failure_report_names_the_level_the_error_and_the_loss() {
    let report = cache_write_failure_report(
        Path::new("/cfg/nostalgia/browse-cache.json"),
        LEVEL_ARTISTS,
        &io::Error::other("no space left on device"),
    );
    assert!(
        report.contains("/cfg/nostalgia/browse-cache.json"),
        "{report}"
    );
    assert!(report.contains(LEVEL_ARTISTS), "{report}");
    assert!(report.contains("no space left on device"), "{report}");
    assert!(report.contains("may show older rows"), "{report}");
    assert!(report.contains("writable"), "{report}");
}

// The cache path is derived from the settings path, which can carry terminal
// controls from an environment variable; the report goes to the terminal, so
// the path must read as text instead of driving it.
#[test]
fn cache_write_failure_report_escapes_terminal_controls_in_the_path() {
    let path = Path::new("/cfg/nostalgia\u{1b}[31m\n/browse-cache.json");

    let report = cache_write_failure_report(path, LEVEL_ARTISTS, &io::Error::other("disk full"));

    assert!(!report.contains('\u{1b}'), "{report}");
    assert!(!report.contains('\n'), "{report}");
    assert!(report.contains("\\u{1b}[31m\\n"), "{report}");
}

// The read refusal names the offending file's length when the opened handle
// reported one, matching the write-side report, and falls back to the cap
// alone when the bounded read itself finds the overflow.
#[test]
fn oversized_cache_error_names_the_reported_size_and_the_cap() {
    assert_eq!(
        oversized_cache_error(Some(MAX_CACHE_BYTES + 42)).to_string(),
        format!(
            "the cache file is {} bytes, larger than the 16 MiB cap",
            MAX_CACHE_BYTES + 42
        )
    );
    assert_eq!(
        oversized_cache_error(None).to_string(),
        "the cache file is larger than the 16 MiB cap"
    );
}

#[test]
fn cache_oversized_write_report_names_the_size_the_cap_and_the_loss() {
    let report = cache_oversized_write_report(
        Path::new("/cfg/nostalgia/browse-cache.json"),
        LEVEL_SONGS,
        20_000_000,
        MAX_CACHE_BYTES,
    );
    assert!(
        report.contains("/cfg/nostalgia/browse-cache.json"),
        "{report}"
    );
    assert!(report.contains(LEVEL_SONGS), "{report}");
    assert!(report.contains("20000000 bytes"), "{report}");
    assert!(report.contains(&MAX_CACHE_BYTES.to_string()), "{report}");
    assert!(report.contains("were not cached"), "{report}");
    assert!(report.contains("may show older rows"), "{report}");
}

// A refused writer thread is not silent: the report must name the OS cause
// and the degraded fallback, so a user whose cache writes now run on iced's
// update thread can tell thread exhaustion from a cache bug.
#[test]
fn cache_writer_spawn_failure_report_names_the_cause_and_the_calling_thread() {
    let report = cache_writer_spawn_failure_report(&io::Error::other("no threads left"));
    assert!(
        report.contains("starting the offline browse cache writer thread failed"),
        "{report}"
    );
    assert!(report.contains("no threads left"), "{report}");
    assert!(report.contains("calling thread"), "{report}");
    assert!(report.contains("block the UI"), "{report}");
}

// A writer still writing when the drop bound expires must report the wait it
// lost and what that costs, so a quit that leaves the newest levels on disk
// behind does not look like a clean shutdown, and the bound is named in the
// log with the same duration the drop applied.
#[test]
fn cache_writer_close_timeout_report_names_the_bound_and_the_lost_levels() {
    let report = cache_writer_close_timeout_report(std::time::Duration::from_secs(5));
    assert!(report.contains("after 5s at shutdown"), "{report}");
    assert!(report.contains("exiting without waiting"), "{report}");
    assert!(report.contains("newest cached levels"), "{report}");
    assert!(report.contains("may not have been written"), "{report}");
}

#[test]
fn unsafe_cache_dir_report_names_the_directory_and_the_recovery() {
    let report = unsafe_cache_dir_report(
        Path::new("/cfg/nostalgia"),
        Path::new("/cfg/nostalgia/browse-cache.json"),
    );
    assert!(report.contains("/cfg/nostalgia"), "{report}");
    assert!(report.contains("writable by group or other"), "{report}");
    assert!(report.contains("chmod 700"), "{report}");
    assert!(report.contains("restart"), "{report}");
    assert!(report.contains("another file's rows"), "{report}");
}

#[test]
fn foreign_cache_symlink_report_names_the_link_and_the_recovery() {
    let report = foreign_cache_symlink_report(Path::new("/cfg/nostalgia/browse-cache.json"));
    assert!(
        report.contains("/cfg/nostalgia/browse-cache.json"),
        "{report}"
    );
    assert!(report.contains("symbolic link"), "{report}");
    assert!(report.contains("remove that link"), "{report}");
    assert!(report.contains("restart"), "{report}");
    assert!(report.contains("another file's rows"), "{report}");
}

#[test]
fn a_disabled_cache_reads_and_writes_nothing() {
    let cache = BrowseCache::disabled();
    cache.write_level_blocking(LEVEL_ARTISTS, &artists());
    assert_eq!(cache.read_level::<Artist>(LEVEL_ARTISTS), None);
}

#[test]
fn the_cache_path_follows_the_settings_path_or_is_disabled() {
    let root = scratch_dir("derive");
    let _ = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    assert!(
        std::fs::metadata(root.join(CACHE_FILE_NAME)).is_err(),
        "derivation alone creates no file"
    );

    // A settings path with no directory (a bare override) has nowhere to
    // sit the cache, so it is disabled rather than dropped in the
    // current directory.
    let bare = BrowseCache::beside_settings(Some(Path::new("settings.ini")));
    assert_eq!(bare.path, None);
    assert_eq!(BrowseCache::beside_settings(None).path, None);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_file_store_names_the_cache_file_beside_the_settings_file() {
    use crate::settings::file_store::FileStore;

    let root = scratch_dir("store");
    let store = FileStore::at(root.join("settings.ini"));
    assert_eq!(store.cache_path(), Some(root.join("browse-cache.json")));

    // A store with no resolved path disables the cache with it.
    let disabled =
        BrowseCache::beside_settings(FileStore::at(PathBuf::from("")).cache_path().as_deref());
    assert_eq!(disabled.path, None);
    std::fs::remove_dir_all(&root).unwrap();
}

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
            );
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

// The offline read path serves a level this process already wrote from its
// in-memory snapshot instead of re-reading and re-parsing the whole file,
// which is hundreds of milliseconds on a large library and runs once per
// level opened while offline.
#[test]
fn read_level_serves_a_written_level_without_rereading_the_file() {
    let root = scratch_dir("snapshot-read");
    let cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    cache.write_level_blocking(LEVEL_SONGS, &songs());
    let reads_before = cache.file_read_count();

    let read: Vec<Song> = cache.read_level(LEVEL_SONGS).expect("songs cached");
    assert_eq!(read, songs());
    assert_eq!(
        cache.file_read_count(),
        reads_before,
        "a level the snapshot holds must be served without a file read"
    );
    assert_eq!(
        cache.read_level::<Artist>(LEVEL_ARTISTS),
        None,
        "a level the snapshot lacks reads as no cache"
    );
    assert_eq!(
        cache.file_read_count(),
        reads_before,
        "an absent level must not force a file read either"
    );

    // A removed file is not served from a snapshot that still holds it: the
    // file read is retried and finds nothing, as before the snapshot path.
    std::fs::remove_file(root.join(CACHE_FILE_NAME)).unwrap();
    assert_eq!(cache.read_level::<Song>(LEVEL_SONGS), None);
    assert_eq!(
        cache.file_read_count(),
        reads_before + 1,
        "a removed file must fall back to the direct read"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A cache that has never written still pays for the whole file on its first
// offline level open; that read must store the per-level texts so opening
// another level does not re-read and re-parse the whole file. An external
// rewrite still forces a fresh read, as the stamp no longer names the file.
#[test]
fn a_cold_cache_reads_the_file_once_for_successive_levels() {
    let root = scratch_dir("cold-snapshot-read");
    let settings = root.join("settings.ini");
    let writer = BrowseCache::beside_settings(Some(&settings));
    writer.write_level_blocking(LEVEL_ARTISTS, &artists());
    writer.write_level_blocking(LEVEL_SONGS, &songs());

    let reader = BrowseCache::beside_settings(Some(&settings));
    let read: Vec<Artist> = reader.read_level(LEVEL_ARTISTS).expect("artists cached");
    assert_eq!(read, vec![uncached_artist_count()]);
    assert_eq!(
        reader.file_read_count(),
        1,
        "the first read fills the snapshot"
    );

    let read: Vec<Song> = reader.read_level(LEVEL_SONGS).expect("songs cached");
    assert_eq!(read, songs());
    assert_eq!(
        reader.file_read_count(),
        1,
        "a second cold level must be served from the snapshot the first read stored"
    );
    assert_eq!(
        reader.read_level::<Album>(LEVEL_ALBUMS),
        None,
        "a level the file lacks reads as no cache without another file read"
    );
    assert_eq!(reader.file_read_count(), 1);

    writer.write_level_blocking(LEVEL_ALBUMS, &[sample_album()]);
    let albums: Vec<Album> = reader
        .read_level(LEVEL_ALBUMS)
        .expect("the rewritten file's albums");
    assert_eq!(albums.len(), 1);
    assert_eq!(
        reader.file_read_count(),
        2,
        "an external rewrite still forces one fresh file read"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// Two players share the cache file. One rewrites it; the other's snapshot no
// longer names the file, so its next read must serve the new rows from the
// file rather than the snapshot's older text.
#[test]
fn a_read_after_another_cache_rewrote_the_file_serves_the_new_rows() {
    let root = scratch_dir("snapshot-read-rewrite");
    let settings = root.join("settings.ini");
    let reader = BrowseCache::beside_settings(Some(&settings));
    reader.write_level_blocking(LEVEL_ARTISTS, &artists());

    let writer = BrowseCache::beside_settings(Some(&settings));
    let mut album = sample_album();
    album.title = "Second".to_string();
    writer.write_level_blocking(LEVEL_ALBUMS, &[album]);

    let read: Vec<Album> = reader
        .read_level(LEVEL_ALBUMS)
        .expect("the rewritten file's albums");
    assert_eq!(
        read.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(),
        ["Second"]
    );
    std::fs::remove_dir_all(&root).unwrap();
}
