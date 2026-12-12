use std::collections::BTreeMap;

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

// A launch adopts a hand-edited `skin=` line and the palette it names, but
// the save snapshot is built from `AppState`, which has no skin field: the
// player must carry the adopted path onto it. Otherwise the first save (a
// changed setting, or even the boot's first persist, since `scalars_match`
// compares `skin`) writes a snapshot without the line and the next launch
// silently loses the skin.
#[test]
fn a_launch_skin_is_carried_into_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let mut saved = Settings::default();
    saved.set_skin(Some("/packs/classic.wsz".to_string()));
    player.adopt_saved_settings(saved);

    // An unchanged message still matches the adopted snapshot, so it writes
    // nothing at all.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 0);

    let _ = update(&mut player, Message::VolumeChange(0.8));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].skin(), Some("/packs/classic.wsz"));
    assert!(
        snapshots[0].to_text().contains("skin=/packs/classic.wsz"),
        "{}",
        snapshots[0].to_text()
    );
}

#[test]
fn repeat_and_equalizer_changes_reach_the_saved_snapshot() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleRepeat);
    assert_eq!(store.snapshots().len(), 1);
    assert_eq!(
        store.snapshots()[0],
        Settings::from_state(&state.blocking_lock())
    );

    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    let current = {
        let state = state.blocking_lock();
        assert!(state.repeat);
        assert_eq!(state.eq_preset(), Some(rock_preset()));
        Settings::from_state(&state)
    };
    assert_eq!(store.snapshots().len(), 2);
    assert_eq!(store.snapshots()[1], current);
}

#[test]
fn toggle_eq_auto_reaches_the_saved_snapshot() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ToggleEqAuto);
    let on = {
        let state = state.blocking_lock();
        assert!(state.eq_auto);
        Settings::from_state(&state)
    };
    assert_eq!(store.snapshots(), vec![on.clone()]);

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleEqAuto);
    let off = {
        let state = state.blocking_lock();
        assert!(!state.eq_auto);
        Settings::from_state(&state)
    };
    assert_eq!(store.snapshots().len(), 2);
    assert_eq!(store.snapshots()[1], off);
    assert_ne!(store.snapshots()[0], store.snapshots()[1]);
}

#[test]
fn saved_eq_auto_is_restored_through_apply_to() {
    let mut auto = AppState::default();
    auto.eq_auto = true;
    let saved = Settings::from_state(&auto);
    let mut restored = AppState::default();
    saved.apply_to(&mut restored);
    assert!(restored.eq_auto);

    Settings::from_state(&AppState::default()).apply_to(&mut restored);
    assert!(!restored.eq_auto);
}

#[test]
fn saved_current_track_survives_the_persist_round_trip() {
    let mut state = AppState::default();
    state.current_track = Some("song-1".to_string());
    assert!(!state.is_playing && !state.paused, "the track sits stopped");

    // The save path, end to end: snapshot, render, parse.
    let loaded = Settings::from_text(&Settings::from_state(&state).to_text());

    // The boot path: apply the loaded snapshot to a fresh state.
    let mut booted = AppState::default();
    loaded.apply_to(&mut booted);
    assert_eq!(booted.current_track.as_deref(), Some("song-1"));
    assert!(!booted.is_playing, "the restored track sits stopped");
    assert!(!booted.paused, "the restored track is not paused");

    // A missing settings file boots with no track.
    let mut from_defaults = AppState::default();
    Settings::default().apply_to(&mut from_defaults);
    assert_eq!(from_defaults.current_track, None);
}

#[test]
fn the_stored_sessions_token_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    // The service holds a session only after a browser sign-in (or a test
    // seed standing in for one); the save path reads the token out of that
    // same session, so its change alone triggers the write — no other value
    // moved.
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();

    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].music_kit_user_token(), Some("ey1.user.ey"));
}

