//! The service-to-message adapter: mapping `AppleMusicService` results onto
//! the UI's `Message`s and reporting failures.
//!
//! A library fetch or playback call returns a `Result`; the `update` loop
//! needs a `Message`. These helpers are the seam between the two: they map a
//! successful result to its `*Loaded`/`TrackPlayed` message, map a failed
//! fetch to its `*LoadFailed` message, and format the stderr report. The
//! fetch helper also carries each browse request's [`RequestGeneration`] so a
//! reply a newer request has superseded is dropped rather than stored. They
//! know the `AppleMusicService` seam and the `Message` type, not the
//! `WinampPlayer` event loop, so they live in their own module, mirroring
//! `views` and `transport`. Each bounded call races its future against
//! [`crate::timeout::with_timeout`], whose generic timer machinery lives in
//! its own module because it knows nothing about the service or the `Message`
//! type.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use iced::Task;

use crate::apple_music::{AppleMusicError, AppleMusicErrorKind, AppleMusicService};
use crate::timeout::with_timeout;

use super::Message;
use super::browse::BrowseList;

/// Runs a playback future through iced's runtime, bounding it with
/// [`with_timeout`] and mapping it to the `TrackPlayed` completion message.
///
/// The playback twin of [`fetch_into`]: a play has no payload to load, only a
/// completion, so success maps straight to `TrackPlayed` while an error is
/// handed to `report_error` first so a failed play is never dropped silently —
/// a backend that rejects a track would otherwise look like the button did
/// nothing. The completion's `committed` flag is that result — `true` only for
/// `Ok` — so a failed or timed-out play never records its track in the history.
/// A backend that never answers is the failure `timeout` exists to
/// bound: without it the play's task would stay pending forever and never emit
/// its completion, so the title recorded for it would linger until some later
/// play pruned it. A timeout is reported with [`play_timeout_report`] and still
/// emits `TrackPlayed`, so the completion path is never stranded. `generation`
/// is the play's place in the playback stream; the completion carries it so
/// `update` can skip pruning the title index on a play a newer selection has
/// superseded. `play` is injected — rather than calling the service directly —
/// so a test can hang it and prove the bound.
pub(super) fn play_into<E, Fut>(
    service: &AppleMusicService,
    track_id: String,
    generation: RequestGeneration,
    timeout: Duration,
    play: impl FnOnce(AppleMusicService, String, RequestGeneration) -> Fut + Send + 'static,
    report_error: impl FnOnce(&E) + Send + 'static,
) -> Task<Message>
where
    E: Send + 'static,
    Fut: Future<Output = Result<(), E>> + Send + 'static,
{
    let service = service.clone();
    let play_generation = generation.issued();
    let report_id = track_id.clone();
    Task::perform(
        async move { with_timeout(timeout, play(service, track_id, generation)).await },
        move |result| {
            let committed = match result {
                Some(Ok(())) => true,
                Some(Err(err)) => {
                    report_error(&err);
                    false
                }
                None => {
                    eprintln!("{}", play_timeout_report(&report_id, timeout));
                    false
                }
            };
            Message::TrackPlayed {
                generation: play_generation,
                committed,
            }
        },
    )
}

/// Runs a transport future through iced's runtime and maps its completion to
/// [`Message::TransportSettled`].
///
/// The transport twin of [`play_into`], for the Play/Pause/Stop transitions:
/// they carry no track and no generation — a pause or stop cannot
/// be superseded by a newer play — so success maps straight to the completion
/// and a backend error is logged through [`transport_failure_report`] first.
/// The completion message exists only so iced re-renders the Now Playing bar
/// after the shared state changes; its payload is ignored. No timeout bounds
/// this call: the service's transport methods lock and send a command to the
/// audio worker, so unlike a fetch or a play they cannot hang on a network.
/// `action` is injected so every transport caller (play/pause toggle, explicit
/// play, pause, stop, and the fading stop) shares the clone-and-report
/// plumbing while each names only the service call it runs.
pub(super) fn transport_into<E, Fut>(
    service: &AppleMusicService,
    context: &'static str,
    action: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
) -> Task<Message>
where
    E: std::fmt::Display + Send + 'static,
    Fut: Future<Output = Result<(), E>> + Send + 'static,
{
    let service = service.clone();
    Task::perform(action(service), move |result| {
        if let Err(err) = result {
            eprintln!("{}", transport_failure_report(context, &err));
        }
        Message::TransportSettled
    })
}

