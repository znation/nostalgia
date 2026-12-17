//! The Preferences panel's title box: its seeded text, submit, the preview
//! that follows the box, and the saved window title both feed.

use super::*;

use super::window_tests::make_current_track_known;
use crate::settings::MAX_TITLE_FORMAT_BYTES;
use crate::ui::views::{
    PREFERENCES_TITLE_CONTROL_NOTE, PREFERENCES_TITLE_LINE_BREAK_NOTE,
    PREFERENCES_TITLE_TOO_LONG_NOTE,
};

// Opening the panel seeds the title box from the saved format; a keystroke
// stores the typed text and clears a stale inline note.
#[test]
fn toggle_preferences_seeds_the_title_box_and_title_changes_clear_the_note() {
    let (mut player, _state) = test_player();
    player.title_format = Some("%a - %t".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    assert_eq!(player.preferences_title_text, "%a - %t");
    player.preferences_note = Some("stale".to_string());

    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("  %t [%l] ".to_string()),
    );
    assert_eq!(player.preferences_title_text, "  %t [%l] ");
    assert!(player.preferences_note.is_none());
}

// Enter in the title box saves the trimmed format, which the window title and
// the Now Playing bar (and so the marquee) render on the next update; an
// empty box clears the format and restores the built-in naming. Both reach
// the settings snapshot the player saves.
#[test]
fn preferences_title_submit_saves_the_format_and_empty_restores_builtin() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("  %a - %t  ".to_string()),
    );
    let saves_before = store.snapshots().len();
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert!(!player.preferences_open);
    assert_eq!(player.title_format.as_deref(), Some("%a - %t"));
    assert_eq!(
        player.window_title(),
        "The Sample Band - Opening - nostalgia"
    );
    assert_eq!(
        player.now_playing_label(Some("song-1")),
        "The Sample Band - Opening"
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), saves_before + 1);
    assert_eq!(snapshots.last().unwrap().title_format(), Some("%a - %t"));

    let _ = update(&mut player, Message::TogglePreferences);
    assert_eq!(player.preferences_title_text, "%a - %t");
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("   ".to_string()),
    );
    let saves_before = store.snapshots().len();
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert_eq!(player.title_format, None);
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia"
    );
    assert_eq!(player.now_playing_label(Some("song-1")), "Opening");
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), saves_before + 1);
    assert_eq!(snapshots.last().unwrap().title_format(), None);
}

// The title submit does not validate tokens: an unknown one is saved as
// typed and renders verbatim, like the presentation formatter already does.
#[test]
fn preferences_title_submit_keeps_an_unknown_token_verbatim() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%x %t".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert_eq!(player.title_format.as_deref(), Some("%x %t"));
    assert_eq!(player.window_title(), "%x Opening - nostalgia");
}

// A multi-line paste cannot become a format: the settings file stores the
// format on one row, so the submit keeps the panel open with the note and
// saves nothing rather than letting the writer flatten the break into a space.
#[test]
fn preferences_title_submit_refuses_a_line_break_and_saves_nothing() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    for typed in ["  %a\n%t  ", "  %a\r%t  "] {
        let _ = update(&mut player, Message::TogglePreferences);
        let _ = update(
            &mut player,
            Message::PreferencesTitleChanged(typed.to_string()),
        );
        let saves_before = store.snapshots().len();
        let _ = update(&mut player, Message::PreferencesTitleSubmitted);
        assert!(
            player.preferences_open,
            "{typed:?} must keep the panel open"
        );
        assert_eq!(player.title_format, None, "{typed:?} must save nothing");
        assert_eq!(
            player.preferences_note.as_deref(),
            Some(PREFERENCES_TITLE_LINE_BREAK_NOTE),
            "{typed:?}"
        );
        assert_eq!(
            store.snapshots().len(),
            saves_before,
            "{typed:?} must not reach the saved snapshot"
        );
        assert_eq!(player.preferences_title_text, typed);
        let _ = update(&mut player, Message::TogglePreferences);
    }
}

// A control character other than a line break is refused like a line break:
// the settings codec and the remote commands refuse one too, so the box stays
// open with its own note and saves nothing.
#[test]
fn preferences_title_submit_refuses_a_control_character_and_saves_nothing() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    for typed in ["  %a\t%t  ", "  %a\u{1b}[1m%t  "] {
        let _ = update(&mut player, Message::TogglePreferences);
        let _ = update(
            &mut player,
            Message::PreferencesTitleChanged(typed.to_string()),
        );
        let saves_before = store.snapshots().len();
        let _ = update(&mut player, Message::PreferencesTitleSubmitted);
        assert!(
            player.preferences_open,
            "{typed:?} must keep the panel open"
        );
        assert_eq!(player.title_format, None, "{typed:?} must save nothing");
        assert_eq!(
            player.preferences_note.as_deref(),
            Some(PREFERENCES_TITLE_CONTROL_NOTE),
            "{typed:?}"
        );
        assert_eq!(
            store.snapshots().len(),
            saves_before,
            "{typed:?} must not reach the saved snapshot"
        );
        assert_eq!(player.preferences_title_text, typed);
        let _ = update(&mut player, Message::TogglePreferences);
    }
}

