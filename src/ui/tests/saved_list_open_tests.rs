//! Opening and playing a saved list through the Playlists sentinel row and the
//! remote `open-list` / `play-list` commands, plus the in-flight resolution
//! replies a newer fetch, a delete, a rename, or Back must not reopen.

use super::*;

// An id the library no longer answers is dropped at open time: the songs the
// ids still resolve to keep their saved order.
#[test]
fn unresolvable_saved_ids_are_dropped_when_the_list_opens() {
    let (mut player, _state) = test_player();
    player
        .saved_playlists
        .push(saved_playlist("Morning Drive", &["song-999", "song-1"]));
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );

    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = futures::executor::block_on(task_output(task, "saved playlist resolution"));
    let _ = update(&mut player, reply);
    assert!(player.current_view == CurrentView::Songs);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        vec!["song-1".to_string()]
    );
}

// A reply a newer songs request superseded is dropped, as every browse reply
// is: `BrowseReply`'s UI-thread re-check names the songs list in its own arm,
// so a slower replay of the first save cannot overwrite the second save's
// resolution. Issue the first resolution, drive it while it is still
// current, issue a newer one before `update` processes the reply, and assert
// the stamped reply is dropped.
#[tokio::test]
async fn a_superseded_saved_list_reply_is_dropped() {
    let (mut player, _state) = test_player();
    player
        .saved_playlists
        .push(saved_playlist("Morning Drive", &["song-1"]));
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );

    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = task_output(task, "first saved-list resolution").await;
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::UserPlaylistLoaded(_))
        ),
        "the driven resolution must produce a stamped reply, got {reply:?}"
    );

    // A newer songs request is issued before `update` processes the reply —
    // a second saved list opened while the first was still resolving.
    let _ = player.songs.begin_fetch();

    let _ = update(&mut player, reply);
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
}

// A saved list can be deleted after its row was opened and before its ids
// finish resolving: the user backs out to Playlists, deletes the row, and the
// late reply arrives afterwards. That reply belongs to a list that no longer
// exists, so it must be dropped instead of switching back to Songs and showing
// the deleted list.
#[tokio::test]
async fn a_deleted_saved_lists_in_flight_resolution_does_not_reopen_it() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = task_output(task, "saved-list resolution").await;
    assert!(
        player.songs.loading,
        "the resolution must still be in flight"
    );

    // Back to Playlists without draining the reply, then delete the row.
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::DeleteSelectedSavedList);
    assert!(player.saved_playlists.is_empty());

    let _ = update(&mut player, reply);
    assert_eq!(
        player.current_view,
        CurrentView::Playlists,
        "a deleted saved list's late reply must not reopen Songs"
    );
    assert!(player.songs.items.is_empty());
}

// The panel's typed-name `Delete` is the by-name way to remove a saved list,
// and it can run while that same list is still resolving into the hidden
// shared songs buffer: open the list, back out, and open a flat song level
// whose Save list panel accepts any name. The late reply belongs to a list
// that no longer exists, so it must be dropped exactly as the Playlists row's
// Delete drops it, or it switches back to Songs showing the deleted list.
#[tokio::test]
async fn a_saved_list_deleted_by_name_does_not_reopen_its_in_flight_resolution() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = task_output(task, "saved-list resolution").await;
    assert!(
        player.songs.loading,
        "the resolution must still be in flight"
    );

    // Back to Playlists without draining the reply, then show the flat All
    // Songs level, whose Save list panel can delete a saved list by typed name.
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
    player.current_view = CurrentView::AllSongs;
    let _ = update(&mut player, Message::AllSongsLoaded(numbered_songs(2)));
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(player.save_list_open);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("  MORNING drive ".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.saved_playlists.is_empty());

    let _ = update(&mut player, reply);
    assert_eq!(
        player.current_view,
        CurrentView::AllSongs,
        "a by-name deleted saved list's late reply must not reopen Songs"
    );
    assert!(player.songs.items.is_empty());
}

// Renaming a saved list while its ids are resolving keeps the pending
// resolution named after the list, so deleting the renamed list still cancels
// that reply. Otherwise the delete's name-based check misses the old name and
// the late reply switches back to Songs showing a list whose row is gone.
#[tokio::test]
async fn renaming_a_list_with_a_pending_resolution_then_deleting_it_does_not_reopen_it() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = task_output(task, "saved-list resolution").await;
    assert!(
        player.songs.loading,
        "the resolution must still be in flight"
    );

    // Back to Playlists without draining the reply, rename the row, then
    // delete it.
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Evening Drive".to_string()),
    );
    let _ = update(&mut player, Message::RenameListSubmitted);
    assert_eq!(player.saved_playlists[0].name, "Evening Drive");
    let _ = update(&mut player, Message::DeleteSelectedSavedList);
    assert!(player.saved_playlists.is_empty());

    let _ = update(&mut player, reply);
    assert_eq!(
        player.current_view,
        CurrentView::Playlists,
        "a renamed and deleted saved list's late reply must not reopen Songs"
    );
    assert!(player.songs.items.is_empty());
}

