use super::super::message::BrowseContextAction;
use super::*;

// The browse context menu's `Play next` row queues one song for the next
// forward step, ahead of the Shuffle/Repeat arithmetic, and binds the queue to
// the row that asked for it. These pin the row's toggle, the queue's
// precedence over Next and a natural preview end, the two stop settings
// leaving it queued, Previous ignoring it, and the stale drops.

/// The shared songs buffer showing the three stepping songs, loaded; returns
/// that list's epoch.
fn songs_view(player: &mut WinampPlayer) -> u64 {
    player.current_view = CurrentView::Songs;
    let _ = update(player, Message::SongsLoaded(stepping_songs()));
    player.songs.epoch
}

/// Right-press `index`, then choose the menu's `Play next` row through the
/// action arm and the `PlayNextSelected` message it publishes, exactly as the
/// panel's button does.
fn choose_play_next(player: &mut WinampPlayer, epoch: u64, index: usize) {
    let _ = update(player, Message::BrowseRowContext { epoch, index });
    let task = update(
        player,
        Message::BrowseContextAction(BrowseContextAction::PlayNext),
    );
    let chosen = futures::executor::block_on(task_output(task, "play next row"));
    assert!(
        matches!(chosen, Message::PlayNextSelected),
        "the Play next row must publish PlayNextSelected: {chosen:?}"
    );
    assert_no_task(update(player, chosen));
}

#[test]
fn choosing_play_next_changes_nothing_until_the_next_forward_step() {
    let (mut player, state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 1);

    // Choosing the row queues it: nothing plays, no view or selection moves,
    // and the menu closes.
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(player.current_view, CurrentView::Songs);
    assert!(!player.browse_context_open);
    let shared = state.blocking_lock();
    assert_eq!(shared.current_track.as_deref(), Some("song-1"));
    assert!(!shared.is_playing);
    drop(shared);

    let task = update(&mut player, Message::NextTrack);
    assert_track_selected(task, epoch, 1);
    assert!(
        player.play_next.is_none(),
        "the forward step must consume the queue"
    );
}

// The queued row wins even on the list's last row with Repeat off, and while
// Shuffle would otherwise pick some other song.
#[test]
fn a_queued_last_row_wins_next_over_repeat_off_and_shuffle() {
    let (mut player, state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);
    state.blocking_lock().shuffle = true;

    choose_play_next(&mut player, epoch, 2);

    let task = update(&mut player, Message::NextTrack);
    assert_track_selected(task, epoch, 2);
}

#[test]
fn the_step_after_a_queued_row_follows_the_normal_rule() {
    let (mut player, state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 1);
    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 1);

    // As the play of the queued row complets, the next Next steps from it.
    state.blocking_lock().current_track = Some("song-2".to_string());
    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 2);
}

#[test]
fn a_finished_preview_selects_the_queued_row() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) = player_playing_stepping_song(&recording, "song-1");
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;

    choose_play_next(&mut player, epoch, 2);

    let selected = drive_playback_finished(&mut player);
    assert!(
        matches!(
            selected,
            Message::TrackSelected { epoch: e, index: 2 } if e == epoch
        ),
        "a natural end must select the queued row: {selected:?}"
    );
    assert!(player.play_next.is_none());
}

#[test]
fn reopening_the_menu_on_the_queued_row_cancels_it() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 1);
    assert!(
        handlers::browse::context::play_next_matches_selection(&player),
        "the queued row must match the selection so the menu labels it Cancel"
    );

    // The same row toggles the queue off.
    choose_play_next(&mut player, epoch, 1);
    assert!(player.play_next.is_none());
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(player.current_view, CurrentView::Songs);

    // The next step is the ordinary successor again.
    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 1);
}

#[test]
fn queueing_another_row_replaces_the_pending_one() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 0);
    choose_play_next(&mut player, epoch, 2);
    assert_eq!(
        player.play_next.as_ref().map(|pending| pending.index),
        Some(2),
        "the later row must replace the earlier queue"
    );

    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 2);
}

#[test]
fn a_view_change_discards_the_queue_unplayed() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 2);
    player.current_view = CurrentView::Artists;

    // The stale row is dropped unplayed and the normal successor steps.
    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 1);
    assert!(player.play_next.is_none());
}

#[test]
fn a_reload_epoch_change_discards_the_queue_unplayed() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 2);
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let reloaded = player.songs.epoch;
    assert_ne!(reloaded, epoch, "a reload must bump the list's epoch");

    assert_track_selected(update(&mut player, Message::NextTrack), reloaded, 1);
    assert!(player.play_next.is_none());
}

#[test]
fn a_changed_row_id_discards_the_queue_unplayed() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 2);
    player.songs.items[2].id = "song-other".to_string();

    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 1);
    assert!(player.play_next.is_none());
}

