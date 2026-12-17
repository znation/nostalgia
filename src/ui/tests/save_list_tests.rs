//! The `Save list` button, its naming panel, and the saved song lists the
//! Playlists view reopens.

use super::*;

/// A player whose flat All Songs or Recently Played list shows two loaded
/// rows under that view — the shape the `Save list` button acts on there.
fn player_showing_flat_songs(view: &CurrentView) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.current_view = match view {
        CurrentView::AllSongs => CurrentView::AllSongs,
        CurrentView::RecentlyPlayed => CurrentView::RecentlyPlayed,
        other => panic!("{other:?} is not a flat song list"),
    };
    let _ = update(
        &mut player,
        match view {
            CurrentView::AllSongs => Message::AllSongsLoaded(numbered_songs(2)),
            CurrentView::RecentlyPlayed => Message::RecentlyPlayedLoaded(numbered_songs(2)),
            other => panic!("{other:?} is not a flat song list"),
        },
    );
    (player, state)
}

// The button is a no-op like Sort's no-ops: off the shared songs list, and
// while the list is loading, failed, or empty, it opens no panel, schedules
// no work, and saves nothing.
#[test]
fn toggle_save_list_is_a_noop_without_a_saveable_songs_list() {
    let (mut player, _state) = test_player();

    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open);

    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;

    player.songs.loading = true;
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open);

    player.songs.loading = false;
    player.songs.error = Some("boom".to_string());
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open);

    player.songs.error = None;
    let _ = update(&mut player, Message::SongsLoaded(Vec::new()));
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open);
    assert!(player.saved_playlists.is_empty());
}

// The button is a no-op over a loading, failed, or empty flat All Songs or
// Recently Played list, and over a parent level even while a flat song
// buffer holds rows.
#[test]
fn toggle_save_list_is_a_noop_without_a_saveable_flat_song_list() {
    fn flat_list<'a>(
        player: &'a mut WinampPlayer,
        view: &CurrentView,
    ) -> &'a mut crate::ui::browse::BrowseList<crate::library::Song> {
        match view {
            CurrentView::AllSongs => &mut player.all_songs,
            CurrentView::RecentlyPlayed => &mut player.recently_played,
            other => panic!("{other:?} is not a flat song list"),
        }
    }

    for view in [CurrentView::AllSongs, CurrentView::RecentlyPlayed] {
        let (mut player, _state) = test_player();
        player.current_view = match &view {
            CurrentView::AllSongs => CurrentView::AllSongs,
            CurrentView::RecentlyPlayed => CurrentView::RecentlyPlayed,
            other => panic!("{other:?} is not a flat song list"),
        };

        flat_list(&mut player, &view).loading = true;
        let _ = update(&mut player, Message::ToggleSaveList);
        assert!(!player.save_list_open, "{view:?} loading opened the panel");

        flat_list(&mut player, &view).loading = false;
        flat_list(&mut player, &view).error = Some("boom".to_string());
        let _ = update(&mut player, Message::ToggleSaveList);
        assert!(!player.save_list_open, "{view:?} failed opened the panel");

        flat_list(&mut player, &view).error = None;
        let empty = match &view {
            CurrentView::AllSongs => Message::AllSongsLoaded(Vec::new()),
            CurrentView::RecentlyPlayed => Message::RecentlyPlayedLoaded(Vec::new()),
            other => panic!("{other:?} is not a flat song list"),
        };
        let _ = update(&mut player, empty);
        let _ = update(&mut player, Message::ToggleSaveList);
        assert!(!player.save_list_open, "{view:?} empty opened the panel");
        assert!(
            player.saved_playlists.is_empty(),
            "{view:?} saved something"
        );
    }

    // A non-song level stays a no-op even while a loaded flat song buffer is
    // present, so the view, not a buffer's contents, decides.
    let (mut player, _state) = player_showing_flat_songs(&CurrentView::AllSongs);
    player.current_view = CurrentView::Artists;
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open, "Artists opened the panel");
}

