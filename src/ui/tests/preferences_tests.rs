//! The OPTIONS menu's `Preferences...` row and its Preferences panel: the
//! panel's open/close script, the fade-length submit validation, the saved
//! `fade_out_secs=` value, and the fade the setting drives.

use super::*;

use super::window_tests::make_current_track_known;
use crate::settings::{DEFAULT_FADE_OUT_SECS, MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS};
use crate::ui::views::{
    PREFERENCES_DEVICE_FAILURE_NOTE, PREFERENCES_DEVICE_LIST_PENDING_NOTE,
    PREFERENCES_DEVICE_PENDING_NOTE, PREFERENCES_INVALID_NOTE, PREFERENCES_KEY_CLAIMED_NOTE,
    PREFERENCES_KEY_EMPTY_NOTE, PREFERENCES_KEY_MALFORMED_NOTE, PREFERENCES_SIGNED_OUT_NOTE,
    PREFERENCES_SKIN_FAILURE_NOTE, PREFERENCES_SKIN_PENDING_NOTE, PREFERENCES_SKIN_RESTART_NOTE,
    PREFERENCES_TITLE_LINE_BREAK_NOTE,
};

/// A player with the Preferences panel open over a recording backend, plus
/// the shared state the test keeps.
fn player_with_preferences_open() -> (Arc<RecordingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let (recording, mut player, state) = player_with_recording();
    open_preferences(&mut player);
    (recording, player, state)
}

/// Opens the Preferences panel and drives its device enumeration the way
/// iced's runtime would: the open returns a task, its one reply is fed back
/// through `update`, and the row then carries the backend's list or failure.
fn open_preferences(player: &mut WinampPlayer) {
    let task = update(player, Message::TogglePreferences);
    for reply in task_outputs(task, "device enumeration") {
        let _ = update(player, reply);
    }
}

/// Presses the Preferences panel's `Refresh` button and drives its device
/// enumeration the way iced's runtime would: the press returns a task, its one
/// reply is fed back through `update`, and the row then carries the backend's
/// list or failure.
fn refresh_devices(player: &mut WinampPlayer) {
    let task = update(player, Message::RefreshPreferencesDevices);
    for reply in task_outputs(task, "device refresh") {
        let _ = update(player, reply);
    }
}

/// The default fade-length box text, derived from the default rather than
/// from the handler's own formatting.
fn default_fade_text() -> String {
    DEFAULT_FADE_OUT_SECS.to_string()
}

/// Drives a Preferences device pick the way iced's runtime would: the arm
/// returns a task that calls the backend on the executor, and the one reply it
/// produces is fed back through `update`, so the saved device and row note are
/// applied exactly as in the app.
fn pick_device(player: &mut WinampPlayer, name: &str) {
    let task = update(player, Message::PreferencesDevicePicked(name.to_string()));
    let reply = futures::executor::block_on(task_output(task, "device pick"));
    let _ = update(player, reply);
}

/// Drives a non-empty Preferences skin submit the way iced's runtime would:
/// the arm returns a task that checks the pack on the executor, and the one
/// reply it produces is fed back through `update`. An empty box returns no
/// task and is not driven through here.
fn submit_skin(player: &mut WinampPlayer) {
    let task = update(player, Message::PreferencesSkinSubmitted);
    let reply = futures::executor::block_on(task_output(task, "skin check"));
    let _ = update(player, reply);
}

// The OPTIONS row's message opens the panel seeded from the saved length,
// closes every other transient panel, and pressing it again closes it.
#[test]
fn toggle_preferences_opens_seeded_and_closes_the_others() {
    let (mut player, _state) = test_player();
    player.about_visible = true;

    let _ = update(&mut player, Message::TogglePreferences);
    assert!(player.preferences_open);
    assert!(!player.about_visible);
    assert_eq!(player.preferences_fade_text, default_fade_text());
    assert_eq!(player.preferences_title_text, "");
    assert!(player.preferences_note.is_none());
    assert!(player.transient_panel_open());

    let _ = update(&mut player, Message::TogglePreferences);
    assert!(!player.preferences_open);
    assert!(!player.transient_panel_open());
}

// Enter on the OPTIONS menu's highlighted Preferences row opens the panel
// through the same handler a click uses.
#[test]
fn options_activate_on_preferences_opens_the_panel_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleOptions);
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::Preferences))
        .unwrap();

    let _ = update(&mut player, Message::OptionsActivate);
    assert!(!player.options_visible);
    assert!(player.preferences_open);
    assert_eq!(player.preferences_fade_text, default_fade_text());
}

// A keystroke stores the typed text and clears a stale inline note.
#[test]
fn preferences_fade_changed_stores_the_text_and_clears_the_note() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    player.preferences_note = Some("stale".to_string());

    let _ = update(
        &mut player,
        Message::PreferencesFadeChanged(" 3 ".to_string()),
    );
    assert_eq!(player.preferences_fade_text, " 3 ");
    assert!(player.preferences_note.is_none());
}

// A whole number of seconds in 1..=10 is saved and closes the panel; every
// other value keeps it open with the inline note and leaves the saved length
// alone.
#[test]
fn preferences_fade_submit_accepts_the_range_and_refuses_everything_else() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesFadeChanged(" 3 ".to_string()),
    );
    assert_message_schedules_no_work(&mut player, Message::PreferencesFadeSubmitted);
    assert!(!player.preferences_open);
    assert_eq!(player.fade_out_secs, 3);
    assert!(player.preferences_note.is_none());

    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::TogglePreferences);
    for bad in ["", "0", "11", "abc", "2.5", "-1"] {
        let _ = update(
            &mut player,
            Message::PreferencesFadeChanged(bad.to_string()),
        );
        assert_message_schedules_no_work(&mut player, Message::PreferencesFadeSubmitted);
        assert!(player.preferences_open, "{bad:?} must keep the panel open");
        assert_eq!(
            player.fade_out_secs, DEFAULT_FADE_OUT_SECS,
            "{bad:?} must leave the saved length alone"
        );
        assert_eq!(
            player.preferences_note.as_deref(),
            Some(PREFERENCES_INVALID_NOTE)
        );
    }

    // The range endpoints themselves are accepted.
    for good in [MIN_FADE_OUT_SECS, MAX_FADE_OUT_SECS] {
        let (mut player, _state) = test_player();
        let _ = update(&mut player, Message::TogglePreferences);
        let _ = update(
            &mut player,
            Message::PreferencesFadeChanged(good.to_string()),
        );
        let _ = update(&mut player, Message::PreferencesFadeSubmitted);
        assert!(!player.preferences_open, "{good} must close the panel");
        assert_eq!(player.fade_out_secs, good);
    }
}

