use super::super::message::BrowseContextAction;
use super::*;

// The browse row's right-click context menu: which row a right press selects,
// when it opens the menu, and what a menu row does. The actions themselves
// (the open path, the row removals, the sort, the save-list panel, the
// refetch) are pinned in their own test modules; these pin the menu's wiring —
// that a menu row runs that action and closes the menu — and the epoch guard
// on the right press.

/// The shared songs buffer showing the three stepping songs, loaded and not
/// searching; returns that list's epoch.
pub(super) fn songs_view(player: &mut WinampPlayer) -> u64 {
    player.current_view = CurrentView::Songs;
    let _ = update(player, Message::SongsLoaded(stepping_songs()));
    player.songs.epoch
}

/// The showing album level's list, for the tests that seed an album row and
/// then read the view's own rows and selection.
pub(super) fn album_list_mut<'a>(
    player: &'a mut WinampPlayer,
    view: &CurrentView,
) -> &'a mut crate::ui::browse::BrowseList<Album> {
    match view {
        CurrentView::Albums => &mut player.albums,
        CurrentView::AllAlbums => &mut player.all_albums,
        CurrentView::RecentlyAdded => &mut player.recently_added,
        other => panic!("{other:?} is not an album level"),
    }
}

/// The artists level showing two loaded artists; returns that list's epoch.
fn artists_view(player: &mut WinampPlayer) -> u64 {
    player.current_view = CurrentView::Artists;
    let _ = update(
        player,
        Message::ArtistsLoaded(vec![
            Artist {
                id: "artist-1".to_string(),
                name: "Alpha".to_string(),
                album_count: 1,
            },
            Artist {
                id: "artist-2".to_string(),
                name: "Beta".to_string(),
                album_count: 2,
            },
        ]),
    );
    player.artists.epoch
}

/// A row's right press on the showing list, through the update arm.
pub(super) fn right_press(player: &mut WinampPlayer, epoch: u64, index: usize) -> Task<Message> {
    update(player, Message::BrowseRowContext { epoch, index })
}

/// Drives a context-menu row and returns the follow-up task, asserting on the
/// way that the menu row published the browse button row's own message rather
/// than a copy of its work: the menu and the button cannot drift because the
/// arm re-dispatches. `expects` names the message the row must publish.
pub(super) fn run_context_action(
    player: &mut WinampPlayer,
    action: BrowseContextAction,
    expects: &str,
) -> Task<Message> {
    let task = update(player, Message::BrowseContextAction(action));
    // A context row must re-dispatch a browse message rather than do the work
    // itself: task_output fails if the arm scheduled no stream.
    let output = futures::executor::block_on(task_output(task, "context action"));
    assert_eq!(
        format!("{output:?}"),
        expects,
        "a context row must publish the browse button row's message",
    );
    update(player, output)
}

#[test]
fn a_right_press_selects_the_row_and_opens_the_menu() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);

    let task = right_press(&mut player, epoch, 1);

    assert_no_task(task);
    assert_eq!(
        player.songs.selected(),
        Some(1),
        "a right press must select the row it names"
    );
    assert!(
        player.browse_context_open,
        "a right press on a live row must open the menu"
    );
    // The press plays and navigates nothing: it only selects and opens.
    assert_eq!(player.current_view, CurrentView::Songs);
}

#[test]
fn a_right_press_rejects_a_stale_epoch_and_an_out_of_range_row() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);

    // A row rendered before the list was replaced: the epoch check rejects it,
    // so it selects nothing and opens nothing.
    let task = right_press(&mut player, epoch.wrapping_add(1), 0);
    assert_no_task(task);
    assert_eq!(
        player.songs.selected(),
        None,
        "a stale right press selected a row"
    );
    assert!(
        !player.browse_context_open,
        "a stale right press opened the menu"
    );

    // An index past the list's last row.
    let past = player.songs.items.len();
    let task = right_press(&mut player, epoch, past);
    assert_no_task(task);
    assert_eq!(
        player.songs.selected(),
        None,
        "an out-of-range right press selected a row"
    );
    assert!(
        !player.browse_context_open,
        "an out-of-range right press opened the menu"
    );
}

#[test]
fn a_right_press_replaces_the_menu_from_another_and_closes_the_other_panels() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::ToggleAbout);
    assert!(player.about_visible);

    let _ = right_press(&mut player, epoch, 0);

    assert!(
        !player.about_visible,
        "a right press left About open behind the menu"
    );
    assert!(player.browse_context_open);

    // A right press on another row moves the menu: it stays open and now names
    // the newly pressed row.
    let _ = right_press(&mut player, epoch, 2);
    assert!(player.browse_context_open);
    assert_eq!(player.songs.selected(), Some(2));

    // And the menu itself is one panel: opening Sort closes it.
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(
        !player.browse_context_open,
        "the Sort panel left the context menu open"
    );
    assert!(player.sort_menu_open);
}