#[test]
fn queued_row_tracks_the_pending_queue() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a list with nothing queued draws no marker"
    );

    choose_play_next(&mut player, epoch, 1);
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        Some(1),
        "the chosen row is the queued one"
    );

    // Queueing another row moves the marker rather than adding a second one.
    choose_play_next(&mut player, epoch, 2);
    assert_eq!(handlers::browse::context::queued_row(&player), Some(2));

    // Reopening the menu on the queued row cancels it.
    choose_play_next(&mut player, epoch, 2);
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a cancelled queue draws no marker"
    );

    // A forward step consumes the queue, so the marker is gone after it.
    choose_play_next(&mut player, epoch, 1);
    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 1);
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a consumed queue draws no marker"
    );
}

#[test]
fn queued_row_hides_a_stale_queue() {
    // A view change no longer matches the queue's view.
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);
    choose_play_next(&mut player, epoch, 1);
    player.current_view = CurrentView::Artists;
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a view change must hide the marker"
    );

    // A reload bumps the list epoch the queue was bound to.
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);
    choose_play_next(&mut player, epoch, 1);
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    assert_ne!(player.songs.epoch, epoch, "a reload must bump the epoch");
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a list revision must hide the marker"
    );

    // A replacement list whose queued index carries another song id.
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);
    choose_play_next(&mut player, epoch, 1);
    player.songs.items[1].id = "song-other".to_string();
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a different song at the queued index must hide the marker"
    );

    // Deleting the queued row leaves no row at its index.
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);
    choose_play_next(&mut player, epoch, 2);
    player.songs.items.remove(2);
    assert_eq!(
        handlers::browse::context::queued_row(&player),
        None,
        "a deleted queued row must hide the marker"
    );
}

#[test]
fn stop_after_current_stops_a_natural_end_and_keeps_the_queue_for_next() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, _state) = player_playing_stepping_song(&recording, "song-1");
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    choose_play_next(&mut player, epoch, 2);
    player.stop_after_current = true;

    let settled = drive_playback_finished(&mut player);
    assert!(
        matches!(settled, Message::TransportSettled),
        "Stop after current must still stop the natural end: {settled:?}"
    );
    assert!(
        player.play_next.is_some(),
        "the stop must leave the pending row queued"
    );

    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 2);
    assert!(player.play_next.is_none());
}

#[test]
fn manual_advance_stops_a_natural_end_and_keeps_the_queue_for_next() {
    let recording = Arc::new(RecordingAudio::default());
    let (mut player, state) = player_playing_stepping_song(&recording, "song-1");
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    choose_play_next(&mut player, epoch, 2);
    state.blocking_lock().manual_advance = true;

    let settled = drive_playback_finished(&mut player);
    assert!(
        matches!(settled, Message::TransportSettled),
        "Manual advance must still stop the natural end: {settled:?}"
    );
    assert!(
        player.play_next.is_some(),
        "the stop must leave the pending row queued"
    );

    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 2);
    assert!(player.play_next.is_none());
}

#[test]
fn previous_never_consumes_the_queue() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let epoch = songs_view(&mut player);

    choose_play_next(&mut player, epoch, 2);

    // Previous follows its ordinary rule (Repeat off keeps the first row) and
    // leaves the queue for the next forward step.
    assert_track_selected(update(&mut player, Message::PreviousTrack), epoch, 0);
    assert!(player.play_next.is_some());

    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 2);
}

#[test]
fn a_fresh_player_has_no_pending_row() {
    let (player, _state) = test_player();
    assert!(
        player.play_next.is_none(),
        "a fresh player must start with no pending row"
    );
}

#[test]
fn play_next_is_a_noop_without_a_selected_row_or_on_another_level() {
    let (mut player, _state) = test_player();
    // No selection: choosing the row queues nothing.
    assert_no_task(update(&mut player, Message::PlayNextSelected));
    assert!(player.play_next.is_none());

    // A selected row on a song level queues; then showing another level makes
    // the row a no-op instead of queueing a row that level cannot name.
    player.songs.items = stepping_songs();
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 1 });
    player.current_view = CurrentView::Artists;
    assert_no_task(update(&mut player, Message::PlayNextSelected));
    assert!(player.play_next.is_none());
}

#[test]
fn a_queued_row_on_a_flat_song_list_plays_that_lists_row() {
    let (mut player, _state) = player_stepping_from(Some("song-1"));
    let _ = update(&mut player, Message::AllSongsLoaded(stepping_songs()));
    player.current_view = CurrentView::AllSongs;
    let epoch = player.all_songs.epoch;

    choose_play_next(&mut player, epoch, 2);

    assert_track_selected(update(&mut player, Message::NextTrack), epoch, 2);
}