// A submit for a panel the user already closed changes nothing.
#[test]
fn preferences_fade_submit_with_the_panel_closed_is_a_noop() {
    let (mut player, _state) = test_player();
    player.preferences_fade_text = "5".to_string();

    let _ = update(&mut player, Message::PreferencesFadeSubmitted);
    assert!(!player.preferences_open);
    assert_eq!(player.fade_out_secs, DEFAULT_FADE_OUT_SECS);
}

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

// The remote set-title-format and clear-title-format messages write the same
// saved setting the Preferences title box does — trimmed, with the window
// title and Now Playing bar following — while an open panel keeps its flag,
// box text, and note. A direct message carrying a line break saves nothing,
// like the box's refusal.
#[test]
fn remote_title_format_sets_and_clears_without_touching_the_panel() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::TogglePreferences);
    let box_text = player.preferences_title_text.clone();
    player.preferences_note = Some("stale".to_string());
    let saves_before = store.snapshots().len();

    let _ = update(
        &mut player,
        Message::SetTitleFormatRemote("  %a - %t  ".to_string()),
    );
    assert!(player.preferences_open);
    assert_eq!(player.preferences_title_text, box_text);
    assert_eq!(player.preferences_note.as_deref(), Some("stale"));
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

    let saves_before = snapshots.len();
    let _ = update(
        &mut player,
        Message::SetTitleFormatRemote("%t\nsecond line".to_string()),
    );
    assert_eq!(player.title_format.as_deref(), Some("%a - %t"));
    assert_eq!(store.snapshots().len(), saves_before);

    let _ = update(&mut player, Message::ClearTitleFormatRemote);
    assert!(player.preferences_open);
    assert_eq!(player.preferences_title_text, box_text);
    assert_eq!(player.preferences_note.as_deref(), Some("stale"));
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

// A remote skin set stores the path the command validated and a remote clear
// drops it, both without touching an open panel's flag, box, or note. Either
// one bumps the skin epoch, so a Preferences check already in flight cannot
// later overwrite the remote pick or restore a path after a clear.
#[test]
fn remote_skin_sets_and_clears_without_touching_the_panel() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.skin_path = Some("/packs/previous.wsz".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let box_text = player.preferences_skin_text.clone();
    player.preferences_skin_note = Some("stale".to_string());
    let saves_before = store.snapshots().len();

    let _ = update(
        &mut player,
        Message::SetSkinRemote("/packs/classic.wsz".to_string()),
    );
    assert!(player.preferences_open);
    assert_eq!(player.preferences_skin_text, box_text);
    assert_eq!(player.preferences_skin_note.as_deref(), Some("stale"));
    assert_eq!(player.skin_path.as_deref(), Some("/packs/classic.wsz"));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), saves_before + 1);
    assert_eq!(snapshots.last().unwrap().skin(), Some("/packs/classic.wsz"));

    let pack = write_fixture_pack("remote-skin");
    let text = pack.to_string_lossy().into_owned();
    let _ = update(&mut player, Message::PreferencesSkinChanged(text));
    let stale = update(&mut player, Message::PreferencesSkinSubmitted);
    let _ = update(&mut player, Message::ClearSkinRemote);
    assert_eq!(player.skin_path, None);

    let stale_reply = futures::executor::block_on(task_output(stale, "stale skin check"));
    let _ = update(&mut player, stale_reply);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path, None);
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_PENDING_NOTE)
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.last().unwrap().skin(), None);
    std::fs::remove_file(&pack).unwrap();
}

// A title submit for a panel the user already closed changes nothing.
#[test]
fn preferences_title_submit_with_the_panel_closed_is_a_noop() {
    let (mut player, _state) = test_player();
    player.preferences_title_text = "%t".to_string();

    let _ = update(&mut player, Message::PreferencesTitleSubmitted);
    assert!(!player.preferences_open);
    assert_eq!(player.title_format, None);
}

// An accepted submit reaches the settings snapshot the player saves; an
// adopted saved snapshot restores the length and seeds the box with it.
#[test]
fn preferences_fade_length_survives_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesFadeChanged("3".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesFadeSubmitted);
    assert_eq!(store.snapshots().len(), 1);
    assert_eq!(store.snapshots()[0].fade_out_secs(), 3);

    let saved = Settings::from_text("fade_out_secs=3\n");
    player.adopt_saved_settings(saved);
    assert_eq!(player.fade_out_secs, 3);
    let _ = update(&mut player, Message::TogglePreferences);
    assert_eq!(player.preferences_fade_text, "3");
}

/// A unique scratch path under the system temp directory, so concurrent runs
/// and other agents' temp files cannot collide with these tests' packs.
fn scratch_path(label: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "nostalgia-skin-{label}-{}-{nanos}.wsz",
        std::process::id()
    ))
}

/// A minimal readable `.wsz` pack: one stored zip entry holding a 1×1 24-bpp
/// `main.bmp`. The caller removes the path when done.
fn write_fixture_pack(label: &str) -> std::path::PathBuf {
    use std::io::Write;

    let path = scratch_path(label);
    let mut bmp = vec![0u8; 58];
    bmp[0..2].copy_from_slice(b"BM");
    bmp[2..6].copy_from_slice(&58u32.to_le_bytes());
    bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&1i32.to_le_bytes());
    bmp[22..26].copy_from_slice(&1i32.to_le_bytes());
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
    bmp[34..38].copy_from_slice(&4u32.to_le_bytes());
    bmp[56] = 0x20;
    bmp[55] = 0x10;
    bmp[54] = 0x10;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    writer.start_file("main.bmp", options).unwrap();
    writer.write_all(&bmp).unwrap();
    std::fs::write(&path, writer.finish().unwrap().into_inner()).unwrap();
    path
}

