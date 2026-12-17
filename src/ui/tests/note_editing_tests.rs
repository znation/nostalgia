//! The Edit note box's open, prefill, line-break refusal, save, delete, and close flow,
//! and the remote set-note and clear-note commands, including the selected-row fallback
//! and the no-target no-op.

use super::*;

use crate::settings::MAX_NOTE_BYTES;
use crate::ui::views::{NOTE_EDIT_LINE_BREAK_NOTE, NOTE_EDIT_TOO_LONG_NOTE};

// The Edit note flow saves the typed note for the File info panel's track and
// the panel then draws it: open the box (empty prefill — no note is saved),
// type, submit, and the state map carries the note and the root view draws
// the `Notes:` line.
#[test]
fn edit_note_saves_and_draws_the_note() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert!(player.note_edit_open);
    assert!(player.note_edit_text.is_empty(), "no note is saved");

    let _ = update(&mut player, Message::NoteEditChanged("Great take".into()));
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!player.note_edit_open, "the submit closes the box");
    assert!(player.file_info_visible, "the File info panel stays open");
    assert_eq!(
        state
            .blocking_lock()
            .notes
            .get("song-1")
            .map(String::as_str),
        Some("Great take")
    );

    let texts: Vec<String> = captured_root_view_text_bounds(&player)
        .texts()
        .map(str::to_owned)
        .collect();
    assert!(
        texts.iter().any(|text| text == "Notes: Great take"),
        "the panel must draw the saved note: {texts:?}"
    );
}

// A multi-line paste cannot become a note: the settings file stores each note
// on one `note-<id>=` row, so the submit keeps the box open with the note and
// saves nothing rather than letting the writer flatten the break into a space.
#[test]
fn note_edit_submit_refuses_a_line_break_and_saves_nothing() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);

    for typed in ["  Great\ntake  ", "  Great\rtake  "] {
        let _ = update(&mut player, Message::NoteEditChanged(typed.to_string()));
        let _ = update(&mut player, Message::NoteEditSubmitted);
        assert!(player.note_edit_open, "{typed:?} must keep the box open");
        assert_eq!(
            player.note_edit_note,
            Some(NOTE_EDIT_LINE_BREAK_NOTE),
            "{typed:?}"
        );
        assert_eq!(
            player.note_edit_text, typed,
            "{typed:?} must keep the box text"
        );
        assert!(
            !state.blocking_lock().notes.contains_key("song-1"),
            "{typed:?} must save nothing"
        );
    }

    // The root view draws the refusal through the overlay, so the user can read
    // why the box stayed open.
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&NOTE_EDIT_LINE_BREAK_NOTE),
        "the refused box must draw its reason: {texts:?}"
    );

    // Typing clears the refusal, so a clean note then saves and closes the box.
    let _ = update(&mut player, Message::NoteEditChanged("Great take".into()));
    assert_eq!(player.note_edit_note, None);
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!player.note_edit_open, "a clean submit closes the box");
    assert_eq!(
        state
            .blocking_lock()
            .notes
            .get("song-1")
            .map(String::as_str),
        Some("Great take")
    );
}

// A note past the byte cap cannot be saved: the settings store refuses a save
// that would carry the file over the loader's read cap, so the submit keeps
// the box open with the inline note and saves nothing. The cap itself is
// accepted, and typing clears the refusal so the at-cap note then saves.
#[test]
fn note_edit_submit_refuses_a_note_past_the_cap_and_saves_nothing() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);

    let too_long = "x".repeat(MAX_NOTE_BYTES + 1);
    let _ = update(&mut player, Message::NoteEditChanged(too_long.clone()));
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(
        player.note_edit_open,
        "the cap refusal must keep the box open"
    );
    assert_eq!(
        player.note_edit_note,
        Some(NOTE_EDIT_TOO_LONG_NOTE),
        "the box must carry the refusal"
    );
    assert_eq!(
        player.note_edit_text, too_long,
        "the refusal must keep the box text"
    );
    assert!(
        !state.blocking_lock().notes.contains_key("song-1"),
        "the refusal must save nothing"
    );

    // The root view draws the refusal through the overlay, so the user can
    // read why the box stayed open.
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&NOTE_EDIT_TOO_LONG_NOTE),
        "the refused box must draw its reason: {texts:?}"
    );

    // Typing clears the refusal, and a note exactly at the cap saves and
    // closes the box.
    let at_cap = "x".repeat(MAX_NOTE_BYTES);
    let _ = update(&mut player, Message::NoteEditChanged(at_cap.clone()));
    assert_eq!(player.note_edit_note, None, "typing clears the refusal");
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!player.note_edit_open, "a note at the cap closes the box");
    assert_eq!(
        state
            .blocking_lock()
            .notes
            .get("song-1")
            .map(String::as_str),
        Some(at_cap.as_str())
    );
}

