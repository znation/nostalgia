//! Saved-list persistence: a saved or moved list, its remote id, and a
//! removal reaching the saved snapshot and its `user_playlist=` lines.

use std::collections::BTreeMap;

use super::*;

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