// The button opens the same empty naming panel over either flat song list.
#[test]
fn the_save_list_panel_opens_on_the_flat_song_lists() {
    for view in [CurrentView::AllSongs, CurrentView::RecentlyPlayed] {
        let (mut player, _state) = player_showing_flat_songs(&view);

        let _ = update(&mut player, Message::ToggleSaveList);

        assert!(player.save_list_open, "{view:?} did not open the panel");
        assert_eq!(player.save_list_name, "", "{view:?}");
        assert_eq!(player.save_list_note, None, "{view:?}");
    }
}

// Submitting a name over either flat song list stores that list's ids in
// showing order and closes the panel when signed out.
#[test]
fn save_list_submitted_saves_the_flat_song_lists_ids() {
    for view in [CurrentView::AllSongs, CurrentView::RecentlyPlayed] {
        let (mut player, _state) = player_showing_flat_songs(&view);
        let _ = update(&mut player, Message::ToggleSaveList);
        let _ = update(
            &mut player,
            Message::SaveListNameChanged("Flat Drive".to_string()),
        );

        let _ = update(&mut player, Message::SaveListSubmitted);

        assert!(!player.save_list_open, "{view:?} left the panel open");
        assert_eq!(player.save_list_note, None, "{view:?}");
        assert_eq!(player.saved_playlists.len(), 1, "{view:?}");
        let saved = &player.saved_playlists[0];
        assert_eq!(saved.name, "Flat Drive", "{view:?}");
        assert_eq!(
            saved.song_ids,
            numbered_songs(2)
                .iter()
                .map(|song| song.id.clone())
                .collect::<Vec<_>>(),
            "{view:?}"
        );
        assert!(
            matches!(
                (&player.current_view, &view),
                (CurrentView::AllSongs, CurrentView::AllSongs)
                    | (CurrentView::RecentlyPlayed, CurrentView::RecentlyPlayed)
            ),
            "{view:?} changed the showing view"
        );
    }
}

// On a loaded, non-empty songs list the button opens the panel with an empty
// box, closing every other transient panel and clearing their flags.
#[test]
fn the_save_list_panel_opens_empty_and_closes_the_other_panels() {
    let (mut player, _state) = player_showing_songs();
    player.jump_time_visible = true;

    let _ = update(&mut player, Message::ToggleSaveList);

    assert!(player.save_list_open);
    assert!(player.transient_panel_open());
    assert_eq!(player.save_list_name, "");
    assert_eq!(player.save_list_note, None);
    assert!(
        !player.jump_time_visible,
        "the save-list panel must close Jump to time on opening"
    );

    player.save_list_open = false;
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "");
}

// Ctrl+S is the `Save list` button's keyboard route: the mapped press opens
// the same empty naming panel, a second press closes it, and a shaded player
// restores before opening.
#[test]
fn ctrl_s_opens_and_closes_the_save_list_panel() {
    use iced::keyboard::{Event, Key, Modifiers, key};

    let (mut player, _state) = player_showing_songs();
    let ctrl_s = |modifiers| Event::KeyPressed {
        key: Key::Character("s".into()),
        modified_key: Key::Character("s".into()),
        physical_key: key::Physical::Code(key::Code::KeyS),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    };

    let message = super::shortcuts::message_for(ctrl_s(Modifiers::CTRL))
        .expect("Ctrl+S must map to a message");
    let _ = update(&mut player, message);
    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "");

    let message = super::shortcuts::message_for(ctrl_s(Modifiers::CTRL))
        .expect("Ctrl+S must map to a message");
    let _ = update(&mut player, message);
    assert!(!player.save_list_open);

    player.shaded = true;
    let message = super::shortcuts::message_for(ctrl_s(Modifiers::CTRL))
        .expect("Ctrl+S must map to a message");
    assert_message_schedules_work(&mut player, message);
    assert!(!player.shaded);
    assert!(player.save_list_open);
}

