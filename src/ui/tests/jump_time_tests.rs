//! Ctrl+J's Jump to time panel: opening, closing, and seeking from it.

use super::window_tests::make_current_track_known;
use super::*;

fn player_with_duration() -> WinampPlayer {
    let (mut player, _state) = test_player();
    player.playback_duration = Some(Duration::from_secs(30));
    player
}

fn submit(player: &mut WinampPlayer, query: &str) {
    let _ = update(player, Message::JumpTimeChanged(query.to_string()));
    let _ = update(player, Message::JumpTimeSubmitted);
}

#[test]
fn toggle_opens_with_an_empty_query_and_closes_again() {
    let mut player = player_with_duration();
    player.jump_time_query = "stale".to_string();

    assert_message_schedules_work(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible);
    assert!(player.jump_time_query.is_empty());

    assert_message_schedules_no_work(&mut player, Message::ToggleJumpTime);
    assert!(!player.jump_time_visible);
}

#[test]
fn toggle_opens_holding_the_current_position() {
    let mut player = player_with_duration();
    player.playback_position = Some(Duration::from_secs(95));

    assert_message_schedules_work(&mut player, Message::ToggleJumpTime);
    assert_eq!(player.jump_time_query, "1:35");
}

#[test]
fn toggle_opens_holding_zero_at_the_start() {
    let mut player = player_with_duration();
    player.playback_position = Some(Duration::ZERO);

    let _ = update(&mut player, Message::ToggleJumpTime);
    assert_eq!(player.jump_time_query, "0:00");
}

#[test]
fn submitting_the_prefilled_query_seeks_to_the_current_position() {
    let mut player = player_with_duration();
    player.playback_position = Some(Duration::from_secs(12));
    let _ = update(&mut player, Message::ToggleJumpTime);
    let epoch = player.position_epoch;

    let _ = update(&mut player, Message::JumpTimeSubmitted);

    assert_eq!(player.playback_position, Some(Duration::from_secs(12)));
    assert_eq!(player.position_epoch, epoch.wrapping_add(1));
    assert!(!player.jump_time_visible);
}

#[test]
fn toggle_needs_a_known_preview_length() {
    let (mut player, _state) = test_player();
    assert_message_schedules_no_work(&mut player, Message::ToggleJumpTime);
    assert!(!player.jump_time_visible);
}

#[test]
fn submit_seeks_records_the_position_and_closes() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);
    let epoch = player.position_epoch;

    submit(&mut player, "0:12");

    assert_eq!(player.playback_position, Some(Duration::from_secs(12)));
    assert_eq!(player.position_epoch, epoch.wrapping_add(1));
    assert!(!player.jump_time_visible);
}

#[test]
fn submit_clamps_to_the_preview_length() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);

    submit(&mut player, "5:00");

    assert_eq!(player.playback_position, Some(Duration::from_secs(30)));
}

#[test]
fn submit_of_an_unparsable_query_keeps_the_panel_open() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);
    let epoch = player.position_epoch;

    submit(&mut player, "abc");

    assert!(player.jump_time_visible);
    assert_eq!(player.jump_time_query, "abc");
    assert_eq!(player.playback_position, None);
    assert_eq!(player.position_epoch, epoch);
}

// A rejected query names what to type, so the panel is not silently inert.
#[test]
fn an_unparsable_query_shows_the_time_format_note() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);

    submit(&mut player, "1:2x");

    assert_eq!(player.jump_time_note, Some(views::JUMP_TIME_BAD_TIME_NOTE));
    assert!(player.jump_time_visible);
}

// A panel opened with no known position starts empty, so an immediate Enter
// is refused as an empty box rather than as a malformed time.
#[test]
fn an_empty_box_shows_the_type_a_time_note() {
    let (mut player, _state) = test_player();
    player.playback_duration = Some(Duration::from_secs(30));
    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_query.is_empty());

    let _ = update(&mut player, Message::JumpTimeSubmitted);

    assert_eq!(player.jump_time_note, Some(views::JUMP_TIME_EMPTY_NOTE));
    assert!(player.jump_time_visible);
    assert_eq!(player.playback_position, None);
}

// Retyping clears the note, as the naming panels do, so it cannot outlive the
// query it describes.
#[test]
fn typing_clears_the_refused_seek_note() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);
    submit(&mut player, "abc");
    assert!(player.jump_time_note.is_some());

    let _ = update(&mut player, Message::JumpTimeChanged("0:05".to_string()));

    assert_eq!(player.jump_time_note, None);
}

// A successful seek closes the panel and drops the note, so reopening shows a
// clean panel rather than the previous refusal.
#[test]
fn a_successful_seek_clears_the_note_and_reopening_shows_none() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);
    submit(&mut player, "abc");
    assert_eq!(player.jump_time_note, Some(views::JUMP_TIME_BAD_TIME_NOTE));

    submit(&mut player, "0:05");

    assert_eq!(player.jump_time_note, None);
    assert!(!player.jump_time_visible);

    let _ = update(&mut player, Message::ToggleJumpTime);
    assert_eq!(player.jump_time_note, None);
}