// The Save list panel's Delete button can remove a saved list whose ids are
// still resolving even though the resolution's own Songs view is in flight:
// the user opens a saved list, backs out, opens All Songs, and deletes the
// list by name from the Save list panel. That late reply belongs to a list
// that no longer exists, so it must not switch back to Songs and show it.
#[tokio::test]
async fn deleting_a_list_by_name_with_its_resolution_in_flight_does_not_reopen_it() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = task_output(task, "saved-list resolution").await;
    assert!(
        player.songs.loading,
        "the resolution must still be in flight"
    );

    // Back to Playlists, then open a different loaded song list and the Save
    // list panel while the hidden songs buffer is still resolving.
    let _ = update(&mut player, Message::Back);
    let _ = update(&mut player, Message::AllSongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::AllSongs;
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(player.save_list_open, "the Save list panel must open");
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(
        player.saved_playlists.is_empty(),
        "the list must be deleted"
    );

    let _ = update(&mut player, reply);
    assert_eq!(
        player.current_view,
        CurrentView::AllSongs,
        "a deleted saved list's late reply must not reopen Songs"
    );
    assert!(player.songs.items.is_empty());
}

// Deleting one saved list must not cancel a different saved list's pending
// resolution: only the reply for the list whose row was removed is stale.
// The user did leave the Songs view with Back, so that kept resolution is
// still dropped rather than reopening Songs, but the unrelated delete must
// leave it in place instead of clearing it.
#[tokio::test]
async fn deleting_another_saved_list_keeps_a_pending_resolution() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 2 });
    let reply = task_output(task, "Evening Drive resolution").await;

    let _ = update(&mut player, Message::Back);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::DeleteSelectedSavedList);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Evening Drive");
    assert!(
        player
            .resolving_saved_list
            .as_ref()
            .is_some_and(|(name, _)| name == "Evening Drive"),
        "deleting another list must not cancel Evening Drive's pending resolution"
    );

    let _ = update(&mut player, reply);
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert!(player.songs.items.is_empty());
}

// The pending record's name can outlive the resolution it named: a newer
// songs fetch supersedes the resolution while `resolving_saved_list` still
// records the list the user opened. Deleting that list must leave the newer
// fetch current instead of moving the shared generation a second time, which
// would drop the newer fetch's own reply and leave the songs buffer loading
// forever. The generation check, not just the name match, keeps a superseded
// resolution untouched.
#[tokio::test]
async fn deleting_a_list_whose_resolution_was_superseded_keeps_the_newer_fetch() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let _reply = task_output(task, "saved-list resolution").await;
    assert!(
        player.songs.loading,
        "the resolution must still be in flight"
    );

    // A newer request takes the shared songs generation while the deleted
    // list's name stays recorded as the pending resolution.
    let newer = player.songs.begin_fetch();

    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::DeleteSelectedSavedList);

    assert!(
        player.saved_playlists.is_empty(),
        "the list must be deleted"
    );
    assert!(
        player.songs.is_current(newer.issued()),
        "a superseded resolution must not cancel the newer songs fetch"
    );
    assert!(player.songs.loading, "the newer fetch must stay in flight");
}

// A reply that lands after the user leaves the Songs view is dropped: Back
// during the resolution returns to Playlists, and the late reply must not
// switch the view back to the saved list's songs.
#[test]
fn a_saved_list_reply_after_back_does_not_reopen_the_songs_view() {
    let (mut player, _state) = test_player();
    player
        .saved_playlists
        .push(saved_playlist("Morning Drive", &["song-1"]));
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );

    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = futures::executor::block_on(task_output(task, "saved-list resolution"));

    // The user leaves the loading Songs view before the reply lands.
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);

    let _ = update(&mut player, reply);
    assert_eq!(
        player.current_view,
        CurrentView::Playlists,
        "a late saved-list reply must not reopen the Songs view"
    );
    assert!(player.songs.items.is_empty());
}