// The mapped press keeps the toggle's no-op guard: with no saveable shared
// Songs list it schedules no focus work and opens no panel.
#[test]
fn ctrl_s_is_a_noop_without_a_saveable_songs_list() {
    use iced::keyboard::{Event, Key, Modifiers, key};

    let (mut player, _state) = test_player();
    let ctrl_s = Event::KeyPressed {
        key: Key::Character("s".into()),
        modified_key: Key::Character("s".into()),
        physical_key: key::Physical::Code(key::Code::KeyS),
        location: iced::keyboard::Location::Standard,
        modifiers: Modifiers::CTRL,
        text: None,
        repeat: false,
    };
    let message = super::shortcuts::message_for(ctrl_s).expect("Ctrl+S must map to a message");

    assert_message_schedules_no_work(&mut player, message);
    assert!(!player.save_list_open);
}

// Enter saves the showing list's song ids, in showing order, under the
// trimmed name and closes the panel. The showing list is untouched.
#[test]
fn save_list_submitted_saves_the_showing_songs_ids() {
    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("  Morning Drive ".to_string()),
    );

    let _ = update(&mut player, Message::SaveListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.saved_playlists.len(), 1);
    let saved = &player.saved_playlists[0];
    assert_eq!(saved.name, "Morning Drive");
    assert_eq!(
        saved.song_ids,
        numbered_songs(2)
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(player.songs.items.len(), 2);
    assert!(player.current_view == CurrentView::Songs);
}

// Typing is refused inline and saves nothing: an empty box keeps the panel
// open with `Type a name`, a colon shows `Use it without a colon` because the
// settings line's separator is the colon, and a closed panel ignores a
// submit.
#[test]
fn save_list_submitted_refuses_empty_colon_and_closed_panels() {
    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Message::ToggleSaveList);

    let _ = update(&mut player, Message::SaveListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::EMPTY_NAME_NOTE)
    );
    assert!(player.saved_playlists.is_empty());

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("A:name".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::COLON_NAME_NOTE)
    );
    assert!(player.saved_playlists.is_empty());

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("My List\neq_auto=on".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::LINE_BREAK_NAME_NOTE)
    );
    assert!(player.saved_playlists.is_empty());

    // A keystroke clears the note, so the next submit starts clean.
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );
    assert_eq!(player.save_list_note, None);

    player.save_list_open = false;
    let _ = update(&mut player, Message::SaveListSubmitted);
    assert!(
        !player.save_list_open,
        "a closed panel must not reopen by saving"
    );
}

// A name equal to an existing save in any case replaces that list's ids in
// place: one row stays and its name is kept as first saved.
#[test]
fn saving_the_same_name_again_replaces_the_saved_ids() {
    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("MORNING DRIVE".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        numbered_songs(3)
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    );
}

// The panel's `Delete` button removes the saved list matching the typed
// name in any case, in its stored position: the other list keeps its stored
// position and its ids.
// The remote `save-list-as` command saves the showing list without opening,
// closing, or editing the Save list panel, and carries the wire command's
// name straight through to the same save the panel's `Save` does.
#[test]
fn save_showing_list_as_saves_the_showing_ids_without_the_panel() {
    let (mut player, _state) = player_showing_songs();
    player.save_list_name = "typed".to_string();
    player.rename_list_target = Some("Earlier".to_string());

    let task = update(
        &mut player,
        Message::SaveListAsRemote("  Morning Drive ".to_string()),
    );

    assert!(iced_runtime::task::into_stream(task).is_none());
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_name, "typed");
    assert_eq!(player.rename_list_target, Some("Earlier".to_string()));
    assert_eq!(player.saved_playlists.len(), 1);
    let saved = &player.saved_playlists[0];
    assert_eq!(saved.name, "Morning Drive");
    assert_eq!(
        saved.song_ids,
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    );

    let (mut routed, _state) = player_showing_songs();
    let _ = update(
        &mut routed,
        crate::ipc::Command::SaveListAs("Morning Drive".to_string())
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(routed.saved_playlists.len(), 1);
    assert_eq!(routed.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        routed.saved_playlists[0].song_ids,
        player.saved_playlists[0].song_ids
    );
}

