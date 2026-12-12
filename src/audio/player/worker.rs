//! The audio worker thread: its command protocol, device-open readiness, and
//! the loop that drives one player.
//!
//! [`Command`] is the seam between [`RodioOutput`](super::RodioOutput) and the
//! thread that owns the device. [`serve_commands`] is generic over the
//! [`WorkerPlayer`] it drives and the previews it fetches, so its state
//! transitions are testable without an output device; [`run_worker`] supplies
//! the production `RodioPlayer` and the guarded preview download.

use std::collections::VecDeque;
use std::fmt::Display;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::Duration;

use crate::music_error::AppleMusicError;
use crate::threads::spawn_named;

use super::super::preview::{PreviewCache, fetch_audio_cached, preview_agent, stream_agent};
use super::super::{EqSnapshot, PlaybackFormat, Spectrum};
use super::rodio_player::RodioPlayer;

/// How many `Play` downloads in a row may fail before a finished query stops
/// reporting the missing player as ended.
const MAX_CONSECUTIVE_FETCH_FAILURES: u32 = 5;

/// How often the worker checks a preload helper thread's result while a
/// download is in flight. Commands still wake the loop immediately; this only
/// bounds how long a finished download waits for the held-preview slot, so a
/// short interval keeps a following `Play` from finding an empty slot without
/// waking the loop often enough to matter.
const PRELOAD_RESULT_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// A command sent from [`RodioOutput`](super::RodioOutput) to its worker thread.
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
    /// [`MAX_CONSECUTIVE_FETCH_FAILURES`] failed downloads in a row after a
    /// `Play`, where it is `Some(true)` so the UI moves on.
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
struct PendingPreload<D> {
    /// The URL the helper thread is downloading, so a repeated `Preload` of
    /// the same URL starts no second download.
    url: String,
    /// The download's outcome, sent once by the helper thread.
    result: Receiver<Result<D, AppleMusicError>>,
}

/// The player handle [`serve_commands`] drives.
///
/// `rodio::Player` can only be built from an open output device, so the
/// command loop names this small seam rather than the concrete type:
/// production implements it for `rodio::Player` over the opened device, and a
/// test stands in a recording fake to exercise the loop's state transitions
/// (including the failed-preview path) without a device. The methods mirror
/// the `rodio::Player` operations the loop uses.
pub(in crate::audio) trait WorkerPlayer {
    /// A decoded preview the player can hold.
    type Preview;

    /// Sets the player's output gain.
    fn set_volume(&self, volume: f32);
    /// Sets the player's stereo balance.
    fn set_balance(&self, balance: f32);
    /// Seeks the player relative to its current position.
    fn seek_by(&self, offset_secs: i64);
    /// Seeks the player to an absolute position.
    fn seek_to(&self, position: Duration);
    /// Reports the player's current position.
    fn position(&self) -> Duration;
    /// Reports the loaded preview's own length, when the player has one. The
    /// default answers `None`, so a fake without a length compiles.
    fn duration(&self) -> Option<Duration> {
        None
    }
    /// Reports the loaded preview's format, when the player has one. The
    /// default answers `None`, so a fake without a format compiles.
    fn playback_format(&self) -> Option<PlaybackFormat> {
        None
    }
    /// Reports the loaded preview's live spectrum, when the player has one.
    /// The default answers `None`, so a fake without a spectrum compiles.
    fn spectrum(&self) -> Option<Spectrum> {
        None
    }
    /// Reports whether the player's loaded preview has played to its end. The
    /// default answers `false`, so a fake without a finished state compiles.
    fn is_finished(&self) -> bool {
        false
    }
    /// Sets the player's equalizer curve.
    fn set_equalizer(&self, equalizer: EqSnapshot);
    /// Appends `preview` to the player's queue.
    fn append(&self, preview: Self::Preview);
    /// Pauses playback.
    fn pause(&self);
    /// Resumes playback.
    fn play(&self);
    /// Stops playback and clears the queue.
    fn stop(&self);
}

