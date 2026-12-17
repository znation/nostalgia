//! The worker's command protocol: the [`Command`] vocabulary, the
//! [`PendingPreload`] handle that binds one helper-thread download's reply to
//! the command that asked for it, and the queue bookkeeping that decides what
//! the loop serves next.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use crate::audio::{EqSnapshot, PlaybackFormat, Spectrum};
use crate::music_error::AppleMusicError;

/// How often the worker checks a preload helper thread's result while a
/// download is in flight. Commands still wake the loop immediately; this only
/// bounds how long a finished download waits for the held-preview slot, so a
/// short interval keeps a following `Play` from finding an empty slot without
/// waking the loop often enough to matter.
const PRELOAD_RESULT_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// The most player queries held while a download is still in flight.
///
/// The UI polls position, duration, format, spectrum, and finished state every
/// tick, and each query's caller gives up after 100ms — well under the one-second
/// position tick — so a live caller has at most one query of a kind waiting. A
/// download that never settles — a DNS resolution with no bound, say — would
/// otherwise leave one deferred query per tick for the life of the process. The
/// cap is far above that live backlog; past it the oldest query is dropped, and
/// in the UI its caller has already timed out.
const MAX_DEFERRED_PLAYER_QUERIES: usize = 64;

/// A command sent from [`RodioOutput`](super::super::RodioOutput) to its worker thread.
pub(in crate::audio) enum Command {
    /// Download, decode, and play the URL, replacing the current player.
    Play(String),
    /// Download and decode the URL on a helper thread and hold the decoded
    /// preview, so the next [`Command::Play`] of the same URL can start
    /// without waiting for a download. The worker keeps serving every other
    /// command while the download runs; a held preload is dropped by any
    /// [`Command::Play`] (matched or not), a [`Command::Stop`], and a newer
    /// `Preload` that replaces it while it downloads.
    Preload(String),
    /// Pause the current player.
    Pause,
    /// Resume the current player, if one is loaded.
    Resume,
    /// Stop and discard the current player.
    Stop,
    /// Set the output gain (`1.0` is full volume).
    SetVolume(f32),
    /// Report the host's output device names on `reply`.
    OutputDevices(Sender<Result<Vec<String>, String>>),
    /// Switch playback to the named output device; an empty name selects the
    /// host default. The worker answers on `reply`: `Ok` once the new sink is
    /// installed (the loaded preview restarts after the answer), or the open
    /// error when the device is refused, leaving the current device playing.
    SetDevice(String, Sender<Result<(), String>>),
    /// Set the stereo balance (`-1.0` hard left, `1.0` hard right).
    SetBalance(f32),
    /// Seek the current player by this many seconds (negative moves backward).
    SeekBy(i64),
    /// Seek the current player to this absolute position.
    SeekTo(Duration),
    /// Report the current player's position on `reply` (`None` when none is
    /// loaded).
    Position(Sender<Option<Duration>>),
    /// Report the loaded preview's own length on `reply` (`None` when none is
    /// loaded).
    Duration(Sender<Option<Duration>>),
    /// Report the loaded preview's sample rate and channel mode on `reply`
    /// (`None` when none is loaded).
    PlaybackFormat(Sender<Option<PlaybackFormat>>),
    /// Report the loaded preview's live spectrum on `reply` (`None` when none
    /// is loaded).
    Spectrum(Sender<Option<Spectrum>>),
    /// Report whether the loaded preview has played to its end on `reply`.
    /// A loaded player answers its own finished state; with no player loaded
    /// the answer is `None`, except for the first
    /// [`MAX_CONSECUTIVE_FETCH_FAILURES`](super::MAX_CONSECUTIVE_FETCH_FAILURES) failed `Play`s in a row after a
    /// `Play` — a failed download or a refused preloaded install — where it is
    /// `Some(true)` so the UI moves on.
    Finished(Sender<Option<bool>>),
    /// Set the equalizer curve applied to the output.
    SetEqualizer(EqSnapshot),
}

/// A preview download running on its own helper thread: the held successor a
/// `Preload` decodes, or the selection a `Play` or device-switch restart will
/// install.
///
/// The result channel belongs to this one download and is read only while
/// this handle is the worker's pending download of that kind: dropping the
/// handle for a download the UI has moved past drops the receiver too, so
/// that download's late reply has nowhere to land and can never install a
/// preview under a newer selection's name.
pub(super) struct PendingPreload<D> {
    /// The URL the helper thread is downloading, so a repeated `Preload` of
    /// the same URL starts no second download.
    pub(super) url: String,
    /// The download's outcome, sent once by the helper thread.
    pub(super) result: Receiver<Result<D, AppleMusicError>>,
}