/// Runs a service call in a task and maps its value onto a reply message.
/// The clone-the-service-then-`Task::perform` shape the preview polls, the
/// restored-track lookups, the saved-list writes, the Preferences device
/// queries, and the re-authentication flow repeat, so the plumbing lives here
/// once and each caller names only the service method and the reply it
/// builds. The query closure is injected so a test can hang or fake it; the
/// reply closure captures its own state (epoch, id) and maps the value into
/// the message. This helper adds no timeout: the caller owns any bound the
/// call needs.
pub(super) fn query_into<T, Fut>(
    service: &AppleMusicService,
    query: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    reply: impl FnOnce(T) -> Message + Send + 'static,
) -> Task<Message>
where
    T: Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    let service = service.clone();
    Task::perform(async move { query(service).await }, move |value| {
        reply(value)
    })
}

/// [`query_into`] for a call whose reply may only be applied while the
/// session it was issued under is still the stored one: a saved-list Apple
/// Music create, append, rename, or delete. The session generation is captured
/// when the task is built, before the request starts, and re-checked when the
/// reply is mapped; a reply that lands after [`AppleMusicService::store_session`]
/// or [`AppleMusicService::sign_out`] replaced the session maps to
/// [`Message::Ignored`], so it cannot record a playlist id created in the old
/// account or schedule a cleanup under the next account's credentials.
pub(super) fn session_query_into<T, Fut>(
    service: &AppleMusicService,
    query: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    reply: impl FnOnce(T) -> Message + Send + 'static,
) -> Task<Message>
where
    T: Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    let service = service.clone();
    let reply_service = service.clone();
    let session = service.session_generation();
    Task::perform(async move { query(service).await }, move |value| {
        if reply_service.session_is_current(session) {
            reply(value)
        } else {
            Message::Ignored
        }
    })
}

/// The recovery hint the browse failure report appends when the fetch's
/// error is an auth rejection — Apple Music answered a signed-in request with
/// HTTP 401 or 403, meaning the stored `MusicKit` token has gone stale or
/// revoked. The wording is pinned by a test so the hint cannot drift; it
/// names the `Sign in again` button the panel draws under this report
/// (see [`report_names_auth_failure`]), so a stale token no longer means
/// quitting and relaunching.
pub(in crate::ui) const AUTH_RECOVERY_HINT: &str = "; Apple Music rejected the signed-in request — use the Sign in again button to re-authenticate";

/// Whether a browse failure report names an auth rejection — the case the
/// browse panel answers with its `Sign in again` button. Only
/// [`fetch_failure_report`] appends [`AUTH_RECOVERY_HINT`], and only when the
/// fetch's error kind is [`AppleMusicErrorKind::Auth`], so the hint suffix is
/// the exact marker: a timeout, a plain failure, and a throttled failure
/// (whose own hint names the Retry button) never carry it. Pure, like the
/// report formatters, so the contract is testable without a renderer.
pub(in crate::ui) fn report_names_auth_failure(report: &str) -> bool {
    report.ends_with(AUTH_RECOVERY_HINT)
}

/// The recovery hint the browse failure report appends when the fetch's
/// error is a rate limit — Apple Music answered a signed-in request with
/// HTTP 429, meaning it counted too many requests from this token and asks
/// the client to back off. The failure is transient, so the recovery is a
/// retry rather than a fresh sign-in: the browse panel's Retry button on
/// Artists or a flat list, or reopening a list that has no Retry (an album's
/// or song list, whose fetch is issued through a parent row). Wording pinned
/// by a test, like [`AUTH_RECOVERY_HINT`].
const THROTTLED_RECOVERY_HINT: &str = "; Apple Music is rate-limiting these requests — wait a bit, then retry (the Retry button, or reopen the list)";