// Opening the panel seeds the skin box from the saved path, and adopting a
// saved snapshot records the `skin=` line the box later edits.
#[test]
fn preferences_open_seeds_the_skin_box_from_the_saved_path() {
    let (mut player, _state) = test_player();
    player.adopt_saved_settings(Settings::from_text("skin=/packs/classic.wsz\n"));
    assert_eq!(player.skin_path.as_deref(), Some("/packs/classic.wsz"));

    let _ = update(&mut player, Message::TogglePreferences);
    assert_eq!(player.preferences_skin_text, "/packs/classic.wsz");
    assert!(player.preferences_skin_note.is_none());
}

// A readable pack path is accepted, stored in the next snapshot, and leaves
// the panel open with the restart note; a keystroke clears a stale note.
#[test]
fn preferences_skin_submit_accepts_a_readable_pack_and_saves_the_path() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let path = write_fixture_pack("accepted");
    let text = path.to_string_lossy().into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let saves_before = store.snapshots().len();
    player.preferences_skin_note = Some("stale".to_string());
    let _ = update(&mut player, Message::PreferencesSkinChanged(text.clone()));
    assert!(player.preferences_skin_note.is_none());
    submit_skin(&mut player);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path.as_deref(), Some(text.as_str()));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_RESTART_NOTE)
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), saves_before + 1);
    assert_eq!(snapshots.last().unwrap().skin(), Some(text.as_str()));
    std::fs::remove_file(&path).unwrap();
}

// The pack is read by the submitted task, not inside `update`: a pack deleted
// after the submit but before the task runs is reported as a failure and the
// previous pick is kept. A synchronous check would already have saved the path
// before the deletion.
#[test]
fn a_skin_check_does_not_block_the_update_thread() {
    let (mut player, _state) = test_player();
    player.skin_path = Some("/packs/previous.wsz".to_string());
    let path = write_fixture_pack("deferred");
    let text = path.to_string_lossy().into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(&mut player, Message::PreferencesSkinChanged(text));
    let task = update(&mut player, Message::PreferencesSkinSubmitted);

    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_PENDING_NOTE)
    );

    std::fs::remove_file(&path).unwrap();
    let reply = futures::executor::block_on(task_output(task, "skin check"));
    let _ = update(&mut player, reply);

    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    let note = player.preferences_skin_note.as_deref().unwrap();
    assert!(note.contains(PREFERENCES_SKIN_FAILURE_NOTE), "{note}");
    assert!(note.contains("could not read"), "{note}");
}

// A late reply from a check a newer submit superseded changes neither the
// saved path nor the note, even though its own pack was readable.
#[test]
fn a_superseded_skin_check_cannot_overwrite_a_newer_pick() {
    let (mut player, _state) = test_player();
    let first = write_fixture_pack("first");
    let second = write_fixture_pack("second");
    let first_text = first.to_string_lossy().into_owned();
    let second_text = second.to_string_lossy().into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged(first_text.clone()),
    );
    let stale = update(&mut player, Message::PreferencesSkinSubmitted);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged(second_text.clone()),
    );
    submit_skin(&mut player);
    assert_eq!(player.skin_path.as_deref(), Some(second_text.as_str()));

    let stale_reply = futures::executor::block_on(task_output(stale, "stale skin check"));
    let _ = update(&mut player, stale_reply);

    assert_eq!(player.skin_path.as_deref(), Some(second_text.as_str()));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_RESTART_NOTE)
    );
    std::fs::remove_file(&first).unwrap();
    std::fs::remove_file(&second).unwrap();
}

// A missing pack keeps the previous pick and the panel open, with a note
// naming the path and the read failure; nothing new is saved.
#[test]
fn preferences_skin_submit_rejects_a_missing_pack_and_keeps_the_previous_path() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.skin_path = Some("/packs/previous.wsz".to_string());
    let missing = scratch_path("missing");
    let _ = std::fs::remove_file(&missing);

    let _ = update(&mut player, Message::TogglePreferences);
    let saves_before = store.snapshots().len();
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged(missing.to_string_lossy().into_owned()),
    );
    submit_skin(&mut player);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    let note = player.preferences_skin_note.as_deref().unwrap();
    assert!(note.contains(PREFERENCES_SKIN_FAILURE_NOTE), "{note}");
    assert!(note.contains(&missing.display().to_string()), "{note}");
    assert!(note.contains("could not read"), "{note}");
    assert_eq!(store.snapshots().len(), saves_before);
}

// An empty box clears the saved pack, which drops the `skin=` line from the
// next snapshot, and shows the restart note.
#[test]
fn preferences_skin_submit_clears_the_saved_path_from_an_empty_box() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.skin_path = Some("/packs/classic.wsz".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged("   ".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesSkinSubmitted);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path, None);
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_RESTART_NOTE)
    );
    assert_eq!(store.snapshots().last().unwrap().skin(), None);
}

/// A player playing `song-1` over a recording backend, the fade tests' start
/// shape.
fn playing_with_recording() -> (Arc<RecordingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let (recording, player, state) = player_with_recording();
    {
        let mut state = state.blocking_lock();
        state.current_track = Some("song-1".to_string());
        state.play();
    }
    (recording, player, state)
}

fn volumes(recording: &RecordingAudio) -> Vec<f32> {
    recording
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            AudioCall::SetVolume(volume) => Some(volume),
            _ => None,
        })
        .collect()
}