// The cap measures the trimmed text the write would store, not the box's raw
// text: padding past the cap trims away, and a note whose trimmed form is
// exactly at the cap saves as that trimmed text.
#[test]
fn the_note_cap_measures_the_trimmed_text() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);

    // The core is exactly at the cap; the trailing padding pushes the raw text
    // over it, and the write stores the trimmed text, not the padded one.
    let mut typed = "x".repeat(MAX_NOTE_BYTES - 2);
    typed.push_str("hi  ");
    assert!(
        typed.len() > MAX_NOTE_BYTES,
        "the raw text must exceed the cap"
    );
    let _ = update(&mut player, Message::NoteEditChanged(typed));
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(
        !player.note_edit_open,
        "the trimmed note is at the cap, not over it"
    );
    let saved = state
        .blocking_lock()
        .notes
        .get("song-1")
        .cloned()
        .expect("the trimmed note must save");
    assert_eq!(saved.len(), MAX_NOTE_BYTES);
    assert!(saved.ends_with("hi"), "the saved note is the trimmed text");
}

// Opening the box prefills it with the saved note, and a blank submit deletes
// the note — the state map entry is gone and the panel draws no `Notes:`
// line.
#[test]
fn edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    state
        .blocking_lock()
        .notes
        .insert("song-1".to_string(), "Great take".to_string());
    player.file_info_visible = true;

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert_eq!(player.note_edit_text, "Great take");

    let _ = update(&mut player, Message::NoteEditChanged("   ".into()));
    let _ = update(&mut player, Message::NoteEditSubmitted);
    assert!(!state.blocking_lock().notes.contains_key("song-1"));

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.iter().all(|text| !text.starts_with("Notes:")),
        "a deleted note must draw no line: {texts:?}"
    );
}

// Closing the Edit note box lands back on the File info panel — the box's
// flag clears but the File info flag stays up, and the panel keeps drawing.
#[test]
fn closing_the_note_edit_box_returns_to_the_file_info_panel() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;
    let _ = update(&mut player, Message::ToggleNoteEdit);

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert!(!player.note_edit_open);
    assert!(player.file_info_visible);
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"Title: Opening"), "{texts:?}");
    assert!(
        texts.iter().all(|text| *text != "EDIT NOTE"),
        "the closed box must not draw: {texts:?}"
    );
}

// The remote set-note command writes the showing song list's selected row's
// note, not the current track's, through the Edit note box's own write: the
// next settings snapshot carries the selected song's row (and a relaunch
// restores it), while the current track keeps its own note, neither note panel
// changes, and the view, selection, and current track stay put.
#[test]
fn set_note_remote_saves_the_selected_rows_note_without_opening_the_panel() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    seed_current_title(&mut player, &state, "Playing");
    state
        .blocking_lock()
        .notes
        .insert("song-1".to_string(), "Current note".to_string());
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let epoch = player.all_songs.epoch;
    assert!(player.all_songs.select_row(epoch, 1).is_some());
    player.file_info_visible = true;
    player.note_edit_open = true;
    player.note_edit_text = "Typed text".to_string();

    let _ = update(
        &mut player,
        Message::SetNoteRemote("  Great take  ".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(
            state.notes.get("song-2").map(String::as_str),
            Some("Great take")
        );
        assert_eq!(
            state.notes.get("song-1").map(String::as_str),
            Some("Current note"),
            "the current track's own note must stay untouched"
        );
        assert_eq!(state.current_track.as_deref(), Some("song-1"));
    }
    assert!(player.file_info_visible, "the panel must not close");
    assert!(player.note_edit_open, "the note box must not close");
    assert_eq!(player.note_edit_text, "Typed text");
    assert_eq!(player.current_view, CurrentView::AllSongs);
    assert_eq!(player.all_songs.selected(), Some(1));

    let snapshots = store.snapshots();
    let saved = snapshots.last().expect("the note change persisted");
    let text = saved.to_text();
    assert!(text.contains("note-song-2=Great take\n"), "{text}");
    assert!(text.contains("note-song-1=Current note\n"), "{text}");
    // The written file's note row survives a settings round-trip.
    let restored = Settings::from_text(&text);
    assert_eq!(
        restored.notes().get("song-2").map(String::as_str),
        Some("Great take")
    );
}