/// Formats the browse-fetch failure report: names the fetch that failed
/// (e.g. "loading albums for artist \"The Sample Band\" (id \"artist-1\")")
/// and includes the underlying
/// error. The play path names the offending track; this names the offending
/// query, so a failed browse tells the user which fetch failed and what it
/// was fetching. The same report is both written to stderr and shown in the
/// browse panel (via the `*LoadFailed` message). Kept as a pure function so
/// the report contract is testable without capturing stderr. The error is
/// formatted with `Display`, not `Debug`, so a real backend's error reads as
/// its human-readable cause (see `AppleMusicError`'s `Display` impl) rather
/// than a struct dump. When the error is an auth rejection
/// ([`AppleMusicErrorKind::Auth`], which the REST transport builds for an
/// HTTP 401/403 reply) one hint line naming the recovery — signing in again
/// — is appended, so a user whose token went stale is pointed at the fix;
/// when the error is a rate limit ([`AppleMusicErrorKind::Throttled`], which
/// the REST transport builds for an HTTP 429 reply, its `Retry-After` echoed
/// into the message) one hint naming the recovery — waiting and retrying —
/// is appended, so a throttled user is pointed at the retry the panel offers
/// for that fetch;
/// every other error reports byte-identically to a plain failure's format.
fn fetch_failure_report(context: &str, err: &AppleMusicError) -> String {
    let mut report = format!("music-library fetch failed ({context}): {err}");
    if err.kind() == AppleMusicErrorKind::Auth {
        report.push_str(AUTH_RECOVERY_HINT);
    } else if err.kind() == AppleMusicErrorKind::Throttled {
        report.push_str(THROTTLED_RECOVERY_HINT);
    }
    report
}

#[cfg(test)]
mod report_kind_tests {
    use super::*;

    // The `Sign in again` button the browse panel draws keys on the hint
    // suffix, so the formatter and the predicate must agree in both
    // directions: an auth rejection's report carries the suffix, and a plain
    // failure's, a throttled failure's (whose own hint must not confuse the
    // predicate), and a timeout's never do.
    #[test]
    fn the_auth_hint_marks_its_report_and_only_its_report() {
        let auth = fetch_failure_report(
            "loading favorite artists",
            &AppleMusicError::new_auth("HTTP 401 Unauthorized"),
        );
        assert!(report_names_auth_failure(&auth));

        let plain = fetch_failure_report(
            "loading favorite artists",
            &AppleMusicError::new("HTTP 500 Internal Server Error"),
        );
        assert!(!report_names_auth_failure(&plain));

        let throttled = fetch_failure_report(
            "loading favorite artists",
            &AppleMusicError::new_throttled("HTTP 429 Too Many Requests"),
        );
        assert!(!report_names_auth_failure(&throttled));

        assert!(!report_names_auth_failure(&fetch_timeout_report(
            "loading favorite artists",
            FETCH_TIMEOUT,
        )));
        assert!(!report_names_auth_failure(
            "music-library fetch failed (loading favorite artists): boom"
        ));
    }
}

/// Formats the playback failure report: names the offending track and
/// includes the underlying error. The playback twin of
/// [`fetch_failure_report`], and pure for the same reason — the play path's
/// stderr report is testable without capturing stderr. The error is formatted
/// with `Display` so a real backend's failure reads as its human-readable
/// cause rather than a struct dump.
pub(super) fn play_failure_report<E: std::fmt::Display>(track_id: &str, err: &E) -> String {
    format!("failed to play track {track_id:?}: {err}")
}

/// Formats the replay failure report: names the restored track whose id the
/// library could not resolve and includes the underlying error, the replay
/// twin of [`play_failure_report`] (and pure for the same reason — the
/// stderr report is testable without capturing stderr).
pub(super) fn replay_failure_report<E: std::fmt::Display>(track_id: &str, err: &E) -> String {
    format!("failed to resolve track {track_id:?} for replay: {err}")
}

/// Formats the report for a replayed id the library answered for but does not
/// know: the restored track is missing from the library, so the transport has
/// nothing to replay. Kept apart from [`replay_failure_report`] so a failed
/// lookup never claims the row is missing, and pure so the wording is testable
/// without capturing stderr.
pub(super) fn replay_missing_report(track_id: &str) -> String {
    format!("nothing to replay: restored track {track_id:?} is not in the library")
}

/// Formats the play-url failure report: names the URL whose play failed and
/// includes the underlying error, the direct-URL twin of [`play_failure_report`]
/// (the URL is the track id `play_url` commits, minus its `url:` prefix).
/// Pure, like the other report formatters, so the contract is testable
/// without capturing stderr.
pub(super) fn play_url_failure_report<E: std::fmt::Display>(url: &str, err: &E) -> String {
    format!("failed to play url {url:?}: {err}")
}

