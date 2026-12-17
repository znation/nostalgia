//! The remote-control `now-playing` query's handler: reads the live player
//! state and answers the waiting listener with one line, changing nothing.

use std::sync::mpsc::Sender;

use iced::Task;

use crate::report_text::escape_terminal_text;
use crate::state::{AppState, TransportMode};
use crate::ui::{Message, WinampPlayer};

/// Answers a remote `now-playing` query: one line on the reply channel —
/// `nostalgia: nothing playing` when no track is current, otherwise
/// `<state>: <label> <time>`, with `<state>` one of `playing`, `paused`, or
/// `stopped`, `<label>` the string the Now Playing bar names the track (the
/// number prefix and the saved `title_format` included, with every control and
/// Unicode format character escaped), and `<time>` the bar's elapsed-over-total
/// readout under its existing `--:--` rule.
///
/// The handler reads state only: it publishes no change, touches no epoch, and
/// schedules no work, so repeating the query leaves playback, selection,
/// panels, and settings identical. The label is untrusted API text at a
/// terminal sink, so it goes through the same escaping as a socket reply's
/// reason ([`crate::report_text::escape_terminal_text`]) before it is written.
pub(in crate::ui) fn remote_now_playing(
    player: &mut WinampPlayer,
    reply: Sender<String>,
) -> Task<Message> {
    let line = {
        let state = player.state.blocking_lock();
        now_playing_reply(player, &state)
    };
    // A closed channel means the listener gave up waiting (its deadline
    // passed); there is nothing left to report it to, and the query changed no
    // state, so the drop is silent.
    let _ = reply.send(line);
    Task::none()
}

/// The one reply line for the current state, pure over the player's readouts
/// so the query's exact wording is testable without a renderer or a socket.
fn now_playing_reply(player: &WinampPlayer, state: &AppState) -> String {
    let Some(current_track) = state.current_track.as_deref() else {
        return "nostalgia: nothing playing".to_string();
    };
    let label = escape_terminal_text(&player.now_playing_query_label(Some(current_track)));
    let elapsed = player.now_playing_elapsed(Some(current_track));
    let total = player.now_playing_time(Some(current_track));
    let time = crate::ui::views::mini_transport_readout(elapsed, total);
    let state_word = match state.transport_mode() {
        TransportMode::Playing => "playing",
        TransportMode::Paused => "paused",
        TransportMode::Stopped => "stopped",
    };
    format!("{state_word}: {label} {time}")
}
