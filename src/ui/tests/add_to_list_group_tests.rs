//! The remote `add-group-to-list` command: it appends the selected `Genres`,
//! `Years`, or `Composers` row's stored ids to a saved list by name with the
//! `ADD TO LIST` panel closed, refusing other levels, an empty group or an
//! unknown name, and scheduling the mirrored bulk append.

use super::add_to_list_tests::saved;
use super::*;

/// A player showing a loaded `Genres` level with the first group row selected;
/// `stepping_songs`'s `Zydeco`/`zydeco` rows group into that first row.
fn genres_player_with_selection() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["song-1"]), saved("Other", &["x"])];
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    (player, state)
}

#[test]
fn add_group_to_list_remote_appends_the_selected_groups_ids_with_the_panel_closed() {
    let (mut player, state) = genres_player_with_selection();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let before_view = player.current_view;
    let before_selection = player.genres.selected();
    let before_showing: Vec<String> = player
        .genres
        .items
        .iter()
        .map(|group| group.name.clone())
        .collect();
    let before_songs: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let before_songs_epoch = player.songs.epoch;
    let playback_before = state.blocking_lock().current_track.clone();
    let before_other = player.saved_playlists[1].clone();

    let task = update(
        &mut player,
        Message::AddGroupToListRemote("mIX".to_string()),
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-1", "song-3"],
        "the earlier id keeps its place and the group's ids follow in stored order, a duplicate adding a copy"
    );
    assert_eq!(player.saved_playlists[0].name, "Mix");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another list changed"
    );
    let row = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Mix")
        .expect("the Playlists list must hold a sentinel row for the saved list");
    assert_eq!(
        row.song_count,
        Some(3),
        "the sentinel row must count every appended id once"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(
        player.genres.selected(),
        before_selection,
        "the selection changed"
    );
    assert_eq!(
        player
            .genres
            .items
            .iter()
            .map(|group| group.name.clone())
            .collect::<Vec<_>>(),
        before_showing,
        "the showing group rows changed"
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        before_songs,
        "the shared songs list changed"
    );
    assert_eq!(player.songs.epoch, before_songs_epoch);
    assert_eq!(
        state.blocking_lock().current_track,
        playback_before,
        "playback changed"
    );
}

#[test]
fn add_group_to_list_remote_is_a_noop_off_group_levels_without_a_selection_for_empty_groups_and_for_unknown_names()
 {
    // Off `Genres`, `Years`, and `Composers`.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "off a group level the command changed a list"
    );
    assert!(
        !player.add_to_list_open,
        "off a group level the panel opened"
    );

    // No selected group row.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(stepping_songs())),
    );
    assert_eq!(player.genres.selected(), None);
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "no selection changed a list"
    );

    // A selected group with no songs.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mix", &["old"])];
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(vec![Genre {
            name: "Empty".to_string(),
            songs: Vec::new(),
        }]),
    );
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "an empty group changed a list"
    );

    // An unknown saved-list name.
    let (mut player, _state) = genres_player_with_selection();
    let before = player.saved_playlists.clone();
    assert_no_task(update(
        &mut player,
        Message::AddGroupToListRemote("No Such List".to_string()),
    ));
    assert_eq!(
        player.saved_playlists, before,
        "an unknown name changed a list"
    );
    assert!(!player.add_to_list_open);
}

#[test]
fn add_group_to_list_remote_schedules_one_bulk_remote_append_and_none_signed_out() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    let mut player = WinampPlayer::new(state, service);
    let _ = update(&mut player, Message::ShowGenres);
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    let _ = update(&mut player, Message::GenresLoaded(group_by_genre(songs)));
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    player.saved_playlists = vec![saved("Mix", &["old"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let task = update(
        &mut player,
        Message::AddGroupToListRemote("mIX".to_string()),
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["old", "song-1", "song-3"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the bulk append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 2, "the reply counts every appended id");
    result.as_ref().expect("the fake transport answers success");
    assert!(!player.add_to_list_open, "the panel stays closed");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = genres_player_with_selection();
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let task = update(
        &mut player,
        Message::AddGroupToListRemote("Mix".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-1", "song-3"]
    );
}