#[test]
fn a_saved_song_list_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].saved_playlists().len(), 1);
    assert_eq!(snapshots[0].saved_playlists()[0].name, "Morning Drive");
    assert_eq!(
        snapshots[0].saved_playlists()[0].song_ids,
        vec!["song-0", "song-1"]
    );
    assert!(
        snapshots[0]
            .to_text()
            .contains("user_playlist=Morning Drive:song-0,song-1")
    );

    // An unchanged follow-up writes nothing more.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

// Moving a saved list persists its new stored position in the snapshot and
// the settings file's `user_playlist=` line order; an unchanged follow-up
// writes nothing more.
#[test]
fn a_moved_saved_list_persists_its_new_order() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Alpha".to_string(),
            song_ids: vec!["song-1".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Beta".to_string(),
            song_ids: vec!["song-1".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Gamma".to_string(),
            song_ids: vec!["song-1".to_string()],
        },
    ];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    // The seeded lists differ from the default saved settings, so the first
    // update writes them; use that write as the baseline the move adds to.
    let _ = update(&mut player, Message::Ignored);
    let baseline = store.snapshots().len();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), baseline + 1);
    let moved = &snapshots[baseline];
    let names: Vec<&str> = moved
        .saved_playlists()
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(names, ["Alpha", "Gamma", "Beta"]);
    let text = moved.to_text();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("user_playlist="))
        .collect();
    assert_eq!(
        lines,
        [
            "user_playlist=Alpha:song-1",
            "user_playlist=Gamma:song-1",
            "user_playlist=Beta:song-1",
        ]
    );

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), baseline + 1);
}

// A saved list's remote Apple Music id reaches the same snapshot and file:
// the map is copied onto the snapshot, the `user_playlist_remote=` line names
// the created playlist, and an unchanged map writes nothing more.
#[test]
fn a_saved_lists_remote_id_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);

    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0]
            .saved_playlist_remotes()
            .get("Morning Drive")
            .map(String::as_str),
        Some("p.1")
    );
    assert!(
        snapshots[0].to_text().contains(
            "user_playlist=Morning Drive:song-0\nuser_playlist_remote=Morning Drive:p.1\n"
        ),
        "got {:?}",
        snapshots[0].to_text()
    );

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(
        store.snapshots().len(),
        1,
        "an unchanged map writes nothing"
    );
}

// A save caused by a scalar change moves the saved lists and state maps the
// old snapshot already holds into the new one. The stored snapshot still
// carries them, and the following unchanged message writes nothing because
// the moved values still compare equal.
#[test]
fn a_scalar_save_keeps_the_saved_lists_it_moved_from_the_old_snapshot() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string(), "song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    state
        .blocking_lock()
        .notes
        .insert("song-0".to_string(), "Great take".to_string());

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::VolumeChange(0.42));
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    assert_eq!(
        snapshots[1].saved_playlists(),
        snapshots[0].saved_playlists()
    );
    assert_eq!(
        snapshots[1].saved_playlist_remotes(),
        snapshots[0].saved_playlist_remotes()
    );
    assert_eq!(
        snapshots[1].notes().get("song-0").map(String::as_str),
        Some("Great take")
    );

    let _ = update(&mut player, Message::Ignored);
    assert_eq!(
        store.snapshots().len(),
        2,
        "the moved lists still compare equal"
    );
}

#[test]
fn saved_song_lists_are_restored_on_boot() {
    let (mut player, _state) = test_player();
    let mut saved = Settings::default();
    saved.set_saved_playlists(vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }]);

    player.adopt_saved_settings(saved);

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
}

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

