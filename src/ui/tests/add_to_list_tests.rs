//! The browse context menu's `Add to list` row and its `ADD TO LIST` panel:
//! capturing the right-clicked song, appending it to a saved list by name, the
//! refusals, and the panel's open/close state.

use super::*;

/// A saved-list fixture in stored order, under the name these tests use.
pub(super) use crate::test_support::saved_playlist as saved;

/// A player showing three loaded song rows on `Songs` with row `index`
/// selected, the shape the context menu's `Add to list` row acts on.
pub(super) fn songs_player_with_selection(index: usize) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = vec![
        saved("Commute", &["song-a", "song-b"]),
        saved("Mid", &["song-c"]),
        saved("Evening", &["song-d"]),
    ];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index });
    (player, state)
}

#[test]
fn the_add_to_list_row_opens_the_panel_for_the_selected_song() {
    let (mut player, _state) = songs_player_with_selection(1);
    // Another transient panel is open; the append opener must replace it.
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);
    assert!(!player.browse_context_open);

    let task = update(&mut player, Message::AddToListSelected);

    assert!(player.add_to_list_open, "the panel must open");
    assert_eq!(
        player.add_to_list_songs.first().map(String::as_str),
        Some("song-1"),
        "the target must be the selected row's song"
    );
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert!(!player.browse_context_open, "the menu must be closed");
    assert!(!player.sort_menu_open, "another panel must be closed");
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "opening must focus and select the name box"
    );
}

#[test]
fn add_to_list_selected_is_a_noop_on_other_views_or_without_a_selection() {
    // No selection on the Songs level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let task = update(&mut player, Message::AddToListSelected);
    assert_no_task(task);
    assert!(!player.add_to_list_open, "no selection opened the panel");

    // A selected row on a non-song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![Artist {
            id: "artist-1".to_string(),
            name: "Alpha".to_string(),
            album_count: 1,
        }]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    assert_eq!(player.artists.selected(), Some(0));
    let task = update(&mut player, Message::AddToListSelected);
    assert_no_task(task);
    assert!(
        !player.add_to_list_open,
        "a non-song view opened the append panel"
    );
}

#[test]
fn add_to_list_submitted_appends_the_id_keeping_name_and_order() {
    let (mut player, _state) = songs_player_with_selection(2);
    let before = player.saved_playlists.clone();
    let _ = update(&mut player, Message::AddToListSelected);

    let _ = update(
        &mut player,
        Message::AddToListNameChanged("  mid  ".to_string()),
    );
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);

    assert!(!player.add_to_list_open, "the panel must close");
    assert!(player.add_to_list_songs.is_empty(), "the target must clear");
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(
        player.saved_playlists.len(),
        3,
        "a list was added or removed"
    );
    assert_eq!(player.saved_playlists[0], before[0], "another list changed");
    assert_eq!(player.saved_playlists[2], before[2], "another list changed");
    let target = &player.saved_playlists[1];
    assert_eq!(target.name, "Mid", "the stored name must not change");
    assert_eq!(
        target.song_ids,
        ["song-c", "song-2"],
        "the id must append last, keeping earlier ids in order"
    );
}

#[test]
fn add_to_list_submitted_appends_a_second_copy_of_an_existing_id() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-0".to_string(), "song-c".to_string()];
    let _ = update(&mut player, Message::AddToListSelected);
    let _ = update(
        &mut player,
        Message::AddToListNameChanged("Mid".to_string()),
    );

    let _ = update(&mut player, Message::AddToListSubmitted);

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-0", "song-c", "song-0"],
        "a duplicate id must append a second copy"
    );
}

