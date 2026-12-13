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
