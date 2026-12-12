//! The `Save list` button, its naming panel, and the saved song lists the
//! Playlists view reopens.

use super::*;

use crate::ui::message::{SortField, SortOrder};

/// A REST transport that answers only after `delay`, the shape of a network
/// that accepts a connection and then stalls — the fault the resolution bound
/// exists to catch.
struct StalledTransport {
    delay: std::time::Duration,
}

impl crate::apple_music::rest::HttpTransport for StalledTransport {
    fn get(
        &self,
        _url: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }

    fn post(
        &self,
        _url: &str,
        _body: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }

    fn delete(
        &self,
        _url: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }

    fn patch(
        &self,
        _url: &str,
        _body: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }
}

/// A signed-in player whose every REST request stalls, so a saved list's
/// resolution takes the hung-network path instead of answering from the
/// sample library. The ids it resolves must not be sample-library ids.
fn hung_rest_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(
        state.clone(),
        Box::new(StalledTransport {
            delay: std::time::Duration::from_millis(300),
        }),
    );
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (WinampPlayer::new(state.clone(), service), state)
}

/// A player whose shared songs list shows two loaded rows under the Songs
/// view — the shape the `Save list` button acts on.
fn player_showing_songs() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    (player, state)
}

/// A player showing the Playlists view: one fetched library playlist, then one
/// sentinel row per saved list name in `names`.
fn player_showing_playlists(names: &[&str]) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = names
        .iter()
        .map(|name| crate::settings::SavedPlaylist {
            name: (*name).to_string(),
            song_ids: vec!["song-1".to_string()],
        })
        .collect();
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    (player, state)
}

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
        crate::ipc::Command::SaveListAs("Morning Drive".to_string()).message(),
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
        crate::settings::SavedPlaylist {
            name: "Morning Drive".to_string(),
            song_ids: vec!["a".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Evening Drive".to_string(),
            song_ids: vec!["b".to_string()],
        },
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
        player.saved_playlists = vec![crate::settings::SavedPlaylist {
            name: "Kept".to_string(),
            song_ids: vec!["song-1".to_string()],
        }];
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

#[test]
fn delete_list_submitted_removes_the_named_saved_list() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Morning Drive".to_string(),
            song_ids: vec!["song-1".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Evening Drive".to_string(),
            song_ids: vec!["song-2".to_string(), "song-3".to_string()],
        },
    ];
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.1".to_string()),
        ("Evening Drive".to_string(), "p.2".to_string()),
    ]);
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("  MORNING drive ".to_string()),
    );

    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.saved_playlists.len(), 1);
    let kept = &player.saved_playlists[0];
    assert_eq!(kept.name, "Evening Drive");
    assert_eq!(
        kept.song_ids,
        vec!["song-2".to_string(), "song-3".to_string()]
    );
    // The deleted list's remote id goes with it; the survivor's stays.
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Evening Drive".to_string(), "p.2".to_string())])
    );
}

// The Playlists context menu's `Delete list` row removes the selected saved
// list and its sentinel row in place, leaving the library row, the other
// saved list, its ids, and its row order untouched; the selection goes with
// the row and the view stays Playlists.
#[test]
fn delete_selected_saved_list_removes_the_row_and_the_saved_entry() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.1".to_string()),
        ("Evening Drive".to_string(), "p.2".to_string()),
    ]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });
    let library_row = player.playlists.items[0].clone();
    let first_saved_row = player.playlists.items[1].clone();

    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-1".to_string()]
    );
    assert_eq!(player.playlists.items, vec![library_row, first_saved_row]);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Morning Drive");
    assert!(player.playlists.selected().is_none());
    assert_eq!(player.current_view, CurrentView::Playlists);
    // The deleted list's remote id goes with it.
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())])
    );
}

// The context row is a no-op with no selection, on a library playlist row
// (the library is read-only), and while another view is showing.
#[test]
fn delete_selected_saved_list_is_a_noop_off_the_playlists_view_or_without_a_saved_selection() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let saved = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();

    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let task = update(&mut player, Message::DeleteSelectedSavedList);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);
}

// The Playlists context menu's `Move list down` and `Move list up` rows swap
// the selected saved list with its stored neighbour, rebuild the sentinel rows,
// and keep the moved row selected at its new position. The other stored lists,
// their ids, the library row, and the remote ids are untouched.
#[test]
fn move_selected_saved_list_swaps_neighbours_and_keeps_the_moved_row_selected() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Alpha".to_string(), "p.1".to_string()),
        ("Beta".to_string(), "p.2".to_string()),
        ("Gamma".to_string(), "p.3".to_string()),
    ]);
    let library_row = player.playlists.items[0].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });

    let task = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_no_task(task);

    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Gamma", "Beta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Gamma", "Beta"]);
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.selected(), Some(3));
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([
            ("Alpha".to_string(), "p.1".to_string()),
            ("Beta".to_string(), "p.2".to_string()),
            ("Gamma".to_string(), "p.3".to_string()),
        ])
    );

    let task = update(&mut player, Message::MoveSelectedSavedListUp);
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Beta", "Gamma"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Beta", "Gamma"]);
    assert_eq!(player.playlists.selected(), Some(2));
}

// The Playlists context menu's `Move list to top` and `Move list to bottom`
// rows move the selected saved list to the stored edge, shift the lists it
// passes, and keep the moved row selected at the edge. Every other list keeps
// its ids, position order, and remote id; the view and playback are unchanged.
#[test]
fn move_selected_saved_list_to_edges_shifts_and_reselects() {
    let (mut player, state) = player_showing_playlists(&["Alpha", "Beta", "Gamma", "Delta"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Alpha".to_string(), "p.1".to_string()),
        ("Beta".to_string(), "p.2".to_string()),
        ("Gamma".to_string(), "p.3".to_string()),
        ("Delta".to_string(), "p.4".to_string()),
    ]);
    let library_row = player.playlists.items[0].clone();
    let ids: std::collections::BTreeMap<String, Vec<String>> = player
        .saved_playlists
        .iter()
        .map(|saved| (saved.name.clone(), saved.song_ids.clone()))
        .collect();
    let remotes = player.saved_playlist_remotes.clone();
    let playback = state.blocking_lock().current_track.clone();

    // Gamma is the third saved list; its row follows the library row.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(&mut player, Message::MoveSelectedSavedListToTop);
    assert_no_task(task);

    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Beta", "Delta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Gamma", "Alpha", "Beta", "Delta"]);
    assert_eq!(player.playlists.selected(), Some(1));
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.saved_playlist_remotes, remotes);
    assert_eq!(
        player
            .saved_playlists
            .iter()
            .map(|saved| (saved.name.clone(), saved.song_ids.clone()))
            .collect::<std::collections::BTreeMap<_, _>>(),
        ids
    );
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(state.blocking_lock().current_track, playback);

    // Beta is now the third saved list again; move it to the bottom.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(&mut player, Message::MoveSelectedSavedListToBottom);
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Delta", "Beta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Gamma", "Alpha", "Delta", "Beta"]);
    assert_eq!(player.playlists.selected(), Some(4));
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.saved_playlist_remotes, remotes);
    assert_eq!(
        player
            .saved_playlists
            .iter()
            .map(|saved| (saved.name.clone(), saved.song_ids.clone()))
            .collect::<std::collections::BTreeMap<_, _>>(),
        ids
    );
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(state.blocking_lock().current_track, playback);
}

// The remote `move-list-up`/`move-list-down` commands reach the same Playlists
// move rows: the selected saved list swaps with its stored neighbour and stays
// selected, and no task is scheduled.
#[test]
fn remote_move_list_commands_reorder_the_selected_saved_list() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    let library_row = player.playlists.items[0].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });

    let task = update(&mut player, crate::ipc::Command::MoveListDown.message());
    assert_no_task(task);

    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Gamma", "Beta"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Gamma", "Beta"]);
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.selected(), Some(3));

    let task = update(&mut player, crate::ipc::Command::MoveListUp.message());
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Beta", "Gamma"]);
    let rows: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(rows, ["Morning Drive", "Alpha", "Beta", "Gamma"]);
    assert_eq!(player.playlists.selected(), Some(2));
}

// The remote `move-list-to-top`/`move-list-to-bottom` commands reach the same
// edge moves as the Playlists menu rows, including the index-1 and len-2 moves
// whose menu rows the one-place rows cover, and keep the moved row selected.
#[test]
fn remote_move_list_to_edge_commands_shift_and_reselect() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma", "Delta"]);
    let library_row = player.playlists.items[0].clone();

    // Gamma moves to the top.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Beta", "Delta"]);
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.selected(), Some(1));

    // Beta moves to the bottom.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let task = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_no_task(task);
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Gamma", "Alpha", "Delta", "Beta"]);
    assert_eq!(player.playlists.selected(), Some(4));

    // Alpha sits at index 1; its to-top move still changes the order even
    // though the menu hides that row behind Move list up.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 2 });
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    let stored: Vec<&str> = player
        .saved_playlists
        .iter()
        .map(|saved| saved.name.as_str())
        .collect();
    assert_eq!(stored, ["Alpha", "Gamma", "Delta", "Beta"]);
    assert_eq!(player.playlists.selected(), Some(1));
}

