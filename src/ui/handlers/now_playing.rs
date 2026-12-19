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
/// Two runtime-only armed states settings does not persist append suffixes in
/// a fixed order: ` | stop after current` while the one-shot
/// [`WinampPlayer::stop_after_current`] arm is set, and ` | next: <artist -
/// title>` while a Play-next row is queued and still live — the queued row's
/// `display_title`, escaped like the label. Liveness is the one existing
/// definition ([`super::browse::context::queued_row`], the gate the `Next`
/// marker and the `Cancel play next` label read), so a stale queue appends
/// nothing, exactly like the marker it shares its definition with. The
/// `nostalgia: nothing playing` line never carries a suffix.
///
/// The handler reads state only: it publishes no change, touches no epoch, and
/// schedules no work, so repeating the query leaves playback, selection,
/// panels, and settings identical. The label and the queued title are untrusted
/// API text at a terminal sink, so they go through the same escaping as a
/// socket reply's reason ([`crate::report_text::escape_terminal_text`]) before
/// they are written.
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
    let mut line = format!("{state_word}: {label} {time}");
    if player.stop_after_current {
        line.push_str(" | stop after current");
    }
    if let Some(title) = queued_play_next_title(player) {
        line.push_str(" | next: ");
        line.push_str(&escape_terminal_text(&title));
    }
    line
}

/// The queued Play-next row's display title while the pending queue still
/// names a row of the showing song list: [`super::browse::context::queued_row`]
/// is the one liveness gate (view, list epoch, index, and song id), and the
/// row it names renders through `Song::display_title` — the artist-and-title
/// text the lists sort by. `None` with no pending queue, off the song views,
/// or a stale queue, so the query line appends nothing.
fn queued_play_next_title(player: &WinampPlayer) -> Option<std::borrow::Cow<'_, str>> {
    let index = super::browse::context::queued_row(player)?;
    let songs = super::browse::showing_song_list(player)?;
    songs.items.get(index).map(|song| song.display_title())
}
