//! Failure and timeout report wording for the service-to-message adapters.
//!
//! These pure formatters are what the adapters in [`super`] log to stderr and
//! hand to a `*LoadFailed` message, plus the recovery hints the browse panel
//! keys on. They live apart from the adapters so the wording a failure shows is
//! changed in one place without touching when a reply is applied; each
//! formatter is pure, so its contract is testable without capturing stderr.

use std::time::Duration;

use crate::apple_music::{AppleMusicError, AppleMusicErrorKind};

#[cfg(test)]
use super::{FETCH_TIMEOUT, PLAY_TIMEOUT};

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

/// Formats a music-library fetch failure report: names the fetch that failed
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
pub(in crate::ui) fn fetch_failure_report(context: &str, err: &AppleMusicError) -> String {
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
pub(in crate::ui) fn play_failure_report<E: std::fmt::Display>(track_id: &str, err: &E) -> String {
    format!("failed to play track {track_id:?}: {err}")
}

/// Formats the replay failure report: names the restored track whose id the
/// library could not resolve and includes the underlying error, the replay
/// twin of [`play_failure_report`] (and pure for the same reason — the
/// stderr report is testable without capturing stderr).
pub(in crate::ui) fn replay_failure_report<E: std::fmt::Display>(
    track_id: &str,
    err: &E,
) -> String {
    format!("failed to resolve track {track_id:?} for replay: {err}")
}

/// Formats the report for a replayed id the library answered for but does not
/// know: the restored track is missing from the library, so the transport has
/// nothing to replay. Kept apart from [`replay_failure_report`] so a failed
/// lookup never claims the row is missing, and pure so the wording is testable
/// without capturing stderr.
pub(in crate::ui) fn replay_missing_report(track_id: &str) -> String {
    format!("nothing to replay: restored track {track_id:?} is not in the library")
}

/// Formats the play-url failure report: names the URL whose play failed and
/// includes the underlying error, the direct-URL twin of [`play_failure_report`]
/// (the URL is the track id `play_url` commits, minus its `url:` prefix).
/// Pure, like the other report formatters, so the contract is testable
/// without capturing stderr.
pub(in crate::ui) fn play_url_failure_report<E: std::fmt::Display>(url: &str, err: &E) -> String {
    format!("failed to play url {url:?}: {err}")
}

/// Formats the transport failure report: names the action that failed (e.g.
/// "pause") and includes the underlying error, the transport twin of
/// [`fetch_failure_report`] and [`play_failure_report`]. Pure, like the other
/// report formatters, so the contract is testable without capturing stderr.
pub(super) fn transport_failure_report<E: std::fmt::Display>(context: &str, err: &E) -> String {
    format!("transport action failed ({context}): {err}")
}

/// Formats the browse-fetch timeout report: names the fetch that timed out
/// and the bound that expired, mirroring [`fetch_failure_report`] so a hung
/// backend is as diagnosable from the log as one that returned an error, and
/// so the panel it is shown in names the failed query. Pure, like the other
/// report formatters, so the contract is testable without capturing stderr.
pub(in crate::ui) fn fetch_timeout_report(context: &str, timeout: Duration) -> String {
    format!("music-library fetch failed ({context}); timed out after {timeout:?}")
}

/// Formats the playback timeout report: names the track that was being played
/// and states that no track change was committed, mirroring
/// [`fetch_timeout_report`] so a hung backend is as diagnosable from the log as
/// one that returned an error. Pure, like the other report formatters, so the
/// contract is testable without capturing stderr.
pub(super) fn play_timeout_report(track_id: &str, timeout: Duration) -> String {
    format!(
        "playback failed (playing track {track_id:?}); timed out after {timeout:?}, leaving the current track unchanged"
    )
}

#[cfg(test)]
mod report_tests {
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
}