// The remote edge-move commands are no-ops off the Playlists view, on a library
// playlist row, with no selection, at the requested edge, with a lone saved
// list, and while the Playlists rows are not in stored order.
#[test]
fn remote_move_list_to_edge_commands_are_noops_off_playlists_at_edges_and_out_of_order() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma", "Delta"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();

    // No selection: a freshly loaded Playlists list has none.
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), None);

    // A library playlist row has no saved list to move.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(0));

    // The first saved row is already at the top, the last already at the
    // bottom.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
    let _ = update(&mut player, Message::SelectRow { epoch, index: 4 });
    let _ = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(4));

    // Another view has no saved-list sentinel.
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    player.current_view = CurrentView::Playlists;

    // Sorting the Playlists rows leaves neither stored-order edge.
    let _ = update(&mut player, Message::SortBrowse);
    let sorted_index = player
        .playlists
        .items
        .iter()
        .position(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the sorted Playlists rows must keep a saved-list sentinel");
    let sorted_epoch = player.playlists.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: sorted_epoch,
            index: sorted_index,
        },
    );
    let sorted_rows = player.playlists.items.clone();
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, sorted_rows);
    assert_eq!(player.playlists.selected(), Some(sorted_index));

    // A lone saved list is both edges already.
    let (mut player, _state) = player_showing_playlists(&["Alpha"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, crate::ipc::Command::MoveListToTop.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListToBottom.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
}

// The remote move-list commands are no-ops on a library playlist row, an edge
// saved row, a lone saved list, and a sorted Playlists list, like the local
// move rows.
#[test]
fn remote_move_list_commands_are_noops_without_a_saved_neighbour() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;

    // A library playlist row has no saved list to move.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, crate::ipc::Command::MoveListUp.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListDown.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(0));

    // The first saved row has nothing above it, the last nothing below.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, crate::ipc::Command::MoveListUp.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let _ = update(&mut player, crate::ipc::Command::MoveListDown.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(3));

    // Sorting the Playlists rows leaves neither stored-order side.
    let _ = update(&mut player, Message::SortBrowse);
    let sorted_index = player
        .playlists
        .items
        .iter()
        .position(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the sorted Playlists rows must keep a saved-list sentinel");
    let sorted_epoch = player.playlists.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: sorted_epoch,
            index: sorted_index,
        },
    );
    let sorted_rows = player.playlists.items.clone();
    let _ = update(&mut player, crate::ipc::Command::MoveListUp.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListDown.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, sorted_rows);
    assert_eq!(player.playlists.selected(), Some(sorted_index));

    // A lone saved list has no neighbour on either side.
    let (mut player, _state) = player_showing_playlists(&["Alpha"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, crate::ipc::Command::MoveListUp.message());
    let _ = update(&mut player, crate::ipc::Command::MoveListDown.message());
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
}

// A move is a no-op on a library playlist row, an edge saved row, a lone saved
// list, and any Playlists order other than the stored one.
#[test]
fn move_selected_saved_list_is_a_noop_without_a_neighbour_or_in_stored_order() {
    let (mut player, _state) = player_showing_playlists(&["Alpha", "Beta", "Gamma"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;

    // A library playlist row has no saved list to move.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(0));

    // The first saved row has nothing above it.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));

    // The last saved row has nothing below it.
    let _ = update(&mut player, Message::SelectRow { epoch, index: 3 });
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(3));

    // Sorting the Playlists rows leaves neither stored-order side. The sort
    // drops the selection, so select a sentinel again and drive both moves.
    let _ = update(&mut player, Message::SortBrowse);
    let sorted_index = player
        .playlists
        .items
        .iter()
        .position(|row| row.id == SAVED_PLAYLIST_ROW_ID)
        .expect("the sorted Playlists rows must keep a saved-list sentinel");
    let sorted_epoch = player.playlists.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: sorted_epoch,
            index: sorted_index,
        },
    );
    let sorted_rows = player.playlists.items.clone();
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, sorted_rows);
    assert_eq!(player.playlists.selected(), Some(sorted_index));

    // A lone saved list has no neighbour on either side.
    let (mut player, _state) = player_showing_playlists(&["Alpha"]);
    let stored = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::MoveSelectedSavedListUp);
    let _ = update(&mut player, Message::MoveSelectedSavedListDown);
    assert_eq!(player.saved_playlists, stored);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.playlists.selected(), Some(1));
}

// The Playlists context menu's `Rename list` row opens the shared naming panel
// in rename mode: the box holds the selected saved list's exact stored name
// and the panel records that name as its target. No selection, a library
// playlist row, and another view open nothing.
#[test]
fn rename_list_selected_prefills_the_panel_with_the_rows_name() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::RenameSelectedSavedList);

    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "Morning Drive");
    assert_eq!(player.rename_list_target, Some("Morning Drive".to_string()));
    assert_eq!(player.save_list_note, None);

    // No selection: nothing opens.
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);

    // A library playlist row is not a saved list.
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);

    // The saved row selected, but another view showing.
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);
}

// Renaming commits in place: the target keeps its position and song ids, the
// showing sentinel row takes the new name, the library row and every other
// saved list stay untouched, and the panel closes with the target cleared.
#[test]
fn rename_list_submitted_renames_in_place_keeping_ids_and_order() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-a".to_string(), "song-b".to_string()];
    player.saved_playlists[1].song_ids = vec!["song-c".to_string()];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let library_row = player.playlists.items[0].clone();
    let evening_row = player.playlists.items[2].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );

    let task = update(&mut player, Message::RenameListSubmitted);
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-a".to_string(), "song-b".to_string()]
    );
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(
        player.saved_playlists[1].song_ids,
        vec!["song-c".to_string()]
    );
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert_eq!(player.playlists.items[2], evening_row);
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
    assert_eq!(player.current_view, CurrentView::Playlists);
    // The remote id follows the list to its new stored name.
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.1".to_string())])
    );
}

// Renaming a list to its own name in another casing is accepted, stores the
// new casing, and creates no second entry.
#[test]
fn rename_list_submitted_changes_only_its_own_name_case() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("MORNING DRIVE".to_string()),
    );
    let _ = update(&mut player, Message::RenameListSubmitted);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "MORNING DRIVE");
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(player.playlists.items[1].name, "MORNING DRIVE");
}

// Renaming refuses inline and changes nothing: an empty box, a colon name, a
// pasted line break, and a name another saved list already carries each keep
// the panel open with their note and leave the saved lists, rows, and target
// as they were.
#[test]
fn rename_list_submitted_refuses_blank_colon_line_break_and_taken_names() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    let saved = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);

    for (name, note) in [
        ("", crate::ui::naming::EMPTY_NAME_NOTE),
        ("A:name", crate::ui::naming::COLON_NAME_NOTE),
        ("Morning\nDrive", crate::ui::naming::LINE_BREAK_NAME_NOTE),
        ("Evening Drive", views::SAVE_LIST_TAKEN_NAME_NOTE),
    ] {
        let _ = update(&mut player, Message::SaveListNameChanged(name.to_string()));
        let task = update(&mut player, Message::RenameListSubmitted);
        assert_no_task(task);
        assert!(player.save_list_open, "{name:?} must keep the panel open");
        assert_eq!(player.save_list_note, Some(note), "{name:?}");
        assert_eq!(
            player.saved_playlists, saved,
            "{name:?} must change nothing"
        );
        assert_eq!(player.playlists.items, rows, "{name:?} must change no row");
        assert_eq!(
            player.rename_list_target,
            Some("Morning Drive".to_string()),
            "{name:?} must keep the target"
        );
    }
}

// A closed panel ignores a rename submit, and a target whose saved list has
// disappeared closes the panel and changes nothing.
#[test]
fn rename_list_submitted_is_a_noop_with_the_panel_closed_or_a_stale_target() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let rows = player.playlists.items.clone();
    player.save_list_name = "Renamed".to_string();
    assert!(!player.save_list_open);
    let task = update(&mut player, Message::RenameListSubmitted);
    assert_no_task(task);
    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(player.playlists.items, rows);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(player.save_list_open);
    player.saved_playlists.clear();
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Renamed".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);
    assert_no_task(task);
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
    assert!(player.saved_playlists.is_empty());
    assert_eq!(player.playlists.items, rows);
}

// The remote `rename-list` command renames the selected saved list directly:
// the list keeps its stored position and song ids, its sentinel row and
// recorded remote id take the trimmed new name, and the selection and view
// stay put. No panel opens, and its state is left untouched.
#[test]
fn rename_selected_saved_list_renames_in_place_without_the_panel() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlists[0].song_ids = vec!["song-a".to_string(), "song-b".to_string()];
    player.saved_playlists[1].song_ids = vec!["song-c".to_string()];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let library_row = player.playlists.items[0].clone();
    let evening_row = player.playlists.items[2].clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("  Commute  ".to_string()),
    );
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        vec!["song-a".to_string(), "song-b".to_string()]
    );
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(
        player.saved_playlists[1].song_ids,
        vec!["song-c".to_string()]
    );
    assert_eq!(player.playlists.items[0], library_row);
    assert_eq!(player.playlists.items[1].id, SAVED_PLAYLIST_ROW_ID);
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert_eq!(player.playlists.items[2], evening_row);
    assert_eq!(player.current_view, CurrentView::Playlists);
    assert_eq!(player.playlists.selected(), Some(1));
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_name, "");
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.1".to_string())])
    );
}

// A remote rename to the target's own name in another casing stores the new
// casing without creating a second saved list or a second remote id.
#[test]
fn rename_selected_saved_list_changes_only_its_own_name_case() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("morning drive".to_string()),
    );
    assert_no_task(task);

    assert_eq!(player.saved_playlists.len(), 2);
    assert_eq!(player.saved_playlists[0].name, "morning drive");
    assert_eq!(player.saved_playlists[1].name, "Evening Drive");
    assert_eq!(player.playlists.items[1].name, "morning drive");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("morning drive".to_string(), "p.1".to_string())])
    );
}

// A taken name and each refused name shape change nothing and draw no note:
// the remote command is a no-op, not the panel's inline refusal.
#[test]
fn rename_selected_saved_list_refuses_taken_and_invalid_names() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive", "Evening Drive"]);
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.1".to_string()),
        ("Evening Drive".to_string(), "p.2".to_string()),
    ]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    for name in ["Evening Drive", "Com:mute", "   ", "Com\nmute"] {
        let saved = player.saved_playlists.clone();
        let rows = player.playlists.items.clone();
        let remotes = player.saved_playlist_remotes.clone();
        let task = update(
            &mut player,
            Message::RenameSelectedSavedListTo(name.to_string()),
        );
        assert_no_task(task);
        assert_eq!(player.saved_playlists, saved, "{name:?}");
        assert_eq!(player.playlists.items, rows, "{name:?}");
        assert_eq!(player.saved_playlist_remotes, remotes, "{name:?}");
        assert!(!player.save_list_open, "{name:?}");
        assert_eq!(player.save_list_note, None, "{name:?}");
        assert_eq!(player.rename_list_target, None, "{name:?}");
    }
}

// The remote command is a no-op with no selection, on a library playlist row,
// on another view, and on a stale sentinel whose saved list is gone.
#[test]
fn rename_selected_saved_list_is_a_noop_off_a_live_saved_sentinel() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.1".to_string())]);
    let saved = player.saved_playlists.clone();
    let rows = player.playlists.items.clone();
    let remotes = player.saved_playlist_remotes.clone();
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);
    assert_eq!(player.saved_playlist_remotes, remotes);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    player.current_view = CurrentView::Songs;
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists, saved);
    assert_eq!(player.playlists.items, rows);

    player.current_view = CurrentView::Playlists;
    player.saved_playlists.clear();
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert!(player.saved_playlists.is_empty());
    assert_eq!(player.playlists.items, rows);
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);
}