#[test]
fn add_to_list_submitted_refuses_blank_colon_line_break_and_unknown_names() {
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();
    let _ = update(&mut player, Message::AddToListSelected);
    let target = player.add_to_list_songs.clone();

    for (input, note) in [
        ("", crate::ui::naming::EMPTY_NAME_NOTE),
        ("Mid:Drive", crate::ui::naming::COLON_NAME_NOTE),
        ("Mid\nDrive", crate::ui::naming::LINE_BREAK_NAME_NOTE),
        ("No Such List", crate::ui::views::SAVE_LIST_NO_SUCH_NOTE),
    ] {
        let _ = update(
            &mut player,
            Message::AddToListNameChanged(input.to_string()),
        );
        let task = update(&mut player, Message::AddToListSubmitted);
        assert_no_task(task);
        assert!(player.add_to_list_open, "{input:?} closed the panel");
        assert_eq!(player.add_to_list_note, Some(note), "{input:?}");
        assert_eq!(
            player.add_to_list_songs, target,
            "{input:?} changed the captured song"
        );
        assert_eq!(
            player.saved_playlists, before,
            "{input:?} changed a saved list"
        );
    }
}

#[test]
fn add_to_list_submitted_is_a_noop_with_the_panel_closed_or_no_target() {
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();

    // The panel closed: the same name that would append does nothing.
    player.add_to_list_name = "Mid".to_string();
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, before);
    assert!(!player.add_to_list_open);

    // The panel open but with no captured song id.
    player.add_to_list_open = true;
    player.add_to_list_songs.clear();
    let task = update(&mut player, Message::AddToListSubmitted);
    assert_no_task(task);
    assert_eq!(player.saved_playlists, before);
}

#[test]
fn closing_the_panel_clears_its_song_name_and_note() {
    let (mut player, _state) = songs_player_with_selection(1);
    let _ = update(&mut player, Message::AddToListSelected);
    player.add_to_list_name = "Mid".to_string();
    player.add_to_list_note = Some(crate::ui::naming::EMPTY_NAME_NOTE);
    player.add_to_list_selected = Some(1);
    assert!(!player.add_to_list_songs.is_empty());

    let task = update(&mut player, Message::CloseAddToList);

    assert_no_task(task);
    assert!(!player.add_to_list_open);
    assert!(player.add_to_list_songs.is_empty());
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
    assert_eq!(player.add_to_list_selected, None);
}

#[test]
fn add_selected_to_list_appends_the_selected_id_case_insensitively() {
    let (mut player, _state) = songs_player_with_selection(2);
    let before = player.saved_playlists.clone();

    let task = update(&mut player, Message::AddSelectedToList("mID".to_string()));

    assert_no_task(task);
    assert!(
        !player.add_to_list_open,
        "the command must not open the panel"
    );
    assert_eq!(
        player.saved_playlists.len(),
        3,
        "a list was added or removed"
    );
    assert_eq!(player.saved_playlists[0], before[0], "another list changed");
    assert_eq!(player.saved_playlists[2], before[2], "another list changed");
    assert_eq!(
        player.saved_playlists[1].name, "Mid",
        "the stored name changed"
    );
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-c", "song-2"],
        "the selected id must append last, keeping earlier ids in order"
    );
}

#[test]
fn add_selected_to_list_appends_a_second_copy_of_an_existing_id() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-0".to_string()];

    let _ = update(&mut player, Message::AddSelectedToList("Mid".to_string()));

    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-0", "song-0"],
        "a duplicate id must append a second copy"
    );
}

#[test]
fn add_selected_to_list_updates_the_showing_playlists_sentinel_count() {
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Mid", &["song-c"])];
    load_sample_playlists(&mut player);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(3)));
    player.current_view = CurrentView::Songs;
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 1 });

    let _ = update(&mut player, Message::AddSelectedToList("Mid".to_string()));

    let row = player
        .playlists
        .items
        .iter()
        .find(|row| row.id == SAVED_PLAYLIST_ROW_ID && row.name == "Mid")
        .expect("the Playlists list must hold a sentinel row for the saved list");
    assert_eq!(
        row.song_count,
        Some(2),
        "the sentinel row must count the appended id without a refetch"
    );
    assert_eq!(
        player.playlists.items.len(),
        2,
        "no row was fetched or added"
    );
}

#[test]
fn add_selected_to_list_schedules_the_mirrored_append_when_signed_in() {
    let (mut player, _state, stub) = signed_in_player_with(StubTransport::returning(""));
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    player.saved_playlists = vec![saved("Mix", &["song-9"])];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.7".to_string())]);
    let epoch = player.songs.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });

    let task = update(&mut player, Message::AddSelectedToList("mIX".to_string()));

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

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "exactly one append POST");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists/p.7/tracks"
    );
    assert!(!player.add_to_list_open, "the panel stays closed");
}

