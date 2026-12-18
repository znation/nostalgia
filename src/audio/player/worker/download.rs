//! The worker's helper-thread preview downloads: starting a download, settling
//! a finished one, and installing the preview it produced.
//!
//! [`super::serve_commands_with`] owns the command loop and calls in here; the
//! pending handles it holds are defined in [`command`](super::command). The download
//! result channel belongs to one handle, so a reply that arrives after the UI
//! moved past its download has nowhere to land and can never install audio
//! under a newer selection's name. The helper threads are capped at
//! [`MAX_IN_FLIGHT_DOWNLOADS`], so a fetch that never returns cannot leave one
//! abandoned thread per track change.

use std::collections::VecDeque;
use std::fmt::Display;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, OnceLock};

use crate::music_error::AppleMusicError;
use crate::threads::spawn_named;

use super::command::{
    Command, PendingPreload, drain_pending, observes_player, supersedes_selection,
};
use super::{PlaybackSettings, WorkerPlayer, stop_and_drop_player};

/// The most preview-download helper threads that may still be running at once.
///
/// The request's own bound cannot interrupt a blocking resolver call that
/// never returns, and a superseded download's helper has no way to be
/// cancelled. Repeated plays or preloads against such a fetch would otherwise
/// leave one abandoned thread per track change for the life of the process.
/// At the cap, a new download is refused at once and the next play or preload
/// tries again after a slot frees.
const MAX_IN_FLIGHT_DOWNLOADS: usize = 16;

/// The process-wide count of preview-download helpers still inside their
/// fetch, shared by the `Play` and `Preload` paths.
static IN_FLIGHT_DOWNLOADS: OnceLock<Arc<AtomicUsize>> = OnceLock::new();

fn in_flight_downloads() -> Arc<AtomicUsize> {
    Arc::clone(IN_FLIGHT_DOWNLOADS.get_or_init(|| Arc::new(AtomicUsize::new(0))))
}

/// Frees a download's slot when its helper returns, panics, or is dropped
/// after the spawn fails.
struct InFlightDownload(Arc<AtomicUsize>);

