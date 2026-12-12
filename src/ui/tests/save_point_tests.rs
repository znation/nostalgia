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

// The backend polls, the marquee's own ticks, a seek drag's moves, and a
// "still playing" finished reply change no persisted value, so the per-message
// save point skips them instead of rebuilding the snapshot and comparing the
// saved lists several times a second while a preview plays. A marquee tick
// during a fade can stop the transport, and a seek release stores the position
// the next save records, so both still run the save point.
#[test]
fn settings_neutral_poll_and_drag_messages_skip_the_save_point() {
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
    let _ = update(&mut player, Message::SeekPreviewChanged(12.0));
    let _ = update(
        &mut player,
        Message::PlaybackFinished {
            epoch: 0,
            finished: false,
        },
    );
    assert_eq!(persist_run_count(), before);
    // The skipped messages still did their own work: the drag stored its thumb
    // and the "still playing" reply left it untouched.
    assert_eq!(player.seek_preview, Some(Duration::from_secs(12)));
}

// A finished reply can remove the ended song's resume line and advance or stop
// the transport, so it keeps the save point; only the "still playing" reply is
// neutral.
#[test]
fn a_finished_reply_still_runs_the_save_point() {
    let (mut player, _state) = test_player();

    let before = persist_run_count();
    let _ = update(
        &mut player,
        Message::PlaybackFinished {
            epoch: 0,
            finished: true,
        },
    );
    assert_eq!(persist_run_count(), before + 1);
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