#[test]
fn add_selected_to_list_sends_no_request_when_signed_out() {
    let (mut player, _state) = songs_player_with_selection(0);
    player.saved_playlists[1].song_ids = vec!["song-9".to_string()];
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mid".to_string(), "p.7".to_string())]);

    let task = update(&mut player, Message::AddSelectedToList("Mid".to_string()));

    assert_no_task(task);
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-9", "song-0"],
        "the local append still lands"
    );
}

#[test]
fn add_selected_to_list_is_a_noop_for_unknown_names_other_views_or_no_selection() {
    // An unknown saved-list name.
    let (mut player, _state) = songs_player_with_selection(1);
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddSelectedToList("No Such List".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "an unknown name changed a list"
    );
    assert!(!player.add_to_list_open);

    // A selected row on a non-song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(
        &mut player,
        Message::ArtistsLoaded(vec![Artist {
            id: "artist-1".to_string(),
            name: "Alpha".to_string(),
            album_count: 1,
        }]),
    );
    player.current_view = CurrentView::Artists;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::BrowseRowContext { epoch, index: 0 });
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddSelectedToList("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "another view changed a list"
    );

    // No selected row on a song level.
    let (mut player, _state) = test_player();
    player.saved_playlists = vec![saved("Commute", &["song-a"])];
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    let before = player.saved_playlists.clone();
    let task = update(
        &mut player,
        Message::AddSelectedToList("Commute".to_string()),
    );
    assert_no_task(task);
    assert_eq!(
        player.saved_playlists, before,
        "no selection changed a list"
    );
}

#[test]
fn options_add_to_list_opens_the_panel_for_the_current_track() {
    for by_keyboard in [false, true] {
        let (mut player, state) = songs_player_with_selection(2);
        // The playing track differs from the selected row, so the panel must
        // capture the current track, not `song-2`.
        state.blocking_lock().current_track = Some("song-1".to_string());
        let view = player.current_view;
        let rows = player.songs.items.clone();
        let selection = player.songs.selected();
        let playlists_before = player.saved_playlists.clone();
        let _ = update(&mut player, Message::ToggleSortMenu);
        player.options_visible = true;

        let context = format!("keyboard: {by_keyboard}");
        let task = if by_keyboard {
            player.options_selected = OptionsRow::ALL
                .iter()
                .position(|row| matches!(row, OptionsRow::AddToList))
                .expect("Add to list is listed in OptionsRow::ALL");
            update(&mut player, Message::OptionsActivate)
        } else {
            update(
                &mut player,
                Message::OptionsChoice(OptionsChoice::AddToList),
            )
        };

        assert!(player.add_to_list_open, "the panel must open ({context})");
        assert_eq!(
            player.add_to_list_songs,
            ["song-1"],
            "the target must be the current track, not the selected row ({context})"
        );
        assert_eq!(player.add_to_list_name, "", "the name box ({context})");
        assert_eq!(player.add_to_list_note, None, "the note ({context})");
        assert!(!player.options_visible, "the menu must close ({context})");
        assert!(
            !player.sort_menu_open,
            "another panel must close ({context})"
        );
        assert!(
            iced_runtime::task::into_stream(task).is_some(),
            "opening must focus and select the name box ({context})"
        );

        let _ = update(
            &mut player,
            Message::AddToListNameChanged("Commute".to_string()),
        );
        assert_no_task(update(&mut player, Message::AddToListSubmitted));

        assert!(!player.add_to_list_open, "the panel must close ({context})");
        assert_eq!(
            player.saved_playlists[0].song_ids,
            ["song-a", "song-b", "song-1"],
            "Save must append exactly the current track ({context})"
        );
        assert_eq!(
            player.saved_playlists[1], playlists_before[1],
            "another list changed ({context})"
        );
        assert_eq!(
            player.saved_playlists[2], playlists_before[2],
            "another list changed ({context})"
        );
        assert_eq!(player.current_view, view, "the view changed ({context})");
        assert_eq!(player.songs.items, rows, "the rows changed ({context})");
        assert_eq!(
            player.songs.selected(),
            selection,
            "the selection changed ({context})"
        );
    }
}

