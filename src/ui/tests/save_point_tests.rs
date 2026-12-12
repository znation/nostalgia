//! The per-message save point: which updates write a settings snapshot and which skip it.

use super::*;

#[test]
fn a_changed_setting_is_saved_once_and_unchanged_updates_are_not() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::VolumeChange(0.8));
    let expected = Settings::from_state(&state.blocking_lock());
    assert_eq!(store.snapshots(), vec![expected]);
    assert_eq!(state.blocking_lock().volume(), 0.8);

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

// The backend polls and the marquee's own ticks change no persisted value, so
// the per-message save point skips them instead of rebuilding the snapshot and
// comparing the saved lists several times a second while a preview plays. A
// marquee tick during a fade can stop the transport, so it still runs the save
// point.
#[test]
fn settings_neutral_poll_messages_skip_the_save_point() {
    let (mut player, _state) = test_player();

    let before = persist_run_count();
    let _ = update(&mut player, Message::PositionTick);
    let _ = update(&mut player, Message::SpectrumTick);
    let _ = update(
        &mut player,
        Message::Spectrum {
            epoch: 0,
            spectrum: None,
        },
    );
    let _ = update(&mut player, Message::MarqueeTick);
    assert_eq!(persist_run_count(), before);
}

#[test]
fn a_marquee_tick_during_a_fade_still_runs_the_save_point() {
    let (mut player, _state) = test_player();
    player.fade_out_ticks = 1;

    let before = persist_run_count();
    let _ = update(&mut player, Message::MarqueeTick);
    assert_eq!(persist_run_count(), before + 1);
}

#[test]
fn a_note_change_is_saved_and_an_unchanged_note_is_not() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(
        &mut player,
        Message::SaveNote {
            id: "song-1".to_string(),
            text: "Great take".to_string(),
        },
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].notes().get("song-1").map(String::as_str),
        Some("Great take")
    );

    // The state-owned map is compared by reference before the snapshot fills
    // it, so an unchanged message still decides without copying it.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}