/// Formats the transport failure report: names the action that failed (e.g.
/// "pause") and includes the underlying error, the transport twin of
/// [`fetch_failure_report`] and [`play_failure_report`]. Pure, like the other
/// report formatters, so the contract is testable without capturing stderr.
fn transport_failure_report<E: std::fmt::Display>(context: &str, err: &E) -> String {
    format!("transport action failed ({context}): {err}")
}

/// The sequence position of one browse request within its list's request
/// stream, paired with the shared counter naming the list's latest request.
///
/// A slow fetch can finish after a newer request for the same list has
/// already landed; storing that older reply would replace the newer list
/// with stale data — the wrong artist's albums, say. The counter is bumped
/// when a request is issued, so [`Self::is_current`] lets the completion
/// tell whether it is still the newest request and its result may be stored.
/// The counter is an `Arc<AtomicU64>` because the completion runs on iced's
/// executor while the player's UI thread issues later requests against the
/// same counter.
pub(super) struct RequestGeneration {
    issued: u64,
    latest: Arc<AtomicU64>,
}

impl RequestGeneration {
    /// Records a new request as the latest for its list and returns the
    /// generation that request's completion must still match to be stored.
    ///
    /// The `+ 1` wraps rather than overflowing: `fetch_add` already wraps the
    /// counter at `u64::MAX` back to `0`, so a plain `+ 1` on the value it
    /// returns would panic in a debug build at that boundary. Wrapping keeps
    /// `issued` equal to the counter `fetch_add` just stored (and matches
    /// `browse::BrowseList::store`'s epoch bump). Reaching the boundary takes
    /// `2^64` requests, but the two counters should not disagree on how they
    /// step.
    pub(super) fn issue(latest: &Arc<AtomicU64>) -> Self {
        Self {
            issued: latest.fetch_add(1, Ordering::SeqCst).wrapping_add(1),
            latest: Arc::clone(latest),
        }
    }

    /// The generation this request was issued as. Carried through to a play's
    /// completion message so `update` can compare it against the shared
    /// counter and recognize a superseded completion.
    pub(super) fn issued(&self) -> u64 {
        self.issued
    }

    /// Whether this request is still the latest issued for its list. A later
    /// request for the same list makes an earlier completion stale.
    pub(super) fn is_current(&self) -> bool {
        self.issued == self.latest.load(Ordering::SeqCst)
    }
}

/// The longest a browse fetch may run before the UI gives up on it.
///
/// The `loading` flag a navigation sets (see `browse::BrowseList::clear`) only
/// clears when the reply lands, so a backend that never answers would leave
/// the browse panel stuck on "Loading…" forever with no way back. Bounding
/// the wait turns that silent hang into a reported failure, exactly as a
/// returned error does.
pub(super) const FETCH_TIMEOUT: Duration = Duration::from_secs(30);

/// The longest a playback call may run before the UI gives up on it.
///
/// The play path has no loading flag to strand, but a backend that never
/// answers would leave the play's task pending forever, so its `TrackPlayed`
/// completion never fires and the title recorded for it lingers in the
/// player's title index until some later play prunes it. Bounding the wait
/// turns that silent hang into a reported failure and still delivers the
/// completion, exactly as a returned error does.
pub(super) const PLAY_TIMEOUT: Duration = Duration::from_secs(30);

/// Formats the browse-fetch timeout report: names the fetch that timed out
/// and the bound that expired, mirroring [`fetch_failure_report`] so a hung
/// backend is as diagnosable from the log as one that returned an error, and
/// so the panel it is shown in names the failed query. Pure, like the other
/// report formatters, so the contract is testable without capturing stderr.
pub(super) fn fetch_timeout_report(context: &str, timeout: Duration) -> String {
    format!("music-library fetch failed ({context}); timed out after {timeout:?}")
}

/// Formats the playback timeout report: names the track that was being played
/// and states that no track change was committed, mirroring
/// [`fetch_timeout_report`] so a hung backend is as diagnosable from the log as
/// one that returned an error. Pure, like the other report formatters, so the
/// contract is testable without capturing stderr.
fn play_timeout_report(track_id: &str, timeout: Duration) -> String {
    format!(
        "playback failed (playing track {track_id:?}); timed out after {timeout:?}, leaving the current track unchanged"
    )
}