/// Waits up to `timeout` for the worker to report whether the default device
/// opened, classifying the three outcomes the caller must tell apart.
///
/// A worker that reports success or a device-open failure yields that result
/// unchanged. A worker that has not reported within `timeout` is reported as a
/// timed-out open, so [`super::super::audio_with_fallback`] can stand in with
/// [`super::super::SilentOutput`] instead of the caller hanging. A worker whose
/// thread ended without reporting (it panicked before sending) is reported
/// distinctly, as before. Kept separate from
/// [`RodioOutput::new`](super::RodioOutput::new) so the bound is testable
/// without a real, hanging audio device.
pub(in crate::audio) fn await_device_ready(
    ready: Receiver<Result<(), AppleMusicError>>,
    timeout: Duration,
) -> Result<(), AppleMusicError> {
    match ready.recv_timeout(timeout) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(error),
        Err(RecvTimeoutError::Timeout) => Err(AppleMusicError::new_timeout(format!(
            "opening the default audio device timed out after {timeout:?}"
        ))),
        Err(RecvTimeoutError::Disconnected) => Err(AppleMusicError::new(
            "the audio thread ended before opening a device",
        )),
    }
}

/// Opens the default device and serves [`Command`]s until the sender closes.
///
/// `ready` receives the open result before the command loop starts, so
/// [`RodioOutput::new`](super::RodioOutput::new) can report a device failure to
/// its caller. Every later failure — a download, a decode — is logged here,
/// because the caller is no longer waiting on this thread.
pub(in crate::audio) fn run_worker(
    receiver: Receiver<Command>,
    ready: Sender<Result<(), AppleMusicError>>,
) {
    let device = match super::device::open_default_device() {
        Ok(device) => device,
        Err(error) => {
            let _ = ready.send(Err(AppleMusicError::new(error)));
            return;
        }
    };
    let _ = ready.send(Ok(()));

    // The first player reuses the device opened for readiness; every later
    // default player opens a fresh one, and a named player opens its own
    // sink, which `RodioPlayer::with_device` keeps alive beside the player.
    let mut initial_sink = Some(device);
    let mut create_player = move |name: Option<&str>| -> Result<RodioPlayer, String> {
        let sink = match name {
            Some(name) => super::device::open_named_device(name)?,
            None => match initial_sink.take() {
                Some(sink) => sink,
                None => super::device::open_default_device()?,
            },
        };
        Ok(RodioPlayer::with_device(
            rodio::Player::connect_new(sink.mixer()),
            sink,
        ))
    };
    let cache = PreviewCache::default();
    serve_commands(receiver, &mut create_player, move |url| {
        fetch_audio_cached(&cache, preview_agent(), stream_agent(), url)
    });
}

/// The gain, stereo balance, and equalizer curve a player starts at. The
/// worker keeps one copy across players, so a setting changed while stopped
/// still applies to the next `Play`, and a new player starts at it rather than
/// the backend's defaults.
#[derive(Debug, Clone, Copy)]
struct PlaybackSettings {
    /// The output gain, where `1.0` is full volume.
    volume: f32,
    /// The stereo balance, where `-1.0` is hard left and `1.0` is hard right.
    balance: f32,
    /// The equalizer curve.
    equalizer: EqSnapshot,
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            volume: 1.0,
            balance: 0.0,
            equalizer: EqSnapshot::default(),
        }
    }
}

/// Runs `act` against the installed player, if one exists.
///
/// Commands that only change the live player are no-ops before the first
/// preview has loaded, since no player has been created yet.
fn with_player<P>(player: &Option<P>, act: impl FnOnce(&P)) {
    if let Some(player) = player {
        act(player);
    }
}

/// Stops the loaded player and drops it. Every path that discards a selection
/// — an explicit stop or a play that failed to fetch or open — does this, so a
/// failed selection never leaves the old preview audible under the new name.
fn stop_and_drop_player<P: WorkerPlayer>(player: &mut Option<P>) {
    with_player(player, WorkerPlayer::stop);
    *player = None;
}