// The same remote save covers both flat song views, not just the shared Songs
// list.
#[test]
fn save_showing_list_as_saves_the_flat_song_lists_ids() {
    let expected: Vec<String> = numbered_songs(2)
        .iter()
        .map(|song| song.id.clone())
        .collect();
    for view in [CurrentView::AllSongs, CurrentView::RecentlyPlayed] {
        let (mut player, _state) = player_showing_flat_songs(&view);
        let task = update(
            &mut player,
            Message::SaveListAsRemote("Morning Drive".to_string()),
        );
        assert!(iced_runtime::task::into_stream(task).is_none(), "{view:?}");
        assert_eq!(player.saved_playlists.len(), 1, "{view:?}");
        assert_eq!(player.saved_playlists[0].name, "Morning Drive", "{view:?}");
        assert_eq!(player.saved_playlists[0].song_ids, expected, "{view:?}");
        assert!(!player.save_list_open, "{view:?}");
    }
}

// A name matching an existing save in any case replaces that list's ids in
// place: its stored name, position, and recorded remote id stay, and the
// following list is untouched.
#[test]
fn save_showing_list_as_replaces_the_named_list_in_place() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![
        saved_playlist("Morning Drive", &["a"]),
        saved_playlist("Evening Drive", &["b"]),
    ];
    player
        .saved_playlist_remotes
        .insert("Morning Drive".to_string(), "p.morning".to_string());

    let _ = update(
        &mut player,
        Message::SaveListAsRemote("morning drive".to_string()),
    );

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        numbered_songs(2)
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(player.saved_playlists[1].song_ids, vec!["b".to_string()]);
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Morning Drive")
            .map(String::as_str),
        Some("p.morning")
    );
}

// Every refused case is a silent no-op that schedules nothing: the saved
// lists, remote ids, and every panel field stay exactly as they were.
#[test]
fn save_showing_list_as_is_a_noop_for_every_refused_case() {
    fn assert_noop(player: &mut WinampPlayer, name: &str, why: &str) {
        let saved = player.saved_playlists.clone();
        let remotes = player.saved_playlist_remotes.clone();
        let open = player.save_list_open;
        let typed = player.save_list_name.clone();
        let target = player.rename_list_target.clone();
        let note = player.save_list_note;
        let task = update(player, Message::SaveListAsRemote(name.to_string()));
        assert!(iced_runtime::task::into_stream(task).is_none(), "{why}");
        assert_eq!(player.saved_playlists, saved, "{why}");
        assert_eq!(player.saved_playlist_remotes, remotes, "{why}");
        assert_eq!(player.save_list_open, open, "{why}");
        assert_eq!(player.save_list_name, typed, "{why}");
        assert_eq!(player.rename_list_target, target, "{why}");
        assert_eq!(player.save_list_note, note, "{why}");
    }

    fn seeded_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
        let (mut player, state) = player_showing_songs();
        player.saved_playlists = vec![saved_playlist("Kept", &["song-1"])];
        player
            .saved_playlist_remotes
            .insert("Kept".to_string(), "p.kept".to_string());
        player.save_list_open = true;
        player.save_list_name = "typed".to_string();
        player.rename_list_target = Some("Kept".to_string());
        (player, state)
    }

    let (mut player, _state) = seeded_player();
    assert_noop(&mut player, "A:name", "a colon name");

    let (mut player, _state) = seeded_player();
    assert_noop(&mut player, "My List\neq_auto=on", "a line-break name");

    let (mut player, _state) = seeded_player();
    assert_noop(
        &mut player,
        &"x".repeat(crate::settings::MAX_NAME_BYTES + 1),
        "a name over the cap",
    );

    let (mut player, _state) = seeded_player();
    player.current_view = CurrentView::Artists;
    assert_noop(&mut player, "Morning Drive", "the Artists view");

    let (mut player, _state) = seeded_player();
    let _ = update(&mut player, Message::SongsLoaded(Vec::new()));
    assert_noop(&mut player, "Morning Drive", "an empty list");

    let (mut player, _state) = seeded_player();
    player.songs.loading = true;
    assert_noop(&mut player, "Morning Drive", "a loading list");

    let (mut player, _state) = seeded_player();
    player.songs.error = Some("boom".to_string());
    assert_noop(&mut player, "Morning Drive", "a failed list");
}

