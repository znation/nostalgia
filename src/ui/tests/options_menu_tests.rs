//! Options-menu behavior driven through `update`.
//! Covers each menu row applying its toggle, keyboard selection and activation,
//! panel exclusion, and right-press on the player chrome to open the menu.

use super::window_tests::make_current_track_known;
use super::*;

// The Stop after current row arms the one-shot and closes the menu; choosing
// it again (here by keyboard) disarms it.
#[test]
fn options_stop_after_current_toggles_the_flag_and_closes_the_panel() {
    let (mut player, _state) = test_player();
    player.options_visible = true;
    let _ = update(
        &mut player,
        Message::OptionsChoice(OptionsChoice::StopAfterCurrent),
    );
    assert!(player.stop_after_current);
    assert!(!player.options_visible);

    player.options_visible = true;
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::StopAfterCurrent))
        .unwrap();
    let _ = update(&mut player, Message::OptionsActivate);
    assert!(!player.stop_after_current);
    assert!(!player.options_visible);
}

// The Manual playlist advance row flips the shared AppState flag and closes
// the menu; activating it by keyboard flips it back.
#[test]
fn options_manual_advance_toggles_the_flag_and_closes_the_panel() {
    let (mut player, state) = test_player();
    player.options_visible = true;
    let _ = update(
        &mut player,
        Message::OptionsChoice(OptionsChoice::ManualAdvance),
    );
    assert!(state.blocking_lock().manual_advance);
    assert!(!player.options_visible);

    player.options_visible = true;
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::ManualAdvance))
        .unwrap();
    let _ = update(&mut player, Message::OptionsActivate);
    assert!(!state.blocking_lock().manual_advance);
    assert!(!player.options_visible);
}

// The Repeat and Shuffle rows flip only their shared AppState flag and close
// the menu; activating each by keyboard flips it back.
#[test]
fn options_repeat_and_shuffle_toggle_shared_state_and_close_the_panel() {
    for choice in [OptionsChoice::Repeat, OptionsChoice::Shuffle] {
        let is_repeat = matches!(choice, OptionsChoice::Repeat);
        let (mut player, state) = test_player();
        let flags = || {
            let state = state.blocking_lock();
            (state.repeat, state.shuffle)
        };
        let before = flags();
        player.options_visible = true;
        let _ = update(&mut player, Message::OptionsChoice(choice));
        let expected = if is_repeat {
            (!before.0, before.1)
        } else {
            (before.0, !before.1)
        };
        assert_eq!(flags(), expected, "{choice:?} must flip only its own flag");
        assert!(!player.options_visible);

        player.options_visible = true;
        player.options_selected = OptionsRow::ALL
            .iter()
            .position(|row| {
                matches!(
                    (row, is_repeat),
                    (OptionsRow::Repeat, true) | (OptionsRow::Shuffle, false)
                )
            })
            .unwrap();
        let _ = update(&mut player, Message::OptionsActivate);
        assert_eq!(flags(), before, "{choice:?} by keyboard must flip it back");
        assert!(!player.options_visible);
    }
}

