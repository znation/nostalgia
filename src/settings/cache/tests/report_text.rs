//! The cache failure reports: what each failure tells the user about the
//! file, the level, the cause, and what was lost, so a cache problem reads as
//! a diagnosis rather than a silent fallback.

use super::super::read::oversized_cache_error;
use super::super::reports::{
    cache_clear_lock_failure_report, cache_lock_failure_report, cache_oversized_write_report,
    cache_serialize_failure_report, cache_write_failure_report, cache_writer_close_timeout_report,
    cache_writer_flush_timeout_report, cache_writer_spawn_failure_report,
    foreign_cache_symlink_report, unsafe_cache_dir_report,
};
use super::*;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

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

// A flush that gives up on a wedged write must say why the sign-in clear did
// not run, so the previous account's rows still on disk are not mistaken for a
// successful clear.
#[test]
fn cache_writer_flush_timeout_report_names_the_bound_and_the_skipped_clear() {
    let report = cache_writer_flush_timeout_report(std::time::Duration::from_secs(5));
    assert!(report.contains("within 5s"), "{report}");
    assert!(report.contains("will not publish"), "{report}");
    assert!(
        report.contains("previous account's cached rows"),
        "{report}"
    );
}