// A format past the byte cap cannot be saved: the settings store refuses a
// save that would carry the file over the loader's read cap, so the submit
// keeps the panel open with the inline note and saves nothing. The cap itself
// is accepted, and typing clears the refusal so the at-cap format then saves.
#[test]
fn preferences_title_submit_refuses_a_format_past_the_cap_and_saves_nothing() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let too_long = "x".repeat(MAX_TITLE_FORMAT_BYTES + 1);
    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged(too_long.clone()),
    );
    let saves_before = store.snapshots().len();
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert!(
        player.preferences_open,
        "the cap refusal must keep the panel open"
    );
    assert_eq!(player.title_format, None, "the refusal must save nothing");
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_TITLE_TOO_LONG_NOTE),
        "the panel must carry the refusal"
    );
    assert_eq!(
        store.snapshots().len(),
        saves_before,
        "the refusal must not reach the saved snapshot"
    );
    assert_eq!(player.preferences_title_text, too_long);

    // Typing clears the refusal, and a format exactly at the cap saves.
    let at_cap = "x".repeat(MAX_TITLE_FORMAT_BYTES);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged(at_cap.clone()),
    );
    assert_eq!(player.preferences_note, None, "typing clears the refusal");
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert!(
        !player.preferences_open,
        "a format at the cap closes the panel"
    );
    assert_eq!(player.title_format.as_deref(), Some(at_cap.as_str()));
}

// The cap measures the trimmed text the write would store, not the box's raw
// text: padding past the cap trims away, and a format whose trimmed form is
// exactly at the cap saves as that trimmed text.
#[test]
fn the_title_format_cap_measures_the_trimmed_text() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::TogglePreferences);
    // The core is exactly at the cap; the trailing padding pushes the raw text
    // over it, and the write stores the trimmed text, not the padded one.
    let mut typed = "x".repeat(MAX_TITLE_FORMAT_BYTES - 2);
    typed.push_str("hi  ");
    assert!(
        typed.len() > MAX_TITLE_FORMAT_BYTES,
        "the raw text must exceed the cap"
    );
    let _ = update(&mut player, Message::PreferencesTitleChanged(typed));
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert!(
        !player.preferences_open,
        "the trimmed format is at the cap, not over it"
    );
    let expected = format!("{}hi", "x".repeat(MAX_TITLE_FORMAT_BYTES - 2));
    assert_eq!(player.title_format.as_deref(), Some(expected.as_str()));
}

// The panel's preview reads the box text, not the saved format, and follows
// typing without saving anything.
#[test]
fn the_title_preview_follows_the_box_text_not_the_saved_format() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    player.title_format = Some("%a - %t".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%t".to_string()),
    );
    assert_eq!(player.title_format_preview(), "Opening");

    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%a".to_string()),
    );
    assert_eq!(player.title_format_preview(), "The Sample Band");
    assert_eq!(player.title_format.as_deref(), Some("%a - %t"));
}

// The preview renders every token against the current track's full metadata.
#[test]
fn the_title_preview_renders_album_year_genre_and_length() {
    let (mut player, state) = test_player();
    let song = crate::sample_library::sample_library()
        .first_song()
        .expect("the sample library has songs");
    player.known_tracks.insert(
        "song-1".to_string(),
        crate::ui::views::KnownTrack::from_song(song, "1. ".to_string()),
    );
    state.blocking_lock().current_track = Some("song-1".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%b (%y) %g / %l".to_string()),
    );
    assert_eq!(
        player.title_format_preview(),
        "First Record (2001) Rock / 3:30"
    );
}

// The preview renders the composer, disc, and rating tokens against the
// current track without touching the saved format.
#[test]
fn the_title_preview_renders_composer_disc_and_rating() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    let track = player
        .known_tracks
        .get_mut("song-1")
        .expect("the current track is recorded");
    track.composer = "Sam Ample".to_string();
    track.disc_number = Some(2);
    track.content_rating = Some(crate::library::ContentRating::Clean);
    player.title_format = Some("%a - %t".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%c|%d|%r".to_string()),
    );
    assert_eq!(player.title_format_preview(), "Sam Ample|2|Clean");
    assert_eq!(player.title_format.as_deref(), Some("%a - %t"));
}

// With no track current the preview uses the sample library's first song, and
// an empty or all-spaces box previews the built-in naming; an unknown token
// stays verbatim.
#[test]
fn the_title_preview_falls_back_to_the_sample_song_and_built_in_naming() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("   ".to_string()),
    );
    assert_eq!(
        player.title_format_preview(),
        "1. The Sample Band - Opening"
    );

    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%x %t".to_string()),
    );
    assert_eq!(player.title_format_preview(), "%x Opening");
}

// Enter saves the box text the last preview showed, so the window title begins
// with exactly that preview.
#[test]
fn the_saved_window_title_starts_with_the_last_preview() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesTitleChanged("%a - %t".to_string()),
    );
    let preview = player.title_format_preview();
    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert!(player.title_format.is_some());
    assert_eq!(player.window_title(), format!("{preview} - nostalgia"));
}