// A saved three-second length makes Shift+V forward 11/12 … 1/12 of the
// saved volume over twelve LCD ticks, then stop and restore the saved level.
// The slider and the settings volume keep the pre-fade value.
#[test]
fn a_saved_three_second_fade_takes_twelve_ticks() {
    let (recording, mut player, state) = playing_with_recording();
    let saved = state.blocking_lock().volume();
    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesFadeChanged("3".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesFadeSubmitted);
    assert_eq!(player.fade_out_secs, 3);

    let _ = update(&mut player, Message::FadeOutAndStop);
    assert_eq!(player.fade_out_ticks, 12);
    assert_eq!(player.fade_out_total, 12);
    assert!(recording.calls().is_empty());

    for _ in 0..11 {
        let _ = update(&mut player, Message::MarqueeTick);
    }
    let steps = volumes(&recording);
    assert_eq!(steps.len(), 11);
    for (index, step) in steps.iter().enumerate() {
        let expected = saved * (11 - index) as f32 / 12.0;
        assert!((step - expected).abs() < 1e-6, "{step} vs {expected}");
    }

    let task = update(&mut player, Message::MarqueeTick);
    futures::executor::block_on(assert_transport_settled(task, "fade stop"));
    let calls = recording.calls();
    assert_eq!(calls[11], AudioCall::Stop);
    assert_eq!(calls[12], AudioCall::SetVolume(saved));
    assert_eq!(calls.len(), 13);
    assert_eq!(state.blocking_lock().volume(), saved);
}

// Submitting a new length while a fade runs leaves that fade's step fractions
// unchanged: the running countdown keeps the total it started with.
#[test]
fn a_preference_change_mid_fade_does_not_retune_the_running_steps() {
    let (recording, mut player, state) = playing_with_recording();
    let saved = state.blocking_lock().volume();
    let _ = update(&mut player, Message::FadeOutAndStop);
    let _ = update(&mut player, Message::MarqueeTick);
    assert_eq!(player.fade_out_total, 8);

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesFadeChanged("3".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesFadeSubmitted);
    assert_eq!(player.fade_out_secs, 3);
    assert_eq!(player.fade_out_total, 8);
    assert_eq!(player.fade_out_ticks, 7);

    let _ = update(&mut player, Message::MarqueeTick);
    let steps = volumes(&recording);
    assert_eq!(steps.len(), 2);
    let expected = saved * 6.0 / 8.0;
    assert!(
        (steps[1] - expected).abs() < 1e-6,
        "the running fade must keep its eighth steps: {} vs {expected}",
        steps[1]
    );
}
// Opening the panel fills the device row from the backend's list; a named
// pick forwards to the backend and becomes the saved value, a Default pick
// clears it, and picking the current device changes nothing.
#[test]
fn preferences_lists_devices_and_a_pick_is_forwarded_and_saved() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    open_preferences(&mut player);
    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()]
    );
    assert!(player.preferences_device_note.is_none());

    pick_device(&mut player, "Headphones");
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
    assert!(player.preferences_device_note.is_none());
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())]
    );
    assert!(
        store
            .snapshots()
            .iter()
            .any(|saved| saved.audio_device() == Some("Headphones")),
        "the pick must reach the settings snapshot"
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::PreferencesDevicePicked("Headphones".to_string()),
    );
    assert_eq!(
        recording.calls().len(),
        1,
        "picking the current device must not forward again"
    );

    pick_device(&mut player, "");
    assert_eq!(player.audio_device, None);
    assert_eq!(
        recording.calls(),
        vec![
            AudioCall::SetDevice("Headphones".to_string()),
            AudioCall::SetDevice(String::new()),
        ],
        "the Default pick must clear the saved device"
    );
}

// A backend whose device enumeration fails opens the panel with an empty row
// and a note naming the failure, rather than keeping a stale list or showing
// an unexplained empty row.
#[test]
fn toggle_preferences_reports_a_failed_device_enumeration() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices_error("the host refused enumeration");
    player.preferences_devices = vec!["Stale".to_string()];

    open_preferences(&mut player);

    assert!(player.preferences_open);
    assert!(
        player.preferences_devices.is_empty(),
        "a failed enumeration must clear the previous list"
    );
    let expected = format!("{PREFERENCES_DEVICE_FAILURE_NOTE}: the host refused enumeration");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(expected.as_str())
    );
}

// A refresh re-lists the backend's devices in place: it replaces the row,
// picks up a device added since the panel opened, and leaves the saved device,
// the panel's other rows, and the settings snapshot alone. It requests no
// device switch.
#[test]
fn refresh_preferences_devices_replaces_the_row_without_touching_the_saved_pick() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.audio_device = Some("Speakers".to_string());
    open_preferences(&mut player);
    let saved_before = store.snapshots().len();
    let fade_before = player.preferences_fade_text.clone();

    refresh_devices(&mut player);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);
    assert!(player.preferences_device_note.is_none());

    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    refresh_devices(&mut player);

    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()],
        "a refresh must pick up a device connected since the panel opened"
    );
    assert_eq!(player.audio_device.as_deref(), Some("Speakers"));
    assert_eq!(player.preferences_fade_text, fade_before);
    assert!(player.preferences_device_note.is_none());
    assert!(
        recording
            .calls()
            .iter()
            .all(|call| !matches!(call, AudioCall::SetDevice(_))),
        "a refresh must not request a device switch: {:?}",
        recording.calls()
    );
    assert_eq!(
        store.snapshots().len(),
        saved_before,
        "a refresh must not write a settings snapshot"
    );
}

// A failed enumeration's note is cleared by a later successful refresh: the
// row fills with the recovered names and the failure note disappears.
#[test]
fn refresh_preferences_devices_recovers_from_a_failed_enumeration() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices_error("the host refused enumeration");
    open_preferences(&mut player);
    assert!(player.preferences_devices.is_empty());
    assert!(player.preferences_device_note.is_some());

    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    refresh_devices(&mut player);

    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()]
    );
    assert!(
        player.preferences_device_note.is_none(),
        "a recovered enumeration must clear the failure note"
    );
}