// Each options-menu row flips exactly the flag its existing toggle owns, then
// closes the menu. Everything else, including playback, stays put.
#[test]
fn options_choice_applies_each_toggle_and_closes_the_panel() {
    for (index, choice) in [
        OptionsChoice::AlwaysOnTop,
        OptionsChoice::TimeDisplay,
        OptionsChoice::Autoscroll,
        OptionsChoice::Visualizer,
        OptionsChoice::VisualizationWindow,
        OptionsChoice::PlaylistWindow,
        OptionsChoice::EqualizerPanel,
        OptionsChoice::LibraryPanel,
    ]
    .into_iter()
    .enumerate()
    {
        for keyboard in [false, true] {
            let (mut player, state) = test_player();
            player.options_visible = true;
            let before = {
                let state = state.blocking_lock();
                (
                    player.always_on_top,
                    player.time_display,
                    player.visualizer_visible,
                    player.marquee_autoscroll,
                    player.eq_panel_visible,
                    player.library_panel_visible,
                    state.transport_mode(),
                    state.current_track.clone(),
                )
            };

            player.options_selected = index;
            let _ = update(
                &mut player,
                if keyboard {
                    Message::OptionsActivate
                } else {
                    Message::OptionsChoice(choice)
                },
            );

            let (
                always_on_top,
                time_display,
                visualizer_visible,
                marquee_autoscroll,
                eq_panel_visible,
                library_panel_visible,
            ) = (
                player.always_on_top,
                player.time_display,
                player.visualizer_visible,
                player.marquee_autoscroll,
                player.eq_panel_visible,
                player.library_panel_visible,
            );
            assert!(!player.options_visible, "{choice:?} must close the menu");
            let expected = match choice {
                OptionsChoice::AlwaysOnTop => {
                    (!before.0, before.1, before.2, before.3, before.4, before.5)
                }
                OptionsChoice::TimeDisplay => (
                    before.0,
                    before.1.toggled(),
                    before.2,
                    before.3,
                    before.4,
                    before.5,
                ),
                OptionsChoice::Autoscroll => {
                    (before.0, before.1, before.2, !before.3, before.4, before.5)
                }
                OptionsChoice::Visualizer => {
                    (before.0, before.1, !before.2, before.3, before.4, before.5)
                }
                // The window ids are not part of this flag snapshot; the
                // dedicated tests cover the open/close, so only the other
                // flags staying put is asserted here.
                OptionsChoice::VisualizationWindow | OptionsChoice::PlaylistWindow => {
                    (before.0, before.1, before.2, before.3, before.4, before.5)
                }
                OptionsChoice::EqualizerPanel => {
                    (before.0, before.1, before.2, before.3, !before.4, before.5)
                }
                OptionsChoice::LibraryPanel => {
                    (before.0, before.1, before.2, before.3, before.4, !before.5)
                }
                OptionsChoice::FadeOutAndStop => {
                    unreachable!(
                        "covered by options_stop_with_fadeout_row_fades_or_stops_and_closes"
                    )
                }
                OptionsChoice::StopAfterCurrent => {
                    unreachable!(
                        "covered by options_stop_after_current_toggles_the_flag_and_closes_the_panel"
                    )
                }
                OptionsChoice::Repeat | OptionsChoice::Shuffle => {
                    unreachable!(
                        "covered by options_repeat_and_shuffle_toggle_shared_state_and_close_the_panel"
                    )
                }
                OptionsChoice::ManualAdvance => {
                    unreachable!(
                        "covered by options_manual_advance_toggles_the_flag_and_closes_the_panel"
                    )
                }
                OptionsChoice::JumpTracksBack | OptionsChoice::JumpTracksForward => {
                    unreachable!("covered by options_ten_song_rows_jump_like_the_keypad")
                }
                OptionsChoice::SeekBackward | OptionsChoice::SeekForward => {
                    unreachable!(
                        "covered by options_back_and_fwd_seconds_rows_seek_like_the_arrows"
                    )
                }
                OptionsChoice::StartOfList | OptionsChoice::EndOfList => {
                    unreachable!("covered by options_start_and_end_of_list_rows_jump_like_the_keys")
                }
                OptionsChoice::JumpTime | OptionsChoice::JumpFile => {
                    unreachable!("covered by options_jump_rows_open_their_panels_or_just_close")
                }
                OptionsChoice::FileInfo => {
                    unreachable!("covered by options_file_info_row_opens_the_panel_or_just_closes")
                }
                OptionsChoice::AddToList => {
                    unreachable!(
                        "covered by options_add_to_list_opens_the_panel_for_the_current_track"
                    )
                }
            };
            assert_eq!(
                (
                    always_on_top,
                    time_display,
                    visualizer_visible,
                    marquee_autoscroll,
                    eq_panel_visible,
                    library_panel_visible,
                ),
                expected,
                "{choice:?} must flip only its own flag and leave the others alone"
            );
            let after = {
                let state = state.blocking_lock();
                (state.transport_mode(), state.current_track.clone())
            };
            assert_eq!(
                after,
                (before.6, before.7),
                "{choice:?} must leave playback alone"
            );
        }
    }
}

// The visualization row opens the separate window through the shared toggle
// message, closes the menu, and a second press closes the window again.
#[test]
fn options_visualization_window_row_opens_and_closes_the_window() {
    let (mut player, _state) = test_player();
    player.options_visible = true;
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::VisualizationWindow))
        .expect("the visualization window row is in the menu");

    assert_message_schedules_work(&mut player, Message::OptionsActivate);
    assert!(!player.options_visible);
    let id = player
        .visualization_window
        .expect("choosing the row must open the window and store its id");

    assert_message_schedules_work(&mut player, Message::ToggleVisualizationWindow);
    assert_eq!(player.visualization_window, None);
    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.visualization_window, None);
}

// The playlist row opens the separate editor through the same shared toggle
// as the PL button and Alt+E, closes the menu, and a second press closes it.
#[test]
fn options_playlist_window_row_opens_and_closes_the_window() {
    let (mut player, _state) = test_player();
    player.options_visible = true;
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::PlaylistWindow))
        .expect("the playlist window row is in the menu");

    assert_message_schedules_work(&mut player, Message::OptionsActivate);
    assert!(!player.options_visible);
    let id = player
        .playlist_window
        .expect("choosing the row must open the window and store its id");
    assert!(player.playlist_window_visible);

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(!player.playlist_window_visible);
    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert_eq!(player.playlist_window, None);
    assert!(!player.playlist_window_visible);
}