/// Serves [`Command`]s until the sender closes, driving players created by
/// `create_player` and previews decoded by `fetch`.
///
/// `create_player` and `fetch` are injected — rather than the loop opening a
/// device and calling the guarded download directly — so its state
/// transitions are testable without an output device (see [`WorkerPlayer`]);
/// production passes `rodio::Player::connect_new` over the opened device and
/// [`fetch_audio_cached`] over the two preview agents.
///
/// A `Preload` the UI issues after a play commit downloads and decodes the
/// likely successor while the current preview still plays, so the next
/// advance does not pay that wait: when the queued `Play` names the held
/// URL, the worker installs the held preview instead of fetching. The
/// download runs on a helper thread, so the worker keeps serving every
/// command that arrives meanwhile — a `Stop`, a `Pause`, a volume or balance
/// change, a seek, or an output-device switch takes effect at once instead
/// of waiting out up to `preview::PREVIEW_TIMEOUT` on a stalled CDN. Player
/// queries (position, length, format, spectrum, and finished) are held until
/// the download settles, because they describe the preview a `Play` installs
/// rather than starting work of their own. A preload the UI has moved past —
/// a `Play`, a `Stop`, or a newer `Preload` that arrives while it downloads —
/// is dropped unheard, exactly like a superseded play, and the actual
/// selection downloads normally.
///
/// A failed `Play` download stops and drops the previous player before
/// logging. By the time the worker downloads a selection, `play_track` has
/// already committed it as the current track, so leaving the previous player
/// running would keep the old preview audible under the new track's name. The
/// seam's `play` returned `Ok` when it queued this command, so the caller
/// cannot observe the asynchronous failure and roll the state back; silencing
/// the old player is what keeps the audio consistent with the committed
/// state. The failure is still observable afterwards: until the next `Play`
/// or `Stop`, a finished query answers `Some(true)` with no player installed,
/// so the UI's end-of-preview poll moves on. After
/// [`MAX_CONSECUTIVE_FETCH_FAILURES`] failures in a row it answers `None`
/// again, so Repeat cannot keep re-downloading unreachable previews.
///
/// A `Play` and a device switch's restart download on their own helper threads
/// too, so the same controls stay live while a selection is fetched: a `Stop`
/// cancels the download and silences the old player at once, while `Pause`,
/// volume, balance, a seek, and the equalizer reach the player that is still
/// sounding. A `Play` or a `Stop` that arrives while a selection downloads
/// supersedes it, so its preview is dropped unheard. Once it finishes, the
/// worker drains the commands already waiting before installing: if a later
/// `Play` or a `Stop` is among them, the just-downloaded selection is already
/// superseded, and installing it would play the old audio under the newer
/// committed track's name. A queued `Play` that a still-newer queued `Play`
/// supersedes is dropped before it is fetched, so one slow download cannot
/// make the worker download every selection the user has already moved past.
/// A `Pause` issued while a `Play` downloads is remembered and applied to the
/// preview when it installs, so a paused selection does not start sounding
/// when its download lands.
pub(in crate::audio) fn serve_commands<P, D, F>(
    receiver: Receiver<Command>,
    create_player: impl FnMut(Option<&str>) -> Result<P, String>,
    fetch: F,
) where
    P: WorkerPlayer<Preview = D>,
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    serve_commands_with(
        receiver,
        create_player,
        fetch,
        super::device::output_device_names,
    )
}

