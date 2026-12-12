//! Settings bookmark tests: the `bookmark=<url>` row's saved-order round
//! trip, the control-character row the parse refuses, and the merge rule
//! that keeps this process's bookmarks while taking another player's.

use super::*;

// Stream bookmarks are one `bookmark=<url>` line each, in saved order. An
// empty value is skipped and reported; the two written URLs round-trip in the
// order the file carried, and a default snapshot writes no line at all.
#[test]
fn bookmarks_round_trip_in_saved_order() {
    let text = "bookmark=https://one.example/live\n\
                bookmark=   \n\
                bookmark= https://two.example/stream \n";
    let (settings, reports) = Settings::from_text_with_reports(text);

    assert_eq!(
        settings.bookmarks(),
        &[
            "https://one.example/live".to_string(),
            "https://two.example/stream".to_string()
        ]
    );
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'bookmark' value '' cannot be used"),
        "{:?}",
        reports[0]
    );

    let written = settings.to_text();
    assert!(written.contains("bookmark=https://one.example/live\n"));
    let first = written.find("bookmark=https://one.example/live").unwrap();
    let second = written.find("bookmark=https://two.example/stream").unwrap();
    assert!(
        first < second,
        "the saved order must survive the round trip"
    );
    assert_eq!(Settings::from_text(&written), settings);
    assert!(!Settings::default().to_text().contains("bookmark="));
}

// A saved bookmark is a URL, and the Play URL panel and the remote `bookmark`
// command both refuse one carrying a control character. A hand-edited line must
// not smuggle an escape sequence into the saved list, so the parse skips and
// reports it like any other unusable value while the other lines still load.
#[test]
fn a_bookmark_line_with_a_control_character_is_skipped_and_reported() {
    let text = "bookmark=https://one.example/live\n\
                bookmark=https://two.example/\u{1b}[31mred\n\
                bookmark=https://three.example/stream\n";
    let (settings, reports) = Settings::from_text_with_reports(text);

    assert_eq!(
        settings.bookmarks(),
        &[
            "https://one.example/live".to_string(),
            "https://three.example/stream".to_string()
        ]
    );
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(reports[0].contains("'bookmark' value"), "{:?}", reports[0]);
    assert!(!reports[0].contains('\u{1b}'), "{:?}", reports[0]);
}

// A bookmark this process added merges like the other player-owned lists: it
// stays on this process's save, and a bookmark another player added is taken
// when this process left its own list alone.
#[test]
fn merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers() {
    let base = Settings::default();
    let mut ours = base.clone();
    ours.set_bookmarks(vec!["https://ours.example/live".to_string()]);
    let mut theirs = base.clone();
    theirs.volume = 0.9;

    let merged = ours.merged_with(&base, &theirs);
    assert_eq!(
        merged.bookmarks(),
        &["https://ours.example/live".to_string()]
    );
    assert_eq!(merged.volume, 0.9);

    let mut theirs_with_bookmark = base.clone();
    theirs_with_bookmark.set_bookmarks(vec!["https://theirs.example/live".to_string()]);
    let merged = base.merged_with(&base, &theirs_with_bookmark);
    assert_eq!(
        merged.bookmarks(),
        &["https://theirs.example/live".to_string()]
    );
}