// A Sort of the Playlists view can move each sentinel row, so the press
// must resolve the saved list by the row's name, not by its position among
// trailing rows: sorting the Playlists rows, then pressing a sentinel row,
// opens the list the row's name names.
#[test]
fn a_sorted_playlists_view_still_opens_the_named_saved_list() {
    let (mut player, _state) = test_player();
    player
        .saved_playlists
        .push(saved_playlist("Morning Drive", &["song-1"]));
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let _ = update(&mut player, Message::SortBrowse);

    let mut sentinel_index = usize::MAX;
    for (index, row) in player.playlists.items.iter().enumerate() {
        if row.id == SAVED_PLAYLIST_ROW_ID {
            sentinel_index = index;
        }
    }
    assert_ne!(sentinel_index, usize::MAX, "the sentinel must still exist");

    let epoch = player.playlists.epoch;
    let task = update(
        &mut player,
        Message::PlaylistSelected {
            epoch,
            index: sentinel_index,
        },
    );
    let _ = update(
        &mut player,
        futures::executor::block_on(task_output(task, "sorted press")),
    );
    assert_eq!(player.current_view, CurrentView::Songs);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        vec!["song-1".to_string()]
    );
}

// Pressing a saved list's sentinel row opens its songs under `SongsOrigin
// ::UserPlaylist`: the ids resolve through `resolve_song` in saved order, so
// the songs are stored on the reply like a genre's group. Back returns to
// the Playlists view.
#[test]
fn a_sentinel_row_press_opens_the_saved_lists_songs() {
    let (mut player, _state) = test_player();
    player
        .saved_playlists
        .push(saved_playlist("Morning Drive", &["song-2", "song-1"]));
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;

    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    assert!(player.current_view == CurrentView::Songs);
    assert!(matches!(
        &player.songs_origin,
        SongsOrigin::UserPlaylist(name) if name == "Morning Drive"
    ));
    let reply = futures::executor::block_on(task_output(task, "saved playlist open"));
    let _ = update(&mut player, reply);
    // The ids resolve in saved order, so the songs are stored in that
    // order, not the library's.
    assert_eq!(player.current_view, CurrentView::Songs);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        vec!["song-2".to_string(), "song-1".to_string()]
    );
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
}

// Pressing `Play list` on a saved list's sentinel row resolves its ids in
// saved order, shows them under `SongsOrigin::UserPlaylist`, and starts the
// first one; Back still returns to Playlists.
#[test]
fn a_sentinel_play_row_plays_the_saved_lists_first_song() {
    let (mut player, state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-2".to_string(), "song-1".to_string()];
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    assert_eq!(player.playlists.selected(), Some(1));

    let task = update(&mut player, Message::PlaySelectedPlaylist);
    assert_eq!(player.current_view, CurrentView::Songs);
    assert!(matches!(
        &player.songs_origin,
        SongsOrigin::UserPlaylist(name) if name == "Morning Drive"
    ));
    let reply = futures::executor::block_on(task_output(task, "saved playlist play"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::UserPlaylistPlaybackLoaded(_))
        ),
        "a saved-list Play list must resolve through the playback reply"
    );
    let play = update(&mut player, reply);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-2", "song-1"],
    );

    let completion = futures::executor::block_on(task_output(play, "play first saved song"));
    assert!(
        matches!(
            completion,
            Message::TrackPlayed {
                committed: true,
                ..
            }
        ),
        "the first saved song's play must commit"
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-2")
    );

    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
}