// The options row's Shown/Hidden label follows the same pressed-state flag as
// the PL button, not the stored window id: a close keeps the id until
// `WindowClosed` confirms it, and during that interval the shared toggle
// reopens a fresh window, so the row must already read Hidden.
#[test]
fn options_playlist_row_hides_the_window_during_the_close_confirmation() {
    let (mut player, _state) = test_player();
    assert!(!screen::options_state(&player).playlist_window_visible);

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert!(screen::options_state(&player).playlist_window_visible);
    let id = player
        .playlist_window
        .expect("opening must store the window id at once");

    assert_message_schedules_work(&mut player, Message::TogglePlaylistWindow);
    assert_eq!(
        player.playlist_window,
        Some(id),
        "the closed id stays stored until WindowClosed confirms the close"
    );
    assert!(
        !screen::options_state(&player).playlist_window_visible,
        "the row must not show as open a window the toggle would reopen"
    );

    assert_message_schedules_no_work(&mut player, Message::WindowClosed(id));
    assert!(!screen::options_state(&player).playlist_window_visible);
}

#[test]
fn options_keyboard_selection_clamps_and_activates_each_row() {
    let (mut player, _state) = test_player();
    player.options_selected = 3;
    for message in [
        Message::OptionsSelectionUp,
        Message::OptionsSelectionDown,
        Message::OptionsActivate,
    ] {
        let _ = update(&mut player, message);
        assert_eq!(player.options_selected, 3);
        assert!(!player.options_visible);
        assert!(!player.about_visible);
    }
    let _ = update(&mut player, Message::ToggleOptions);
    assert_eq!(player.options_selected, 0);
    let _ = update(&mut player, Message::OptionsSelectionUp);
    assert_eq!(player.options_selected, 0);
    for index in 1..OptionsRow::ALL.len() {
        let _ = update(&mut player, Message::OptionsSelectionDown);
        assert_eq!(player.options_selected, index);
    }
    let _ = update(&mut player, Message::OptionsSelectionDown);
    assert_eq!(player.options_selected, OptionsRow::ALL.len() - 1);
    let _ = update(&mut player, Message::OptionsActivate);
    assert!(!player.options_visible);
    assert!(!player.about_visible);
    let _ = update(&mut player, Message::ToggleOptions);
    assert_eq!(player.options_selected, 0);
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::About))
        .unwrap();
    let _ = update(&mut player, Message::OptionsActivate);
    assert!(player.about_visible);
    assert!(!player.options_visible);
}

// The Play URL row's message is not an `OptionsChoice`, so keyboard activation
// must still dispatch it: Enter opens the panel and closes the menu.
#[test]
fn options_activate_on_play_url_opens_the_panel_and_closes_the_menu() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleOptions);
    assert!(player.options_visible);
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::PlayUrl))
        .unwrap();

    let _ = update(&mut player, Message::OptionsActivate);
    assert!(player.play_url_open);
    assert!(!player.options_visible);
}

/// A transient panel's visibility getter: reads the flag its toggle flips.
type PanelVisibility = fn(&WinampPlayer) -> bool;

/// The four transient panels the options menu excludes, as (toggle message,
/// visibility getter) pairs. Both the exclusion test and the backdrop test
/// below walk this set, so a panel added here is covered by both.
fn transient_panels_excluded_by_options() -> [(Message, PanelVisibility); 4] {
    [
        (Message::ToggleAbout, |player: &WinampPlayer| {
            player.about_visible
        }),
        (Message::ToggleFileInfo, |player| player.file_info_visible),
        (Message::ToggleJumpTime, |player| player.jump_time_visible),
        (Message::ToggleJumpFile, |player| player.jump_file_visible),
    ]
}

// The options menu is transient like the other panels: opening it closes each
// of them, opening any of them closes it, and with nothing shaded a toggle
// schedules no work.
#[test]
fn toggle_options_opens_and_closes_and_excludes_each_other_panel() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    make_current_track_known(&mut player, &state);
    player.playback_duration = Some(Duration::from_secs(210));

    assert_message_schedules_no_work(&mut player, Message::ToggleOptions);
    assert!(player.options_visible);
    assert_message_schedules_no_work(&mut player, Message::ToggleOptions);
    assert!(!player.options_visible);

    for (toggle, is_open) in transient_panels_excluded_by_options() {
        let _ = update(&mut player, Message::EscapePressed);
        let _ = update(&mut player, Message::ToggleOptions);
        assert!(player.options_visible);
        let _ = update(&mut player, toggle.clone());
        assert!(
            !player.options_visible,
            "opening {toggle:?} must close the options menu"
        );
        assert!(is_open(&player), "opening {toggle:?} must open its panel");

        let _ = update(&mut player, Message::EscapePressed);
        let _ = update(&mut player, toggle);
        assert!(is_open(&player));
        assert_message_schedules_no_work(&mut player, Message::ToggleOptions);
        assert!(
            player.options_visible && !is_open(&player),
            "opening the options menu must close the other panel"
        );
    }
}