/// What the command loop should do next when it has not taken a command yet.
pub(super) enum NextCommand {
    /// Handle this command.
    Command(Command),
    /// No command or download result arrived yet; poll again.
    Poll,
    /// The sender is gone and no download still needs settling.
    Stop,
}

/// The next command for the worker's loop: queued work first, then a deferred
/// player query when no download is in flight, then a new command from the
/// receiver. While a download settles, a bounded `recv_timeout` lets the loop
/// poll its result; a disconnected sender is polled too, because a download
/// already committed must still install (or fail) before the loop stops.
pub(super) fn next_command(
    receiver: &Receiver<Command>,
    queued: &mut VecDeque<Command>,
    deferred: &mut VecDeque<Command>,
    download_in_flight: bool,
) -> NextCommand {
    if let Some(command) = queued.pop_front() {
        return NextCommand::Command(command);
    }
    if !download_in_flight {
        if let Some(command) = deferred.pop_front() {
            return NextCommand::Command(command);
        }
        return match receiver.recv() {
            Ok(command) => NextCommand::Command(command),
            Err(_) => NextCommand::Stop,
        };
    }
    match receiver.recv_timeout(PRELOAD_RESULT_POLL_INTERVAL) {
        Ok(command) => NextCommand::Command(command),
        Err(_) => NextCommand::Poll,
    }
}

/// Drops the download in flight unheard. An abandoned download is not a
/// failure, so it ends any failed run it was part of.
pub(super) fn abandon_pending_play<D>(
    pending_play: &mut Option<PendingPreload<D>>,
    failed_fetches: &mut u32,
) {
    if pending_play.take().is_some() {
        *failed_fetches = 0;
    }
}

/// Whether `command` leaves the worker's current selection behind: a newer
/// `Play` names the next selection, and a `Stop` ends this one. The three
/// places that drop a selection the UI has already replaced decide with this —
/// the pre-download check in [`superseded_before_any_reply`] and the two
/// post-download checks — so a future command that also replaces the selection
/// only has to be named here.
pub(super) fn supersedes_selection(command: &Command) -> bool {
    matches!(command, Command::Play(_) | Command::Stop)
}

/// Whether the `Play` just taken from the queue is superseded by a newer
/// selection the UI has already committed: scanning what the worker drained,
/// the first command that either names a new selection (`Play`, `Stop`) or
/// waits for an answer about the current one (a query's reply sender) decides.
///
/// A newer `Play` or `Stop` first means the preview fetched here could only be
/// dropped unheard — exactly as a preview superseded mid-download is — so the
/// download is pure waste and only delays the newer selection. A query first
/// means the UI is waiting to learn about the current selection, so its
/// download must still run and its failure still advance the
/// `MAX_CONSECUTIVE_FETCH_FAILURES` count the query is answered from. The
/// transport and gain commands in between act on whichever player is installed
/// and decide neither way.
pub(super) fn superseded_before_any_reply(queued: &VecDeque<Command>) -> bool {
    let first_decider = queued
        .iter()
        .find(|command| supersedes_selection(command) || observes_player(command));
    first_decider.is_some_and(supersedes_selection)
}

/// Moves every command already waiting in the channel into `queued`, keeping
/// their order. Shared by the two places the worker needs the pending commands
/// visible: before fetching a preview, so a selection a newer one supersedes is
/// never downloaded, and after a download, so a preview superseded mid-flight is
/// dropped rather than installed.
pub(super) fn drain_pending(receiver: &Receiver<Command>, queued: &mut VecDeque<Command>) {
    while let Ok(command) = receiver.try_recv() {
        queued.push_back(command);
    }
}

/// Adds a player query to `deferred`, dropping the oldest waiting query once
/// the queue has reached [`MAX_DEFERRED_PLAYER_QUERIES`].
///
/// The UI polls position, duration, format, spectrum, and finished state every
/// tick while a selection downloads. A download that never settles — a DNS
/// resolution with no bound, say — would otherwise leave one deferred query
/// per tick for the life of the process. Past the cap the oldest query is
/// dropped: in the UI its caller has already timed out (each query wait is
/// 100ms, well under the one-second position tick), while dropping it keeps any
/// deferred `Play` behind the live queries instead of an ever-growing stale
/// backlog. Only a player query is removed, so a deferred `Preload` or `Play`
/// keeps its place.
pub(super) fn defer_player_query(deferred: &mut VecDeque<Command>, command: Command) {
    if deferred.len() >= MAX_DEFERRED_PLAYER_QUERIES
        && let Some(index) = deferred.iter().position(observes_player)
    {
        deferred.remove(index);
    }
    deferred.push_back(command);
}