#[test]
fn submit_with_the_panel_closed_seeks_nothing() {
    let mut player = player_with_duration();
    submit(&mut player, "0:12");
    assert_eq!(player.playback_position, None);
}

#[test]
fn jump_time_and_the_other_panels_close_each_other() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    player.playback_duration = Some(Duration::from_secs(30));

    let _ = update(&mut player, Message::ToggleAbout);
    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible && !player.about_visible);

    let _ = update(&mut player, Message::ToggleAbout);
    assert!(player.about_visible && !player.jump_time_visible);

    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible && !player.about_visible);
    let _ = update(&mut player, Message::ToggleFileInfo);
    assert!(player.file_info_visible && !player.jump_time_visible);

    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible && !player.file_info_visible);
}

#[test]
fn toggle_while_shaded_restores_the_window_first() {
    let (mut player, _state) = player_with_window_id();
    player.playback_duration = Some(Duration::from_secs(30));
    shade_with_known_size(&mut player);

    assert_message_schedules_work(&mut player, Message::ToggleJumpTime);

    assert!(!player.shaded);
    assert!(player.jump_time_visible);
}

#[test]
fn stop_closes_the_panel_whose_preview_length_it_clears() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible);

    let _ = update(&mut player, Message::Stop);

    assert!(player.playback_duration.is_none());
    assert!(!player.jump_time_visible);
}

#[test]
fn a_duration_reply_without_a_length_closes_the_panel() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible);

    // A reply the freshness guard rejects leaves the length and the panel
    // alone, so a poll issued before the panel opened cannot close it.
    let epoch = player.position_epoch;
    let _ = update(
        &mut player,
        Message::PlaybackDuration {
            epoch: epoch.wrapping_add(1),
            duration: None,
        },
    );
    assert_eq!(player.playback_duration, Some(Duration::from_secs(30)));
    assert!(player.jump_time_visible);

    player.pending_position_transitions = 1;
    let _ = update(
        &mut player,
        Message::PlaybackDuration {
            epoch,
            duration: None,
        },
    );
    assert_eq!(player.playback_duration, Some(Duration::from_secs(30)));
    assert!(player.jump_time_visible);

    player.pending_position_transitions = 0;
    let _ = update(
        &mut player,
        Message::PlaybackDuration {
            epoch,
            duration: None,
        },
    );

    assert!(player.playback_duration.is_none());
    assert!(!player.jump_time_visible);
}

#[test]
fn selecting_a_track_closes_the_panel_whose_preview_length_it_clears() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.playback_duration = Some(Duration::from_secs(30));
    let _ = update(&mut player, Message::ToggleJumpTime);
    assert!(player.jump_time_visible);

    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });

    assert!(player.playback_duration.is_none());
    assert!(!player.jump_time_visible);
}

// The root view draws the note the submit handler stored after a refused
// seek, under the time box and above the buttons, and a just-opened panel
// (no stored note) draws none. Driving the real handler and root view pins
// the overlay's pass-through of the note, not just `view_jump_time_overlay`.
#[test]
fn the_root_view_draws_the_stored_refused_seek_note_under_the_box() {
    let mut player = player_with_duration();
    let _ = update(&mut player, Message::ToggleJumpTime);

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts
            .iter()
            .any(|text| text.contains("Type a time") || text.contains("Use a time")),
        "a fresh panel must draw no note: {texts:?}"
    );

    submit(&mut player, "1:2x");

    let note = "Use a time like 95 or 1:35";
    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&note),
        "the panel must draw its refusal note: {texts:?}"
    );
    let note_bounds = capture.find(note);
    let length_bounds = capture.find("Track length: 0:30");
    let jump_bounds = capture.find("Jump");
    assert!(
        note_bounds.y >= length_bounds.y + length_bounds.height
            && jump_bounds.y >= note_bounds.y + note_bounds.height,
        "the note must sit under the box and above the buttons: \
         {note_bounds:?} {length_bounds:?} {jump_bounds:?}"
    );
}

// The root view draws the panel only while a preview length is known and the
// window is not shaded; flags set directly isolate the overlay choice.
#[test]
fn the_root_view_draws_the_panel_with_the_track_length() {
    let mut player = player_with_duration();
    player.jump_time_visible = true;

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"JUMP TO TIME"), "{texts:?}");
    assert!(texts.contains(&"Track length: 0:30"), "{texts:?}");
}

#[test]
fn the_root_view_draws_no_panel_without_a_length_or_while_shaded() {
    let mut player = player_with_duration();
    player.jump_time_visible = true;
    player.shaded = true;
    let capture = captured_root_view_text_bounds(&player);
    assert!(!capture.texts().any(|t| t == "JUMP TO TIME"));

    player.shaded = false;
    player.playback_duration = None;
    let capture = captured_root_view_text_bounds(&player);
    assert!(!capture.texts().any(|t| t == "JUMP TO TIME"));
}

#[test]
fn the_root_view_draws_file_info_ahead_of_the_jump_time_panel() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    player.playback_duration = Some(Duration::from_secs(30));
    player.file_info_visible = true;
    player.jump_time_visible = true;

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"FILE INFO"), "{texts:?}");
    assert!(!texts.contains(&"JUMP TO TIME"), "{texts:?}");
}