fn toggle_options_count(messages: &[Message]) -> usize {
    messages
        .iter()
        .filter(|message| matches!(message, Message::ToggleOptions))
        .count()
}

#[test]
fn right_press_on_the_player_panels_toggles_options() {
    let (player, _state) = test_player();
    for id in [views::SEEK_STRIP_ID, views::BALANCE_SLIDER_ID] {
        let bounds = captured_root_view_container(&player, id)
            .unwrap_or_else(|| panic!("{id} must be laid out"));
        let messages = root_right_press_messages(&player, bounds);
        assert_eq!(messages.len(), 1, "{id}: {messages:?}");
        assert_eq!(toggle_options_count(&messages), 1, "{id}");
    }
}

#[test]
fn right_press_on_the_library_does_not_toggle_options() {
    let (player, _state) = test_player();
    let footer = captured_root_view_container(&player, views::MINI_VOLUME_ID)
        .expect("the library footer's volume slider must be laid out");
    // The footer slider itself, and a spot above it inside the browse list.
    let list = iced::Rectangle {
        y: footer.y - 40.0,
        ..footer
    };
    let balance = captured_root_view_container(&player, views::BALANCE_SLIDER_ID)
        .expect("the balance slider must be laid out");
    assert!(
        list.y > balance.y + balance.height,
        "the spot must sit in the library"
    );
    for bounds in [footer, list] {
        let messages = root_right_press_messages(&player, bounds);
        assert_eq!(
            toggle_options_count(&messages),
            0,
            "{bounds:?}: {messages:?}"
        );
    }
}

// While any transient panel is open, the modal backdrop swallows left
// presses but not right-presses, so the base must not carry the options
// right-press at all: a right-press behind the panel opens nothing and the
// panel stays up.
#[test]
fn right_press_behind_an_open_panel_does_not_open_options() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
    make_current_track_known(&mut player, &state);
    player.playback_duration = Some(Duration::from_secs(210));

    for (toggle, is_open) in transient_panels_excluded_by_options() {
        let _ = update(&mut player, Message::EscapePressed);
        let _ = update(&mut player, toggle.clone());
        assert!(is_open(&player), "{toggle:?} must open its panel");
        let bounds = captured_root_view_container(&player, views::SEEK_STRIP_ID)
            .expect("the seek strip must be laid out");
        let messages = root_right_press_messages(&player, bounds);
        assert!(
            messages.is_empty(),
            "a right-press behind {toggle:?} must publish nothing: {messages:?}"
        );
        assert!(is_open(&player));
    }
}

#[test]
fn right_press_on_the_shade_strip_toggles_options() {
    let (mut player, _state) = player_with_window_id();
    shade_with_known_size(&mut player);
    let bounds = captured_root_view_container(&player, views::MINI_VOLUME_ID)
        .expect("the shade strip's volume slider must be laid out");
    let messages = root_right_press_messages(&player, bounds);
    assert_eq!(toggle_options_count(&messages), 1, "{messages:?}");

    assert_message_schedules_work(&mut player, Message::ToggleOptions);
    assert!(player.options_visible);
    assert!(!player.shaded);
}

// A panel opened before the window is rolled up keeps its flag, but shade mode
// never draws it. The shade strip therefore keeps the options right-press even
// then; guarding it like the normal base would leave a rolled-up window unable
// to open the menu until the hidden flag cleared.
#[test]
fn right_press_on_the_shade_strip_opens_options_with_a_panel_flag_left_set() {
    let (mut player, state) = player_with_window_id();
    make_current_track_known(&mut player, &state);
    let _ = update(&mut player, Message::ToggleFileInfo);
    assert!(player.file_info_visible);
    shade_with_known_size(&mut player);

    let bounds = captured_root_view_container(&player, views::MINI_VOLUME_ID)
        .expect("the shade strip's volume slider must be laid out");
    let messages = root_right_press_messages(&player, bounds);
    assert_eq!(toggle_options_count(&messages), 1, "{messages:?}");

    assert_message_schedules_work(&mut player, Message::ToggleOptions);
    assert!(player.options_visible);
    assert!(!player.shaded);
    assert!(!player.file_info_visible);
}
