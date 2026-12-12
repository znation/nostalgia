//! Known-tracks index tests for the browse hierarchy.

use super::*;

// The `known_tracks` index backs the Now Playing bar's title and time
// lookup, and it is populated only when a track is played — not when an album
// is loaded. Folding a browsed album's songs into the index would make it grow
// with every album the user visits while the bar only ever reads the playing
// track's entry, so the browse path must leave the index untouched and
// `TrackSelected` must record the played song's title and duration.
#[test]
fn songs_loaded_does_not_populate_the_known_tracks_index() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));

    assert!(player.known_tracks.is_empty());
}

// The recording above only covers a `TrackSelected` whose index still names
// a song in the loaded `songs`, so the arm's stale-press guards are never
// entered. A stale click reaches them: the row was rendered from the album
// the user just browsed away from, so its message carries that list's epoch
// and an index into it, and by the time the click is processed `SongsLoaded`
// has replaced `songs` and bumped the epoch. The guards must leave
// `known_tracks` exactly as it was — an already-recorded title survives the
// stale click, and a press whose index names no song adds no entry (the
// index stays proportional to songs actually played). A regression that
// recorded a title before the guards would either clobber a known title or
// grow the index with stale entries.
#[test]
fn track_selected_stale_press_leaves_known_tracks_untouched() {
    let (mut player, _state) = test_player();

    // Play song-1 (title "One", index 0) while album-1 is loaded, recording
    // its title. `SongsLoaded` leaves the buffer's epoch at 1.
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });

    // Browse to album-2, replacing `songs` and bumping the epoch to 2, then
    // deliver the stale click from the old list (epoch 1) and one whose
    // index names no song in the new one.
    let _ = update(&mut player, Message::SongsLoaded(second_album_songs()));
    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });
    let _ = update(&mut player, Message::TrackSelected { epoch: 2, index: 9 });

    // The stale clicks changed nothing: the known title survived and no entry
    // was added.
    assert_eq!(
        player
            .known_tracks
            .get("song-1")
            .map(|track| track.title.as_str()),
        Some("One")
    );
    assert_eq!(player.known_tracks.len(), 1);

    // The Now Playing bar still names the playing track rather than its id.
    assert_eq!(player.now_playing_label(Some("song-1")), "One");
}

// A play completion can reach `update` after the user has already selected a
// newer track but before that newer play commits. Pruning the title index on
// that stale completion would delete the pending track's title, and once the
// pending play committed the bar would fall back to the raw id for good. The
// completion carries its play's generation, so `update` prunes only when it is
// still the latest play; a superseded completion leaves the index alone.
#[test]
fn a_stale_play_completion_does_not_prune_a_pending_selection() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));

    // song-1 plays and commits, but its completion has not reached `update`.
    let first = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });
    let first_done = futures::executor::block_on(task_output(first, "first play"));
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );

    // The user switches to song-3 before song-1's completion is processed.
    let second = update(&mut player, Message::TrackSelected { epoch: 1, index: 2 });

    // The stale completion must not prune song-3's still-pending title.
    let _ = update(&mut player, first_done);
    assert_eq!(
        player
            .known_tracks
            .get("song-3")
            .map(|track| track.title.as_str()),
        Some("Three")
    );

    // song-3's own completion is the latest, so it prunes the index to it.
    let second_done = futures::executor::block_on(task_output(second, "second play"));
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-3")
    );
    let _ = update(&mut player, second_done);

    assert_eq!(player.known_tracks.len(), 1);
    assert_eq!(player.now_playing_label(Some("song-3")), "Three");
}

// When the latest play fails before committing a track, `current_track` is
// still `None`, so no entry the bar can read should remain. The completion
// must clear the index rather than leave the failed selection's title behind
// — the `None` case is exactly where an unbounded map would otherwise start.
#[test]
fn a_failed_play_completion_clears_the_index_when_nothing_committed() {
    let (mut player, state) = test_player();
    // A song with a blank id is rejected by the service seam, so the play
    // fails without committing `current_track`.
    player.songs.items = vec![Song {
        id: String::new(),
        title: "Blank".to_string(),
        album: String::new(),
        duration_ms: 0,
        ..sample_song()
    }];

    let task = update(&mut player, Message::TrackSelected { epoch: 0, index: 0 });
    assert_eq!(player.known_tracks.len(), 1);

    let done = futures::executor::block_on(task_output(task, "failed play"));

    let _ = update(&mut player, done);

    assert_eq!(state.blocking_lock().current_track, None);
    assert!(player.known_tracks.is_empty());
}