// A launch with a saved signed-out Recently Played list seeds its ids bit
// for bit, and the seed holds snapshot parity: the boot's persist saves
// nothing back, so the whole-file write the first message would otherwise
// schedule cannot erase the `recently_played=` line. When the resolve
// answers, the rows write the (possibly shortened, here unanswerable
// `song-9` drops) list back — like a stale saved-playlist id disappears.
#[test]
fn saved_recently_played_is_restored_on_boot_and_seeded_until_the_answer() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let mut saved = Settings::default();
    saved.set_recently_played(vec![
        "song-3".to_string(),
        "song-9".to_string(),
        "song-1".to_string(),
    ]);
    player.adopt_saved_settings(saved);
    assert_eq!(
        player.recently_played_seeded,
        vec![
            "song-3".to_string(),
            "song-9".to_string(),
            "song-1".to_string()
        ]
    );

    // The boot's persist carries the seed, so the saved file and the
    // snapshot compare equal and nothing is written.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 0);

    // The resolve answers: `song-9` is unanswerable, the rows land, and the
    // next persist shortens the file's list to what the library names.
    let songs = stepping_songs();
    let _ = update(
        &mut player,
        Message::RecentlyPlayedResolved {
            songs: vec![Some(songs[2].clone()), None, Some(songs[0].clone())],
        },
    );
    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].recently_played(),
        &["song-3".to_string(), "song-1".to_string()]
    );
    assert!(
        snapshots[0]
            .to_text()
            .contains("recently_played=song-3,song-1")
    );

    // The written snapshot is now the remembered one; nothing more saves.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

// A play that commits while the boot restore is in flight joins the seed in
// the pre-answer persist: the save carries the seeded ids with the play's
// newest-first ids on top, so a quit during the answer's window keeps every
// row the previous file held plus the run's own play — and when the reply
// then lands, the restored composition equals that remembered snapshot, so
// no extra write happens.
#[test]
fn a_mid_restore_play_persists_the_seed_rows_with_the_play_on_top() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let mut saved = Settings::default();
    saved.set_recently_played(vec!["song-3".to_string(), "song-1".to_string()]);
    player.adopt_saved_settings(saved);

    // The boot issues the restore's resolve, as `main`'s task chain does.
    let _ = update(&mut player, Message::ResolveRecentlyPlayed);

    // The boot's persist holds the seed: nothing is written yet.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 0);

    // A play commits while the resolve is still in flight.
    let songs = stepping_songs();
    player.played_songs.record(songs[1].clone());
    let _ = update(&mut player, Message::Ignored);

    // The pre-answer persist keeps the file whole: the play's ids on top of
    // the seed, not a replace-with-one-row write that would erase the seed.
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].recently_played(),
        &[
            "song-2".to_string(),
            "song-3".to_string(),
            "song-1".to_string()
        ]
    );
    assert!(
        snapshots[0]
            .to_text()
            .contains("recently_played=song-2,song-3,song-1")
    );

    // The resolve answers every seed id in seed order (newest first); the
    // restored composition is the same list the pre-answer persist saved, so
    // nothing more writes.
    let _ = update(
        &mut player,
        Message::RecentlyPlayedResolved {
            songs: vec![Some(songs[2].clone()), Some(songs[0].clone())],
        },
    );
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

// A mid-restore play that replays an id the seed already names must not let
// the pre-answer persist write that id twice: the composition folds the
// seed's naming of it under the play's newest-first row instead of standing
// it again, so the file never gains a duplicated `recently_played=` row.
#[test]
fn a_mid_restore_replay_of_a_seed_row_persists_it_once() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let mut saved = Settings::default();
    saved.set_recently_played(vec!["song-3".to_string(), "song-1".to_string()]);
    player.adopt_saved_settings(saved);

    // The boot issues the restore's resolve, as `main`'s task chain does.
    let _ = update(&mut player, Message::ResolveRecentlyPlayed);
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 0);

    // A replay of the seed's OLDEST row (song-1) commits while the resolve
    // is still in flight: the play's id now tops the composition, so the
    // snapshot differs from the file and exactly one save happens — the
    // seed's naming of song-1 folded under the play, not stood a second
    // time (`song-1,song-3,song-1` would read as a doubled row).
    let songs = stepping_songs();
    player.played_songs.record(songs[0].clone());
    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        snapshots[0].recently_played(),
        &["song-1".to_string(), "song-3".to_string()]
    );
    assert!(
        snapshots[0]
            .to_text()
            .contains("recently_played=song-1,song-3")
    );

    // The reply answers both seed ids in save order: the replay drops back
    // to its restored position and the re-recorded mid-flight play pins the
    // composition at the list the pre-answer persist already wrote, so
    // nothing more saves.
    let _ = update(
        &mut player,
        Message::RecentlyPlayedResolved {
            songs: vec![Some(songs[2].clone()), Some(songs[0].clone())],
        },
    );
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