// A refresh whose enumeration fails clears the row and draws the same
// failure note the open path draws, naming the backend's error.
#[test]
fn refresh_preferences_devices_reports_a_failed_enumeration() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    open_preferences(&mut player);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);

    recording.set_output_devices_error("the host refused enumeration");
    refresh_devices(&mut player);

    assert!(player.preferences_devices.is_empty());
    let expected = format!("{PREFERENCES_DEVICE_FAILURE_NOTE}: the host refused enumeration");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(expected.as_str())
    );
}

// A refresh replaces only the row's names and an enumeration-failure note: a
// pending switch and a refused pick keep their notes, because neither is an
// enumeration failure and the refresh says nothing about the device.
#[test]
fn refresh_preferences_devices_keeps_pending_and_refused_notes() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string()]);
    open_preferences(&mut player);
    recording.set_device_timeout(true);
    pick_device(&mut player, "Headphones");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE)
    );

    refresh_devices(&mut player);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a refresh must keep a pending switch's note"
    );

    let (_audio, mut player, _state) = player_with_failing_audio(FailingAudio::failing_device());
    open_preferences(&mut player);
    pick_device(&mut player, "Broken");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some("the audio device is gone")
    );

    refresh_devices(&mut player);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some("the audio device is gone"),
        "a refresh must keep a refused pick's note"
    );
}

// A refresh while the panel is closed changes neither the device row nor its
// note, so it cannot fetch a list no one can see.
#[test]
fn refresh_preferences_devices_is_a_noop_while_closed() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    player.preferences_devices = vec!["Stale".to_string()];
    player.preferences_device_note = Some("keep me".to_string());

    assert_message_schedules_no_work(&mut player, Message::RefreshPreferencesDevices);

    assert_eq!(player.preferences_devices, vec!["Stale".to_string()]);
    assert_eq!(player.preferences_device_note.as_deref(), Some("keep me"));
}

// Opening the panel's device enumeration runs as a task, not on iced's update
// thread: the open returns with the row pending and the backend not yet
// queried, and only the reply fills the list. An enumeration that waited for
// the backend inside `update` would freeze the window for up to
// `DEVICE_QUERY_TIMEOUT` while the worker is busy with a preview download.
#[test]
fn opening_preferences_does_not_block_the_update_thread() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);

    let task = update(&mut player, Message::TogglePreferences);

    assert!(player.preferences_open);
    assert!(
        player.preferences_devices.is_empty(),
        "the list must arrive only when the enumeration task runs"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_LIST_PENDING_NOTE),
        "the row must say the list is still being looked up"
    );

    let reply = futures::executor::block_on(task_output(task, "device enumeration"));
    let _ = update(&mut player, reply);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);
    assert!(player.preferences_device_note.is_none());
}

// A Refresh press must not call the backend on iced's update thread: the
// press returns with the row still showing the old list and the enumeration
// running as a task, and only its reply replaces the row. A synchronous
// refresh would freeze the window for up to `DEVICE_QUERY_TIMEOUT` while the
// worker is busy with a preview download.
#[test]
fn refreshing_preferences_devices_does_not_block_the_update_thread() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    open_preferences(&mut player);
    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);

    let task = update(&mut player, Message::RefreshPreferencesDevices);

    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string()],
        "the list must arrive only when the refresh task runs"
    );

    let reply = futures::executor::block_on(task_output(task, "device refresh"));
    let _ = update(&mut player, reply);
    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()]
    );
}

// An enumeration requested by an earlier open, or for a panel that has since
// closed, must not replace a newer open's list or clear its pending note.
#[test]
fn a_superseded_device_enumeration_cannot_replace_a_newer_list() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);

    let older = update(&mut player, Message::TogglePreferences);
    let older_reply = futures::executor::block_on(task_output(older, "older device enumeration"));

    let _ = update(&mut player, Message::TogglePreferences);
    recording.set_output_devices(vec!["Headphones".to_string()]);
    let newer = update(&mut player, Message::TogglePreferences);
    let newer_reply = futures::executor::block_on(task_output(newer, "newer device enumeration"));

    let _ = update(&mut player, newer_reply);
    assert_eq!(player.preferences_devices, vec!["Headphones".to_string()]);

    let _ = update(&mut player, older_reply);
    assert_eq!(
        player.preferences_devices,
        vec!["Headphones".to_string()],
        "an older open's list must not replace the newest list"
    );
}
// A pick the backend could not answer within its bound is queued behind a
// preview download, not refused: it is saved and the row notes the switch is
// pending rather than denying a device the worker will move to.
#[test]
fn a_timed_out_pick_is_saved_as_pending_instead_of_refused() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    open_preferences(&mut player);
    recording.set_device_timeout(true);
    pick_device(&mut player, "Headphones");

    assert_eq!(
        player.audio_device.as_deref(),
        Some("Headphones"),
        "a timed-out pick must not leave the old device saved"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a timeout must read as a pending switch, not as the backend's refusal"
    );
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())],
        "the timed-out pick must still reach the backend"
    );
    assert!(
        store
            .snapshots()
            .iter()
            .any(|saved| saved.audio_device() == Some("Headphones")),
        "the pending pick must reach the settings snapshot"
    );
}