// Closing the rename panel drops rename mode, and the browse button then
// opens save mode with its own empty box.
#[test]
fn closing_or_reopening_the_naming_panel_drops_the_rename_mode() {
    let (mut player, _state) = player_showing_playlists(&["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(player.save_list_open);
    assert_eq!(player.rename_list_target, Some("Morning Drive".to_string()));

    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(!player.save_list_open);
    assert_eq!(player.rename_list_target, None);

    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::ToggleSaveList);
    assert!(player.save_list_open);
    assert_eq!(player.rename_list_target, None);
    assert!(player.save_list_name.is_empty());
    assert_eq!(player.save_list_note, None);
}

// Deleting refuses inline and removes nothing: an empty box keeps the panel
// open with `Type a name`, a colon shows `Use it without a colon`, a pasted
// line break shows `Use one line`, and a name no saved list carries shows
// `No such playlist` with the panel staying open and the typed name kept.
#[test]
fn delete_list_submitted_refuses_blank_colon_line_break_and_unknown_names() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    let _ = update(&mut player, Message::ToggleSaveList);

    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::EMPTY_NAME_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("A:name".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::COLON_NAME_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning\nDrive".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(crate::ui::naming::LINE_BREAK_NAME_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Nocturne".to_string()),
    );
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(
        player.save_list_open,
        "an unknown name must keep the panel open"
    );
    assert_eq!(player.save_list_note, Some(views::SAVE_LIST_NO_SUCH_NOTE));
    assert_eq!(player.save_list_name, "Nocturne");
    assert_eq!(
        player.saved_playlists[0].name, "Morning Drive",
        "an unknown name must remove nothing"
    );
}

// A closed panel ignores a delete: nothing is removed and the flag stays
// closed.
#[test]
fn delete_list_submitted_is_a_noop_with_the_panel_closed() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.save_list_name = "Morning Drive".to_string();
    player.save_list_open = false;

    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
}

// Deleting the saved list whose songs are currently showing touches only
// the saved list: the showing rows, the playing track, and the view stay
// exactly as they were, like a removed preset's applied curve.
#[test]
fn deleting_the_showing_saved_list_leaves_the_showing_rows_untouched() {
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: numbered_songs(2).iter().map(|s| s.id.clone()).collect(),
    }];
    let showing_ids: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Morning Drive".to_string()),
    );

    let _ = update(&mut player, Message::DeleteListSubmitted);

    assert!(player.saved_playlists.is_empty());
    assert!(player.current_view == CurrentView::Songs);
    let still_showing: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    assert_eq!(still_showing, showing_ids, "the showing rows must stay");
}

// The Playlists fetch lands with one sentinel row appended per saved list,
// after the library's rows, so they render with continued numbering and the
// footer counts them.
#[test]
fn playlists_loaded_appends_a_sentinel_row_per_saved_list() {
    let (mut player, _state) = test_player();
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    });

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

// Pressing a saved list's sentinel row opens its songs under `SongsOrigin
// ::UserPlaylist`: the ids resolve through `resolve_song` in saved order, so
// the songs are stored on the reply like a genre's group. Back returns to
// the Playlists view.
#[test]
fn a_sentinel_row_press_opens_the_saved_lists_songs() {
    let (mut player, _state) = test_player();
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-2".to_string(), "song-1".to_string()],
    });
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
        crate::ipc::Command::OpenList("Morning Drive".to_string()).message(),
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
        crate::ipc::Command::OpenList("morning drive".to_string()).message(),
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
        crate::ipc::Command::OpenList("Evening Drive".to_string()).message(),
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
        crate::ipc::Command::PlayList("morning drive".to_string()).message(),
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
        crate::ipc::Command::PlayList("Evening Drive".to_string()).message(),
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
        crate::ipc::Command::PlayList("Morning Drive".to_string()).message(),
    );
    let reply = futures::executor::block_on(task_output(task, "empty remote play list"));
    let _ = update(&mut player, reply);
    assert_view(&player, CurrentView::Songs);
    assert!(player.songs.items.is_empty());
    assert_eq!(state.blocking_lock().current_track, None);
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

// An id the library no longer answers is dropped at open time: the songs the
// ids still resolve to keep their saved order.
#[test]
fn unresolvable_saved_ids_are_dropped_when_the_list_opens() {
    let (mut player, _state) = test_player();
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-999".to_string(), "song-1".to_string()],
    });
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
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    });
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
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    });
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
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    });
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

// A saved list's ids resolve through the network one by one when the player
// is signed in, and nothing bounded that whole walk: the REST client bounds
// each request (30s) but a saved list of many ids against a stalled network
// kept the songs panel on "Loading…" for the whole list with no report and no
// way back. `resolve_into` races the whole resolution against one bound, so
// the hang lands as the songs list's failure report — which the view shows —
// exactly like a browse fetch that timed out.
#[tokio::test]
async fn a_hung_saved_list_resolution_reports_a_failed_songs_list() {
    let (mut player, _state) = hung_rest_player();
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["i.1".to_string(), "i.2".to_string()],
    });
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    // The handler's clear-then-issue step, so the reply's stamp is the one the
    // songs list still accepts.
    let _ = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    assert!(player.songs.loading);

    // Drive the same resolution with a short bound: each stub request sleeps
    // 300 ms, so the first id already runs past 50 ms and the bound expires
    // with the list unresolved.
    let generation = player.songs.begin_fetch();
    let task = handlers::save_list::resolve_into(
        &player.apple_music_service,
        player.saved_playlists[0].song_ids.clone(),
        generation,
        std::time::Duration::from_millis(50),
        "Morning Drive".to_string(),
    );
    let reply = task_output(task, "hung saved-list resolution").await;
    let report = match &reply {
        Message::BrowseReply { reply, .. } => match reply.as_ref() {
            Message::SongsLoadFailed(report) => report.clone(),
            other => panic!("a hung resolution must fail the songs list, got {other:?}"),
        },
        other => panic!("the resolution reply must carry a browse stamp, got {other:?}"),
    };
    // The report must name the list the user pressed and the bound that
    // expired, as every fetch timeout's does.
    assert!(
        report.contains("opening saved song list \"Morning Drive\"")
            && report.contains("timed out after 50ms"),
        "the report must name the saved list and the bound, got {report:?}"
    );

    let _ = update(&mut player, reply);
    // The panel is no longer loading and shows the report: a user sees a
    // failed list, not a permanent spinner.
    assert!(!player.songs.loading);
    assert!(player.songs.error.is_some());
    assert!(player.songs.items.is_empty());
}

// The bound the production path applies is the browse fetches' one, so a
// saved list gets no looser a budget than any other browse request. Format
// the report with it to pin the seconds the shipped path states.
#[test]
fn the_saved_list_resolution_shares_the_browse_fetch_bound() {
    assert_eq!(
        handlers::save_list::SAVED_LIST_RESOLVE_TIMEOUT,
        std::time::Duration::from_secs(30)
    );
    let report = crate::ui::loading::fetch_timeout_report(
        "opening saved song list \"Morning Drive\"",
        handlers::save_list::SAVED_LIST_RESOLVE_TIMEOUT,
    );
    assert_eq!(
        report,
        "music-library fetch failed (opening saved song list \"Morning Drive\"); timed out after 30s"
    );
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

// The signed-in save's Apple Music half. The stub is the shared recording
// stub, so the test keeps a handle and reads the POSTs it saw.

/// A signed-in player with `stub` as its REST transport, plus the handle.
fn signed_in_player_with(
    stub: StubTransport,
) -> (WinampPlayer, Arc<Mutex<AppState>>, StubTransport) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (WinampPlayer::new(state.clone(), service), state, stub)
}

/// A signed-in player showing two loaded song rows, over `stub`.
fn signed_in_player_showing_songs(stub: StubTransport) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    (player, stub)
}

// Signed out there is no library to write to: the save closes the panel as
// it always has, commits the local list, and issues no POST.
#[test]
fn a_signed_out_save_closes_the_panel_and_issues_no_post() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning(crate::test_support::EMPTY_DATA_BODY);
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let _ = update(&mut player, Message::SaveListSubmitted);

    assert!(!player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(stub.posts().len(), 0);
}

// Signed in, the save keeps the panel open with the in-flight note, commits
// the local list, and one POST carries the name and the ids to the
// library-playlists endpoint; the settled message puts the success note on
// the panel's line.
#[test]
fn a_signed_in_save_posts_once_and_reports_the_created_playlist() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);

    assert!(player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let Message::SaveListSynced { name, result, .. } = &synced else {
        panic!("the sync task must map onto SaveListSynced, got {synced:?}");
    };
    assert_eq!(name, "Mix");
    result.as_ref().expect("the fake transport answers success");
    let cleanup = update(&mut player, synced);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "a first save has no old remote copy to remove"
    );

    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
    assert!(player.save_list_open);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "the success reply's playlist id is remembered against the saved list"
    );
    assert!(
        stub.deletes().is_empty(),
        "a first save has no old copy to remove"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-1");
}

// The remote save's signed-in half is the panel save's: one create POST
// carrying the trimmed name and showing ids, the created playlist id recorded
// against the saved list, and the panel never opened by the remote command.
#[test]
fn a_signed_in_save_list_as_posts_once_and_records_the_created_playlist() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let task = update(
        &mut player,
        Message::SaveListAsRemote("  Morning Drive ".to_string()),
    );

    assert!(!player.save_list_open);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE)
    );
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list as sync"));
    let Message::SaveListSynced { name, result, .. } = &synced else {
        panic!("the sync task must map onto SaveListSynced, got {synced:?}");
    };
    assert_eq!(name, "Morning Drive");
    result.as_ref().expect("the fake transport answers success");
    let cleanup = update(&mut player, synced);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "a first save has no old remote copy to remove"
    );

    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
    assert!(!player.save_list_open);
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Morning Drive")
            .map(String::as_str),
        Some("p.1")
    );
    let posts = stub.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Morning Drive");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-1");
}

