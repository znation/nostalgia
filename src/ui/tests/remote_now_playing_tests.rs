//! The remote-control `now-playing` query handler: the one reply line for
//! each transport state, the label and time sources the Now Playing bar uses,
//! the terminal escaping of untrusted track text, and the state-unchanged
//! guarantee.

use std::sync::mpsc;

use super::window_tests::make_current_track_known;
use super::*;

/// Drives the query through `update` and returns the one line the handler
/// answered on the listener's reply channel.
fn query_line(player: &mut WinampPlayer) -> String {
    let (sender, receiver) = mpsc::channel();
    let _task = update(player, Message::RemoteNowPlaying(sender));
    receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the handler should answer the query")
}

// With a track selected and the transport playing, the query names the state
// word, the Now Playing bar's label for the track (the row number and the
// artist included), and the bar's elapsed-over-total readout — `00:00` being
// the existing no-position rendering of a known track.
#[test]
fn a_playing_query_names_the_track_with_the_bar_label_and_readout() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().is_playing = true;

    assert_eq!(
        query_line(&mut player),
        "playing: 1. The Sample Band - Opening 00:00/3:30"
    );
}

// The paused and stopped transports report their own state words with the
// same label and time sources.
#[test]
fn a_paused_and_stopped_query_report_their_state_words() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);

    state.blocking_lock().paused = true;
    assert_eq!(
        query_line(&mut player),
        "paused: 1. The Sample Band - Opening 00:00/3:30"
    );

    state.blocking_lock().paused = false;
    assert_eq!(
        query_line(&mut player),
        "stopped: 1. The Sample Band - Opening 00:00/3:30"
    );
}

// With no track current the query reports the nothing-playing line, whatever
// the transport flags say.
#[test]
fn a_query_with_no_current_track_reports_nothing_playing() {
    let (mut player, state) = test_player();
    state.blocking_lock().is_playing = true;

    assert_eq!(query_line(&mut player), "nostalgia: nothing playing");
}

// A saved `title_format` changes the printed label the same way it changes the
// bar's: the formatted text carries the whole naming, so the number prefix and
// the separate artist are gone.
#[test]
fn a_saved_title_format_changes_the_printed_label() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().is_playing = true;
    player.title_format = Some("%a - %t".to_string());

    assert_eq!(
        query_line(&mut player),
        "playing: The Sample Band - Opening 00:00/3:30"
    );
}

// A track the index does not know names itself by its raw id, and the time
// keeps the existing unknown-track `--:--` rendering — elapsed only, never
// `--:--/--:--`.
#[test]
fn an_unknown_track_names_its_id_with_the_placeholder_time() {
    let (mut player, state) = test_player();
    state.blocking_lock().current_track = Some("song-9".to_string());

    assert_eq!(query_line(&mut player), "stopped: song-9 --:--");
}

// The label is untrusted API text at a terminal sink: a title carrying a
// newline or an escape sequence prints with those characters debug-escaped,
// so the one line never carries a raw control or format character, while
// ordinary printable text prints as-is.
#[test]
fn a_control_character_in_the_title_prints_escaped() {
    let (mut player, state) = test_player();
    seed_current_title(&mut player, &state, "bad\u{1b}[31m\nline");

    let line = query_line(&mut player);

    assert!(
        !line.contains('\n'),
        "the line must stay one line: {line:?}"
    );
    assert!(
        !line.contains('\u{1b}'),
        "the escape must not reach raw: {line:?}"
    );
    assert_eq!(line, "stopped: bad\\u{1b}[31m\\nline 00:00/3:30");
}

// Repeating the query leaves playback, selection, and panels untouched: the
// shared playback state and the view are identical before and after.
#[test]
fn a_query_leaves_playback_and_view_state_untouched() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().is_playing = true;
    let before = playback_snapshot(&state);
    let view_before = player.current_view;

    for _ in 0..3 {
        query_line(&mut player);
    }

    assert_eq!(playback_snapshot(&state), before);
    assert_eq!(player.current_view, view_before);
}