// A remote set or clear writes the same saved device the Preferences row does
// with the panel closed: its reply applies only while its epoch is current, a
// same-device pick is a no-op, and a timed-out switch still saves with the
// pending note. Opening the panel afterwards starts from a fresh list query,
// so the timed-out switch's note cannot linger as stale device text.
#[test]
fn remote_output_device_set_and_clear_work_with_the_panel_closed() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string(), "Speakers".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    assert!(!player.preferences_open);

    let task = update(
        &mut player,
        Message::SetOutputDeviceRemote("  Headphones  ".to_string()),
    );
    assert!(!player.preferences_open);
    assert_eq!(
        player.audio_device, None,
        "the saved device changes only when the reply lands"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE)
    );
    let reply = futures::executor::block_on(task_output(task, "remote device set"));
    let _ = update(&mut player, reply);
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
    assert!(player.preferences_device_note.is_none());
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())]
    );
    assert!(
        store
            .snapshots()
            .iter()
            .any(|saved| saved.audio_device() == Some("Headphones")),
        "the remote pick must reach the settings snapshot"
    );
    assert!(!player.preferences_open);

    assert_message_schedules_no_work(
        &mut player,
        Message::SetOutputDeviceRemote(" Headphones ".to_string()),
    );
    assert_eq!(
        recording.calls().len(),
        1,
        "a remote pick naming the current device must not forward again"
    );

    let task = update(&mut player, Message::SetOutputDeviceRemote(String::new()));
    let reply = futures::executor::block_on(task_output(task, "remote device clear"));
    let _ = update(&mut player, reply);
    assert_eq!(player.audio_device, None);
    assert!(player.preferences_device_note.is_none());
    assert_eq!(
        recording.calls(),
        vec![
            AudioCall::SetDevice("Headphones".to_string()),
            AudioCall::SetDevice(String::new()),
        ],
        "a remote clear must select the host default"
    );
    assert_eq!(
        store.snapshots().last().unwrap().audio_device(),
        None,
        "the next snapshot must carry no audio_device line"
    );
    assert!(!player.preferences_open);
    assert_message_schedules_no_work(&mut player, Message::SetOutputDeviceRemote(String::new()));
    assert_eq!(recording.calls().len(), 2);

    recording.set_device_timeout(true);
    let task = update(
        &mut player,
        Message::SetOutputDeviceRemote("Speakers".to_string()),
    );
    let reply = futures::executor::block_on(task_output(task, "timed-out remote device set"));
    let _ = update(&mut player, reply);
    assert_eq!(player.audio_device.as_deref(), Some("Speakers"));
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a remote timeout must read as a pending switch, not a refusal"
    );
    assert!(!player.preferences_open);

    let open = update(&mut player, Message::TogglePreferences);
    assert!(player.preferences_open);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_LIST_PENDING_NOTE),
        "opening the panel must start from a fresh list note"
    );
    for reply in task_outputs(open, "device enumeration") {
        let _ = update(&mut player, reply);
    }
    assert_eq!(
        player.preferences_devices,
        vec!["Headphones".to_string(), "Speakers".to_string()]
    );
    assert!(player.preferences_device_note.is_none());
}

// The pick's backend call runs as a task, not on iced's update thread: the
// arm returns while the backend has not been called, and only the reply
// applies the saved device. A pick that waited for the backend inside `update`
// would freeze the window for the switch's whole bound whenever the worker is
// still busy with a slow preview download.
#[test]
fn a_device_pick_does_not_block_the_update_thread() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string()]);
    open_preferences(&mut player);

    let task = update(
        &mut player,
        Message::PreferencesDevicePicked("Headphones".to_string()),
    );

    assert!(
        recording.calls().is_empty(),
        "the pick must not call the backend before its task runs"
    );
    assert_eq!(
        player.audio_device, None,
        "the saved device changes only when the reply lands"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "the row must say the switch is in flight"
    );

    let reply = futures::executor::block_on(task_output(task, "device pick"));
    let _ = update(&mut player, reply);
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())]
    );
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
}

// A pick can start while the open's device list is still being looked up (the
// row draws a Default button meanwhile). The pick's own note is newer than the
// list-pending note, so the arriving list fills the row without replacing the
// pick's note.
#[test]
fn a_pick_during_the_device_list_query_keeps_its_note() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);

    let open = update(&mut player, Message::TogglePreferences);
    recording.set_device_timeout(true);
    pick_device(&mut player, "Headphones");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE)
    );

    let list_reply = futures::executor::block_on(task_output(open, "device enumeration"));
    let _ = update(&mut player, list_reply);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "the arriving list must not replace the pick's newer note"
    );
}

// Two picks can be in flight at once; the worker applies them in order, so the
// newest pick's reply names the final device. An older reply that lands later
// must not save its device over the newer pick or clear its pending note.
#[test]
fn a_superseded_device_pick_reply_cannot_overwrite_a_newer_pick() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string(), "Speakers".to_string()]);
    open_preferences(&mut player);

    let older = update(
        &mut player,
        Message::PreferencesDevicePicked("Headphones".to_string()),
    );
    let newer = update(
        &mut player,
        Message::PreferencesDevicePicked("Speakers".to_string()),
    );

    let older_reply = futures::executor::block_on(task_output(older, "older device pick"));
    let _ = update(&mut player, older_reply);
    assert_eq!(
        player.audio_device, None,
        "a superseded reply must not save its device"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a superseded reply must not clear the newer pick's pending note"
    );

    let newer_reply = futures::executor::block_on(task_output(newer, "newer device pick"));
    let _ = update(&mut player, newer_reply);
    assert_eq!(player.audio_device.as_deref(), Some("Speakers"));
    assert!(player.preferences_device_note.is_none());
}

// A refused pick keeps the old device and draws the backend's error; a saved
// device is sent once at boot, and a refused saved name leaves the line in
// place.
#[test]
fn a_refused_pick_or_saved_device_keeps_the_current_device() {
    let (audio, mut player, _state) = player_with_failing_audio(FailingAudio::failing_device());
    let _ = update(&mut player, Message::TogglePreferences);
    pick_device(&mut player, "Broken");
    assert_eq!(player.audio_device, None);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some("the audio device is gone")
    );
    assert_eq!(audio.attempts(FailingCommand::Device), 1);

    let (recording, mut player, _state) = player_with_recording();
    player.adopt_saved_settings(Settings::from_text("audio_device=Headphones\n"));
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())],
        "adopting a saved device must send it once"
    );
}

