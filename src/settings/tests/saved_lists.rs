//! Settings saved-list tests: a repeated `user_playlist=` line loads each
//! saved list in file order, the `user_playlist_remote=` ids that follow
//! them bind by name, the id cap trims a corrupted line, and a
//! player-sized list survives the parse whole.

use super::*;

// The saved song lists are a repeated `user_playlist=` line: every
// valid line loads in file order, and a line without a `:`, a blank
// name, or an empty id list is skipped without failing the load. The
// whole list must round-trip through `to_text` → `from_text` untouched.
#[test]
fn user_playlist_lines_round_trip_and_skip_the_malformed_ones() {
    let text = "user_playlist=Morning Drive:song-1, song-2 ,song-3\n\
                user_playlist:no\n\
                user_playlist=:song-1\n\
                user_playlist=   :song-1\n\
                user_playlist=Empty list:\n\
                user_playlist=Bad\u{1b}Name:song-1\n\
                ignore-me=x\n";
    let settings = Settings::from_text(text);
    assert_eq!(settings.saved_playlists().len(), 1);
    let saved = &settings.saved_playlists()[0];
    assert_eq!(saved.name, "Morning Drive");
    assert_eq!(saved.song_ids, vec!["song-1", "song-2", "song-3"]);

    // A hand-edited padded name stores the trimmed form, the same name the
    // Save list panel would save.
    let padded = Settings::from_text("user_playlist=  Morning Drive  :song-1\n");
    assert_eq!(padded.saved_playlists()[0].name, "Morning Drive");

    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert!(
        settings
            .to_text()
            .contains("user_playlist=Morning Drive:song-1,song-2,song-3")
    );
    // A default snapshot writes no saved-list lines at all.
    assert!(!Settings::default().to_text().contains("user_playlist"));
}

// The remote Apple Music id a signed-in save created is a
// `user_playlist_remote=<name>:<playlist-id>` line after the saved-list lines.
// A line without a `:`, a blank name or id, or a name no saved list carries
// is skipped; a later line for the same name replaces an earlier one; and the
// whole map round-trips through `to_text` → `from_text`.
#[test]
fn user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones() {
    let text = "user_playlist=Mix:song-1\n\
                user_playlist_remote= Mix :p.1\n\
                user_playlist_remote=no-colon\n\
                user_playlist_remote=:p.2\n\
                user_playlist_remote=   :p.4\n\
                user_playlist_remote=Mix:\n\
                user_playlist_remote=Gone:p.3\n\
                user_playlist_remote= Mix : p.9 \n\
                ignore-me=x\n";
    let settings = Settings::from_text(text);

    assert_eq!(settings.saved_playlists().len(), 1);
    assert_eq!(
        settings
            .saved_playlist_remotes()
            .get("Mix")
            .map(String::as_str),
        Some("p.9"),
        "a later line for the same name replaces the earlier one"
    );
    assert_eq!(settings.saved_playlist_remotes().len(), 1);
    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert!(
        settings
            .to_text()
            .contains("user_playlist=Mix:song-1\nuser_playlist_remote=Mix:p.9\n")
    );
    assert!(
        !Settings::default()
            .to_text()
            .contains("user_playlist_remote")
    );

    // A remote line before its saved-list line names no list yet, so it is
    // skipped; the writer's order (saved lists first) never produces that.
    let out_of_order =
        Settings::from_text("user_playlist_remote=Mix:p.1\nuser_playlist=Mix:song-1\n");
    assert!(out_of_order.saved_playlist_remotes().is_empty());

    // The naming panel and the remote commands both refuse a name or id with
    // a control character, so a hand-edited line must not smuggle one in.
    let control =
        Settings::from_text("user_playlist=Mix:song-1\nuser_playlist_remote=Mix:p.\u{1b}2\n");
    assert!(control.saved_playlist_remotes().is_empty());
}

// A saved list's line is as unbounded as the Recently Played line: a damaged
// or hand-edited 1 MiB file can carry hundreds of thousands of comma-split
// ids on one `user_playlist=` row. The parse keeps only the leading
// SAVED_PLAYLIST_ID_LIMIT ids, so the snapshot (and the per-message comparison
// of it) stays bounded, and the next save writes the shortened line back.
#[test]
fn a_bloated_user_playlist_line_keeps_only_the_leading_ids() {
    let ids: Vec<String> = (0..text::SAVED_PLAYLIST_ID_LIMIT + 25)
        .map(|index| format!("song-{index}"))
        .collect();
    let bloated = format!("user_playlist=Huge:{}\n", ids.join(","));

    let settings = Settings::from_text(&bloated);
    let kept = &settings.saved_playlists()[0].song_ids;

    assert_eq!(kept.len(), text::SAVED_PLAYLIST_ID_LIMIT);
    assert_eq!(kept.first().map(String::as_str), Some("song-0"));
    let last_kept = format!("song-{}", text::SAVED_PLAYLIST_ID_LIMIT - 1);
    assert_eq!(kept.last().map(String::as_str), Some(last_kept.as_str()));
    // Re-saving writes only the kept ids, so the line shrinks back.
    let written = Settings::from_text(&settings.to_text()).to_text();
    let line = written
        .lines()
        .find(|line| line.starts_with("user_playlist="))
        .expect("the snapshot still carries the saved list");
    assert_eq!(line.split(',').count(), text::SAVED_PLAYLIST_ID_LIMIT);
    assert!(!written.contains(&format!("song-{},", text::SAVED_PLAYLIST_ID_LIMIT)));
}

// The cap only trims a corrupted line. A list as large as a full browse fetch
// (MAX_PAGES × 100 rows) is what the player itself can save, and it survives
// whole.
#[test]
fn a_player_sized_user_playlist_survives_the_parse() {
    let ids: Vec<String> = (0..1000).map(|index| format!("song-{index}")).collect();
    let line = format!("user_playlist=Big:{}\n", ids.join(","));

    let settings = Settings::from_text(&line);
    let kept = &settings.saved_playlists()[0].song_ids;

    assert_eq!(kept.len(), 1000);
    assert_eq!(kept.first().map(String::as_str), Some("song-0"));
    assert_eq!(kept.last().map(String::as_str), Some("song-999"));
}
