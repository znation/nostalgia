//! The worker's helper-thread preview downloads: starting a download, settling
//! a finished one, and installing the preview it produced.
//!
//! [`super::serve_commands_with`] owns the command loop and calls in here; the
//! pending handles it holds are defined in the parent module. The download
//! result channel belongs to one handle, so a reply that arrives after the UI
//! moved past its download has nowhere to land and can never install audio
//! under a newer selection's name.

use std::collections::VecDeque;
use std::fmt::Display;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::music_error::AppleMusicError;
use crate::threads::spawn_named;

use super::{
    Command, PendingPreload, PlaybackSettings, WorkerPlayer, drain_pending, observes_player,
    stop_and_drop_player, supersedes_selection,
};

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
pub(super) fn start_preload<D, F>(url: &str, fetch: &Arc<F>) -> Option<PendingPreload<D>>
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
pub(super) fn start_play<D, F>(url: &str, fetch: &Arc<F>) -> Option<PendingPreload<D>>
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
pub(super) fn settle_finished_preload<D>(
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
pub(super) fn install_preloaded<P, D>(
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
                    super::super::device::set_device_failure_report(device_name, &error)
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
pub(super) fn settle_finished_play<P, D>(
    receiver: &Receiver<Command>,
    pending: &mut Option<PendingPreload<D>>,
    queued: &mut VecDeque<Command>,
    deferred: &mut VecDeque<Command>,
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
    // A deferred query is waiting for the selection this download produced, so
    // a newer `Play` the drain just collected must not supersede it: the query
    // has to be answered against this selection before the newer one starts.
    // A `Stop` still supersedes, since the waiting queries answer the stopped
    // state. The deferred commands arrived before the drained batch, so move
    // them ahead of it and let the outer loop serve the waiting query first.
    let query_waits = deferred.iter().any(observes_player);
    let superseded = queued.iter().any(|command| {
        matches!(command, Command::Stop) || (!query_waits && supersedes_selection(command))
    });
    if superseded {
        *failed_fetches = 0;
        return;
    }
    if query_waits && !queued.is_empty() {
        deferred.extend(queued.drain(..));
        std::mem::swap(deferred, queued);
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
                super::super::device::set_device_failure_report(device_name, &error)
            );
            *current_url = None;
            *failed_fetches += 1;
        }
    }
}
