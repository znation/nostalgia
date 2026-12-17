use super::*;

/// A player showing 25 numbered songs with `current` playing.
fn player_jumping_from(current: &str) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.songs.items = numbered_songs(25);
    state.blocking_lock().current_track = Some(current.to_string());
    (player, state)
}

#[test]
fn jump_forward_selects_ten_songs_on() {
    let (mut player, _state) = player_jumping_from("song-3");
    let task = update(&mut player, Message::JumpTracksForward);
    assert_track_selected(task, 0, 13);
}

#[test]
fn jump_back_selects_ten_songs_back() {
    let (mut player, _state) = player_jumping_from("song-15");
    let task = update(&mut player, Message::JumpTracksBack);
    assert_track_selected(task, 0, 5);
}

#[test]
fn jumps_clamp_at_the_list_ends() {
    let (mut player, _state) = player_jumping_from("song-20");
    assert_track_selected(update(&mut player, Message::JumpTracksForward), 0, 24);
    let (mut player, _state) = player_jumping_from("song-4");
    assert_track_selected(update(&mut player, Message::JumpTracksBack), 0, 0);
}

#[test]
fn jumps_ignore_shuffle_and_repeat() {
    let (mut player, state) = player_jumping_from("song-3");
    {
        let mut state = state.blocking_lock();
        state.shuffle = true;
        state.repeat = true;
    }
    assert_track_selected(update(&mut player, Message::JumpTracksForward), 0, 13);
    assert_track_selected(update(&mut player, Message::JumpTracksBack), 0, 0);
}

#[test]
fn jumps_with_no_songs_loaded_do_nothing() {
    let (mut player, _state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::JumpTracksBack);
    assert_message_schedules_no_work(&mut player, Message::JumpTracksForward);
}

// The remote ten-song commands carry the same messages as keypad 1 and 3, so
// ForwardTen lands ten rows on from the current song and BackTen ten rows back,
// and both schedule nothing with no song list.
#[test]
fn remote_ten_song_jumps_jump_like_the_keypad_ones() {
    let (mut player, _state) = player_jumping_from("song-3");
    assert_track_selected(
        update(
            &mut player,
            crate::ipc::Command::ForwardTen
                .message()
                .expect("action commands map to a player message"),
        ),
        0,
        13,
    );

    let (mut player, _state) = player_jumping_from("song-15");
    assert_track_selected(
        update(
            &mut player,
            crate::ipc::Command::BackTen
                .message()
                .expect("action commands map to a player message"),
        ),
        0,
        5,
    );

    let (mut player, _state) = test_player();
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::BackTen
            .message()
            .expect("action commands map to a player message"),
    );
    assert_message_schedules_no_work(
        &mut player,
        crate::ipc::Command::ForwardTen
            .message()
            .expect("action commands map to a player message"),
    );
}

// The keypad 1/3 jump follows the landed row the way Next does: it reveals it,
// scrolling only as far as needed. From song-15 back to index 5 with a two-row
// viewport showing rows 3 and 4, the landed row sits below the viewport, so the
// list scrolls to the row's bottom edge minus the viewport (`PAD + 5.0 * ROW +
// ROW - 2.0 * ROW`); snapping the row to the top would land at `PAD + 5.0 * ROW`,
// an offset further down. A jump inside a tall viewport scrolls nothing.
#[test]
fn a_ten_song_jump_reveals_the_landed_row() {
    const ROW: f32 = views::BROWSE_ROW_HEIGHT;
    const PAD: f32 = views::BROWSE_LIST_PADDING;
    const VIEWPORT: f32 = 2.0 * ROW;

    let (mut player, _state) = player_jumping_from("song-15");
    player.current_view = CurrentView::Songs;

    futures::executor::block_on(assert_task_reveals_browse_row(
        update(&mut player, Message::JumpTracksBack),
        "ten-song jump back",
        VIEWPORT,
        PAD + 3.0 * ROW,
        PAD + 5.0 * ROW + ROW - VIEWPORT,
    ));

    let (mut player, _state) = player_jumping_from("song-15");
    player.current_view = CurrentView::Songs;
    let effects = futures::executor::block_on(browse_scroll_effects_at(
        update(&mut player, Message::JumpTracksBack),
        "ten-song jump within the viewport",
        100.0 * ROW,
        0.0,
    ));
    assert!(!effects.any());
}

