//! The audio worker thread: device-open readiness and the loop that drives one
//! player, with its command protocol and queue bookkeeping in [`command`]; the
//! helper-thread preview downloads the loop starts and settles live in
//! [`download`].
//!
//! [`Command`] is the seam between [`RodioOutput`](super::RodioOutput) and the
//! thread that owns the device. [`serve_commands`] is generic over the
//! [`WorkerPlayer`] it drives and the previews it fetches, so its state
//! transitions are testable without an output device; [`run_worker`] supplies
//! the production `RodioPlayer` and the guarded preview download.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use crate::music_error::AppleMusicError;

use super::super::preview::{PreviewCache, fetch_audio_cached, preview_agent, stream_agent};
use super::super::{EqSnapshot, PlaybackFormat, Spectrum};
use super::rodio_player::RodioPlayer;

mod command;
mod download;

pub(in crate::audio) use self::command::Command;
use self::command::{
    NextCommand, PendingPreload, abandon_pending_play, defer_player_query, drain_pending,
    next_command, observes_player, superseded_before_any_reply,
};
use self::download::{
    install_preloaded, settle_finished_play, settle_finished_preload, start_play, start_preload,
};
#[cfg(test)]
pub(in crate::audio) use self::download::{playback_failure_report, preload_failure_report};

/// How many `Play` downloads in a row may fail before a finished query stops
/// reporting the missing player as ended.
const MAX_CONSECUTIVE_FETCH_FAILURES: u32 = 5;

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
pub(super) fn stop_and_drop_player<P: WorkerPlayer>(player: &mut Option<P>) {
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
/// A failed `Play` — a download that cannot be fetched or a preloaded install
/// whose device open fails — stops and drops the previous player before
/// logging. By the time the worker handles a selection, `play_track` has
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
/// committed track's name — unless a player query is already deferred for
/// the finished selection, which is answered against it before that `Play`
/// starts. A queued `Play` that a still-newer queued `Play`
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
    // Consecutive preview failures, each leaving no player for a selection
    // the UI already shows as playing: a `Play` download, a preloaded install,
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
    // same order a query behind a download has always waited in. The queue is
    // bounded by `MAX_DEFERRED_PLAYER_QUERIES` (see `defer_player_query`), so
    // tick-by-tick polling of a download that never settles cannot grow it
    // without bound. A `Preload` that arrives while a `Play` downloads also
    // waits here: its successor work can start once the committed selection
    // has installed.
    let mut deferred: VecDeque<Command> = VecDeque::new();
    loop {
        // Publish a download that finished while the worker served other
        // commands: a held successor, or the commit's preview ready to install.
        settle_finished_play(
            &receiver,
            &mut pending_play,
            &mut queued,
            &mut deferred,
            &mut player,
            settings,
            &mut create_player,
            device_name.as_deref(),
            &mut current_url,
            &mut failed_fetches,
            paused,
        );
        settle_finished_preload(&mut pending_preload, &mut preload, |line| {
            eprintln!("{line}")
        });

        let command = match next_command(
            &receiver,
            &mut queued,
            &mut deferred,
            pending_preload.is_some() || pending_play.is_some(),
        ) {
            NextCommand::Command(command) => command,
            NextCommand::Poll => continue,
            NextCommand::Stop => break,
        };
        // A download must not hold back the transport or the gain, so only
        // the player queries wait for it to settle. A `Preload` also waits
        // behind a `Play` download, so its speculative fetch cannot race the
        // committed selection's install.
        if (pending_play.is_some() || pending_preload.is_some()) && observes_player(&command) {
            defer_player_query(&mut deferred, command);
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
                    abandon_pending_play(&mut pending_play, &mut failed_fetches);
                    continue;
                }
                // A new selection supersedes any download still running: a
                // preload's audio is no longer the likely successor, and an
                // older selection's preview would install under this one's
                // name. Both are dropped unheard; abandoning the older
                // selection's download ends any failed run it was part of.
                pending_preload = None;
                abandon_pending_play(&mut pending_play, &mut failed_fetches);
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
                let failed = if let Some((_, preview)) = matched {
                    !install_preloaded(
                        &mut player,
                        settings,
                        &mut create_player,
                        device_name.as_deref(),
                        preview,
                    )
                } else if let Some(pending) = start_play(&url, &fetch) {
                    // Download on a helper thread so the transport, gain,
                    // and seek stay live while the selection fetches. Its
                    // result installs only while this handle is still the
                    // pending selection (see `settle_finished_play`).
                    pending_play = Some(pending);
                    false
                } else {
                    true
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