/// [`serve_commands`] with the output-device enumeration injected, so a test
/// can make it hang and prove the worker still handles the commands behind it.
/// Production passes the bounded [`super::device::output_device_names`], which
/// runs the platform call on its own helper thread.
pub(in crate::audio) fn serve_commands_with<P, D, F>(
    receiver: Receiver<Command>,
    mut create_player: impl FnMut(Option<&str>) -> Result<P, String>,
    fetch: F,
    enumerate_devices: impl Fn() -> Result<Vec<String>, AppleMusicError>,
) where
    P: WorkerPlayer<Preview = D>,
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    let fetch = Arc::new(fetch);
    let mut player: Option<P> = None;
    let mut settings = PlaybackSettings::default();
    // The device the current player opened: `None` is the host default, and
    // `Some(name)` is the name the user picked. A later Play opens the same
    // device, and a refused SetDevice leaves it unchanged.
    let mut device_name: Option<String> = None;
    // The preview the player last installed, so SetDevice can restart it on
    // the new device from its beginning. Cleared by Stop and a failed Play.
    let mut current_url: Option<String> = None;
    // Commands that arrived while a download was in flight, handled in order
    // once it finishes. A later `Play` or `Stop` among them supersedes the
    // preview the download produced.
    let mut queued: VecDeque<Command> = VecDeque::new();
    // Consecutive preview downloads that failed, each leaving no player for a
    // selection the UI already shows as playing: a `Play`, a preload install,
    // or a device switch's restart. Reset by a download that does not fail or
    // a `Stop`.
    let mut failed_fetches: u32 = 0;
    // The last successfully fetched `Preload`, keyed by its URL, ready for a
    // matching `Play` to install without a download. At most one is held, so
    // the memory stays bounded by one decoded preview.
    let mut preload: Option<(String, D)> = None;
    // The preload download currently running on its helper thread, if any.
    // Its own result channel binds the reply to this download, so a reply
    // that lands after the UI moved past it is dropped with the handle.
    let mut pending_preload: Option<PendingPreload<D>> = None;
    // The `Play` or device-switch restart download in flight, if any. It is
    // bound to this one handle, so a `Play` or `Stop` that supersedes it drops
    // the receiver and its late reply cannot install audio under the newer
    // selection's name.
    let mut pending_play: Option<PendingPreload<D>> = None;
    // Whether the committed selection was paused while it downloaded. A
    // `Pause` takes effect on the sounding player at once, and this remembers
    // it so the preview that installs does not start playing behind it.
    let mut paused = false;
    // Player queries that arrived while a download ran. They describe the
    // preview a `Play` installs, so they are answered once the download
    // settles rather than against the preview that is on its way out — the
    // same order a query behind a download has always waited in. A `Preload`
    // that arrives while a `Play` downloads also waits here: its successor
    // work can start once the committed selection has installed.
    let mut deferred: VecDeque<Command> = VecDeque::new();
    loop {
        // Publish a download that finished while the worker served other
        // commands: a held successor, or the commit's preview ready to install.
        settle_finished_play(
            &receiver,
            &mut pending_play,
            &mut queued,
            &mut player,
            settings,
            &mut create_player,
            device_name.as_deref(),
            &mut current_url,
            &mut failed_fetches,
            paused,
        );
        settle_finished_preload(&mut pending_preload, &mut preload);

        let command = match queued.pop_front() {
            Some(command) => command,
            None if pending_preload.is_none() && pending_play.is_none() => {
                match deferred.pop_front() {
                    Some(command) => command,
                    None => match receiver.recv() {
                        Ok(command) => command,
                        Err(_) => break,
                    },
                }
            }
            None => match receiver.recv_timeout(PRELOAD_RESULT_POLL_INTERVAL) {
                Ok(command) => command,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    // A download already committed must still install (or
                    // fail) after the sender goes away, as it did while the
                    // fetch ran on this thread. Keep polling its result.
                    if pending_play.is_some() || pending_preload.is_some() {
                        continue;
                    }
                    break;
                }
            },
        };
        // A download must not hold back the transport or the gain, so only
        // the player queries wait for it to settle. A `Preload` also waits
        // behind a `Play` download, so its speculative fetch cannot race the
        // committed selection's install.
        if (pending_play.is_some() || pending_preload.is_some()) && observes_player(&command) {
            deferred.push_back(command);
            continue;
        }
        if pending_play.is_some() && matches!(command, Command::Preload(_)) {
            deferred.push_back(command);
            continue;
        }
        match command {
            Command::Play(url) => {
                // A query is already waiting for the selection in flight, so
                // that download must still finish and answer it before this
                // newer selection starts — the order the queue always had.
                // Hold this `Play` behind those queries instead of cancelling
                // the download they describe.
                if pending_play.is_some() && deferred.iter().any(observes_player) {
                    deferred.push_back(Command::Play(url));
                    continue;
                }
                // Take everything already waiting, then skip a selection a
                // newer `Play` or `Stop` supersedes before it: such a preview
                // is dropped unheard exactly as one superseded mid-download is
                // (see `settle_finished_play`), so fetching it spends a whole
                // download — up to `preview::PREVIEW_TIMEOUT` on a stalled CDN
                // — on audio nobody hears, and makes the newer selection wait
                // behind it. Skipping never strands the loop: each skip drops
                // one `Play` from the queue, and a query waiting in front of
                // the newer selection keeps this one's download running so the
                // query is still answered.
                drain_pending(&receiver, &mut queued);
                if superseded_before_any_reply(&queued) {
                    // Whatever the UI moved past this selection for can no
                    // longer be the next thing played, so the held preload —
                    // matched to this selection or not — and any download
                    // still in flight for it are dropped unheard. An abandoned
                    // download is not a failure, so it ends the failed run.
                    preload = None;
                    pending_preload = None;
                    if pending_play.take().is_some() {
                        failed_fetches = 0;
                    }
                    continue;
                }
                // A new selection supersedes any download still running: a
                // preload's audio is no longer the likely successor, and an
                // older selection's preview would install under this one's
                // name. Both are dropped unheard; abandoning the older
                // selection's download ends any failed run it was part of.
                pending_preload = None;
                if pending_play.take().is_some() {
                    failed_fetches = 0;
                }
                deferred.retain(|command| !matches!(command, Command::Preload(_)));
                // A committed play starts a new selection playing, so a pause
                // that applied to the previous one does not carry over.
                paused = false;
                // A held preload naming this URL installs without a download:
                // appended to the ended live player for a gapless advance, or
                // through the fresh-player swap when the previous preview is
                // still playing (a mid-track Next), so the switch stays
                // immediate. Any other `Play` supersedes the preload — a
                // different URL or a missing one downloads normally.
                let matched = preload.take().filter(|(held, _)| *held == url);
                let failed = match matched {
                    Some((_, preview)) => !install_preloaded(
                        &mut player,
                        settings,
                        &mut create_player,
                        device_name.as_deref(),
                        preview,
                    ),
                    None => {
                        // Download on a helper thread so the transport, gain,
                        // and seek stay live while the selection fetches. Its
                        // result installs only while this handle is still the
                        // pending selection (see `settle_finished_play`).
                        match start_play(&url, &fetch) {
                            Some(pending) => {
                                pending_play = Some(pending);
                                false
                            }
                            None => true,
                        }
                    }
                };
                if pending_play.is_none() {
                    current_url = (!failed).then(|| url.clone());
                    failed_fetches = if failed { failed_fetches + 1 } else { 0 };
                }
            }
            Command::Preload(url) => {
                // A failed download is logged when it settles and dropped: the
                // next `Play` of the URL then downloads normally, as it did
                // before the preload existed. A repeated preload of the URL
                // already downloading starts no second fetch.
                if pending_preload
                    .as_ref()
                    .is_none_or(|pending| pending.url != url)
                {
                    pending_preload = start_preload(&url, &fetch);
                }
            }
            Command::Pause => {
                paused = true;
                with_player(&player, WorkerPlayer::pause);
            }
            Command::Resume => {
                paused = false;
                with_player(&player, WorkerPlayer::play);
            }
            Command::Stop => {
                stop_and_drop_player(&mut player);
                current_url = None;
                failed_fetches = 0;
                paused = false;
                // Nothing will Play the held URL until a new selection
                // commits, and that commit preloads its own successor. A
                // download still in flight for it is dropped unheard too.
                preload = None;
                pending_preload = None;
                pending_play = None;
                // A `Stop` supersedes any selection deferred behind a query:
                // those plays must not start after it. The queries themselves
                // still answer against the stopped state.
                deferred.retain(observes_player);
            }
            Command::SetVolume(new_volume) => {
                settings.volume = new_volume;
                with_player(&player, |player| player.set_volume(settings.volume));
            }
            Command::OutputDevices(reply) => {
                let _ = reply.send(enumerate_devices().map_err(|error| error.to_string()));
            }
            Command::SetDevice(name, reply) => {
                let target = (!name.is_empty()).then_some(name.as_str());
                if device_name.as_deref() == target {
                    let _ = reply.send(Ok(()));
                    continue;
                }
                let next = match create_player(target) {
                    Ok(player) => player,
                    Err(error) => {
                        eprintln!(
                            "{}",
                            super::device::set_device_failure_report(target, &error)
                        );
                        let _ = reply.send(Err(error));
                        continue;
                    }
                };
                // Drop the old player before installing the new one, so the
                // previous device's stream is gone even with no preview to
                // restart. The new player starts empty; a restart below
                // installs the current preview with the remembered settings.
                with_player(&player, WorkerPlayer::stop);
                player = Some(next);
                device_name = target.map(str::to_string);
                // Answer before the restart re-downloads the loaded preview:
                // the switch itself is done, and that download can outlast the
                // caller's bound.
                let _ = reply.send(Ok(()));
                // A selection already downloading will install on the new
                // device, so restarting the old URL here would fetch audio
                // that is about to be replaced.
                if pending_play.is_some() {
                    continue;
                }
                let Some(url) = current_url.clone() else {
                    continue;
                };
                // Restart the loaded preview on the new device off the
                // command loop, like a `Play`: Stop, Pause, volume, and seeks
                // stay live while it re-downloads.
                match start_play(&url, &fetch) {
                    Some(pending) => pending_play = Some(pending),
                    None => {
                        stop_and_drop_player(&mut player);
                        current_url = None;
                        failed_fetches += 1;
                    }
                }
            }
            Command::SetBalance(new_balance) => {
                settings.balance = new_balance;
                with_player(&player, |player| player.set_balance(settings.balance));
            }
            Command::SeekBy(offset_secs) => {
                with_player(&player, |player| player.seek_by(offset_secs));
            }
            Command::SeekTo(position) => {
                with_player(&player, |player| player.seek_to(position));
            }
            Command::Position(reply) => {
                let _ = reply.send(player.as_ref().map(WorkerPlayer::position));
            }
            Command::Duration(reply) => {
                let _ = reply.send(player.as_ref().and_then(WorkerPlayer::duration));
            }
            Command::PlaybackFormat(reply) => {
                let _ = reply.send(player.as_ref().and_then(WorkerPlayer::playback_format));
            }
            Command::Spectrum(reply) => {
                let _ = reply.send(player.as_ref().and_then(WorkerPlayer::spectrum));
            }
            Command::Finished(reply) => {
                // A selection whose download failed has no player, but the UI
                // committed it as playing; report it as ended so the UI moves
                // on instead of showing a track that will never advance. Past
                // MAX_CONSECUTIVE_FETCH_FAILURES it stops, so Repeat cannot
                // cycle a list of unreachable previews forever.
                let finished = match player.as_ref() {
                    Some(player) => Some(player.is_finished()),
                    None => (1..=MAX_CONSECUTIVE_FETCH_FAILURES)
                        .contains(&failed_fetches)
                        .then_some(true),
                };
                let _ = reply.send(finished);
            }
            Command::SetEqualizer(new_equalizer) => {
                settings.equalizer = new_equalizer;
                with_player(&player, |player| player.set_equalizer(settings.equalizer));
            }
        }
    }
}