// A create reply for a list deleted before it landed has no saved list to
// name, so it stores no remote id: no `user_playlist_remote=` line can survive
// for a list that is gone. The playlist the create made is still real, so the
// reply removes it rather than leaving an unreferenced copy in the library.
#[test]
fn a_save_sync_for_a_deleted_list_stores_no_remote_id_and_removes_the_copy() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    // Delete the list through the still-open panel before the reply lands.
    let _ = update(&mut player, Message::DeleteListSubmitted);
    assert!(player.saved_playlists.is_empty());

    let cleanup = update(&mut player, synced);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "a reply for a list deleted before it landed must store no id"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "created copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the orphaned copy's removal must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.1");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(
        deletes.len(),
        1,
        "the orphaned copy is removed exactly once"
    );
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
}

// Saving over an existing list with a new successful create replaces its
// remote id; a failed create leaves the prior id — and the local save — in
// place.
#[test]
fn a_resave_replaces_the_remote_id_and_a_failed_resave_keeps_it() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "a new successful create replaces the old remote id"
    );

    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning_results(&[Err(
            crate::apple_music::AppleMusicError::new_auth(
                "HTTP 401 Unauthorized: Invalid developer token",
            ),
        )]));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert_eq!(player.saved_playlists.len(), 1, "the local save stands");
    assert!(
        stub.deletes().is_empty(),
        "a failed create removes no old remote copy"
    );
}

// A resave over a list with a stored remote id creates the replacement first
// and only then removes the old copy: one POST, then one DELETE naming the old
// id. The new id is recorded before the cleanup runs, the panel keeps
// `Saved to Apple Music`, and the next persist writes the new id's line.
#[test]
fn a_resave_creates_the_replacement_then_deletes_the_old_remote_copy() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning(r#"{"data":[{"id":"p.2"}]}"#));
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let Message::SaveListSynced { result, .. } = &synced else {
        panic!("the sync task must map onto SaveListSynced, got {synced:?}");
    };
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.2"));

    let cleanup = update(&mut player, synced);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.2"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE)
    );
    assert_eq!(stub.posts().len(), 1, "one create makes the replacement");
    assert!(
        stub.deletes().is_empty(),
        "nothing is removed until the new copy exists"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.1");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE),
        "a successful cleanup leaves the panel note alone"
    );

    let _ = update(&mut player, Message::Ignored);
    let snapshots = store.snapshots();
    let snapshot = snapshots.last().expect("the save changed the remote id");
    assert_eq!(
        snapshot
            .saved_playlist_remotes()
            .get("Mix")
            .map(String::as_str),
        Some("p.2")
    );
    assert!(
        snapshot
            .to_text()
            .contains("user_playlist_remote=Mix:p.2\n"),
        "got {:?}",
        snapshot.to_text()
    );
}

// A failed removal is reported on stderr while the new copy and its recorded
// id stay: the save is not rolled back and the panel note is not rewritten.
#[test]
fn a_failed_old_copy_removal_keeps_the_new_copy_and_its_id() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning_results(&[
        Ok(r#"{"data":[{"id":"p.2"}]}"#.to_string()),
        Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        )),
    ]));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let cleanup = update(&mut player, synced);
    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved { result, .. } = &removed else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert!(result.is_err());
    let _ = update(&mut player, removed);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.2"),
        "a failed cleanup keeps the new copy recorded"
    );
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE),
        "a failed cleanup rewrites no panel note"
    );
    assert_eq!(stub.deletes().len(), 1, "the cleanup is not retried");
}

// The removal report names the saved list and the old playlist id alongside
// the cause, the cleanup twin of the create-failure report.
#[test]
fn the_old_copy_removal_report_names_the_list_and_the_old_id() {
    let report = handlers::save_list::remote_copy_removal_report(
        "Mix",
        "p.1",
        &crate::apple_music::AppleMusicError::new("HTTP 500: the server is having a bad day"),
    );

    assert_eq!(
        report,
        "removing the replaced Apple Music copy \"p.1\" of saved playlist \"Mix\" failed: HTTP 500: the server is having a bad day"
    );
}

// Adopting a saved snapshot at boot restores the remote-id map beside the
// saved lists when the launch reseeded the session from the same saved token,
// so the next save rewrites the lines a past run stored.
#[test]
fn adopting_saved_settings_restores_the_remote_ids() {
    let (mut player, _state) = player_showing_songs();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let mut saved = crate::settings::Settings::default();
    saved.set_music_kit_user_token(Some("ey1.user.ey".to_string()));
    saved.set_saved_playlists(vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-1".to_string()],
    }]);
    saved.set_saved_playlist_remotes(std::collections::BTreeMap::from([(
        "Mix".to_string(),
        "p.1".to_string(),
    )]));

    player.adopt_saved_settings(saved);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1")
    );
}

// A browser sign-in can replace the session before the boot snapshot is
// adopted, and a launch with no session has no account at all. Neither proves
// the saved remote ids name the current account, so adoption drops them while
// keeping the saved lists themselves.
#[test]
fn adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own() {
    let (mut player, _state) = player_showing_songs();
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();
    let mut saved = crate::settings::Settings::default();
    saved.set_music_kit_user_token(Some("ey1.user.ey".to_string()));
    saved.set_saved_playlists(vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-1".to_string()],
    }]);
    saved.set_saved_playlist_remotes(std::collections::BTreeMap::from([(
        "Mix".to_string(),
        "p.1".to_string(),
    )]));

    player.adopt_saved_settings(saved);

    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the previous account's remote id must not survive a session it does not name"
    );
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(player.saved_playlists[0].name, "Mix");
}

// A saved-list Apple Music write is bound to the session it was issued under
// too. A create that answered after a re-sign-in stored another session must
// map to `Message::Ignored`, not to `SaveListSynced` carrying the old
// account's new playlist id; recording that id under the new account would
// point later appends, renames, and deletes at the old account's copy.
#[test]
fn a_saved_list_create_reply_mapped_after_a_session_replacement_is_ignored() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    let task = handlers::save_list::sync_into(
        &player.apple_music_service,
        player.save_list_sync_epoch,
        "Mix".to_string(),
        vec!["song-0".to_string()],
    );

    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();

    let reply = futures::executor::block_on(task_output(
        task,
        "save list sync across a session replacement",
    ));
    assert!(
        matches!(reply, Message::Ignored),
        "a reply from before the stored session must be dropped, got {reply:?}"
    );
    let cleanup = update(&mut player, reply);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "a dropped reply must schedule no cleanup"
    );
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the old account's playlist id must not be recorded against the new session"
    );
}

// A sync reply from a panel session that was closed and reopened names no
// save in the fresh panel, so it must not write its note there. The list it
// did create still exists and has no other remote copy, so the id is adopted
// rather than dropped: the save succeeded, and the list must not be offered
// again as a second playlist.
#[test]
fn a_save_sync_from_a_closed_and_reopened_panel_changes_no_note() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::ToggleSaveList);
    assert_eq!(player.save_list_note, None, "a reopened panel starts clean");

    let cleanup = update(&mut player, synced);
    assert!(
        iced_runtime::task::into_stream(cleanup).is_none(),
        "the list's only remote copy is adopted, not removed"
    );
    assert_eq!(
        player.save_list_note, None,
        "a reply from the previous panel session must not write this panel's note"
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.1"),
        "a stale reply still records the copy it created when the list has none"
    );
}

// Two saves issued from one open panel: the older create request's reply must
// not replace the newer save's in-flight note. Each save names a different
// list, so both created playlists are recorded under their own list rather
// than one being dropped or removed.
#[test]
fn an_older_save_sync_does_not_replace_a_newer_saves_note() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning_results(&[
        Ok(r#"{"data":[{"id":"p.1"}]}"#.to_string()),
        Ok(r#"{"data":[{"id":"p.2"}]}"#.to_string()),
    ]));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("First".into()));
    let first = update(&mut player, Message::SaveListSubmitted);
    let first_synced = futures::executor::block_on(task_output(first, "first save sync"));

    let _ = update(&mut player, Message::SaveListNameChanged("Second".into()));
    let second = update(&mut player, Message::SaveListSubmitted);
    let second_synced = futures::executor::block_on(task_output(second, "second save sync"));

    let _ = update(&mut player, first_synced);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SAVING_NOTE),
        "the first save's reply is stale while the second is in flight"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("First")
            .map(String::as_str),
        Some("p.1"),
        "the superseded save's created copy is still recorded for its list"
    );

    let _ = update(&mut player, second_synced);
    assert_eq!(
        player.save_list_note,
        Some(views::SAVE_LIST_SYNC_SUCCESS_NOTE),
        "the current save's reply still lands"
    );
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Second")
            .map(String::as_str),
        Some("p.2")
    );
    assert!(
        stub.deletes().is_empty(),
        "two different lists keep both of their created copies"
    );
}

// A stale reply for a list that already records a different remote copy made
// a playlist that the app will never record: it is a superseded duplicate of
// the copy already on the list, so the reply removes it instead of leaving it
// in the user's library forever. The recorded copy and the fresh panel's note
// are untouched.
#[test]
fn a_superseded_save_sync_removes_the_duplicate_copy_it_created() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);

    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    // Reopen the panel before the reply lands, so the reply is stale.
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::ToggleSaveList);
    assert_eq!(player.save_list_note, None, "a reopened panel starts clean");

    let cleanup = update(&mut player, synced);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a stale reply must not replace the copy the list already records"
    );
    assert_eq!(
        player.save_list_note, None,
        "a stale reply must not write the reopened panel's note"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "duplicate copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the duplicate's removal must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.1");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the duplicate is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.1"
    );
}

// The Rename list row opens the same naming panel, so it starts a fresh sync
// session too: a save reply issued before the rename panel opened must not
// write its note there, just as it must not into a reopened Save list panel.
#[test]
fn a_save_sync_from_before_a_rename_panel_opened_changes_no_note() {
    let (mut player, _stub) = signed_in_player_showing_songs(StubTransport::returning(
        crate::test_support::CREATED_PLAYLIST_BODY,
    ));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    let synced = futures::executor::block_on(task_output(task, "save list sync"));

    // The save left a saved list; show the Playlists view and open Rename on
    // its sentinel row (index 1, after the fetched library playlist).
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    assert!(player.save_list_open);
    assert_eq!(player.rename_list_target, Some("Mix".to_string()));
    assert_eq!(player.save_list_note, None, "a rename panel starts clean");

    let _ = update(&mut player, synced);
    assert_eq!(
        player.save_list_note, None,
        "a reply from before the rename panel opened must not write its note"
    );
}