/// Runs a library-fetch future through iced's runtime, mapping its `Result`
/// onto the matching message: the `*Loaded` message built by `loaded` on
/// success, or the `*LoadFailed` message built by `failed` on a returned
/// error or a timeout (after the cause is reported to stderr via
/// [`fetch_failure_report`] or [`fetch_timeout_report`], whose report is the
/// string handed to `failed`). `context` names the fetch —
/// "loading favorite artists", "loading albums for artist \"The Sample Band\"
/// (id \"artist-1\")", "loading songs from album \"The Sample Band - First
/// Record\" (id \"album-1\")", or "searching the library for \"zzz\"" — so a
/// failed browse reports *which*
/// query failed and what it was fetching, not just that a fetch failed.
/// `generation` names the request's place in its list's stream: when a newer
/// request for the same list has been issued by the time this fetch completes,
/// the reply is superseded and becomes [`Message::Ignored`] instead of
/// overwriting the newer list. The reply is also bound to the session the
/// fetch was issued under; a sign-in that stored another session makes it
/// stale for the same reason. Both checks run on iced's executor thread, so
/// the mapped reply is also stamped with the request and session generations
/// (as [`Message::BrowseReply`]) for `update` to re-check on the UI thread,
/// where the store happens — a navigation or sign-in in between must still
/// drop the reply. `timeout` bounds the wait via [`with_timeout`],
/// so a backend that never answers is reported as a failed fetch instead of
/// leaving the panel on "Loading…". [`fetch_level`] drives every browse-level
/// fetch through here, so no arm repeats the clone-the-service-then-
/// `Task::perform` boilerplate.
pub(super) fn fetch_into<T, Fut>(
    service: &AppleMusicService,
    context: String,
    generation: RequestGeneration,
    timeout: Duration,
    fetch: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    loaded: impl Fn(Vec<T>) -> Message + Send + 'static,
    failed: impl Fn(String) -> Message + Send + 'static,
) -> Task<Message>
where
    T: Send + 'static,
    Fut: Future<Output = Result<Vec<T>, AppleMusicError>> + Send + 'static,
{
    let service = service.clone();
    let reply_service = service.clone();
    let session = service.session_generation();
    Task::perform(
        async move { with_timeout(timeout, fetch(service)).await },
        move |result| {
            if !generation.is_current() || !reply_service.session_is_current(session) {
                return Message::Ignored;
            }
            let reply = match result {
                Some(Ok(items)) => loaded(items),
                Some(Err(err)) => {
                    let report = fetch_failure_report(&context, &err);
                    eprintln!("{report}");
                    failed(report)
                }
                None => {
                    let report = fetch_timeout_report(&context, timeout);
                    eprintln!("{report}");
                    failed(report)
                }
            };
            Message::BrowseReply {
                issued: generation.issued(),
                session,
                reply: Box::new(reply),
            }
        },
    )
}