#[test]
fn playing_an_empty_saved_list_shows_no_rows_and_starts_nothing() {
    let (mut player, state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids.clear();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(&mut player, Message::PlaySelectedPlaylist);
    let reply = futures::executor::block_on(task_output(task, "empty saved playlist play"));
    let _ = update(&mut player, reply);
    assert_view(&player, CurrentView::Songs);
    assert!(player.songs.items.is_empty());
    assert_eq!(state.blocking_lock().current_track, None);
}

#[test]
fn a_saved_list_play_reply_after_back_starts_nothing() {
    let (mut player, state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-1".to_string()];
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(&mut player, Message::PlaySelectedPlaylist);
    let reply = futures::executor::block_on(task_output(task, "saved playlist play resolution"));
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);

    let _ = update(&mut player, reply);
    assert_eq!(
        player.current_view,
        CurrentView::Playlists,
        "a late saved-list play reply must not reopen the Songs view"
    );
    assert!(player.songs.items.is_empty());
    assert_eq!(state.blocking_lock().current_track, None);
}

// The remote `open-list` command opens the named saved list through the
// Playlists row's own path: the Songs view shows the ids in saved order under
// the saved-list origin, and Back returns to Playlists.
#[test]
fn remote_open_list_opens_the_named_saved_list() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-2".to_string(), "song-1".to_string()];

    let task = update(
        &mut player,
        crate::ipc::Command::OpenList("Morning Drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.current_view, CurrentView::Songs);
    assert!(matches!(
        &player.songs_origin,
        SongsOrigin::UserPlaylist(name) if name == "Morning Drive"
    ));
    let reply = futures::executor::block_on(task_output(task, "remote open list"));
    let _ = update(&mut player, reply);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        vec!["song-2".to_string(), "song-1".to_string()]
    );
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
}

// A name matches a saved list ignoring ASCII case and the stored casing becomes
// the origin; a name no saved list carries changes nothing and schedules no
// task.
#[test]
fn remote_open_list_matches_ignoring_case_and_is_a_noop_unknown() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-2".to_string(), "song-1".to_string()];
    let task = update(
        &mut player,
        crate::ipc::Command::OpenList("morning drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(matches!(
        &player.songs_origin,
        SongsOrigin::UserPlaylist(name) if name == "Morning Drive"
    ));
    let reply = futures::executor::block_on(task_output(task, "remote open list lower case"));
    let _ = update(&mut player, reply);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        vec!["song-2".to_string(), "song-1".to_string()]
    );

    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    player.search_query = "moon".to_string();
    player.search_active = true;
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let view = player.current_view;
    let origin = format!("{:?}", player.songs_origin);
    let songs = player.songs.items.clone();
    let pending = player.resolving_saved_list.clone();
    let selection = player.playlists.selected();

    let task = update(
        &mut player,
        crate::ipc::Command::OpenList("Evening Drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    assert_no_task(task);
    assert_eq!(player.current_view, view);
    assert_eq!(format!("{:?}", player.songs_origin), origin);
    assert_eq!(player.songs.items, songs);
    assert_eq!(player.resolving_saved_list, pending);
    assert_eq!(player.playlists.selected(), selection);
    assert_eq!(player.search_query, "moon");
    assert!(player.search_active);
}

// The remote `play-list` command plays the named saved list through the
// Playlists `Play list` row's own path: the Songs view shows the ids in saved
// order under the saved-list origin, the first one starts and commits over the
// previous track, and Back returns to Playlists.
#[test]
fn remote_play_list_plays_the_named_saved_list() {
    let (mut player, state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-2".to_string(), "song-1".to_string()];
    state.blocking_lock().current_track = Some("song-9".to_string());

    let task = update(
        &mut player,
        crate::ipc::Command::PlayList("morning drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(player.current_view, CurrentView::Songs);
    assert!(matches!(
        &player.songs_origin,
        SongsOrigin::UserPlaylist(name) if name == "Morning Drive"
    ));
    let reply = futures::executor::block_on(task_output(task, "remote play list"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::UserPlaylistPlaybackLoaded(_))
        ),
        "a remote play list must resolve through the playback reply"
    );
    let play = update(&mut player, reply);
    assert_ids(
        &player.songs.items,
        |song| song.id.as_str(),
        &["song-2", "song-1"],
    );

    let completion = futures::executor::block_on(task_output(play, "play first saved song"));
    assert!(
        matches!(
            completion,
            Message::TrackPlayed {
                committed: true,
                ..
            }
        ),
        "the first saved song's play must commit"
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-2")
    );

    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
}

// A remote play-list name no saved list carries changes nothing: no task, view,
// songs buffer, origin, pending resolution, selection, search state, or
// playback changes.
#[test]
fn remote_play_list_is_a_noop_for_an_unknown_name() {
    let (mut player, state) = player_showing_playlists(&["Morning Drive"]);
    state.blocking_lock().current_track = Some("song-1".to_string());
    player.search_query = "moon".to_string();
    player.search_active = true;
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let view = player.current_view;
    let origin = format!("{:?}", player.songs_origin);
    let songs = player.songs.items.clone();
    let pending = player.resolving_saved_list.clone();
    let selection = player.playlists.selected();

    let task = update(
        &mut player,
        crate::ipc::Command::PlayList("Evening Drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    assert_no_task(task);
    assert_eq!(player.current_view, view);
    assert_eq!(format!("{:?}", player.songs_origin), origin);
    assert_eq!(player.songs.items, songs);
    assert_eq!(player.resolving_saved_list, pending);
    assert_eq!(player.playlists.selected(), selection);
    assert_eq!(player.search_query, "moon");
    assert!(player.search_active);
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("song-1")
    );
}

// Playing an empty saved list by name shows an empty Songs view and starts
// nothing.
#[test]
fn remote_play_list_of_an_empty_saved_list_starts_nothing() {
    let (mut player, state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlists[0].song_ids.clear();

    let task = update(
        &mut player,
        crate::ipc::Command::PlayList("Morning Drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    let reply = futures::executor::block_on(task_output(task, "empty remote play list"));
    let _ = update(&mut player, reply);
    assert_view(&player, CurrentView::Songs);
    assert!(player.songs.items.is_empty());
    assert_eq!(state.blocking_lock().current_track, None);
}