#[test]
fn the_close_row_and_escape_close_the_menu_without_running_an_action() {
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let before = player.songs.selected();

    assert_message_schedules_no_work(&mut player, Message::CloseBrowseContext);

    assert!(
        !player.browse_context_open,
        "CloseBrowseContext left the menu open"
    );
    assert_eq!(
        player.songs.selected(),
        before,
        "closing the menu changed the selection"
    );
    assert!(!player.transient_panel_open());

    // Escape reaches the same closer through the shared transient-panel path.
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.transient_panel_open());
    assert_message_schedules_no_work(&mut player, Message::EscapePressed);
    assert!(!player.browse_context_open);
    assert_eq!(player.songs.selected(), before);

    // The remote dismiss closes the menu the remote open command re-opened;
    // no toggle command can close this panel.
    let view = player.current_view;
    let _ = update(
        &mut player,
        crate::ipc::Command::OpenBrowseContext
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(player.browse_context_open);
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::Dismiss
            .message()
            .expect("action commands map to a player message"),
    );
    assert!(!player.browse_context_open);
    assert_eq!(
        player.songs.selected(),
        before,
        "the remote dismiss changed the selection"
    );
    assert_eq!(player.current_view, view);
}

#[test]
fn an_add_to_list_row_closes_the_menu_and_opens_the_panel_for_the_right_clicked_song() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved_playlist("Morning Drive", &["song-0"])];
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddToList,
        "AddToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add to list row left the menu open"
    );
    assert!(
        player.add_to_list_open,
        "an Add to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs.first().map(String::as_str),
        Some("song-2"),
        "the append target must be the right-clicked row's song, not the playing track"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add to list row must run the panel opener's focus work"
    );
}

#[test]
fn an_add_all_to_list_row_opens_the_panel_for_the_whole_showing_list() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved_playlist("Morning Drive", &["song-0"])];
    let epoch = songs_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddAllToList,
        "AddAllToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add all to list row left the menu open"
    );
    assert!(
        player.add_to_list_open,
        "an Add all to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-1", "song-2", "song-3"],
        "the panel must carry every showing id in showing order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add all to list row must run the panel opener's focus work"
    );
}

#[test]
fn an_add_list_to_list_row_opens_the_panel_for_the_saved_lists_stored_ids() {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![
        saved_playlist("Source", &["song-a", "song-b"]),
        saved_playlist("Target", &["song-d"]),
    ];
    player.current_view = CurrentView::Playlists;
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    // The fetched library playlist is row 0, saved Source row 1, saved Target
    // row 2.
    let rows_before = player.playlists.items.clone();
    let epoch = player.playlists.epoch;
    let _ = right_press(&mut player, epoch, 1);
    assert!(player.browse_context_open);
    let songs_before: Vec<String> = player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect();
    let songs_epoch = player.songs.epoch;
    let playback_before = state.blocking_lock().current_track.clone();

    let task = run_context_action(
        &mut player,
        BrowseContextAction::AddListToList,
        "AddListToListSelected",
    );

    assert!(
        !player.browse_context_open,
        "an Add list to list row left the menu open"
    );
    assert_view(&player, CurrentView::Playlists);
    assert_eq!(
        player.playlists.selected(),
        Some(1),
        "the right-clicked saved list must stay selected"
    );
    assert_eq!(
        player.playlists.items, rows_before,
        "the Playlists rows must be unchanged"
    );
    assert!(
        player.add_to_list_open,
        "an Add list to list row must open the append panel"
    );
    assert_eq!(
        player.add_to_list_songs,
        ["song-a", "song-b"],
        "the panel must carry the saved list's ids in stored order"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.clone())
            .collect::<Vec<_>>(),
        songs_before,
        "the shared songs list must be unchanged"
    );
    assert_eq!(player.songs.epoch, songs_epoch);
    assert_eq!(
        state.blocking_lock().current_track,
        playback_before,
        "opening the panel must not change playback"
    );
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the Add list to list row must run the panel opener's focus work"
    );
}

#[test]
fn a_menu_row_on_a_closed_menu_still_runs_its_action() {
    // The menu rows map to the browse buttons' messages, whose arms are not
    // gated on the menu being open. A row only ever arrives from the drawn
    // menu, so this pins that the action handler adds no extra gate: Remove
    // behaves exactly as the Remove button does with no menu open.
    let (mut player, _state) = test_player();
    let epoch = songs_view(&mut player);
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    assert!(!player.browse_context_open);

    let _ = run_context_action(
        &mut player,
        BrowseContextAction::Remove,
        "RemoveSelectedBrowse",
    );

    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>(),
        ["song-2", "song-3"],
        "Remove outside the menu must match the Remove button",
    );
}