/// Whether `command` leaves the worker's current selection behind: a newer
/// `Play` names the next selection, and a `Stop` ends this one. The three
/// places that drop a selection the UI has already replaced decide with this —
/// the pre-download check in [`superseded_before_any_reply`] and the two
/// post-download checks — so a future command that also replaces the selection
/// only has to be named here.
fn supersedes_selection(command: &Command) -> bool {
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
fn superseded_before_any_reply(queued: &VecDeque<Command>) -> bool {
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
fn drain_pending(receiver: &Receiver<Command>, queued: &mut VecDeque<Command>) {
    while let Ok(command) = receiver.try_recv() {
        queued.push_back(command);
    }
}

/// Whether `command` only asks about the player that is loaded — its position,
/// length, format, spectrum, or finished state — rather than acting on the
/// output. Those queries are held while a preload downloads so they describe
/// the preview a `Play` installs, while every command that changes what is
/// heard is served at once.
fn observes_player(command: &Command) -> bool {
    matches!(
        command,
        Command::Position(_)
            | Command::Duration(_)
            | Command::PlaybackFormat(_)
            | Command::Spectrum(_)
            | Command::Finished(_)
    )
}

/// Starts `url`'s download on a named helper thread and returns the pending
/// download that owns its one-slot result.
fn start_download<D, F>(
    thread_name: &str,
    url: &str,
    fetch: &Arc<F>,
) -> Result<PendingPreload<D>, std::io::Error>
where
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    let (sender, result) = mpsc::channel();
    let fetch = Arc::clone(fetch);
    let thread_url = url.to_string();
    spawn_named(thread_name, move || {
        let _ = sender.send(fetch(&thread_url));
    })?;
    Ok(PendingPreload {
        url: url.to_string(),
        result,
    })
}

/// Starts a `Preload` download, reporting a helper thread that could not
/// start. It then yields no pending download, so the next `Play` of the URL
/// downloads normally instead of the worker waiting for a result that will
/// never arrive.
fn start_preload<D, F>(url: &str, fetch: &Arc<F>) -> Option<PendingPreload<D>>
where
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    match start_download("nostalgia-preload", url, fetch) {
        Ok(pending) => Some(pending),
        Err(error) => {
            eprintln!("{}", preload_failure_report(url, &error));
            None
        }
    }
}