// The Preferences panel's `Sign out` press clears the stored session and the
// token the launch adopted, notes that the sample library is showing, switches
// the browse to Artists, and leaves playback, volume, and the panel alone; the
// next snapshot carries no `music_kit_user_token=` line.
#[test]
fn preferences_sign_out_clears_the_session_and_the_saved_token() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.adopt_saved_settings(Settings::from_text("music_kit_user_token=ey1.adopted.ey\n"));
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);
    let _ = update(&mut player, Message::TogglePreferences);
    player.current_view = CurrentView::Albums;
    let fade_before = player.fade_out_secs;
    let volume_before = state.blocking_lock().volume();

    let _ = update(&mut player, Message::SignOut);

    assert!(player.apple_music_service.session().is_none());
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the signed-out account's remote playlist ids must not stay recorded"
    );
    assert!(
        player.signed_out,
        "the save path must latch that this run signed out"
    );
    assert!(
        player.preferences_open,
        "signing out must not close the panel"
    );
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "signing out must show the sample library's artists"
    );
    assert_eq!(player.fade_out_secs, fade_before);
    assert_eq!(state.blocking_lock().volume(), volume_before);
    let snapshot = store
        .snapshots()
        .last()
        .cloned()
        .expect("the press must save a snapshot");
    assert_eq!(snapshot.music_kit_user_token(), None);
    assert!(
        snapshot.saved_playlist_remotes().is_empty(),
        "the saved file must carry no remote ids after a sign-out"
    );
    assert!(
        !snapshot.to_text().contains("music_kit_user_token"),
        "the saved file must carry no token line after a sign-out"
    );
}

// A saved token this run adopted is kept on every save until the panel's
// `Sign out` row is pressed.
#[test]
fn an_adopted_token_survives_saves_without_a_sign_out() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.adopt_saved_settings(Settings::from_text("music_kit_user_token=ey1.adopted.ey\n"));

    let _ = update(&mut player, Message::ToggleTimeDisplay);

    assert_eq!(
        store.snapshots().last().unwrap().music_kit_user_token(),
        Some("ey1.adopted.ey")
    );
}

// `SignOut` changes nothing while the panel is closed or a `Sign in again`
// flow is pending.
#[test]
fn sign_out_with_the_panel_closed_or_a_sign_in_pending_is_a_noop() {
    let (mut player, _state) = test_player();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.current_view = CurrentView::Albums;

    let _ = update(&mut player, Message::SignOut);
    assert!(player.apple_music_service.session().is_some());
    assert!(!player.signed_out);
    assert_eq!(player.preferences_note, None);
    assert_eq!(player.current_view, CurrentView::Albums);

    let _ = update(&mut player, Message::TogglePreferences);
    player.sign_in_pending = true;
    let task = update(&mut player, Message::SignOut);
    assert_eq!(task.units(), 0, "a pending sign-in must schedule nothing");
    assert!(player.apple_music_service.session().is_some());
    assert!(!player.signed_out);
    assert_eq!(player.preferences_note, None);
    assert_eq!(player.current_view, CurrentView::Albums);
}

// After a sign-out the panel offers `Sign in again`: the press marks a flow
// pending and schedules one task, and a successful reply clears the latch and
// the signed-out note, keeps the panel open, and lets the next save write the
// fresh token.
#[test]
fn signing_in_again_after_signing_out_restores_the_session_and_the_panel() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();

    let _ = update(&mut player, Message::SignOut);
    assert!(player.apple_music_service.session().is_none());
    assert!(player.signed_out);
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);

    let task = update(&mut player, Message::SignInAgain);
    assert!(player.sign_in_pending);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "a browser flow that can reach another account must drop the old account's ids"
    );
    assert_eq!(task.units(), 1, "the press must schedule the browser flow");
    let again = update(&mut player, Message::SignInAgain);
    assert_eq!(
        again.units(),
        0,
        "a second press while pending must schedule nothing"
    );

    // The real flow stores its fresh session before replying `Ok`; seed one so
    // the reply sees the same service state.
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.fresh.ey")
        .unwrap();
    let _refetch = update(&mut player, Message::SignInAgainFinished(Ok(())));

    assert!(!player.sign_in_pending);
    assert!(!player.signed_out, "a successful flow must clear the latch");
    assert_eq!(
        player.preferences_note, None,
        "the signed-out note must not remain under a signed-in panel"
    );
    assert!(player.preferences_open, "the panel must stay open");

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshot = store
        .snapshots()
        .last()
        .cloned()
        .expect("the save must write a snapshot");
    assert_eq!(snapshot.music_kit_user_token(), Some("ey1.fresh.ey"));
    assert!(
        snapshot
            .to_text()
            .contains("music_kit_user_token=ey1.fresh.ey")
    );
}

// A failed recovery flow leaves the latch, the signed-out note, and the
// recovery row in place once the pending flag clears.
#[test]
fn a_failed_sign_in_again_after_signing_out_keeps_the_recovery_row() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::SignOut);
    let _task = update(&mut player, Message::SignInAgain);

    let _ = update(
        &mut player,
        Message::SignInAgainFinished(Err(crate::music_error::AppleMusicError::new("flow failed"))),
    );

    assert!(!player.sign_in_pending);
    assert!(player.signed_out, "a failed flow must keep the latch");
    assert!(player.apple_music_service.session().is_none());
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    assert!(player.preferences_open);
    assert!(
        player.signed_out && !player.sign_in_pending,
        "the recovery row returns once the pending flag clears"
    );
}

/// Builds a plain `KeyPressed` event for `key`, filling the fields the
/// shortcut mapper ignores with neutral values.
fn key_pressed(key: iced::keyboard::Key) -> iced::keyboard::Event {
    iced::keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::KeyA),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::NONE,
        text: None,
        repeat: false,
    }
}

/// The message `player`'s current keymap maps a plain character press to.
fn mapped_letter(player: &WinampPlayer, letter: &str) -> Option<Message> {
    super::shortcuts::message_for_with(
        &player.keymap,
        key_pressed(iced::keyboard::Key::Character(letter.into())),
    )
}