// A 401 (a developer token without the write scope) is reported on the
// panel's note line and never retried — exactly one POST — while the local
// save stands and the panel stays open.
#[test]
fn a_401_save_reports_the_auth_failure_and_keeps_the_local_save() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning_results(&[Err(
            crate::apple_music::AppleMusicError::new_auth(
                "HTTP 401 Unauthorized: Invalid developer token",
            ),
        )]));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(player.save_list_note, Some(views::SAVE_LIST_SYNC_AUTH_NOTE));
    assert!(player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(stub.posts().len(), 1, "the failure must not be retried");
}

// A 429 (Apple Music rate-limited the create request) is reported on the
// panel's note line with the recovery the panel offers — saving again — while
// the local save stands and the panel stays open. The wording is spelled out
// as a literal so the user-visible sentence cannot drift silently; unlike the
// auth note, it must not read as a hard rejection with nothing to do.
#[test]
fn a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning_results(&[Err(
            crate::apple_music::AppleMusicError::new_throttled(
                "HTTP 429 Too Many Requests (retry after 5 s)",
            ),
        )]));
    let _ = update(&mut player, Message::ToggleSaveList);
    let _ = update(&mut player, Message::SaveListNameChanged("Mix".into()));
    let task = update(&mut player, Message::SaveListSubmitted);
    assert_eq!(player.saved_playlists.len(), 1);

    let synced = futures::executor::block_on(task_output(task, "save list sync"));
    let _ = update(&mut player, synced);

    assert_eq!(
        player.save_list_note,
        Some("Apple Music save failed — rate-limited, try again"),
        "a throttle is transient, so the note names saving again"
    );
    assert!(player.save_list_open);
    assert_eq!(player.saved_playlists.len(), 1);
    assert_eq!(stub.posts().len(), 1, "the failure must not be retried");
}

// The stderr report a failed Apple Music save logs: it names the list the
// create request was about and carries the verbatim error, the write twin
// of the fetch and transport failure reports.
#[test]
fn the_sync_failure_report_names_the_playlist_and_carries_the_error() {
    let report = handlers::save_list::sync_failure_report(
        "Mix",
        &crate::apple_music::AppleMusicError::new_auth(
            "HTTP 401 Unauthorized: Invalid developer token",
        ),
    );

    assert_eq!(
        report,
        "saving playlist \"Mix\" to Apple Music failed: HTTP 401 Unauthorized: Invalid developer token"
    );
}

// The remote `save-list` command is Ctrl+S's route: over a loaded songs list
// it opens the empty naming panel, a second invocation closes it, and with no
// saveable Songs list showing it does nothing.
#[test]
fn remote_save_list_toggles_like_ctrl_s() {
    use crate::ipc::Command;

    let (mut player, _state) = player_showing_songs();
    let _ = update(&mut player, Command::SaveList.message());
    assert!(player.save_list_open);
    assert_eq!(player.save_list_name, "");
    let _ = update(&mut player, Command::SaveList.message());
    assert!(!player.save_list_open);

    let (mut player, _state) = test_player();
    let _ = update(&mut player, Command::SaveList.message());
    assert!(!player.save_list_open);
}

// An append to a signed-in list with a recorded Apple Music id also adds the
// one song to the remote playlist: the local append and panel close happen
// first, exactly one POST reaches the playlist's tracks endpoint with the
// `songs` entry, and the settled message changes no state.
#[test]
fn a_signed_in_append_to_a_mirrored_list_posts_the_song() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0"],
        "the local append must land before the request"
    );

    let reply = futures::executor::block_on(task_output(task, "saved list append sync"));
    let Message::SavedListAppendSynced {
        name,
        song_id,
        result,
    } = &reply
    else {
        panic!("the append task must map onto SavedListAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(song_id, "song-0");
    result.as_ref().expect("the fake transport answers success");

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.7"),
        "a successful append changes no recorded id"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([{"id": "song-0", "type": "songs"}])
    );
}

// Signed out, or signed in with an unmirrored list, the append stays local:
// no POST is issued and the submit schedules no sync task.
#[test]
fn an_append_to_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9", "song-0"]);
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9", "song-0"]);
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
}

// The append failure report names the song, the saved list, and the cause, so
// the stderr line is diagnosable without the panel.
#[test]
fn append_failure_report_names_the_song_list_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::append_failure_report("Mix", "song-0", &err),
        "appending song \"song-0\" to saved playlist \"Mix\" failed: HTTP 403: Forbidden"
    );
}

// A failed mirrored append must not leave the Apple Music copy permanently
// missing the song the local list already committed: the handler replaces the
// copy from the stored ids through the same create-then-delete resync a
// removal or reorder uses, so the two copies converge.
#[test]
fn a_failed_append_replaces_the_mirrored_lists_apple_music_copy() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string(), "song-0".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let local_ids = player.saved_playlists[0].song_ids.clone();

    let task = handlers::save_list::saved_list_append_synced(
        &mut player,
        "Mix",
        "song-0",
        Err(crate::apple_music::AppleMusicError::new(
            "the request failed",
        )),
    );

    let reply = futures::executor::block_on(task_output(task, "append failure resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("a failed append must schedule the copy resync, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &local_ids, "the replacement holds the stored ids");
    assert_eq!(old_id, "p.7");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-9");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-0");

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.7");
    result.as_ref().expect("the fake transport answers success");
    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7"
    );
}

/// A signed-in player showing the saved list `name`'s songs over `stub`: the
/// list stores `ids` and records remote playlist `remote_id`, the showing rows
/// are `Song` `song-0`, `song-1`, … in stored order, and `saved` is the row to
/// select before the Delete.
fn signed_in_player_showing_a_saved_lists_songs(
    stub: StubTransport,
    name: &str,
    ids: &[&str],
    remote_id: &str,
    saved: usize,
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: name.to_string(),
        song_ids: ids.iter().map(|id| (*id).to_string()).collect(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([(name.to_string(), remote_id.to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist(name.to_string());
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(ids.len())));
    let epoch = player.songs.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch,
            index: saved,
        },
    );
    (player, stub)
}

// A move in a signed-out saved list's songs, shown in stored order, rewrites
// the stored ids so a reopen and the next launch keep the new order; the move
// stays local and the next settings save carries the new order.
#[test]
fn moving_a_saved_lists_song_rewrites_its_stored_order() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.apple_music_service.sign_out();

    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-2", "song-1"]
    );
    assert_eq!(player.songs.selected(), Some(1));
    assert_eq!(
        player.songs.items[1].id, "song-2",
        "the moved row stays selected at its new index"
    );
    assert!(stub.posts().is_empty(), "a signed-out move sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out move removes nothing"
    );

    let snapshots = store.snapshots();
    let snapshot = snapshots.last().expect("the move changed the stored ids");
    assert!(
        snapshot
            .to_text()
            .contains("user_playlist=Mix:song-0,song-2,song-1\n"),
        "got {:?}",
        snapshot.to_text()
    );
}

// A move in a mirrored saved list's songs replaces its Apple Music copy: one
// POST names the list and the new order, the reply's new id is recorded, and
// only then is the old copy removed by one DELETE.
#[test]
fn moving_a_mirrored_saved_lists_song_replaces_its_apple_music_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );

    let task = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-2", "song-1"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "the old id stands until the replacement's reply lands"
    );
    let replies = task_outputs(task, "reorder resync");
    let reply = replies
        .into_iter()
        .next()
        .expect("the move schedules the copy resync");
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the reorder task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &["song-0", "song-2", "song-1"]);
    assert_eq!(old_id, "p.0");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert!(
        stub.deletes().is_empty(),
        "the old copy is removed only once replacement cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-2");
    assert_eq!(body["relationships"]["tracks"]["data"][2]["id"], "song-1");

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.0");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.0"
    );
}

// An edge move rewrites a saved list's stored order exactly like the one-place
// move, so Alt+Shift+Up/Down keeps the list's new order too.
#[test]
fn an_edge_move_of_a_saved_lists_song_rewrites_the_stored_order() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        0,
    );
    player.apple_music_service.sign_out();

    let _ = update(&mut player, Message::MoveSelectedRowToBottom);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-0"]
    );
    assert_eq!(player.songs.selected(), Some(2));
    assert!(
        stub.posts().is_empty(),
        "a signed-out edge move sends nothing"
    );
    assert!(
        stub.deletes().is_empty(),
        "a signed-out edge move removes nothing"
    );
}

// A sorted or reversed view no longer matches the stored order, so a move in
// it stays one-shot: the stored ids and recorded remote id are untouched and
// no request is issued.
#[test]
fn a_move_in_a_sorted_or_reversed_saved_list_stays_one_shot() {
    for reorder in [
        Message::SortFieldSelected(SortField::Name, SortOrder::Descending),
        Message::ReverseBrowse,
    ] {
        let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
            StubTransport::returning(""),
            "Mix",
            &["song-0", "song-1", "song-2"],
            "p.0",
            2,
        );
        let _ = update(&mut player, reorder);
        let epoch = player.songs.epoch;
        let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

        let _ = update(&mut player, Message::MoveSelectedRowUp);

        assert_eq!(
            player.saved_playlists[0].song_ids,
            ["song-0", "song-1", "song-2"],
            "a reordered view must not rewrite the stored order"
        );
        assert_eq!(
            player.saved_playlist_remotes.get("Mix").map(String::as_str),
            Some("p.0")
        );
        assert!(stub.posts().is_empty(), "no replacement is created");
        assert!(stub.deletes().is_empty(), "no old copy is removed");
    }
}

// A search result over a saved list is not the list in stored order, so a move
// in it stays one-shot.
#[test]
fn a_move_in_a_search_over_a_saved_list_stays_one_shot() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );
    player.search_active = true;

    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-1", "song-2"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0")
    );
    assert!(stub.posts().is_empty(), "a search move sends nothing");
    assert!(stub.deletes().is_empty(), "a search move removes nothing");
}

// A stored id that did not resolve into a showing row means the rows are not
// the whole list, so a move stays one-shot instead of rewriting the list from
// an incomplete view.
#[test]
fn a_saved_list_with_an_unresolved_id_keeps_a_move_one_shot() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );
    player.saved_playlists[0]
        .song_ids
        .push("song-9".to_string());

    let _ = update(&mut player, Message::MoveSelectedRowUp);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-1", "song-2", "song-9"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0")
    );
    assert!(stub.posts().is_empty(), "an unresolved id sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "an unresolved id removes nothing"
    );
}

