//! Settings resume-position and note tests: the per-song `resume-<id>` and
//! `note-<id>` lines round-trip, their unusable forms report instead of
//! resetting silently, and a repeated id takes the file's later row.

use super::*;

// The resume rows round-trip like the id rows around them, and their two
// unusable forms — a non-number of seconds and an id-less key — report
// instead of resetting silently.
#[test]
fn resume_position_lines_round_trip_and_skip_the_malformed_values() {
    let none = Settings::default();
    assert_eq!(none.resume_positions.len(), 0);
    assert!(
        !none.to_text().contains("resume-"),
        "an empty map writes no resume line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").resume_positions,
        BTreeMap::new(),
        "a missing resume line must fall back to no position"
    );

    let mut saved = none.clone();
    saved.resume_positions.insert("song-1".to_string(), 12);
    saved.resume_positions.insert("album-9".to_string(), 305);
    let text = saved.to_text();
    assert!(text.contains("resume-song-1=12"), "{text}");
    assert!(text.contains("resume-album-9=305"), "{text}");
    assert_eq!(
        Settings::from_text(&text),
        saved,
        "both rows must survive the round trip"
    );

    // A non-number of seconds is unusable and is reported; the line loads
    // nothing and the other lines still load.
    let (loaded, reports) = Settings::from_text_with_reports("resume-song-1=abc\nvolume=0.25\n");
    assert_eq!(loaded.resume_positions, BTreeMap::new());
    assert_eq!(loaded.volume, 0.25);
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'resume-song-1' value 'abc' cannot be used"),
        "{:?}",
        reports[0]
    );

    // An empty seconds value and an id-less key are unusable too.
    let (loaded, reports) = Settings::from_text_with_reports("resume-song-1=\nresume-=5\n");
    assert_eq!(loaded.resume_positions, BTreeMap::new());
    assert_eq!(reports.len(), 2, "{reports:?}");
}

// The note rows round-trip like the resume rows beside them, and their two
// unusable forms — an empty note and an id-less key — report instead of
// resetting silently.
#[test]
fn note_lines_round_trip_and_skip_the_malformed_values() {
    let none = Settings::default();
    assert_eq!(none.notes.len(), 0);
    assert!(
        !none.to_text().contains("note-"),
        "an empty map writes no note line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").notes,
        BTreeMap::new().into(),
        "a missing note line must fall back to no note"
    );

    let mut saved = none.clone();
    let mut notes = BTreeMap::new();
    notes.insert("song-1".to_string(), "Great take".to_string());
    notes.insert("album-9".to_string(), "Buy this one".to_string());
    saved.set_notes(notes);
    let text = saved.to_text();
    assert!(text.contains("note-song-1=Great take"), "{text}");
    assert!(text.contains("note-album-9=Buy this one"), "{text}");
    assert_eq!(
        Settings::from_text(&text),
        saved,
        "both rows must survive the round trip"
    );

    // An empty note is unusable (the file cannot tell it from a deleted
    // note) and an id-less key is unusable too; both are reported, and the
    // other lines still load.
    let (loaded, reports) =
        Settings::from_text_with_reports("note-song-1=\nnote-=5\nvolume=0.25\n");
    assert_eq!(loaded.notes, BTreeMap::new().into());
    assert_eq!(loaded.volume, 0.25);
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(
        reports.iter().any(|report| report.contains("line 1")),
        "the empty note's line number must be reported: {reports:?}"
    );
}

// The note rows behave like the resume rows below: a repeated id is the
// file's later row, so a hand-appended correction wins over the row above it.
#[test]
fn a_later_note_line_replaces_an_earlier_one_for_the_same_id() {
    let (loaded, reports) =
        Settings::from_text_with_reports("note-song-1=First\nnote-song-1=Second\n");
    assert!(reports.is_empty(), "{reports:?}");
    assert_eq!(
        loaded.notes.get("song-1"),
        Some(&"Second".to_string()),
        "the later row must win"
    );
}

// Repeated rows for one id are the file's later row, like the preset rows:
// a hand-appended correction wins over the row above it.
#[test]
fn a_later_resume_line_replaces_an_earlier_one_for_the_same_id() {
    let (loaded, reports) =
        Settings::from_text_with_reports("resume-song-1=12\nresume-song-1=47\n");
    assert!(reports.is_empty(), "{reports:?}");
    assert_eq!(
        loaded.resume_positions.get("song-1"),
        Some(&47),
        "the later row must win"
    );
}
