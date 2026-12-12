//! The service-to-message adapters: mapping `AppleMusicService` results onto
//! the UI's `Message`s.
//!
//! A library fetch or playback call returns a `Result`; the `update` loop
//! needs a `Message`. These helpers are the seam between the two: they map a
//! successful result to its `*Loaded`/`TrackPlayed` message, map a failed
//! fetch to its `*LoadFailed` message, and format the stderr report with the
//! pure formatters in the `reports` submodule. The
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

use crate::apple_music::{AppleMusicError, AppleMusicService};
use crate::timeout::with_timeout;

use super::Message;
use super::browse::BrowseList;

mod reports;

#[cfg(test)]
pub(in crate::ui) use reports::AUTH_RECOVERY_HINT;
pub(in crate::ui) use reports::{
    fetch_failure_report, fetch_timeout_report, play_failure_report, play_url_failure_report,
    replay_failure_report, replay_missing_report, report_names_auth_failure,
};
use reports::{play_timeout_report, transport_failure_report};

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
/// builds. The query closure is injected so the caller names its own service
/// method and moves its owned inputs into the future; the reply closure
/// captures its own state (epoch, id) and maps the value into the message.
/// This helper adds no timeout: the caller owns any bound the call needs.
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

    /// Wraps a mapped `reply` in [`Message::BrowseReply`], stamped with this
    /// request's generation and the `session` the request was issued under, so
    /// `update` can re-check both on the UI thread before storing the reply.
    /// Every browse reply — [`fetch_into`]'s and the saved-list resolver's —
    /// carries the same two stamps, built here once instead of at each mapper.
    pub(super) fn stamp(&self, session: u64, reply: Message) -> Message {
        Message::BrowseReply {
            issued: self.issued,
            session,
            reply: Box::new(reply),
        }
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

/// The report a browse list records when a stored-session change superseded
/// its in-flight fetch. The old reply's rows and error are not stored (they
/// belong to the replaced account or the signed-out state), but the loading
/// flag it left behind must still clear, or the panel would sit on
/// "Loading…" with no reply ever coming.
pub(super) const SESSION_CHANGED_FETCH_REPORT: &str =
    "the music library session changed while this list was loading; open it again";

/// The longest a playback call may run before the UI gives up on it.
///
/// The play path has no loading flag to strand, but a backend that never
/// answers would leave the play's task pending forever, so its `TrackPlayed`
/// completion never fires and the title recorded for it lingers in the
/// player's title index until some later play prunes it. Bounding the wait
/// turns that silent hang into a reported failure and still delivers the
/// completion, exactly as a returned error does.
pub(super) const PLAY_TIMEOUT: Duration = Duration::from_secs(30);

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
            if !generation.is_current() {
                return Message::Ignored;
            }
            let reply = if reply_service.session_is_current(session) {
                match result {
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
                }
            } else {
                // Still build this list's own failure variant, but never the
                // old result: `browse_reply` uses the variant to identify the
                // list whose loading flag the superseded fetch stranded, and
                // applies a session-changed report instead of the rows, error,
                // or offline cache the old account's reply would carry.
                failed(SESSION_CHANGED_FETCH_REPORT.to_string())
            };
            generation.stamp(session, reply)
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

    // `stamp` is the only place a `BrowseReply` is built from a request: it
    // must carry the request's own generation and the session handed in, not
    // each other or a value read later from the service.
    #[test]
    fn stamp_carries_the_request_generation_and_the_given_session() {
        let latest = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let generation = RequestGeneration::issue(&latest);

        let stamped = generation.stamp(7, Message::Ignored);

        match stamped {
            Message::BrowseReply {
                issued,
                session,
                reply,
            } => {
                assert_eq!(issued, 1);
                assert_eq!(session, 7);
                assert!(matches!(*reply, Message::Ignored));
            }
            other => panic!("stamp must build a BrowseReply, got {other:?}"),
        }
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