impl Drop for InFlightDownload {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Starts a download helper on a named thread; injectable so a test can make
/// the OS-style spawn refusal deterministic.
type DownloadSpawn = fn(&str, Box<dyn FnOnce() + Send + 'static>) -> std::io::Result<()>;

/// The production spawn seam: a detached thread through the crate's fallible
/// named spawner.
fn spawn_download(
    thread_name: &str,
    work: Box<dyn FnOnce() + Send + 'static>,
) -> std::io::Result<()> {
    spawn_named(thread_name, work)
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
    start_download_with_cap(
        thread_name,
        url,
        fetch,
        MAX_IN_FLIGHT_DOWNLOADS,
        in_flight_downloads(),
        spawn_download,
    )
}

/// [`start_download`] with its cap, counter, and spawner injected, so a test
/// can prove a stalled fetch spends a slot, a spent cap refuses the next
/// download without waiting out the production cap, and a refused spawn frees
/// the slot it took.
fn start_download_with_cap<D, F>(
    thread_name: &str,
    url: &str,
    fetch: &Arc<F>,
    cap: usize,
    in_flight: Arc<AtomicUsize>,
    spawn: DownloadSpawn,
) -> Result<PendingPreload<D>, std::io::Error>
where
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    if in_flight.fetch_add(1, Ordering::SeqCst) >= cap {
        in_flight.fetch_sub(1, Ordering::SeqCst);
        return Err(std::io::Error::other(format!(
            "all {cap} preview downloads are still in flight; refusing another until one finishes"
        )));
    }
    let slot = InFlightDownload(in_flight);
    let (sender, result) = mpsc::channel();
    let fetch = Arc::clone(fetch);
    let thread_url = url.to_string();
    spawn(
        thread_name,
        Box::new(move || {
            let _slot = slot;
            let _ = sender.send(fetch(&thread_url));
        }),
    )?;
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
/// held for an earlier URL, or reports and drops a failed one.
///
/// The result is read from the pending download's own channel, so only the
/// current download can land here; a superseded download's handle was dropped
/// and its late reply has nowhere to go. Both a fetch error and a helper that
/// ends without sending a result are reported through `report` with the URL and
/// cause, so a preload thread that panicked is not silently lost; the preload
/// is advisory, so the report is the only notice it gets.
pub(super) fn settle_finished_preload<D>(
    pending: &mut Option<PendingPreload<D>>,
    held: &mut Option<(String, D)>,
    mut report: impl FnMut(&str),
) {
    let Some(finished) = pending.take() else {
        return;
    };
    match finished.result.try_recv() {
        Ok(Ok(preview)) => *held = Some((finished.url, preview)),
        Ok(Err(error)) => {
            report(&preload_failure_report(&finished.url, &error));
        }
        Err(TryRecvError::Empty) => *pending = Some(finished),
        Err(TryRecvError::Disconnected) => {
            report(&preload_failure_report(
                &finished.url,
                &"the download thread ended without a result",
            ));
        }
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

/// Orders the worker's two pending queues after a `Play` download failed.
///
/// The success path below drains the channel and moves the deferred player
/// queries ahead of the drained batch, so a query waiting for the settled
/// selection is answered before newer work starts the next selection. The
/// failure path has to do the same: the failed download's deferred queries
/// are waiting for the selection that just ended, and a later command drained
/// into `queued` — often the next selection's `Play`, or a `Finished` for a
/// selection whose download has not even started — must not jump ahead of
/// them and be answered from a `failed_fetches` that does not yet include
/// this failure. A `Stop`, or a `Play` with no query waiting, still supersedes
/// and is left for the outer loop to serve first; the failed run's count was
/// already spent by the failure itself, so nothing is reset here.
fn order_waited_queries_ahead_of_drained(
    receiver: &Receiver<Command>,
    queued: &mut VecDeque<Command>,
    deferred: &mut VecDeque<Command>,
) {
    drain_pending(receiver, queued);
    let query_waits = deferred.iter().any(observes_player);
    let superseded = queued.iter().any(|command| {
        matches!(command, Command::Stop) || (!query_waits && supersedes_selection(command))
    });
    if superseded {
        return;
    }
    if query_waits && !queued.is_empty() {
        deferred.extend(queued.drain(..));
        std::mem::swap(deferred, queued);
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
            order_waited_queries_ahead_of_drained(receiver, queued, deferred);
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
            order_waited_queries_ahead_of_drained(receiver, queued, deferred);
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
    // state.
    let query_waits = deferred.iter().any(observes_player);
    let superseded = queued.iter().any(|command| {
        matches!(command, Command::Stop) || (!query_waits && supersedes_selection(command))
    });
    if superseded {
        *failed_fetches = 0;
        return;
    }
    // The deferred commands arrived before the drained batch — the worker
    // received them from the channel before this settle drained it, and the
    // channel is first-in-first-out — but the loop serves `queued` ahead of
    // `deferred`, so without this merge the drained batch would jump ahead of
    // whatever waits deferred. A waiting query is the case the merge was added
    // for, but a deferred `Preload` is the same story: a `Preload` that
    // arrived while this download ran waits deferred, and a query drained
    // after it must not be answered before that `Preload` has even started its
    // own download — a `Play` of the preloaded URL would then find no held
    // preview and download it again. Move the deferred commands ahead of the
    // drained batch whenever the drained batch has anything and the deferred
    // side still holds commands.
    if !deferred.is_empty() && !queued.is_empty() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    // A stalled fetch spends its slot, so a download past the cap is refused
    // instead of spawning another helper that may never return. Releasing the
    // stalled fetch frees the slot and admits the next download.
    #[test]
    fn a_download_refuses_another_when_the_cap_is_spent_on_a_stalled_fetch() {
        let calls = Arc::new(AtomicUsize::new(0));
        let (release, blocked) = mpsc::channel::<()>();
        let blocked = Arc::new(std::sync::Mutex::new(blocked));
        let fetch_calls = Arc::clone(&calls);
        let fetch = Arc::new(move |_url: &str| -> Result<(), AppleMusicError> {
            if fetch_calls.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = blocked
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .recv();
            }
            Ok(())
        });
        let in_flight = Arc::new(AtomicUsize::new(0));

        let first = start_download_with_cap(
            "nostalgia-test-download",
            "u1",
            &fetch,
            1,
            Arc::clone(&in_flight),
            spawn_download,
        )
        .expect("the first download starts");
        let error = match start_download_with_cap::<(), _>(
            "nostalgia-test-download",
            "u2",
            &fetch,
            1,
            Arc::clone(&in_flight),
            spawn_download,
        ) {
            Ok(_) => panic!("a download past the cap must be refused"),
            Err(error) => error,
        };
        assert_eq!(error.kind(), std::io::ErrorKind::Other);
        assert!(
            error
                .to_string()
                .contains("all 1 preview downloads are still in flight"),
            "the refusal must name the spent cap, got: {error}"
        );
        assert_eq!(in_flight.load(Ordering::SeqCst), 1);

        release
            .send(())
            .expect("the stalled fetch is still waiting");
        let deadline = Instant::now() + Duration::from_secs(5);
        while in_flight.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            in_flight.load(Ordering::SeqCst),
            0,
            "the finished fetch frees its slot"
        );

        let third = start_download_with_cap(
            "nostalgia-test-download",
            "u3",
            &fetch,
            1,
            Arc::clone(&in_flight),
            spawn_download,
        )
        .expect("the freed slot admits the next download");
        drop(third);
        drop(first);
    }

    // A spawn the OS refuses must free the slot taken before it, so a refused
    // download cannot leave the cap one slot smaller for every later play or
    // preload. The spawner is injected so the refusal is deterministic.
    #[test]
    fn a_refused_download_spawn_frees_its_slot() {
        let in_flight = Arc::new(AtomicUsize::new(0));
        let fetch = Arc::new(|_url: &str| -> Result<(), AppleMusicError> { Ok(()) });

        let refused = start_download_with_cap::<(), _>(
            "nostalgia-test-download",
            "u1",
            &fetch,
            1,
            Arc::clone(&in_flight),
            |_name, _work| Err(std::io::Error::other("no threads")),
        );
        let error = match refused {
            Ok(_) => panic!("a download whose helper thread cannot start must be refused"),
            Err(error) => error,
        };
        assert_eq!(error.to_string(), "no threads");
        assert_eq!(
            in_flight.load(Ordering::SeqCst),
            0,
            "a refused spawn must not spend one of the cap's slots"
        );

        let served = start_download_with_cap::<(), _>(
            "nostalgia-test-download",
            "u2",
            &fetch,
            1,
            Arc::clone(&in_flight),
            spawn_download,
        );
        assert!(
            served.is_ok(),
            "the download after a refused spawn is served, not refused for a slot the spawn never used"
        );
        drop(served);
    }

    // A fetch that panics unwinds its helper before it can send a result, and
    // the guard must still free the slot: a leaked slot would shrink the cap
    // for the life of the process. The panic is expected and printed by the
    // detached helper thread.
    #[test]
    fn a_panicking_fetch_frees_its_slot() {
        let (entered, entered_fetch) = mpsc::channel::<()>();
        let entered = Arc::new(std::sync::Mutex::new(entered));
        let calls = Arc::new(AtomicUsize::new(0));
        let fetch_calls = Arc::clone(&calls);
        let fetch = Arc::new(move |_url: &str| -> Result<(), AppleMusicError> {
            if fetch_calls.fetch_add(1, Ordering::SeqCst) == 0 {
                let _ = entered
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .send(());
                panic!("injected download fetch panic");
            }
            Ok(())
        });
        let in_flight = Arc::new(AtomicUsize::new(0));

        let first = start_download_with_cap(
            "nostalgia-test-download",
            "u1",
            &fetch,
            1,
            Arc::clone(&in_flight),
            spawn_download,
        )
        .expect("the panicking download starts");
        entered_fetch
            .recv_timeout(Duration::from_secs(5))
            .expect("the injected fetch must run");

        let deadline = Instant::now() + Duration::from_secs(5);
        while in_flight.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            in_flight.load(Ordering::SeqCst),
            0,
            "a panicking fetch must free its slot instead of shrinking the cap"
        );

        let served = start_download_with_cap(
            "nostalgia-test-download",
            "u2",
            &fetch,
            1,
            Arc::clone(&in_flight),
            spawn_download,
        );
        assert!(
            served.is_ok(),
            "the download after a panicking fetch is served, not refused for a slot the panic never released"
        );

        let deadline = Instant::now() + Duration::from_secs(5);
        while in_flight.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            in_flight.load(Ordering::SeqCst),
            0,
            "the served download frees its slot when it returns"
        );
        drop(served);
        drop(first);
    }

    // A preload helper that panics drops its result sender without sending,
    // so the pending download's channel disconnects. That is a failed
    // preload, not a silent success: it must be reported with the URL and
    // cause like a fetch error, while the result is still dropped and no
    // held preview is replaced. The reporter is injected so the contract is
    // testable without capturing stderr.
    #[test]
    fn a_preload_failure_and_a_helper_that_ends_without_a_result_are_reported() {
        let mut reports = Vec::new();

        let (sender, receiver) = mpsc::channel();
        sender
            .send(Err::<(), _>(AppleMusicError::new(
                "the preview download failed",
            )))
            .expect("the test controls the preload result");
        drop(sender);
        let mut pending = Some(PendingPreload {
            url: "failed".to_string(),
            result: receiver,
        });
        let mut held = Some(("held".to_string(), ()));
        settle_finished_preload(&mut pending, &mut held, |line| {
            reports.push(line.to_string());
        });
        assert!(pending.is_none(), "a settled download leaves no pending");
        assert_eq!(
            held,
            Some(("held".to_string(), ())),
            "a failed preload must leave the held preview alone"
        );

        let (sender, receiver) = mpsc::channel::<Result<(), AppleMusicError>>();
        drop(sender);
        let mut pending = Some(PendingPreload {
            url: "disconnected".to_string(),
            result: receiver,
        });
        settle_finished_preload(&mut pending, &mut held, |line| {
            reports.push(line.to_string());
        });
        assert!(pending.is_none(), "an ended helper leaves no pending");

        assert_eq!(
            reports,
            vec![
                r#"audio preload failed for "failed": the preview download failed"#.to_string(),
                r#"audio preload failed for "disconnected": the download thread ended without a result"#
                    .to_string(),
            ]
        );
    }
}
