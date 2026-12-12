use super::*;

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