#[test]
fn options_add_to_list_is_a_noop_without_a_current_track_a_url_track_or_a_saved_list() {
    const URL: &str = "url:https://example.test/stream";
    let cases = [
        (None, true, "no current track"),
        (Some(URL), true, "a url stream"),
        (Some("song-1"), false, "no saved list"),
    ];
    for (current, saved_lists, context) in cases {
        let (mut player, state) = test_player();
        if saved_lists {
            player.saved_playlists = vec![saved("Commute", &["song-a"])];
        }
        state.blocking_lock().current_track = current.map(str::to_string);
        player.options_visible = true;

        assert_no_task(update(
            &mut player,
            Message::OptionsChoice(OptionsChoice::AddToList),
        ));
        assert!(!player.options_visible, "the menu must close ({context})");
        assert!(!player.add_to_list_open, "a panel opened ({context})");
        assert!(
            !player.transient_panel_open(),
            "another panel opened ({context})"
        );
    }
}

/// The `ADD TO LIST` panel open over the three-list fixture (`Commute`,
/// `Mid`, `Evening`) with one song captured, as the browse context menu's
/// `Add to list` row leaves it: no highlight, empty box, no note.
fn open_panel_for_pick_navigation() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = songs_player_with_selection(1);
    let _ = update(&mut player, Message::AddToListSelected);
    assert!(player.add_to_list_open);
    assert_eq!(
        player.add_to_list_selected, None,
        "the panel opens with no highlight"
    );
    assert_eq!(
        player.add_to_list_name, "",
        "the panel opens with an empty box"
    );
    (player, state)
}

// The first Down highlights the first stored list and fills the box with its
// full stored name — exactly what clicking the row does — and schedules the
// row's reveal.
#[test]
fn add_to_list_first_down_fills_and_highlights_the_first_list() {
    let (mut player, _state) = open_panel_for_pick_navigation();
    let task = update(&mut player, Message::AddToListSelectionDown);
    assert_eq!(player.add_to_list_selected, Some(0));
    assert_eq!(player.add_to_list_name, "Commute");
    assert_eq!(player.add_to_list_note, None);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the move must reveal the highlighted row"
    );
}

// Stepping clamps at both ends: Down stops at the last list, Up at the first,
// and from no highlight Up picks the last list.
#[test]
fn add_to_list_selection_steps_clamp_at_both_ends() {
    let (mut player, _state) = open_panel_for_pick_navigation();

    // Up from no highlight picks the last list.
    let _ = update(&mut player, Message::AddToListSelectionUp);
    assert_eq!(player.add_to_list_selected, Some(2));
    assert_eq!(player.add_to_list_name, "Evening");

    // Up at the first list holds it.
    let _ = update(&mut player, Message::AddToListSelectionUp);
    let _ = update(&mut player, Message::AddToListSelectionUp);
    assert_eq!(player.add_to_list_selected, Some(0));
    assert_eq!(player.add_to_list_name, "Commute");

    // Down walks back one list at a time and clamps at the last.
    let _ = update(&mut player, Message::AddToListSelectionDown);
    assert_eq!(player.add_to_list_selected, Some(1));
    assert_eq!(player.add_to_list_name, "Mid");
    for _ in 0..5 {
        let _ = update(&mut player, Message::AddToListSelectionDown);
    }
    assert_eq!(
        player.add_to_list_selected,
        Some(2),
        "Down clamps at the last list"
    );
    assert_eq!(player.add_to_list_name, "Evening");
}

// A keystroke in the box clears the highlight and keeps the typed text; the
// next Down starts again from the first stored list.
#[test]
fn a_keystroke_in_the_box_clears_the_highlight_and_the_next_down_starts_over() {
    let (mut player, _state) = open_panel_for_pick_navigation();
    let _ = update(&mut player, Message::AddToListSelectionDown);
    let _ = update(&mut player, Message::AddToListSelectionDown);
    assert_eq!(player.add_to_list_selected, Some(1));

    assert_no_task(update(
        &mut player,
        Message::AddToListNameChanged("Mi".to_string()),
    ));
    assert_eq!(player.add_to_list_name, "Mi", "the typed text stays");
    assert_eq!(
        player.add_to_list_selected, None,
        "typing clears the highlight"
    );

    let _ = update(&mut player, Message::AddToListSelectionDown);
    assert_eq!(
        player.add_to_list_selected,
        Some(0),
        "the next Down starts from the first list"
    );
    assert_eq!(player.add_to_list_name, "Commute");
}

