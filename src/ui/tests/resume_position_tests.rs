//! The saved resume position: which whole-second playback position reaches the
//! `resume-<song-id>=` line, and how boot replays it.

use std::collections::BTreeMap;

use super::*;

// The current track's whole-second position reaches the saved snapshot while
// a preview plays: the poll's per-second replies rewrite the
// `resume-<song-id>=<seconds>` line as the song advances, and an unchanged
// position saves nothing.
#[test]
fn the_playing_position_reaches_the_saved_snapshot() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    state.blocking_lock().current_track = Some("song-1".to_string());
    player.saved_settings = Settings::from_state(&state.blocking_lock());

    player.playback_position = Some(Duration::from_secs(30));
    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].resume_positions().get("song-1"),
        Some(&30),
        "the whole seconds must be saved"
    );

    // An unchanged position writes nothing: the poll reply that moves the
    // readout without moving the whole second must not touch the file.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    player.playback_position = Some(Duration::from_secs(31));
    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_eq!(snapshots[1].resume_positions().get("song-1"), Some(&31));
}

// A resume-position save changes only the resume map. The notes map and the
// saved lists did not change, so the new snapshot must carry them over rather
// than dropping them while it copies only the map that moved.
#[test]
fn a_resume_save_keeps_unchanged_notes_and_saved_lists() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    {
        let mut locked = state.blocking_lock();
        locked.current_track = Some("song-1".to_string());
        locked
            .notes
            .insert("song-0".to_string(), "Great take".to_string());
        let mut saved = Settings::from_state(&locked);
        saved.set_saved_playlists(player.saved_playlists.clone());
        player.saved_settings = saved;
    }

    player.playback_position = Some(Duration::from_secs(9));
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].notes().get("song-0").map(String::as_str),
        Some("Great take")
    );
    assert_eq!(snapshots[0].saved_playlists()[0].name, "Morning Drive");
}

// The opening of a fresh play carries no position worth resuming: a reported
// position under one second records no line, so a song that is stopped (or
// closed) within its first second leaves no resume row behind.
#[test]
fn a_position_under_one_second_records_no_resume_line() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    state.blocking_lock().current_track = Some("song-1".to_string());
    player.saved_settings = Settings::from_state(&state.blocking_lock());

    player.playback_position = Some(Duration::from_millis(500));
    let _ = update(&mut player, Message::Ignored);

    assert_eq!(store.snapshots().len(), 0, "nothing changed, so no save");
    assert!(state.blocking_lock().resume_positions.is_empty());
}

// The file carries the current track's resume line alone: recording the new
// song's position drops the id the play moved away from, like a stale
// saved-playlist id disappears.
#[test]
fn a_new_current_track_replaces_the_saved_resume_position() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    {
        let mut locked = state.blocking_lock();
        locked.resume_positions.insert("song-1".to_string(), 30);
        player.saved_settings = Settings::from_state(&locked);
    }

    state.blocking_lock().current_track = Some("song-2".to_string());
    player.playback_position = Some(Duration::from_secs(5));
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].resume_positions(),
        &BTreeMap::from([("song-2".to_string(), 5)]),
        "song-1's stale line must be gone"
    );
}

// A saved resume position replays into the next launch's state through the
// boot `apply_to`, beside the restored track: the whole snapshot round-trip
// the settings tests drive.
#[test]
fn a_saved_resume_position_survives_the_persist_round_trip() {
    let mut state = AppState::default();
    state.current_track = Some("song-1".to_string());
    state.resume_positions.insert("song-1".to_string(), 12);

    let loaded = Settings::from_text(&Settings::from_state(&state).to_text());
    let mut booted = AppState::default();
    loaded.apply_to(&mut booted);
    assert_eq!(booted.current_track.as_deref(), Some("song-1"));
    assert_eq!(booted.resume_positions.get("song-1"), Some(&12));
    assert!(!booted.is_playing, "the restored track sits stopped");
}