#[test]
fn an_unchanged_token_writes_nothing() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::Ignored);

    // A seeded launch holds the same token its snapshot already saved, so a
    // later poll message must not rewrite the file for the token's sake.
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(store.snapshots().len(), 1);
}

#[test]
fn a_sessionless_run_keeps_the_adopted_saved_token() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    // A launch that passed a saved token to `init_service` but whose session
    // never arrives — sign-in skipped with the variable unset, still in
    // flight, or failed — must keep that token in every write it makes: the
    // docs promise the saved line is left alone until a fresh sign-in
    // overwrites it, so an ordinary persist before the sign-in lands cannot
    // erase it.
    let mut adopted = Settings::from_state(&player.state.blocking_lock());
    adopted.set_music_kit_user_token(Some("ey1.user.ey".to_string()));
    player.adopt_saved_settings(adopted);

    let _ = update(&mut player, Message::VolumeChange(0.8));

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].music_kit_user_token(), Some("ey1.user.ey"));
}

#[test]
fn the_landed_sessions_token_replaces_the_adopted_one() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    // A saved line from an earlier sign-in stays through session-less
    // persists, and the session that finally lands replaces it in the next
    // write, so a rotated token is never shadowed by the stale value.
    let mut adopted = Settings::from_state(&player.state.blocking_lock());
    adopted.set_music_kit_user_token(Some("old.user".to_string()));
    player.adopt_saved_settings(adopted);
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::VolumeChange(0.8));

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].music_kit_user_token(), Some("ey1.user.ey"));
}

#[test]
fn a_sessionless_run_saves_no_token_line() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::VolumeChange(0.8));

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].music_kit_user_token(), None);
    assert!(!snapshots[0].to_text().contains("music_kit_user_token"));
}

// A fresh fetch that replaces a sorted parent list must drop the saved sort
// permutation: the replacement's rows are already in library order, so Back
// must not reapply the old sort's inverse to them. The sign-in re-issuing
// `LoadArtists` is the production path that can replace the list the user
// already sorted while a child list is open.
#[test]
fn a_fresh_artists_reply_drops_the_saved_sort_permutation() {
    let (mut player, _state) = test_player();
    player.artists.items = vec![
        Artist {
            id: "zulu".to_string(),
            name: "Zulu".to_string(),
            album_count: 0,
        },
        Artist {
            id: "alpha".to_string(),
            name: "alpha".to_string(),
            album_count: 0,
        },
        Artist {
            id: "bravo".to_string(),
            name: "bravo".to_string(),
            album_count: 0,
        },
    ];
    player.artists.loading = false;
    let _ = update(&mut player, Message::SortBrowse);
    assert_eq!(artist_names(&player), ["alpha", "bravo", "Zulu"]);

    // The refresh lands with a different same-length order while the child
    // list is showing, so the saved permutation no longer describes these
    // rows.
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![
            Artist {
                id: "bravo".to_string(),
                name: "bravo".to_string(),
                album_count: 0,
            },
            Artist {
                id: "zulu".to_string(),
                name: "Zulu".to_string(),
                album_count: 0,
            },
            Artist {
                id: "alpha".to_string(),
                name: "alpha".to_string(),
                album_count: 0,
            },
        ]),
    );
    assert_eq!(artist_names(&player), ["bravo", "Zulu", "alpha"]);

    player.current_view = CurrentView::Albums;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::Back);

    assert_eq!(
        artist_names(&player),
        ["bravo", "Zulu", "alpha"],
        "a fresh reply's library order must survive Back"
    );
    assert_eq!(
        player.artists.epoch, epoch,
        "restoring a list with no saved sort must be a no-op"
    );
}