// Opening the Preferences panel seeds the key row from the settings keymap's
// first action, with an empty box and no note.
#[test]
fn toggle_preferences_seeds_the_first_key_action_and_an_empty_box() {
    let (_recording, player, _state) = player_with_preferences_open();
    let first = crate::settings::keymap::ACTIONS[0].name;
    assert_eq!(player.preferences_key_action, first);
    assert_eq!(
        player.keymap.binding_text(player.preferences_key_action),
        "z (default)"
    );
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
}

// Picking another action moves the row and clears the typed text and any
// stale note; a name outside the table changes nothing.
#[test]
fn picking_a_key_action_moves_the_row_and_clears_the_box_and_note() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    player.preferences_key_text = "j".to_string();
    player.preferences_key_note = Some("stale".to_string());

    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    assert_eq!(player.preferences_key_action, "next");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());

    let _ = update(
        &mut player,
        Message::PreferencesKeyActionPicked("not-an-action"),
    );
    assert_eq!(player.preferences_key_action, "next");
}

// The Bookmarks panel's chord is a pickable row in the key list, seeded with
// its classic default until the user moves it.
#[test]
fn bookmarks_is_pickable_and_seeds_its_default_binding() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(
        &mut player,
        Message::PreferencesKeyActionPicked("bookmarks"),
    );
    assert_eq!(player.preferences_key_action, "bookmarks");
    assert_eq!(player.keymap.binding_text("bookmarks"), "ctrl+d (default)");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
}

// `Set` stores the typed keysym through the settings parser, maps the new
// chord live, drops the action's classic chord, and reaches the next saved
// snapshot.
#[test]
fn setting_a_binding_applies_live_and_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    assert!(player.preferences_open);
    assert_eq!(player.keymap.binding_text("next"), "j");
    assert!(matches!(
        mapped_letter(&player, "j"),
        Some(Message::NextTrack)
    ));
    assert!(mapped_letter(&player, "b").is_none());
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
    let snapshot = store.snapshots().last().cloned().expect("a save");
    assert_eq!(snapshot.keymap().binding_text("next"), "j");
}

// A blank `Set` binds nothing and asks for a key; the `Clear` row is how an
// action is unbound.
#[test]
fn an_empty_set_shows_the_type_a_key_note_and_changes_nothing() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("   ".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    assert_eq!(
        player.preferences_key_note.as_deref(),
        Some(PREFERENCES_KEY_EMPTY_NOTE)
    );
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
}

// A malformed keysym leaves the map alone and names the parser's rule.
#[test]
fn a_malformed_keysym_shows_the_note_and_leaves_the_keymap_alone() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("hyper+j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    assert_eq!(
        player.preferences_key_note.as_deref(),
        Some(PREFERENCES_KEY_MALFORMED_NOTE)
    );
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
}

// A chord another saved override claims is refused with the claiming action
// named, and neither action's map entry changes.
#[test]
fn a_claimed_keysym_names_the_claiming_action_and_changes_nothing() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let expected = format!("{PREFERENCES_KEY_CLAIMED_NOTE} next");
    assert_eq!(
        player.preferences_key_note.as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(player.keymap.binding_text("next"), "j");
    assert_eq!(player.keymap.binding_text("play"), "x (default)");
}

// `Clear` writes an unbound override for the selected action only.
#[test]
fn clear_unbinds_the_selected_action_and_leaves_the_others_alone() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("k".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(&mut player, Message::PreferencesKeyBindingCleared);

    assert_eq!(player.keymap.binding_text("next"), "Unbound");
    assert_eq!(player.keymap.binding_text("play"), "k");
    assert!(player.keymap.override_for("next").is_some());
    assert!(mapped_letter(&player, "b").is_none());
    assert!(!matches!(
        mapped_letter(&player, "j"),
        Some(Message::NextTrack)
    ));
}

// `Default` drops only the selected action's override, restoring its classic
// binding and leaving another action's saved chord in place.
#[test]
fn default_restores_one_classic_binding_and_keeps_the_other_overrides() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("k".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let _ = update(&mut player, Message::PreferencesKeyBindingDefaulted);
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    assert_eq!(player.keymap.binding_text("play"), "k");
}

// `Reset all` drops every override and the next saved snapshot carries none.
#[test]
fn reset_all_clears_every_override_and_the_next_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("j".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("play"));
    let _ = update(
        &mut player,
        Message::PreferencesKeyBindingChanged("k".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesKeyBindingSubmitted);

    let _ = update(&mut player, Message::PreferencesKeymapReset);
    assert!(player.keymap.overrides().next().is_none());
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    let snapshot = store.snapshots().last().cloned().expect("a save");
    assert!(snapshot.keymap().overrides().next().is_none());
}

// An adopted `key-next=j` snapshot shows through the row's current binding.
#[test]
fn an_adopted_saved_binding_seeds_the_current_line() {
    let mut saved = Settings::default();
    let mut keymap = saved.keymap().clone();
    assert!(keymap.set("next", "j").is_ok());
    saved.set_keymap(keymap);
    let (mut player, _state) = test_player();
    player.adopt_saved_settings(saved);
    open_preferences(&mut player);
    let _ = update(&mut player, Message::PreferencesKeyActionPicked("next"));

    assert_eq!(player.keymap.binding_text("next"), "j");
}

// Every key-row handler is a no-op while the panel is closed.
#[test]
fn key_row_handlers_are_noops_while_the_panel_is_closed() {
    let (mut player, _state) = test_player();
    assert!(!player.preferences_open);
    for message in [
        Message::PreferencesKeyActionPicked("next"),
        Message::PreferencesKeyBindingChanged("j".to_string()),
        Message::PreferencesKeyBindingSubmitted,
        Message::PreferencesKeyBindingCleared,
        Message::PreferencesKeyBindingDefaulted,
        Message::PreferencesKeymapReset,
    ] {
        let _ = update(&mut player, message);
    }

    assert!(player.keymap.overrides().next().is_none());
    assert_eq!(player.keymap.binding_text("next"), "b (default)");
    assert_eq!(player.preferences_key_text, "");
    assert!(player.preferences_key_note.is_none());
}