/// Whether `command` only asks about the player that is loaded — its position,
/// length, format, spectrum, or finished state — rather than acting on the
/// output. Those queries are held while a preload downloads so they describe
/// the preview a `Play` installs, while every command that changes what is
/// heard is served at once.
pub(super) fn observes_player(command: &Command) -> bool {
    matches!(
        command,
        Command::Position(_)
            | Command::Duration(_)
            | Command::PlaybackFormat(_)
            | Command::Spectrum(_)
            | Command::Finished(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn position_command() -> (Command, mpsc::Receiver<Option<Duration>>) {
        let (sender, receiver) = mpsc::channel();
        (Command::Position(sender), receiver)
    }

    #[test]
    fn supersedes_selection_names_only_a_new_play_or_a_stop() {
        assert!(supersedes_selection(&Command::Play("u1".to_string())));
        assert!(supersedes_selection(&Command::Stop));
        for command in [
            Command::Preload("u1".to_string()),
            Command::Pause,
            Command::Resume,
            Command::SetVolume(0.5),
            Command::SetBalance(0.0),
            Command::SeekBy(5),
            Command::SeekTo(Duration::from_secs(5)),
            Command::SetEqualizer(EqSnapshot::default()),
        ] {
            assert!(
                !supersedes_selection(&command),
                "a command that replaces no selection must not supersede"
            );
        }
        // A query carries a reply sender but replaces no selection either.
        let (command, _receiver) = position_command();
        assert!(!supersedes_selection(&command));
    }

    #[test]
    fn observes_player_names_only_the_five_player_queries() {
        let (command, _receiver) = position_command();
        assert!(observes_player(&command));
        let (command, _receiver) = duration_command();
        assert!(observes_player(&command));
        let (command, _receiver) = format_command();
        assert!(observes_player(&command));
        let (command, _receiver) = spectrum_command();
        assert!(observes_player(&command));
        let (command, _receiver) = finished_command();
        assert!(observes_player(&command));
        // SetDevice also carries a reply sender, but it acts on the output
        // rather than asking about the loaded player.
        let (sender, _receiver) = mpsc::channel();
        assert!(!observes_player(&Command::SetDevice(String::new(), sender)));
        assert!(!observes_player(&Command::Pause));
        assert!(!observes_player(&Command::Play("u1".to_string())));
        assert!(!observes_player(&Command::Preload("u1".to_string())));
    }

    fn duration_command() -> (Command, mpsc::Receiver<Option<Duration>>) {
        let (sender, receiver) = mpsc::channel();
        (Command::Duration(sender), receiver)
    }

    fn format_command() -> (Command, mpsc::Receiver<Option<PlaybackFormat>>) {
        let (sender, receiver) = mpsc::channel();
        (Command::PlaybackFormat(sender), receiver)
    }

    fn spectrum_command() -> (Command, mpsc::Receiver<Option<Spectrum>>) {
        let (sender, receiver) = mpsc::channel();
        (Command::Spectrum(sender), receiver)
    }

    fn finished_command() -> (Command, mpsc::Receiver<Option<bool>>) {
        let (sender, receiver) = mpsc::channel();
        (Command::Finished(sender), receiver)
    }

    #[test]
    fn a_new_play_or_stop_in_the_queue_supersedes_the_fetch_before_any_reply() {
        // Transport and gain commands in between decide neither way; the
        // newer selection decides whenever it appears.
        let queued = VecDeque::from([Command::Pause, Command::Play("u2".to_string())]);
        assert!(superseded_before_any_reply(&queued));
        let queued = VecDeque::from([Command::SetVolume(0.5), Command::Stop]);
        assert!(superseded_before_any_reply(&queued));
        let queued = VecDeque::from([Command::Play("u1".to_string())]);
        assert!(superseded_before_any_reply(&queued));
    }

    #[test]
    fn a_query_ahead_of_a_new_selection_keeps_the_fetch_running() {
        // The UI is waiting to learn about the current selection, so the
        // download must still run and its failure still advance the failed
        // count the query is answered from.
        let (command, _receiver) = position_command();
        let queued = VecDeque::from([command, Command::Play("u2".to_string())]);
        assert!(!superseded_before_any_reply(&queued));
        let (command, _receiver) = finished_command();
        let queued = VecDeque::from([command, Command::Stop]);
        assert!(!superseded_before_any_reply(&queued));
        // The same pair in the other order: the newer play decides first.
        let (command, _receiver) = position_command();
        let queued = VecDeque::from([Command::Play("u2".to_string()), command]);
        assert!(superseded_before_any_reply(&queued));
    }

    #[test]
    fn commands_that_decide_neither_leave_the_fetch_running() {
        // A preload and a pause name no new selection and wait on no reply.
        let queued = VecDeque::from([Command::Preload("u1".to_string()), Command::Pause]);
        assert!(!superseded_before_any_reply(&queued));
        let queued = VecDeque::new();
        assert!(!superseded_before_any_reply(&queued));
    }

    #[test]
    fn defer_player_query_appends_behind_the_waiting_queries() {
        let mut deferred = VecDeque::new();
        let (first, _receiver) = position_command();
        deferred.push_back(first);
        let (second, _receiver) = duration_command();
        defer_player_query(&mut deferred, second);
        assert_eq!(deferred.len(), 2);
        assert!(matches!(deferred.front(), Some(Command::Position(_))));
        assert!(matches!(deferred.back(), Some(Command::Duration(_))));
    }

    #[test]
    fn defer_player_query_drops_the_oldest_query_past_the_cap_and_keeps_the_rest() {
        // A non-query holds the head while the cap is reached with 63
        // queries behind it, so the next query must drop the oldest query —
        // the non-query at the head keeps its place.
        let mut deferred = VecDeque::new();
        deferred.push_back(Command::Preload("u1".to_string()));
        let mut receivers = Vec::new();
        for _ in 0..MAX_DEFERRED_PLAYER_QUERIES - 1 {
            let (command, receiver) = position_command();
            receivers.push(receiver);
            deferred.push_back(command);
        }
        assert_eq!(deferred.len(), MAX_DEFERRED_PLAYER_QUERIES);

        let (next, _receiver) = position_command();
        defer_player_query(&mut deferred, next);

        assert_eq!(deferred.len(), MAX_DEFERRED_PLAYER_QUERIES);
        assert!(matches!(deferred.front(), Some(Command::Preload(_))));
        // A dropped command's reply sender goes with it, so exactly one
        // receiver reads Disconnected: the oldest query's.
        let dropped = receivers
            .iter()
            .filter(|receiver| matches!(receiver.try_recv(), Err(mpsc::TryRecvError::Disconnected)))
            .count();
        assert_eq!(dropped, 1);
        assert!(matches!(
            receivers[0].try_recv(),
            Err(mpsc::TryRecvError::Disconnected)
        ));
        for receiver in &receivers[1..] {
            assert!(matches!(
                receiver.try_recv(),
                Err(mpsc::TryRecvError::Empty)
            ));
        }
    }

    #[test]
    fn defer_player_query_removes_only_queries_when_the_cap_is_reached() {
        // With no query waiting there is nothing the cap may drop, so the
        // new query appends rather than evicting a deferred play or preload.
        let mut deferred = VecDeque::new();
        for _ in 0..MAX_DEFERRED_PLAYER_QUERIES {
            deferred.push_back(Command::Preload("u1".to_string()));
        }
        let (next, _receiver) = position_command();
        defer_player_query(&mut deferred, next);
        assert_eq!(deferred.len(), MAX_DEFERRED_PLAYER_QUERIES + 1);
        assert!(matches!(deferred.front(), Some(Command::Preload(_))));
    }

    #[test]
    fn drain_pending_moves_every_waiting_command_keeping_their_order() {
        let (sender, receiver) = mpsc::channel();
        sender.send(Command::Pause).unwrap();
        let (query, _receiver) = position_command();
        sender.send(query).unwrap();
        sender.send(Command::Play("u1".to_string())).unwrap();
        let mut queued = VecDeque::new();
        drain_pending(&receiver, &mut queued);
        assert_eq!(queued.len(), 3);
        assert!(matches!(queued.front(), Some(Command::Pause)));
        assert!(matches!(queued.pop_front(), Some(Command::Pause)));
        assert!(matches!(queued.pop_front(), Some(Command::Position(_))));
        assert!(matches!(queued.pop_front(), Some(Command::Play(_))));
        assert!(queued.is_empty());
        // A second drain with nothing waiting adds nothing.
        drain_pending(&receiver, &mut queued);
        assert!(queued.is_empty());
    }

    #[test]
    fn abandoning_a_pending_play_ends_the_failed_run_it_was_part_of() {
        let (sender, receiver) = mpsc::channel::<Result<(), AppleMusicError>>();
        drop(sender);
        let mut pending = Some(PendingPreload {
            url: "u1".to_string(),
            result: receiver,
        });
        let mut failed_fetches = 3;
        abandon_pending_play(&mut pending, &mut failed_fetches);
        assert!(pending.is_none());
        assert_eq!(failed_fetches, 0);

        // With nothing pending the count stands: the abandonment ends no run.
        let mut failed_fetches = 2;
        let mut pending: Option<PendingPreload<()>> = None;
        abandon_pending_play(&mut pending, &mut failed_fetches);
        assert_eq!(failed_fetches, 2);
    }

    #[test]
    fn next_command_serves_queued_work_before_anything_else() {
        let (sender, receiver) = mpsc::channel();
        sender.send(Command::Play("u1".to_string())).unwrap();
        let mut queued = VecDeque::new();
        queued.push_back(Command::Pause);
        let mut deferred = VecDeque::new();
        let (query, _receiver) = position_command();
        deferred.push_back(query);
        // A download in flight: deferred queries wait, but queued work
        // still leads both of them.
        match next_command(&receiver, &mut queued, &mut deferred, true) {
            NextCommand::Command(command) => {
                assert!(matches!(command, Command::Pause));
            }
            _ => panic!("queued work must be served first"),
        }
        assert_eq!(deferred.len(), 1);
    }

    #[test]
    fn next_command_serves_a_deferred_query_before_waiting_on_the_channel() {
        let (sender, receiver) = mpsc::channel();
        sender.send(Command::Play("u1".to_string())).unwrap();
        let mut queued = VecDeque::new();
        let mut deferred = VecDeque::new();
        let (query, _receiver) = position_command();
        deferred.push_back(query);
        // No download in flight: the deferred query leads the channel's new
        // play, so the channel is never read here.
        match next_command(&receiver, &mut queued, &mut deferred, false) {
            NextCommand::Command(command) => {
                assert!(matches!(command, Command::Position(_)));
            }
            _ => panic!("a deferred query must be served before a new command"),
        }
        assert!(deferred.is_empty());
    }

    #[test]
    fn next_command_polls_rather_than_stopping_while_a_download_is_in_flight() {
        // A committed download must still install (or fail) before the loop
        // stops, so a disconnected sender still polls.
        let (sender, receiver) = mpsc::channel::<Command>();
        drop(sender);
        let mut queued = VecDeque::new();
        let mut deferred = VecDeque::new();
        assert!(matches!(
            next_command(&receiver, &mut queued, &mut deferred, true),
            NextCommand::Poll
        ));

        // With the sender alive and nothing waiting, the bounded wait ends
        // in a poll too, and the deferred query keeps its place.
        let (_sender, receiver) = mpsc::channel::<Command>();
        let (query, _receiver) = position_command();
        deferred.push_back(query);
        assert!(matches!(
            next_command(&receiver, &mut queued, &mut deferred, true),
            NextCommand::Poll
        ));
        assert_eq!(deferred.len(), 1);
    }

    #[test]
    fn next_command_serves_a_new_command_received_while_a_download_is_in_flight() {
        let (sender, receiver) = mpsc::channel();
        sender.send(Command::Pause).unwrap();
        let mut queued = VecDeque::new();
        let mut deferred = VecDeque::new();
        match next_command(&receiver, &mut queued, &mut deferred, true) {
            NextCommand::Command(command) => {
                assert!(matches!(command, Command::Pause));
            }
            _ => panic!("a command waiting in the channel must be served"),
        }
    }

    #[test]
    fn next_command_stops_when_the_sender_is_gone_and_no_download_needs_settling() {
        let (sender, receiver) = mpsc::channel::<Command>();
        drop(sender);
        let mut queued = VecDeque::new();
        let mut deferred = VecDeque::new();
        assert!(matches!(
            next_command(&receiver, &mut queued, &mut deferred, false),
            NextCommand::Stop
        ));
    }
}