fn saved_library_view(store: &MemorySettingsStore) -> crate::settings::library_view::LibraryView {
    store
        .snapshots()
        .last()
        .expect("a snapshot must have been saved")
        .library_view()
}

#[test]
fn library_view_reaches_the_saved_snapshot() {
    use crate::settings::library_view::LibraryView;

    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ShowAllSongs);
    assert_eq!(saved_library_view(&store), LibraryView::AllSongs);

    let _ = update(&mut player, Message::ShowPlaylists);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Playlist;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Playlists);

    player.songs_origin = SongsOrigin::Album;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Artists);

    // Leave Artists first so the artist-owned songs view writes a changed
    // value rather than passing on an unchanged snapshot.
    let _ = update(&mut player, Message::ShowAllSongs);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Artist;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Artists);

    let _ = update(&mut player, Message::ShowAllAlbums);
    assert_eq!(saved_library_view(&store), LibraryView::AllAlbums);
    player.search_active = true;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Artists);
    player.search_active = false;

    let _ = update(&mut player, Message::ShowGenres);
    assert_eq!(saved_library_view(&store), LibraryView::Genres);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Genre;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Genres);

    let _ = update(&mut player, Message::ShowYears);
    assert_eq!(saved_library_view(&store), LibraryView::Years);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Year;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Years);

    let _ = update(&mut player, Message::ShowComposers);
    assert_eq!(saved_library_view(&store), LibraryView::Composers);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Composer;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Composers);
}

#[test]
fn restore_view_opens_the_saved_list() {
    use crate::settings::library_view::LibraryView;

    let (mut player, _state) = test_player();
    let _ =
        crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::RecentlyAdded);
    assert_eq!(player.current_view, CurrentView::RecentlyAdded);
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Artists);
    assert_eq!(player.current_view, CurrentView::RecentlyAdded);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Artists);
    assert_eq!(player.current_view, CurrentView::Artists);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Genres);
    assert_eq!(player.current_view, CurrentView::Genres);
    assert!(player.genres.loading);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Years);
    assert_eq!(player.current_view, CurrentView::Years);
    assert!(player.years.loading);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Composers);
    assert_eq!(player.current_view, CurrentView::Composers);
    assert!(player.composers.loading);
}

#[test]
fn session_ready_refetches_only_the_flat_list_showing() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::AllAlbums;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::AllAlbums);
    assert!(player.all_albums.loading);
    assert!(player.artists.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Genres;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Genres);
    assert!(player.genres.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Years;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Years);
    assert!(player.years.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Composers;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Composers);
    assert!(player.composers.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Albums;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Albums);
    assert!(player.artists.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::AllSongs;
    player.search_active = true;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::AllSongs);
    assert!(player.search_active);
}

// Saving a preset through the naming panel reaches the saved snapshot as an
// `eq_custom_preset=` row: the player carries its `custom_eq_presets` list
// onto the snapshot before `to_text`, so one save writes exactly one new
// snapshot and the panel open/close and typing alone write none.
#[test]
fn saving_a_preset_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let _ = update(
        &mut player,
        Message::EqPresetSelected(PresetChoice::BuiltIn(rock_preset())),
    );
    assert_eq!(store.snapshots().len(), 1);

    let _ = update(&mut player, Message::ToggleSavePreset);
    let _ = update(
        &mut player,
        Message::SavePresetNameChanged("Very Fuzzed".to_string()),
    );
    let _ = update(&mut player, Message::SavePresetSubmitted);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 2);
    let saved = &snapshots[1];
    assert!(
        saved.to_text().contains("eq_custom_preset=Very Fuzzed:"),
        "the saved snapshot must carry the custom preset line: {}",
        saved.to_text()
    );
    assert_eq!(saved.eq_custom_presets().len(), 1);
    let preset = &saved.eq_custom_presets()[0];
    assert_eq!(preset.name, "Very Fuzzed");
    assert_eq!(preset.preamp, rock_preset().preamp);
    assert_eq!(preset.bands, rock_preset().bands);

    // Opening and closing the panel alone writes nothing.
    let _ = update(&mut player, Message::ToggleSavePreset);
    let _ = update(&mut player, Message::ToggleSavePreset);
    assert_eq!(store.snapshots().len(), 2);
}