// The Playlists fetch lands with one sentinel row appended per saved list,
// after the library's rows, so they render with continued numbering and the
// footer counts them.
#[test]
fn playlists_loaded_appends_a_sentinel_row_per_saved_list() {
    let (mut player, _state) = test_player();
    player
        .saved_playlists
        .push(saved_playlist("Morning Drive", &["song-1"]));

    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );

    assert_eq!(player.playlists.items.len(), 2);
    assert_eq!(player.playlists.items[0].id, "playlist-1");
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Morning Drive");
}

// Saving a list updates the cached Playlists rows too, so Back (which does
// not refetch a parent list) still lists the new saved name beneath the
// library's playlists.
#[test]
fn saving_a_list_updates_the_cached_playlists_rows() {
    let (mut player, _state) = test_player();
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Playlist;

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);
    let _ = update(&mut player, Message::Back);

    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(player.playlists.items.len(), 2);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Morning Drive");
}

// A saved list's Playlists row counts the ids it stores, and the cached row
// follows an append, a removal, and a re-save without a refetch.
#[test]
fn saved_playlist_rows_show_and_keep_their_song_counts() {
    fn saved_row(player: &WinampPlayer) -> &crate::library::Playlist {
        player
            .playlists
            .items
            .iter()
            .find(|row| row.id == SAVED_PLAYLIST_ROW_ID)
            .expect("the Playlists list must hold the saved sentinel row")
    }

    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    assert_eq!(saved_row(&player).name, "Morning Drive");
    assert_eq!(saved_row(&player).song_count, Some(1));

    // Append a second id through `Add to list` from a showing Songs list.
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::AddToListSubmitted);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-1".to_string(), "song-0".to_string()]
    );
    assert_eq!(saved_row(&player).song_count, Some(2));

    // Open the saved list, delete one of its songs, and return to Playlists.
    player.current_view = CurrentView::Playlists;
    let epoch = player.playlists.epoch;
    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = futures::executor::block_on(task_output(task, "saved playlist open"));
    let _ = update(&mut player, reply);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::RemoveSelectedBrowse);
    let _ = update(&mut player, Message::Back);
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(saved_row(&player).song_count, Some(1));

    // Re-saving the showing 3-song list replaces the cached row's count.
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );
    let _ = update(&mut player, Message::SaveListSubmitted);
    assert_eq!(saved_row(&player).song_count, Some(3));
}

// The Save list button renders in the Top/Sort/Reload row so a list a user
// assembles can be named without leaving the level it shows on.
#[test]
fn the_save_list_button_lays_out_in_the_nav_row() {
    let (player, _state) = test_player();
    let capture = captured_root_view_text_bounds(&player);
    let reload = capture.find("Reload");
    let save_list = capture.find("Save list");

    assert_eq!(
        save_list.y,
        reload.y,
        "Save list must share the Reload row: {:?}",
        capture.fragments()
    );
    assert!(
        save_list.x >= reload.x + reload.width,
        "Save list must render to the right of Reload: {:?}",
        capture.fragments()
    );
}