// A failed reorder resync keeps the new local order and the old remote id and
// schedules no DELETE, exactly like a failed removal resync.
#[test]
fn a_failed_reorder_resync_keeps_the_old_remote_id() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        ))]),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        2,
    );

    let task = update(&mut player, Message::MoveSelectedRowUp);
    let replies = task_outputs(task, "reorder resync");
    let reply = replies
        .into_iter()
        .next()
        .expect("the move schedules the copy resync");
    let Message::SavedListCopyResynced { result, .. } = &reply else {
        panic!("the reorder task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert!(result.is_err());
    let _ = update(&mut player, reply);

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-2", "song-1"]
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert!(stub.deletes().is_empty(), "a failed create removes no copy");
}

// Deleting a song from a mirrored saved list replaces its Apple Music copy:
// one POST names the list and the surviving ids in stored order, the reply's
// new id is recorded, and only then is the old copy removed by one DELETE.
#[test]
fn deleting_a_song_from_a_mirrored_saved_list_replaces_its_apple_music_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        1,
    );

    let task = update(&mut player, Message::RemoveSelectedBrowse);

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-2"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "the old id stands until the replacement's reply lands"
    );
    let reply = futures::executor::block_on(task_output(task, "removal resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the removal task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &["song-0", "song-2"]);
    assert_eq!(old_id, "p.0");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert!(
        stub.deletes().is_empty(),
        "the old copy is removed only once the replacement exists and the cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-2");

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.0");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.0"
    );
}

// An unmirrored list, and any signed-out list, keeps the removal local: no
// request is issued and the shortened list is the whole result.
#[test]
fn a_delete_on_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(""),
        "Mix",
        &["song-0", "song-1"],
        "p.0",
        0,
    );
    player.saved_playlist_remotes.clear();

    assert_no_task(update(&mut player, Message::RemoveSelectedBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "an unmirrored list removes nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-0".to_string(), "song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist("Mix".to_string());
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    assert_no_task(update(&mut player, Message::RemoveSelectedBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out player removes nothing"
    );
}

// Removing duplicates from a mirrored saved list replaces its Apple Music
// copy with one holding the surviving ids: the replacement is created and
// recorded first, then the old copy is removed.
#[test]
fn removing_duplicates_from_a_mirrored_saved_list_replaces_its_apple_music_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "p.0",
    );

    let task = update(&mut player, Message::RemoveDuplicatesBrowse);

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-0", "song-1"],
        "the showing rows drop the repeat with the stored ids"
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "the old id stands until the replacement's reply lands"
    );
    let reply = futures::executor::block_on(task_output(task, "dedupe resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the dedupe task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &["song-0", "song-1"]);
    assert_eq!(old_id, "p.0");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));

    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.9"),
        "the replacement id is recorded before its cleanup runs"
    );
    assert!(
        stub.deletes().is_empty(),
        "the old copy is removed only once the replacement exists and the cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Mix");
    assert_eq!(body["relationships"]["tracks"]["data"][0]["id"], "song-0");
    assert_eq!(body["relationships"]["tracks"]["data"][1]["id"], "song-1");

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name,
        old_id,
        result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(old_id, "p.0");
    result.as_ref().expect("the fake transport answers success");
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.0"
    );
}

// An unmirrored list, and any signed-out list, keeps the deduplication local:
// no request is issued and the shortened list is the whole result.
#[test]
fn a_duplicates_removal_on_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning(""),
        "p.0",
    );
    player.saved_playlist_remotes.clear();

    assert_no_task(update(&mut player, Message::RemoveDuplicatesBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "an unmirrored list removes nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: ["song-0", "song-1", "song-0"].map(str::to_string).to_vec(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.0".to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist("Mix".to_string());
    player.current_view = CurrentView::Songs;
    let first = numbered_songs(2);
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![first[0].clone(), first[1].clone(), first[0].clone()]),
    );

    assert_no_task(update(&mut player, Message::RemoveDuplicatesBrowse));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
    assert!(
        stub.deletes().is_empty(),
        "a signed-out player removes nothing"
    );
}

// A search result over a saved list is not that saved list: the showing rows
// dedupe, but the stored ids and the remote copy stay as they were.
#[test]
fn a_duplicates_removal_in_a_search_over_a_mirrored_saved_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning(""),
        "p.0",
    );
    player.search_active = true;

    assert_no_task(update(&mut player, Message::RemoveDuplicatesBrowse));

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-0", "song-1", "song-0"],
        "a search result leaves the saved list's stored ids alone"
    );
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a search result leaves the recorded remote id alone"
    );
    assert!(stub.posts().is_empty(), "a search result sends nothing");
    assert!(stub.deletes().is_empty(), "a search result removes nothing");
}

// A signed-in player showing a saved list whose stored ids repeat one song,
// over `stub`: the list stores `song-0, song-1, song-0`, records remote
// playlist `remote_id`, and the showing rows carry the same repeat.
fn signed_in_player_showing_a_saved_lists_duplicated_songs(
    stub: StubTransport,
    remote_id: &str,
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: ["song-0", "song-1", "song-0"].map(str::to_string).to_vec(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), remote_id.to_string())]);
    player.songs_origin = SongsOrigin::UserPlaylist("Mix".to_string());
    player.current_view = CurrentView::Songs;
    let first = numbered_songs(2);
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![first[0].clone(), first[1].clone(), first[0].clone()]),
    );
    (player, stub)
}

// A failed deduplication replacement create keeps the old remote id and old
// copy, leaves the shortened local list, schedules no DELETE, and changes no
// state.
#[test]
fn a_failed_duplicates_removal_resync_keeps_the_old_remote_id() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_duplicated_songs(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        ))]),
        "p.0",
    );

    let task = update(&mut player, Message::RemoveDuplicatesBrowse);
    let reply = futures::executor::block_on(task_output(task, "dedupe resync"));
    let Message::SavedListCopyResynced { result, .. } = &reply else {
        panic!("the dedupe task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert!(result.is_err());
    assert_no_task(update(&mut player, reply));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-1"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert!(stub.deletes().is_empty(), "a failed create removes no copy");
}

// A failed replacement create keeps the old remote id and old copy, leaves the
// shortened local list, schedules no DELETE, and changes no state.
#[test]
fn a_failed_removal_resync_keeps_the_old_remote_id() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new(
            "HTTP 500: the server is having a bad day",
        ))]),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        1,
    );

    let task = update(&mut player, Message::RemoveSelectedBrowse);
    let reply = futures::executor::block_on(task_output(task, "removal resync"));
    let Message::SavedListCopyResynced { result, .. } = &reply else {
        panic!("the removal task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert!(result.is_err());
    assert_no_task(update(&mut player, reply));

    assert_eq!(player.saved_playlists[0].song_ids, ["song-0", "song-2"]);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.0"),
        "a failed create leaves the prior remote id in place"
    );
    assert!(stub.deletes().is_empty(), "a failed create removes no copy");
}

// A reply whose recorded id changed before it landed stores nothing and
// removes the copy it created, so a superseded create leaves no extra copy.
#[test]
fn a_removal_resync_whose_remote_id_changed_removes_its_new_copy() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0", "song-1", "song-2"],
        "p.0",
        1,
    );

    let task = update(&mut player, Message::RemoveSelectedBrowse);
    let reply = futures::executor::block_on(task_output(task, "removal resync"));

    // Another save replaced the recorded id between issuing and applying.
    player
        .saved_playlist_remotes
        .insert("Mix".to_string(), "p.5".to_string());
    let cleanup = update(&mut player, reply);

    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.5"),
        "a superseded reply stores no new id"
    );
    assert!(
        stub.deletes().is_empty(),
        "the superseded create waits to be removed"
    );

    let removed = futures::executor::block_on(task_output(cleanup, "superseded copy removal"));
    let Message::SaveListOldCopyRemoved { old_id, .. } = &removed else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(
        old_id, "p.9",
        "the copy this reply created is the one removed"
    );
    let _ = update(&mut player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1);
    assert_eq!(
        deletes[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.9"
    );
}

// Removing a saved list's last song removes the list itself, so there is no
// replacement to create: no request is issued and the remote copy is left
// alone.
#[test]
fn deleting_a_lists_last_song_sends_no_apple_music_request() {
    let (mut player, stub) = signed_in_player_showing_a_saved_lists_songs(
        StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#),
        "Mix",
        &["song-0"],
        "p.0",
        0,
    );

    assert_no_task(update(&mut player, Message::RemoveSelectedBrowse));

    assert!(player.saved_playlists.is_empty());
    assert!(
        player.saved_playlist_remotes.contains_key("Mix"),
        "the removed list's remote id is left as it was"
    );
    assert!(stub.posts().is_empty(), "no replacement is created");
    assert!(stub.deletes().is_empty(), "the old copy is left alone");
}

// The removal sync's failure report names the saved list and the cause, so the
// stderr line is diagnosable without the panel.
#[test]
fn saved_list_copy_failure_report_names_the_list_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::saved_list_copy_failure_report("Mix", &err),
        "updating the Apple Music copy of saved playlist \"Mix\" after a change failed: HTTP 403: Forbidden"
    );
}

// The signed-in rename's Apple Music half. The stub is the shared recording
// stub, so the test keeps a handle and reads the PATCHes it saw.

/// A signed-in player showing the Playlists view over `stub`: one fetched
/// library playlist, then one sentinel row per saved list name in `names`.
fn signed_in_player_showing_playlists(
    stub: StubTransport,
    names: &[&str],
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    player.saved_playlists = names
        .iter()
        .map(|name| crate::settings::SavedPlaylist {
            name: (*name).to_string(),
            song_ids: vec!["song-1".to_string()],
        })
        .collect();
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    (player, stub)
}

// A rename to a new name on a signed-in, mirrored list sends exactly one PATCH
// to the recorded id's endpoint with the new name, while the local rename, the
// moved remote id, and the closed panel are committed first; the settled
// message schedules no further work.
#[test]
fn a_signed_in_rename_of_a_mirrored_list_renames_the_remote_playlist() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );

    let task = update(&mut player, Message::RenameListSubmitted);

    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the remote id must follow the local rename"
    );
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert!(!player.save_list_open, "the panel must close");
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);

    let reply = futures::executor::block_on(task_output(task, "saved list rename sync"));
    let Message::SavedListRenamed {
        name,
        playlist_id,
        result,
    } = &reply
    else {
        panic!("the rename task must map onto SavedListRenamed, got {reply:?}");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");
    result.as_ref().expect("the fake transport answers success");

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player
            .saved_playlist_remotes
            .get("Commute")
            .map(String::as_str),
        Some("p.7")
    );

    let patches = stub.patches();
    assert_eq!(patches.len(), 1, "exactly one rename request");
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7"
    );
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Commute");
}