// Without a selected song row the remote set-note command writes the current
// track's note, exactly as the Edit note box would, and leaves every other
// note alone.
#[test]
fn set_note_remote_falls_back_to_the_current_track() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    seed_current_title(&mut player, &state, "Playing");
    state
        .blocking_lock()
        .notes
        .insert("song-2".to_string(), "Another note".to_string());
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    assert_eq!(player.all_songs.selected(), None);

    let _ = update(
        &mut player,
        Message::SetNoteRemote("Great take".to_string()),
    );

    {
        let state = state.blocking_lock();
        assert_eq!(
            state.notes.get("song-1").map(String::as_str),
            Some("Great take")
        );
        assert_eq!(
            state.notes.get("song-2").map(String::as_str),
            Some("Another note")
        );
    }
    let snapshots = store.snapshots();
    let saved = snapshots.last().expect("the note change persisted");
    assert!(
        saved.to_text().contains("note-song-1=Great take\n"),
        "{}",
        saved.to_text()
    );
}

// The remote clear-note command removes exactly the target's note through the
// Edit note box's blank write; a second clear changes nothing and writes no
// settings snapshot.
#[test]
fn clear_note_remote_removes_only_the_targets_note_and_is_idempotent() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    seed_current_title(&mut player, &state, "Playing");
    {
        let mut state = state.blocking_lock();
        state
            .notes
            .insert("song-1".to_string(), "Current note".to_string());
        state
            .notes
            .insert("song-2".to_string(), "Selected note".to_string());
    }
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let epoch = player.all_songs.epoch;
    assert!(player.all_songs.select_row(epoch, 1).is_some());

    let _ = update(&mut player, Message::ClearNoteRemote);
    {
        let state = state.blocking_lock();
        assert!(!state.notes.contains_key("song-2"));
        assert_eq!(
            state.notes.get("song-1").map(String::as_str),
            Some("Current note")
        );
    }
    let snapshots_after_first_clear = store.snapshots().len();

    let _ = update(&mut player, Message::ClearNoteRemote);
    assert_eq!(
        store.snapshots().len(),
        snapshots_after_first_clear,
        "clearing a note that is already gone must write no settings"
    );
    assert!(!state.blocking_lock().notes.contains_key("song-2"));
}

// With no selected row and no current track both remote note commands are
// silent no-ops that still go through the successful message path: no note
// changes and no settings snapshot is written.
#[test]
fn note_remote_commands_are_noops_without_a_target() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    assert_eq!(state.blocking_lock().current_track, None);

    let _ = update(
        &mut player,
        Message::SetNoteRemote("Great take".to_string()),
    );
    let _ = update(&mut player, Message::ClearNoteRemote);

    assert!(state.blocking_lock().notes.is_empty());
    assert!(
        store.snapshots().is_empty(),
        "a no-op note command must write no settings"
    );
    assert!(!player.file_info_visible);
    assert!(!player.note_edit_open);
}

// The box is bound to the song it opened for: the current track ending (a new
// current track landing in state while the box holds) must not move the typed
// note to the song that took over.
#[test]
fn a_note_saved_after_a_track_advance_stays_with_the_song_the_box_named() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "Opening");
    player.file_info_visible = true;

    let _ = update(&mut player, Message::ToggleNoteEdit);
    assert_eq!(player.note_edit_track_id.as_deref(), Some("song-1"));
    let _ = update(&mut player, Message::NoteEditChanged("Great take".into()));

    // The song ends and the next one starts before the submit: File info now
    // names "song-2", but the typed note was written about "song-1".
    player
        .known_tracks
        .insert("song-2".to_string(), known_track("Closing", "", ""));
    state.blocking_lock().current_track = Some("song-2".to_string());

    let _ = update(&mut player, Message::NoteEditSubmitted);
    let notes = state.blocking_lock().notes.clone();
    assert_eq!(
        notes.get("song-1").map(String::as_str),
        Some("Great take"),
        "the note must stay with the song the box named: {notes:?}"
    );
    assert!(
        !notes.contains_key("song-2"),
        "the song that took over must get no note: {notes:?}"
    );
}