/// Starts the download for a `Play` or a device-switch restart, reporting a
/// helper thread that could not start as a failed play. It then yields no
/// pending download, so the caller treats the committed selection as failed
/// instead of waiting for a result that will never arrive.
fn start_play<D, F>(url: &str, fetch: &Arc<F>) -> Option<PendingPreload<D>>
where
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    match start_download("nostalgia-play", url, fetch) {
        Ok(pending) => Some(pending),
        Err(error) => {
            eprintln!("{}", playback_failure_report(url, &error));
            None
        }
    }
}

/// Publishes a completed preload download into `held`, replacing any preview
/// held for an earlier URL, or logs and drops a failed one.
///
/// The result is read from the pending download's own channel, so only the
/// current download can land here; a superseded download's handle was dropped
/// and its late reply has nowhere to go.
fn settle_finished_preload<D>(
    pending: &mut Option<PendingPreload<D>>,
    held: &mut Option<(String, D)>,
) {
    let Some(finished) = pending.take() else {
        return;
    };
    match finished.result.try_recv() {
        Ok(Ok(preview)) => *held = Some((finished.url, preview)),
        Ok(Err(error)) => {
            eprintln!("{}", preload_failure_report(&finished.url, &error));
        }
        Err(TryRecvError::Empty) => *pending = Some(finished),
        Err(TryRecvError::Disconnected) => {}
    }
}