// The remote `rename-list` command drives the same mirrored rename as the
// panel: one PATCH to the recorded id with the new name, while the local
// rename and the moved remote id commit first and no panel state changes.
#[test]
fn a_signed_in_remote_rename_of_a_mirrored_list_renames_the_remote_playlist() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );

    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(player.saved_playlists[0].song_ids, ["song-1"]);
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the remote id must follow the local rename"
    );
    assert_eq!(player.playlists.items[1].name, "Commute");
    assert!(!player.save_list_open);
    assert_eq!(player.save_list_note, None);
    assert_eq!(player.rename_list_target, None);

    let reply = futures::executor::block_on(task_output(task, "saved list rename sync"));
    let Message::SavedListRenamed {
        name,
        playlist_id,
        result,
    } = &reply
    else {
        panic!("the rename task must map onto SavedListRenamed, got {reply:?}");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");
    result.as_ref().expect("the fake transport answers success");
    assert_no_task(update(&mut player, reply));

    let patches = stub.patches();
    assert_eq!(patches.len(), 1, "exactly one rename request");
    assert_eq!(
        patches[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7"
    );
    let body: serde_json::Value = serde_json::from_str(&patches[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], "Commute");
}

// A remote rename of a signed-in unmirrored list, and of a signed-out mirrored
// list, renames locally and schedules or sends nothing.
#[test]
fn a_remote_rename_of_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert!(player.saved_playlist_remotes.is_empty());
    assert!(
        stub.patches().is_empty(),
        "an unmirrored list sends nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let task = update(
        &mut player,
        Message::RenameSelectedSavedListTo("Commute".to_string()),
    );

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the signed-out local rename still moves the recorded id"
    );
    assert!(
        stub.patches().is_empty(),
        "a signed-out player sends nothing"
    );
}

// Submitting the prefilled stored name unchanged commits nothing new and
// sends no request, even signed in with a mirrored list.
#[test]
fn a_rename_to_the_same_name_sends_no_request() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);

    let task = update(&mut player, Message::RenameListSubmitted);

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())])
    );
    assert!(stub.patches().is_empty(), "an unchanged name sends nothing");
}

// A signed-in unmirrored list, and a signed-out mirrored list, each rename
// locally but send no request and schedule no sync task.
#[test]
fn a_rename_of_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert!(player.saved_playlist_remotes.is_empty());
    assert!(
        stub.patches().is_empty(),
        "an unmirrored list sends nothing"
    );

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-1".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]),
        "the signed-out local rename still moves the recorded id"
    );
    assert!(
        stub.patches().is_empty(),
        "a signed-out player sends nothing"
    );
}

// A refused rename — blank or another list's name — leaves the remote map
// untouched and sends no request.
#[test]
fn a_refused_rename_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_playlists(
        StubTransport::returning(""),
        &["Morning Drive", "Evening Drive"],
    );
    player.saved_playlist_remotes = std::collections::BTreeMap::from([
        ("Morning Drive".to_string(), "p.7".to_string()),
        ("Evening Drive".to_string(), "p.8".to_string()),
    ]);
    let remotes = player.saved_playlist_remotes.clone();
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);

    for name in ["", "Evening Drive"] {
        let _ = update(&mut player, Message::SaveListNameChanged(name.to_string()));
        let task = update(&mut player, Message::RenameListSubmitted);
        assert_no_task(task);
        assert!(player.save_list_open, "{name:?} must keep the panel open");
        assert_eq!(player.saved_playlists[0].name, "Morning Drive", "{name:?}");
        assert_eq!(player.saved_playlist_remotes, remotes, "{name:?}");
        assert!(stub.patches().is_empty(), "{name:?} must send nothing");
    }
}

// A failed rename reply leaves the local rename, the moved remote id, and the
// closed panel exactly as they were, schedules no work, and is not retried.
#[test]
fn a_failed_rename_keeps_the_local_rename_and_schedules_nothing() {
    let (mut player, stub) = signed_in_player_showing_playlists(
        StubTransport::returning_results(&[Err(crate::apple_music::AppleMusicError::new_auth(
            "HTTP 403: Forbidden",
        ))]),
        &["Morning Drive"],
    );
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let task = update(&mut player, Message::RenameListSubmitted);

    let reply = futures::executor::block_on(task_output(task, "saved list rename sync"));
    let Message::SavedListRenamed {
        name,
        playlist_id,
        result,
    } = &reply
    else {
        panic!("the rename task must map onto SavedListRenamed, got {reply:?}");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");
    assert!(
        result.is_err(),
        "the fake transport answers the queued failure"
    );

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlist_remotes,
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())])
    );
    assert!(!player.save_list_open);
    assert_eq!(
        stub.patches().len(),
        1,
        "a failed rename must not be retried"
    );
}

// The rename failure report names the saved list and the cause, so the stderr
// line is diagnosable without the panel.
#[test]
fn rename_failure_report_names_the_list_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::rename_failure_report("Commute", &err),
        "renaming the Apple Music copy of saved playlist \"Commute\" failed: HTTP 403: Forbidden"
    );
    let (player, _state) = test_player();
    assert_no_task(handlers::save_list::saved_list_renamed(
        &player,
        "Commute",
        "p.7",
        Err(err),
    ));
}

// Two quick renames of one mirrored list leave two requests in flight. When
// the newer one succeeds and the older one then succeeds too, the older reply
// must reconcile the remote copy to the list's current name: otherwise the
// slower older PATCH could have landed last, leaving Apple Music under the
// intermediate name while the local list shows the newest.
#[test]
fn an_older_rename_success_reconciles_the_remote_to_the_current_name() {
    let (mut player, stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Drive".to_string()),
    );
    let first = update(&mut player, Message::RenameListSubmitted);

    // The second rename starts from the first one's local name, so both
    // requests target the same remote id with different names.
    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });
    let _ = update(&mut player, Message::RenameSelectedSavedList);
    let _ = update(
        &mut player,
        Message::SaveListNameChanged("Commute".to_string()),
    );
    let second = update(&mut player, Message::RenameListSubmitted);
    assert_eq!(player.saved_playlists[0].name, "Commute");

    // Both requests run now, in issue order: the older one sends "Drive"
    // and the newer one sends "Commute", but their replies are delivered
    // below in the opposite order.
    let older = futures::executor::block_on(task_output(first, "saved list rename sync"));
    let newer = futures::executor::block_on(task_output(second, "saved list rename sync"));

    // The newer request's reply arrives first; its success needs no follow-up.
    assert_no_task(update(&mut player, newer));

    // The older request's reply arrives last, still naming "Drive". Its
    // success must send the current name again so the remote cannot be left
    // on "Drive".
    let Message::SavedListRenamed { name, .. } = &older else {
        panic!("the rename task must map onto SavedListRenamed, got {older:?}");
    };
    assert_eq!(name, "Drive");
    let reconcile = update(&mut player, older);
    let reply = futures::executor::block_on(task_output(reconcile, "saved list rename reconcile"));
    let Message::SavedListRenamed {
        name, playlist_id, ..
    } = reply
    else {
        panic!("the reconcile task must map onto SavedListRenamed");
    };
    assert_eq!(name, "Commute");
    assert_eq!(playlist_id, "p.7");

    let patches = stub.patches();
    assert_eq!(patches.len(), 3, "two renames and one reconcile");
    let bodies: Vec<serde_json::Value> = patches
        .iter()
        .map(|(_, body, _)| serde_json::from_str(body).unwrap())
        .collect();
    let names: Vec<&str> = bodies
        .iter()
        .map(|body| body["attributes"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Drive", "Commute", "Commute"]);
}

// A rename's success can arrive after the list it named was removed (the
// saved-list Delete path drops the remote id while a request is in flight).
// With no list carrying that id there is no current name to reconcile to, so
// the settlement schedules nothing instead of sending a request for a copy
// that no longer exists.
#[test]
fn a_rename_success_for_a_removed_playlist_id_schedules_nothing() {
    let (mut player, _stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Morning Drive".to_string(), "p.7".to_string())]);

    assert_no_task(handlers::save_list::saved_list_renamed(
        &player,
        "Drive",
        "p.9",
        Ok(()),
    ));
}

// A rename's success can also arrive after the user signed out. Even when the
// list has since been renamed again, the settlement must not schedule the
// reconciliation request from a signed-out player: the guard leaves only the
// local rename standing, exactly as a rename started while signed out does.
#[test]
fn a_rename_success_after_sign_out_schedules_nothing() {
    let (mut player, _stub) =
        signed_in_player_showing_playlists(StubTransport::returning(""), &["Morning Drive"]);
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Commute".to_string(), "p.7".to_string())]);
    player.apple_music_service.sign_out();

    assert_no_task(handlers::save_list::saved_list_renamed(
        &player,
        "Drive",
        "p.7",
        Ok(()),
    ));
}

// `Add all to list` on a signed-in mirrored list sends one request carrying
// every showing id in order; the settled success changes no state.
#[test]
fn a_signed_in_bulk_append_posts_every_id_in_one_request() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let _ = update(&mut player, Message::AddAllToListSelected);
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1"]);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"],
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
    assert_eq!(*appended, 2);
    result.as_ref().expect("the fake transport answers success");

    let follow_up = update(&mut player, reply);
    assert_no_task(follow_up);
    assert_eq!(
        player.saved_playlist_remotes.get("Mix").map(String::as_str),
        Some("p.7"),
        "a successful bulk append changes no recorded id"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-0", "type": "songs"},
            {"id": "song-1", "type": "songs"}
        ]),
        "the one request must list the appended ids in showing order"
    );
}

// A bulk append to an unmirrored list, or from a signed-out player, stays
// local: no POST is issued and the submit schedules no sync task.
#[test]
fn a_bulk_append_to_an_unmirrored_or_signed_out_list_sends_no_request() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let _ = update(&mut player, Message::AddAllToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"]
    );
    assert!(stub.posts().is_empty(), "an unmirrored list sends nothing");

    let state = Arc::new(Mutex::new(AppState::default()));
    let stub = StubTransport::returning("");
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    let mut player = WinampPlayer::new(state.clone(), service);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let _ = update(&mut player, Message::AddAllToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"]
    );
    assert!(stub.posts().is_empty(), "a signed-out player sends nothing");
}