/// Starts one browse-level fetch: clears `list` and marks it loading (the
/// [`BrowseList::clear`] step before every browse request), issues the
/// request's generation, and hands both to [`fetch_into`].
///
/// Every browse fetch — the artists load, the navigation arms' albums and
/// songs loads, the flat-list and Playlists loads, and the library search's
/// songs load — repeats the same clear-then-issue-then-fetch sequence. Issuing
/// the request without clearing first would let the previous level's rows
/// render, and be pressed, while the reply is in flight, so the ordering lives
/// here once instead of at each arm. `list` and `service` are separate borrows
/// of the player's fields, so a caller can pass `&mut player.songs` and
/// `&player.apple_music_service` together.
pub(super) fn fetch_level<T, Fut>(
    list: &mut BrowseList<T>,
    service: &AppleMusicService,
    context: String,
    fetch: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    loaded: impl Fn(Vec<T>) -> Message + Send + 'static,
    failed: impl Fn(String) -> Message + Send + 'static,
) -> Task<Message>
where
    T: Send + 'static,
    Fut: Future<Output = Result<Vec<T>, AppleMusicError>> + Send + 'static,
{
    list.clear();
    let generation = list.begin_fetch();
    fetch_into(
        service,
        context,
        generation,
        FETCH_TIMEOUT,
        fetch,
        loaded,
        failed,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // The playback twin of `fetch_timeout_report`'s test: a hung play's report
    // must name the track and the bound that expired, so it is as diagnosable
    // from the log as a returned error. Pinned so the wording can't drift.
    #[test]
    fn play_timeout_report_names_the_track_and_the_bound() {
        // Format with the production `PLAY_TIMEOUT`, not a test-local
        // literal: the report the app logs must describe the bound the app
        // actually applies, so the expected wording below pins the constant
        // too. A test-local 30s would pass even if the production constant
        // changed, leaving the log naming a bound nothing enforces.
        let report = play_timeout_report("song-1", PLAY_TIMEOUT);
        assert_eq!(
            report,
            "playback failed (playing track \"song-1\"); timed out after 30s, leaving the current track unchanged"
        );
    }

    #[test]
    fn fetch_failure_report_names_the_fetch_and_includes_the_error() {
        // The browse error report must identify the failing query (the fetch
        // context plus the underlying error), not just say a fetch failed —
        // otherwise a broken backend would log identical lines for several
        // browse paths with no way to tell which query failed. The format is
        // pinned here so the contract can't drift.
        let report = fetch_failure_report(
            "loading albums for artist \"artist-1\"",
            &AppleMusicError::new("boom"),
        );
        assert_eq!(
            report,
            "music-library fetch failed (loading albums for artist \"artist-1\"): boom"
        );
    }

    // An auth rejection (a 401/403 the transport classified as
    // `AppleMusicErrorKind::Auth`) is the one failure whose report names the
    // recovery — signing in again — because the message alone reads like any
    // other REST failure with no hint the stored token went stale. The full
    // format is pinned here so the hint's wording and placement cannot drift.
    // The hint is spelled out as a literal rather than interpolating
    // `AUTH_RECOVERY_HINT`: expecting the production constant would pass no
    // matter how the user-visible sentence was reworded, leaving the wording
    // free to drift.
    #[test]
    fn an_auth_error_report_appends_the_sign_in_hint() {
        let report = fetch_failure_report(
            "loading favorite artists",
            &AppleMusicError::new_auth("HTTP 401 Unauthorized: Invalid developer token"),
        );
        assert_eq!(
            report,
            "music-library fetch failed (loading favorite artists): \
             HTTP 401 Unauthorized: Invalid developer token; Apple Music rejected the \
             signed-in request — use the Sign in again button to re-authenticate"
        );
    }

    // A rate limit (a 429 the transport classified as
    // `AppleMusicErrorKind::Throttled`) is the other failure whose report
    // names the recovery — waiting and retrying — because a throttle is
    // transient and the message alone reads like a hard failure. The full
    // format is pinned here too; the plain-error pin above already proves a
    // non-throttled report carries no hint (`AppleMusicError::new` builds
    // `Other`).
    #[test]
    fn a_throttled_error_report_appends_the_retry_hint() {
        let report = fetch_failure_report(
            "loading favorite artists",
            &AppleMusicError::new_throttled("HTTP 429 Too Many Requests (retry after 5 s)"),
        );
        assert_eq!(
            report,
            format!(
                "music-library fetch failed (loading favorite artists): \
                 HTTP 429 Too Many Requests (retry after 5 s)\
                 {THROTTLED_RECOVERY_HINT}"
            )
        );
    }

    #[test]
    fn play_failure_report_names_the_track_and_includes_the_error() {
        // The playback error report is the sibling of the browse one: it must
        // name the offending track and include the underlying error, so a
        // rejected play is diagnosable from the log. `Display` formatting is
        // pinned here too — `&str` renders bare, so a regression to `Debug`
        // would quote it as `"boom"`.
        let report = play_failure_report("track-1", &"boom");
        assert_eq!(report, "failed to play track \"track-1\": boom");
    }

    #[test]
    fn play_url_failure_report_names_the_url_and_includes_the_error() {
        // The URL play report must name which URL failed and carry the
        // service's cause, so a refused URL is as diagnosable from the log as
        // a failed track play. `Display` formatting is pinned here too —
        // `&str` renders bare, so a regression to `Debug` would quote it.
        let report = play_url_failure_report("https://example.com/live", &"boom");
        assert_eq!(
            report,
            "failed to play url \"https://example.com/live\": boom"
        );
    }

    #[test]
    fn transport_failure_report_names_the_action_and_includes_the_error() {
        // The transport report must name which transition failed ("pause")
        // and carry the backend's cause, so a rejected pause, resume, stop, or
        // toggle is as diagnosable from the log as a failed fetch or play.
        // `Display` formatting is pinned here too — `&str` renders bare, so a
        // regression to `Debug` would quote it as `"boom"`.
        let report = transport_failure_report("pause", &"boom");
        assert_eq!(report, "transport action failed (pause): boom");
    }

    // The relaunch replay's failure report is the sibling of the play and
    // transport ones: `resolve_replay_song` logs it when the saved id's
    // library lookup fails, so a boot replay that stays silent must still
    // name the id it tried and the cause that stopped it, as its doc
    // promises. The wording is pinned verbatim because it is what tells this
    // line apart from a play or transport failure in the same startup log
    // (`resolve`, not `play` — the lookup failed, nothing was handed to the
    // backend), and `Display` formatting is pinned too: `&str` renders bare,
    // so a regression to `Debug` would quote the cause as
    // `"library unavailable"`.
    #[test]
    fn replay_failure_report_names_the_track_and_includes_the_error() {
        let report = replay_failure_report("saved-track", &"library unavailable");
        assert_eq!(
            report,
            "failed to resolve track \"saved-track\" for replay: library unavailable"
        );
    }

    // The missing-row report is only for an id the library answered for and
    // does not know. It is a separate line from the failed-lookup report above
    // because claiming the row is missing when the lookup itself failed would
    // misdirect the reader; the wording is pinned for that distinction.
    #[test]
    fn replay_missing_report_names_the_track_and_the_missing_row() {
        let report = replay_missing_report("gone-track");
        assert_eq!(
            report,
            "nothing to replay: restored track \"gone-track\" is not in the library"
        );
    }

    // The timeout report names the fetch and the bound that expired, so a
    // hung backend is as diagnosable from the log as one that returned an
    // error. Pinned so the wording can't drift.
    #[test]
    fn fetch_timeout_report_names_the_fetch_and_the_bound() {
        // The playback report's twin: format with the production
        // `FETCH_TIMEOUT` so the wording pins the bound the browse path
        // actually applies.
        let report = fetch_timeout_report("loading favorite artists", FETCH_TIMEOUT);
        assert_eq!(
            report,
            "music-library fetch failed (loading favorite artists); timed out after 30s"
        );
    }

    // `FETCH_TIMEOUT` and `PLAY_TIMEOUT` are production behavior — how long a
    // hung backend may run before the UI gives up (reporting the fetch as
    // failed, or leaving the current track unchanged) — and every fetch and play
    // in `ui` passes one of them. The report tests above pin their wording
    // through these constants; this test states the documented bound itself, so
    // a change to either value (a zero bound would abandon every fetch and play
    // instantly) fails here rather than only through a report string.
    #[test]
    fn fetch_and_play_timeouts_are_the_documented_thirty_seconds() {
        assert_eq!(FETCH_TIMEOUT, Duration::from_secs(30));
        assert_eq!(PLAY_TIMEOUT, Duration::from_secs(30));
    }

    // The counter wraps at `u64::MAX` instead of overflowing. `fetch_add`
    // already wraps the atomic back to `0`, so the `+ 1` that derives `issued`
    // from the value it returns must wrap too, or a debug build would panic at
    // the boundary and leave `issued` disagreeing with the counter. Seeded at
    // `u64::MAX` because that is the only value the next `fetch_add` wraps
    // from, and pinning `is_current` keeps the wrapped generation usable.
    #[test]
    fn issue_wraps_the_generation_counter_at_the_maximum() {
        let latest = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(u64::MAX));
        let generation = RequestGeneration::issue(&latest);
        assert_eq!(generation.issued(), 0);
        assert!(generation.is_current());
    }

    // A later request for the same list makes an earlier one stale, while a
    // request on a different list's counter is unaffected.
    #[test]
    fn a_newer_request_makes_the_older_one_stale_on_the_same_counter_only() {
        let latest = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let other = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let first = RequestGeneration::issue(&latest);
        let elsewhere = RequestGeneration::issue(&other);
        assert_eq!(first.issued(), 1);
        assert!(first.is_current());

        let second = RequestGeneration::issue(&latest);
        assert_eq!(second.issued(), 2);
        assert!(!first.is_current(), "the superseded request must be stale");
        assert!(second.is_current());
        assert!(elsewhere.is_current(), "another list's counter is separate");
    }
}