/// The report for a rejected play download: names the URL that failed and
/// the cause, so a failed play's stderr line says which asset failed rather
/// than only that a download failed. `url` is echoed with `Debug` (matching
/// the play log and the seek report) so a value with control characters reads
/// as escaped text. Pure, like the other report helpers, so the contract is
/// testable without capturing stderr.
pub(in crate::audio) fn playback_failure_report(url: &str, error: &impl Display) -> String {
    format!("audio playback failed for {url:?}: {error}")
}

/// The report for a rejected preload download: names the URL that failed and
/// the cause, so a failed preload's stderr line says which asset failed rather
/// than only that a download failed. `url` is echoed with `Debug` (matching
/// the play log and the play report) so a value with control characters reads
/// as escaped text. Pure, like the other report helpers, so the contract is
/// testable without capturing stderr.
pub(in crate::audio) fn preload_failure_report(url: &str, error: &impl Display) -> String {
    format!("audio preload failed for {url:?}: {error}")
}

/// Opens a fresh player for `preview` at the remembered gain, balance, and
/// equalizer. Both paths that install a new player — the play handler and the
/// preloaded install — build it through here, so a fresh selection always
/// starts with the same settings and the decoded preview queued.
fn new_player<P, D>(
    create_player: &mut impl FnMut(Option<&str>) -> Result<P, String>,
    device_name: Option<&str>,
    settings: PlaybackSettings,
    preview: D,
) -> Result<P, String>
where
    P: WorkerPlayer<Preview = D>,
{
    let next = create_player(device_name)?;
    next.set_volume(settings.volume);
    next.set_balance(settings.balance);
    next.set_equalizer(settings.equalizer);
    next.append(preview);
    Ok(next)
}