// An album-level append opens the panel for the fetched album's ids and
// submits them through the same bulk path as `Add all to list`, in album
// order; signed out it stays local.
#[test]
fn an_album_append_panel_submits_every_album_id_in_order() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);

    let _ = update(
        &mut player,
        Message::AlbumSongsToAddLoaded(numbered_songs(2)),
    );
    assert!(player.add_to_list_open, "the reply must open the panel");
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1"]);
    assert_eq!(player.add_to_list_name, "");
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"],
        "the earlier id stays first, then the album ids in album order"
    );

    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the album append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 2);
    result.as_ref().expect("the fake transport answers success");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-0", "type": "songs"},
            {"id": "song-1", "type": "songs"}
        ]),
        "the one request must list the album ids in order"
    );

    // Signed out, even a mirrored list stays local: no POST and no task.
    let (mut player, _state) = player_showing_songs();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let _ = update(
        &mut player,
        Message::AlbumSongsToAddLoaded(numbered_songs(2)),
    );
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mix".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"]
    );
}

// A group-level append opens the panel for the selected group's ids and
// submits them through the same bulk path as `Add all to list`, in the group's
// stored order.
#[test]
fn a_group_append_panel_submits_every_group_id_in_order() {
    let (mut player, stub) = signed_in_player_showing_songs(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    player.current_view = CurrentView::Genres;
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(numbered_songs(2))),
    );
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });

    let _ = update(&mut player, Message::AddGroupToListSelected);
    assert!(
        player.add_to_list_open,
        "the group add row must open the panel"
    );
    assert_eq!(player.add_to_list_songs, ["song-0", "song-1"]);
    assert_eq!(player.add_to_list_name, "");
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("mIX".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the panel must close");
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-0", "song-1"],
        "the earlier id stays first, then the group ids in stored order"
    );

    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the group append task must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 2);
    result.as_ref().expect("the fake transport answers success");

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-0", "type": "songs"},
            {"id": "song-1", "type": "songs"}
        ]),
        "the one request must list the group ids in stored order"
    );
}

// The bulk report names the saved list, the appended count, and the cause, so
// a failed whole-list append is diagnosable from stderr alone.
#[test]
fn bulk_append_failure_report_names_the_list_count_and_cause() {
    let err = crate::apple_music::AppleMusicError::new_auth("HTTP 403: Forbidden");

    assert_eq!(
        handlers::save_list::bulk_append_failure_report("Mix", 3, &err),
        "appending 3 songs to saved playlist \"Mix\" failed: HTTP 403: Forbidden"
    );
}

// A failed bulk append resyncs the mirrored list's copy once from the stored
// ids, the same repair a failed one-id append makes.
#[test]
fn a_failed_bulk_append_resyncs_the_mirrored_lists_copy_once() {
    let (mut player, stub) =
        signed_in_player_showing_songs(StubTransport::returning(r#"{"data":[{"id":"p.9"}]}"#));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec![
            "song-9".to_string(),
            "song-0".to_string(),
            "song-1".to_string(),
        ],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let local_ids = player.saved_playlists[0].song_ids.clone();

    let task = handlers::save_list::saved_list_bulk_append_synced(
        &mut player,
        "Mix",
        2,
        Err(crate::apple_music::AppleMusicError::new(
            "the request failed",
        )),
    );

    let reply = futures::executor::block_on(task_output(task, "bulk append failure resync"));
    let Message::SavedListCopyResynced {
        name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("a failed bulk append must schedule the copy resync, got {reply:?}");
    };
    assert_eq!(name, "Mix");
    assert_eq!(ids, &local_ids, "the replacement holds the stored ids");
    assert_eq!(old_id, "p.7");
    assert_eq!(result.as_ref().map(String::as_str), Ok("p.9"));
    assert_eq!(
        stub.posts().len(),
        1,
        "one create makes the replacement, so the failure resyncs once"
    );
}

// A remote album append's reply appends every fetched id, in album order,
// after the list's earlier ids, without opening the panel or touching the
// showing view, its rows, or another saved list.
#[test]
fn an_album_append_remote_reply_appends_every_album_id_in_order() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Commute".to_string(),
            song_ids: vec!["song-9".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Other".to_string(),
            song_ids: vec!["song-8".to_string()],
        },
    ];
    player.current_view = CurrentView::Songs;
    player.songs.items = second_album_songs();
    let before_view = player.current_view;
    let before_songs = player.songs.items.clone();
    let before_other = player.saved_playlists[1].clone();
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "commute".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the earlier id keeps its place and the album ids follow in album order"
    );
    assert_eq!(player.saved_playlists[0].name, "Commute");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another saved list changed"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(player.songs.items, before_songs, "the showing rows changed");
}

// A song already in the list appends another copy, exactly as the panel's bulk
// append does; an empty reply changes nothing.
#[test]
fn an_album_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Commute".to_string(),
        song_ids: vec!["song-2".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an id already in the list must append another copy in album order"
    );

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session,
            songs: Vec::new(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an empty reply appended something"
    );
}

// A reply whose named list was renamed away, or whose session no longer
// matches the player's, appends nothing: both are checked at reply time.
#[test]
fn an_album_append_remote_reply_drops_a_renamed_list_or_a_changed_session() {
    // The list was renamed while the fetch was in flight, so the reply's old
    // name matches nothing.
    let (mut player, _state, _stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Drive".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9"]);

    // The player signed out while the fetch was in flight.
    player.saved_playlists[0].name = "Commute".to_string();
    player.apple_music_service.sign_out();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Commute".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9"],
        "a reply from a superseded session appended something"
    );
}

// A signed-in mirrored list receives one bulk append carrying every album id;
// a signed-out player or an unmirrored list schedules no request.
#[test]
fn an_album_append_remote_reply_mirrors_one_bulk_request() {
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "mIX".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the album append must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 3, "the reply counts every album id");
    result.as_ref().expect("the fake transport answers success");
    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-1", "type": "songs"},
            {"id": "song-2", "type": "songs"},
            {"id": "song-3", "type": "songs"}
        ]),
        "the one request must list the album ids in order"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );

    // Signed in but unmirrored: the local append lands, no request runs.
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::AlbumSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );
    assert!(
        stub.posts().is_empty(),
        "an unmirrored list sent a remote append"
    );
}

// A remote artist append's reply appends every fetched id, in the artist
// fetch's album order, after the list's earlier ids, without opening the panel
// or touching the showing view, its rows, or another saved list.
#[test]
fn an_artist_append_remote_reply_appends_every_artist_id_in_order() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![
        crate::settings::SavedPlaylist {
            name: "Morning Drive".to_string(),
            song_ids: vec!["song-9".to_string()],
        },
        crate::settings::SavedPlaylist {
            name: "Other".to_string(),
            song_ids: vec!["song-8".to_string()],
        },
    ];
    player.current_view = CurrentView::Songs;
    player.songs.items = second_album_songs();
    let before_view = player.current_view;
    let before_songs = player.songs.items.clone();
    let before_other = player.saved_playlists[1].clone();
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "morning drive".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the earlier id keeps its place and the fetched ids follow in order"
    );
    assert_eq!(player.saved_playlists[0].name, "Morning Drive");
    assert_eq!(
        player.saved_playlists[1], before_other,
        "another saved list changed"
    );
    assert!(!player.add_to_list_open, "the panel must stay closed");
    assert_eq!(player.current_view, before_view, "the view changed");
    assert_eq!(player.songs.items, before_songs, "the showing rows changed");
}

// An artist id already in the list appends another copy, preserving the
// artist fetch's order; an empty reply changes nothing.
#[test]
fn an_artist_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-2".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an id already in the list must append another copy in order"
    );

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session,
            songs: Vec::new(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-2", "song-1", "song-2", "song-3"],
        "an empty reply appended something"
    );
}

// An artist reply whose named list was renamed away, or whose session no
// longer matches the player's, appends nothing: both are checked at reply time.
#[test]
fn an_artist_append_remote_reply_drops_a_renamed_list_or_a_changed_session() {
    // The list was renamed while the fetch was in flight, so the reply's old
    // name matches nothing.
    let (mut player, _state, _stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Drive".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session: session.clone(),
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(player.saved_playlists[0].song_ids, ["song-9"]);

    // The player signed out while the fetch was in flight.
    player.saved_playlists[0].name = "Morning Drive".to_string();
    player.apple_music_service.sign_out();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Morning Drive".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9"],
        "a reply from a superseded session appended something"
    );
}

// A signed-in mirrored list receives one bulk append carrying every artist id;
// a signed-out player or an unmirrored list schedules no request.
#[test]
fn an_artist_append_remote_reply_mirrors_one_bulk_request() {
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-9".to_string()],
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();

    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "mIX".to_string(),
            session,
            songs: stepping_songs(),
        },
    );

    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-9", "song-1", "song-2", "song-3"],
        "the local append must land before the request"
    );
    let reply = futures::executor::block_on(task_output(task, "saved list bulk append sync"));
    let Message::SavedListBulkAppendSynced {
        name,
        appended,
        result,
    } = &reply
    else {
        panic!("the artist append must map onto SavedListBulkAppendSynced, got {reply:?}");
    };
    assert_eq!(name, "Mix", "the reply names the list by its stored casing");
    assert_eq!(*appended, 3, "the reply counts every fetched id");
    result.as_ref().expect("the fake transport answers success");
    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one bulk append POST");
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(
        body["data"],
        serde_json::json!([
            {"id": "song-1", "type": "songs"},
            {"id": "song-2", "type": "songs"},
            {"id": "song-3", "type": "songs"}
        ]),
        "the one request must list the fetched ids in order"
    );

    // Signed out with a recorded id: the local append lands, no request runs.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );

    // Signed in but unmirrored: the local append lands, no request runs.
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    player.saved_playlists = vec![crate::settings::SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: Vec::new(),
    }];
    let session = player.apple_music_service.session();
    let task = update(
        &mut player,
        Message::ArtistSongsToAddRemoteLoaded {
            name: "Mix".to_string(),
            session,
            songs: stepping_songs(),
        },
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[0].song_ids,
        ["song-1", "song-2", "song-3"]
    );
    assert!(
        stub.posts().is_empty(),
        "an unmirrored list sent a remote append"
    );
}