// With the panel closed, or with no saved list stored, the navigation messages
// change nothing: no highlight, no name, no note, no scheduled work.
#[test]
fn add_to_list_selection_is_a_noop_with_the_panel_closed_or_no_lists() {
    // The panel closed.
    let (mut player, _state) = songs_player_with_selection(1);
    assert_no_task(update(&mut player, Message::AddToListSelectionDown));
    assert_no_task(update(&mut player, Message::AddToListSelectionUp));
    assert_eq!(player.add_to_list_selected, None);
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);

    // The panel open with no saved list stored.
    let (mut player, _state) = test_player();
    player.add_to_list_open = true;
    assert_no_task(update(&mut player, Message::AddToListSelectionDown));
    assert_no_task(update(&mut player, Message::AddToListSelectionUp));
    assert_eq!(player.add_to_list_selected, None);
    assert_eq!(player.add_to_list_name, "");
    assert_eq!(player.add_to_list_note, None);
}

// A highlight index past the stored lists' count — a stale one a differently
// shaped set left behind — re-clamps against the current count, so a move
// never names a missing row.
#[test]
fn a_stale_highlight_index_never_names_a_missing_row() {
    let (mut player, _state) = open_panel_for_pick_navigation();
    player.add_to_list_selected = Some(9);
    let _ = update(&mut player, Message::AddToListSelectionDown);
    assert_eq!(player.add_to_list_selected, Some(2));
    assert_eq!(player.add_to_list_name, "Evening");
    let _ = update(&mut player, Message::AddToListSelectionUp);
    assert_eq!(player.add_to_list_selected, Some(1));
    assert_eq!(player.add_to_list_name, "Mid");
}

// A pick move never appends: after Down fills the box, one Enter appends the
// captured songs exactly once — one copy, not two — and closes the panel.
#[test]
fn enter_after_a_pick_appends_the_captured_songs_exactly_once() {
    let (mut player, _state) = open_panel_for_pick_navigation();
    let captured = player.add_to_list_songs.clone();
    let original = player.saved_playlists[0].song_ids.clone();

    let _ = update(&mut player, Message::AddToListSelectionDown);
    assert_eq!(player.add_to_list_name, "Commute");

    let _ = update(&mut player, Message::AddToListSubmitted);

    assert!(!player.add_to_list_open, "the append closes the panel");
    let appended = player.saved_playlists[0].song_ids.clone();
    assert_eq!(
        appended.len(),
        original.len() + 1,
        "exactly one copy, not two"
    );
    let expected: Vec<String> = original.into_iter().chain(captured).collect();
    assert_eq!(
        appended, expected,
        "the target must gain exactly one copy of each captured id"
    );
    assert_eq!(
        player.saved_playlists[1].song_ids,
        ["song-c"],
        "another list changed"
    );
}

// A submit leaves the pick highlight alone, refused or successful: only a
// keystroke, a close, or a re-open clears it. The refused case drives a
// colon-bearing name a pick itself could not carry, set directly, because
// typing a name clears the highlight the refusal must leave in place.
#[test]
fn a_refused_submit_leaves_the_pick_highlight_alone() {
    let (mut player, _state) = open_panel_for_pick_navigation();
    player.add_to_list_selected = Some(0);
    player.add_to_list_name = "Com:mute".to_string();

    let _ = update(&mut player, Message::AddToListSubmitted);

    assert!(player.add_to_list_open, "the refusal keeps the panel open");
    assert!(
        player.add_to_list_note.is_some(),
        "the refusal stores its note"
    );
    assert_eq!(
        player.add_to_list_selected,
        Some(0),
        "the refusal leaves the highlight"
    );
}