#[test]
fn a_right_press_on_a_song_row_publishes_its_epoch_and_position() {
    // The acceptance case from the row's own widget: the right press reaches
    // the update loop with the row's list epoch and position, exactly like the
    // left press's SelectRow, and a left press still works beside it.
    let (mut player, _state) = player_stepping_from(None);
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    assert!(player.songs.items.len() >= 2, "need at least two rows");

    let capture = captured_root_view_text_bounds(&player);
    let second_row = capture.find("2. ");
    let messages = root_right_press_messages(&player, second_row);
    let contexts: Vec<String> = messages
        .iter()
        .filter(|message| matches!(message, Message::BrowseRowContext { .. }))
        .map(|message| format!("{message:?}"))
        .collect();
    assert_eq!(
        contexts,
        vec![format!("BrowseRowContext {{ epoch: {epoch}, index: 1 }}")],
        "a right press on the second row must publish one press naming it",
    );

    // The MouseArea wrapping must not swallow the left press: selection still
    // reaches the update loop.
    let left = layout_capture::publish_at(
        view(&player),
        &mut layout_capture::headless_renderer(),
        &[
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Left,
            )),
        ],
        iced::Point::new(second_row.center_x(), second_row.center_y()),
    );
    let selects: Vec<&Message> = left
        .iter()
        .filter(|message| matches!(message, Message::SelectRow { .. }))
        .collect();
    assert_eq!(
        selects.len(),
        1,
        "a left press on the row must still publish one SelectRow: {left:?}"
    );

    // A right press outside the browse rows — over the title bar's wordmark,
    // above the list — publishes no context press.
    let above = root_right_press_messages(&player, capture.find("NOSTALGIA"));
    assert!(
        !above
            .iter()
            .any(|message| matches!(message, Message::BrowseRowContext { .. })),
        "a right press outside the browse rows published a context press: {above:?}"
    );
}

#[test]
fn a_right_press_works_on_every_browse_level() {
    // The selection arm covers all eleven lists; a right press must reach the
    // same list the showing view renders on each of them.
    for view in BROWSE_VIEWS {
        let (mut player, _state) = test_player();
        let epoch = match &view {
            CurrentView::Artists => {
                player.artists.items = vec![sample_artist()];
                player.artists.epoch
            }
            CurrentView::Albums => {
                player.albums.items = vec![sample_album()];
                player.albums.epoch
            }
            CurrentView::Songs => {
                player.songs.items = vec![sample_song()];
                player.songs.epoch
            }
            CurrentView::AllSongs => {
                player.all_songs.items = vec![sample_song()];
                player.all_songs.epoch
            }
            CurrentView::AllAlbums => {
                player.all_albums.items = vec![sample_album()];
                player.all_albums.epoch
            }
            CurrentView::RecentlyAdded => {
                player.recently_added.items = vec![sample_album()];
                player.recently_added.epoch
            }
            CurrentView::RecentlyPlayed => {
                player.recently_played.items = vec![sample_song()];
                player.recently_played.epoch
            }
            CurrentView::Playlists => {
                player.playlists.items = vec![sample_playlist()];
                player.playlists.epoch
            }
            CurrentView::Genres => {
                player.genres.items = vec![Genre {
                    name: "rock".to_string(),
                    songs: Vec::new(),
                }];
                player.genres.epoch
            }
            CurrentView::Years => {
                player.years.items = vec![Year {
                    name: "2001".to_string(),
                    songs: Vec::new(),
                }];
                player.years.epoch
            }
            CurrentView::Composers => {
                player.composers.items = vec![Composer {
                    name: "Amy".to_string(),
                    songs: Vec::new(),
                }];
                player.composers.epoch
            }
        };
        player.current_view = view;

        let task = right_press(&mut player, epoch, 0);

        assert_no_task(task);
        let selected = match &player.current_view {
            CurrentView::Artists => player.artists.selected(),
            CurrentView::Albums => player.albums.selected(),
            CurrentView::Songs => player.songs.selected(),
            CurrentView::AllSongs => player.all_songs.selected(),
            CurrentView::AllAlbums => player.all_albums.selected(),
            CurrentView::RecentlyAdded => player.recently_added.selected(),
            CurrentView::RecentlyPlayed => player.recently_played.selected(),
            CurrentView::Playlists => player.playlists.selected(),
            CurrentView::Genres => player.genres.selected(),
            CurrentView::Years => player.years.selected(),
            CurrentView::Composers => player.composers.selected(),
        };
        assert_eq!(
            selected,
            Some(0),
            "a right press on a {:?} row must select it",
            player.current_view
        );
        assert!(
            player.browse_context_open,
            "a right press on a {:?} row must open the menu",
            player.current_view
        );
    }

    // Open on a level routes to that level's action, not the song one.
    let (mut player, _state) = test_player();
    let epoch = artists_view(&mut player);
    let _ = right_press(&mut player, epoch, 1);
    let task = run_context_action(&mut player, BrowseContextAction::Open, "OpenSelected");
    assert!(!player.browse_context_open);
    let output = futures::executor::block_on(task_output(task, "artist open"));
    assert!(
        matches!(output, Message::ArtistSelected { epoch: e, index: 1 } if e == epoch),
        "an artist Open row must dispatch the artist action: {output:?}",
    );
}

#[test]
fn a_right_press_on_a_failed_or_empty_list_opens_no_menu() {
    // A list with no rows draws no row button, so this is the defensive case:
    // an index-carrying press cannot name a row, and the menu never opens over
    // nothing.
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Songs;
    player.songs.loading = false;
    player.songs.fail("no albums".to_string());
    let epoch = player.songs.epoch;

    let task = right_press(&mut player, epoch, 0);

    assert_no_task(task);
    assert!(
        !player.browse_context_open,
        "a right press over a failed list opened the menu"
    );
}
