//! The OPTIONS menu's `Preferences...` row and its Preferences panel: the
//! panel's open/close script, the fade-length submit validation, the saved
//! `fade_out_secs=` value, and the fade the setting drives.

use super::*;

use super::window_tests::make_current_track_known;
use crate::settings::{DEFAULT_FADE_OUT_SECS, MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS};
use crate::test_support::unique_temp_path;
use crate::ui::views::{PREFERENCES_INVALID_NOTE, PREFERENCES_SKIN_PENDING_NOTE};

/// The default fade-length box text, derived from the default rather than
/// from the handler's own formatting.
fn default_fade_text() -> String {
    DEFAULT_FADE_OUT_SECS.to_string()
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
    for refused in ["%t\nsecond line", "%a\t- %t"] {
        let _ = update(
            &mut player,
            Message::SetTitleFormatRemote(refused.to_string()),
        );
        assert_eq!(
            player.title_format.as_deref(),
            Some("%a - %t"),
            "{refused:?} must save nothing"
        );
        assert_eq!(store.snapshots().len(), saves_before, "{refused:?}");
    }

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

/// A minimal readable `.wsz` pack: one stored zip entry holding a 1×1 24-bpp
/// `main.bmp`. The caller removes the path when done.
pub(super) fn write_fixture_pack(label: &str) -> std::path::PathBuf {
    use std::io::Write;

    let path = unique_temp_path(label).with_extension("wsz");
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