#[test]
fn jumps_in_all_songs_use_the_flat_list() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(second_album_songs()));
    let _ = update(&mut player, Message::AllSongsLoaded(numbered_songs(25)));
    player.current_view = CurrentView::AllSongs;
    state.blocking_lock().current_track = Some("song-2".to_string());

    assert_track_selected(update(&mut player, Message::JumpTracksForward), 1, 12);
}

fn options_position(row: OptionsRow) -> usize {
    OptionsRow::ALL
        .iter()
        .position(|r| std::mem::discriminant(r) == std::mem::discriminant(&row))
        .expect("row is listed in OptionsRow::ALL")
}

// The ten-song rows run the keypad jumps, by mouse and by keyboard, and with
// no song list they only close the menu.
#[test]
fn options_ten_song_rows_jump_like_the_keypad() {
    for (row, expected) in [
        (OptionsRow::JumpTracksBack, 5),
        (OptionsRow::JumpTracksForward, 24),
    ] {
        for by_keyboard in [false, true] {
            let (mut player, _state) = player_jumping_from("song-15");
            player.options_visible = true;
            let task = if by_keyboard {
                player.options_selected = options_position(row);
                update(&mut player, Message::OptionsActivate)
            } else {
                update(&mut player, row.message())
            };
            assert!(!player.options_visible, "menu must close ({row:?})");
            assert_track_selected(task, 0, expected);

            let (mut player, _state) = test_player();
            player.options_visible = true;
            let task = update(&mut player, row.message());
            assert!(!player.options_visible, "menu must close empty ({row:?})");
            assert_no_task(task);
        }
    }
}

// The edge-jump rows run the Ctrl+Z / Ctrl+B jumps, by mouse and by keyboard,
// and with no song list they only close the menu.
#[test]
fn options_start_and_end_of_list_rows_jump_like_the_keys() {
    for (row, expected) in [(OptionsRow::StartOfList, 0), (OptionsRow::EndOfList, 24)] {
        for by_keyboard in [false, true] {
            let (mut player, _state) = player_jumping_from("song-15");
            player.options_visible = true;
            let task = if by_keyboard {
                player.options_selected = options_position(row);
                update(&mut player, Message::OptionsActivate)
            } else {
                update(&mut player, row.message())
            };
            assert!(!player.options_visible, "menu must close ({row:?})");
            assert_track_selected(task, 0, expected);

            let (mut player, _state) = test_player();
            player.options_visible = true;
            let task = update(&mut player, row.message());
            assert!(!player.options_visible, "menu must close empty ({row:?})");
            assert_no_task(task);
        }
    }
}

// Give a Jump panel its prerequisite: the time row needs a playback duration
// on the loaded track, the file row needs the song list its view reads.
// `available: false` leaves the fresh player untouched, so the panel reports
// itself unavailable there.
fn prepare_jump_source(player: &mut WinampPlayer, is_time: bool, available: bool) {
    if !available {
        return;
    }
    if is_time {
        player.playback_duration = Some(Duration::from_secs(90));
        return;
    }
    let _ = update(player, Message::SongsLoaded(stepping_songs()));
    player.current_view = CurrentView::Songs;
}

// The Jump rows close the menu and open their panel when it is available, by
// mouse and by keyboard; when it is not, they only close the menu.
#[test]
fn options_jump_rows_open_their_panels_or_just_close() {
    for (row, is_time) in [(OptionsRow::JumpTime, true), (OptionsRow::JumpFile, false)] {
        let position = options_position(row);
        for by_keyboard in [false, true] {
            for available in [true, false] {
                let (mut player, _state) = test_player();
                prepare_jump_source(&mut player, is_time, available);
                player.options_visible = true;
                let _ = if by_keyboard {
                    player.options_selected = position;
                    update(&mut player, Message::OptionsActivate)
                } else {
                    update(&mut player, row.message())
                };
                let context =
                    format!("time: {is_time}, keyboard: {by_keyboard}, available: {available}");
                assert!(!player.options_visible, "menu must close ({context})");
                assert_eq!(
                    player.jump_time_visible,
                    is_time && available,
                    "jump time flag ({context})"
                );
                assert_eq!(
                    player.jump_file_visible,
                    !is_time && available,
                    "jump file flag ({context})"
                );
            }
        }
    }
}