/// Installs a held preload's decoded preview: appended to the live player
/// when it has already played to its end — the queue is empty, so the append
/// starts immediately and no download sits between the tracks — or through
/// the fresh-player swap when the previous preview is still sounding, so a
/// mid-track selection still replaces it right away. Both arms start at the
/// remembered gain, balance, and equalizer: the ended player already carries
/// them, and the fresh one is built by [`new_player`]. Returns whether a
/// player accepted the preview; a refused device stops and drops the previous
/// player, so a failed install never leaves the old preview audible under the
/// new selection's name.
fn install_preloaded<P, D>(
    player: &mut Option<P>,
    settings: PlaybackSettings,
    create_player: &mut impl FnMut(Option<&str>) -> Result<P, String>,
    device_name: Option<&str>,
    preview: D,
) -> bool
where
    P: WorkerPlayer<Preview = D>,
{
    match player {
        Some(player) if player.is_finished() => {
            player.append(preview);
            // Resume in case the ended preview was left paused: the UI
            // committed the new track as playing, so it must sound.
            player.play();
            true
        }
        _ => match new_player(create_player, device_name, settings, preview) {
            Ok(next) => {
                *player = Some(next);
                true
            }
            Err(error) => {
                stop_and_drop_player(player);
                eprintln!(
                    "{}",
                    super::device::set_device_failure_report(device_name, &error)
                );
                false
            }
        },
    }
}

/// Publishes a finished `Play` or device-switch restart: installs its decoded
/// preview, drops it when a newer selection is already queued, or stops the
/// old player and counts the failure.
///
/// The pending handle is taken before its result is read, so only the worker's
/// current download can land here; a superseded download's receiver was
/// dropped and its late reply has nowhere to go. A failed play stops and drops
/// the previous player (as `Command::Stop` does), so the old preview is not
/// left audible under the new track's name. A successful install is paused
/// when the user paused the committed selection while it downloaded.
#[allow(clippy::too_many_arguments)]
fn settle_finished_play<P, D>(
    receiver: &Receiver<Command>,
    pending: &mut Option<PendingPreload<D>>,
    queued: &mut VecDeque<Command>,
    player: &mut Option<P>,
    settings: PlaybackSettings,
    create_player: &mut impl FnMut(Option<&str>) -> Result<P, String>,
    device_name: Option<&str>,
    current_url: &mut Option<String>,
    failed_fetches: &mut u32,
    paused: bool,
) where
    P: WorkerPlayer<Preview = D>,
{
    let Some(finished) = pending.take() else {
        return;
    };
    let preview = match finished.result.try_recv() {
        Ok(Ok(preview)) => preview,
        Ok(Err(error)) => {
            stop_and_drop_player(player);
            eprintln!("{}", playback_failure_report(&finished.url, &error));
            *current_url = None;
            *failed_fetches += 1;
            return;
        }
        Err(TryRecvError::Empty) => {
            *pending = Some(finished);
            return;
        }
        Err(TryRecvError::Disconnected) => {
            stop_and_drop_player(player);
            eprintln!(
                "{}",
                playback_failure_report(
                    &finished.url,
                    &"the download thread ended without a result"
                )
            );
            *current_url = None;
            *failed_fetches += 1;
            return;
        }
    };

    // Collect every command that arrived while the download ran. If one
    // supersedes this selection, drop the preview and let the queued command
    // be handled by the outer loop; the UI has already committed the newer
    // state, so playing this one would be the wrong audio under the right
    // title. The successful download still ends the failed run.
    drain_pending(receiver, queued);
    if queued.iter().any(supersedes_selection) {
        *failed_fetches = 0;
        return;
    }

    // A fresh player per track replaces the previous one, so a new selection
    // does not queue behind the old track. It starts at the remembered gain
    // rather than rodio's full-volume default.
    match new_player(create_player, device_name, settings, preview) {
        Ok(next) => {
            if paused {
                next.pause();
            }
            *player = Some(next);
            *current_url = Some(finished.url);
            *failed_fetches = 0;
        }
        Err(error) => {
            stop_and_drop_player(player);
            eprintln!(
                "{}",
                super::device::set_device_failure_report(device_name, &error)
            );
            *current_url = None;
            *failed_fetches += 1;
        }
    }
}