// A minimized window reports the position the window system parked it at (on
// Windows, far off-screen). That move is not a placement, so it must not
// become the next launch's position however the window was minimized.
#[test]
fn a_minimized_window_move_is_not_saved() {
    let (mut player, _state) = player_with_window_id();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let main = player.window_id.expect("the player has a window id");

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(-32000.0, -32000.0), Some(true)),
    );
    assert_eq!(player.window_position, None);
    assert_eq!(store.snapshots().len(), 0);

    let _ = update(
        &mut player,
        Message::WindowMoveChecked(main, iced::Point::new(300.0, 200.0), Some(false)),
    );
    assert_eq!(player.window_position, Some((300.0, 200.0)));
    assert_eq!(store.snapshots().len(), 1);
    assert_eq!(store.snapshots()[0].window_position(), Some((300.0, 200.0)));
}

#[test]
fn a_resolved_window_id_checks_for_minimized_before_recording_a_move() {
    let (mut player, _state) = player_with_window_id();
    let main = player.window_id.expect("the player has a window id");

    assert_message_schedules_work(
        &mut player,
        Message::WindowMoved(main, iced::Point::new(300.0, 200.0)),
    );
    assert_eq!(player.window_position, None);
}

// A relaunch adopts the saved custom curves: `adopt_saved_settings` reads
// them off the loaded snapshot, so the pick list offers them again.
#[test]
fn the_saved_custom_presets_are_adopted_at_launch() {
    let (mut player, _state) = test_player();
    let mut bands: [f32; BAND_COUNT] = [0.0; BAND_COUNT];
    bands[0] = GAIN_MAX_DB;
    let mut saved = Settings::default();
    saved.set_eq_custom_presets(vec![CustomPreset::from_curve(
        String::from("Very Fuzzed"),
        2.5,
        bands,
    )]);

    player.adopt_saved_settings(saved);

    assert_eq!(player.custom_eq_presets.len(), 1);
    assert_eq!(player.custom_eq_presets[0].name, "Very Fuzzed");
    assert_eq!(player.custom_eq_presets[0].preamp, 2.5);
    assert_eq!(player.custom_eq_presets[0].bands, bands);
}

// Deleting a song from the saved list it was opened from changes the player's
// saved ids, so the shared persist sweep's next save carries the shortened
// `user_playlist=` line.
#[test]
fn removing_a_saved_list_song_reaches_the_saved_snapshot() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string(), "song-1".to_string()],
    }];
    // Adopt the same saved view and lists the player is about to hold, so the
    // removal alone makes the next update save; a view mismatch here would
    // write an extra snapshot before the Delete.
    let mut saved = Settings::default();
    saved.set_library_view(crate::settings::library_view::LibraryView::Playlists);
    saved.set_saved_playlists(player.saved_playlists.clone());
    player.adopt_saved_settings(saved);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::UserPlaylist("Morning Drive".to_string());
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let _ = update(&mut player, Message::RemoveSelectedBrowse);
    let _ = update(&mut player, Message::Ignored);

    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].saved_playlists().len(), 1);
    assert_eq!(snapshots[0].saved_playlists()[0].song_ids, vec!["song-1"]);
    assert!(
        snapshots[0]
            .to_text()
            .contains("user_playlist=Morning Drive:song-1"),
        "{}",
        snapshots[0].to_text()
    );
}
