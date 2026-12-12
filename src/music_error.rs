//! The failure type shared by the Apple Music service seam and the `MusicKit`
//! authorization flow.
//!
//! It lives in its own module so the two can share one error without depending
//! on each other: [`crate::music_kit_auth`] reports a failed sign-in with it,
//! [`crate::apple_music`] reports a failed browse, playback, or sign-in with
//! it, and only `apple_music` depends on `music_kit_auth`, never the reverse.
//! The type stays reachable as `apple_music::AppleMusicError` through the
//! re-export in [`crate::apple_music`].

/// A failed music-library, playback, or sign-in operation.
///
/// The service's id guard produces one when handed an invalid id:
/// `play_track` rejects a blank or control-character track id,
/// `get_song_by_id` and `resolve_song` reject a blank or control-character
/// track id (`resolve_song` folds the rejection to `None`), and
/// `get_albums_by_artist`, `get_songs_from_album`, and
/// `get_songs_from_playlist` reject a blank or control-character
/// artist/album/playlist id (an id is blank when it is empty or only
/// whitespace). `search_songs` rejects a blank query through the same guard's
/// query twin. The REST-backed browse queries report transport, response,
/// and mapping failures through this type as well, while a sample-library
/// lookup with a valid id succeeds; the audio backend reports a failed preview
/// download, decode, or audio-thread command through it too.
/// [`crate::apple_music::AppleMusicService::authenticate`] reports a
/// malformed developer token, a browser that will not open, a rejected
/// callback, or a timeout through this type as well.
/// The seam carries this type so the REST client and the sign-in flow can
/// report a failure without tying the seam's public API to a specific HTTP
/// client. The message is the human-readable cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppleMusicError {
    message: String,
    kind: AppleMusicErrorKind,
}

/// What category of failure an [`AppleMusicError`] reports. Carried by the
/// error so a consumer that knows what it can do about a failure — the UI's
/// browse failure report, say — can read it without parsing the message.
/// New constructors default to [`AppleMusicErrorKind::Other`]; only the REST
/// transport's auth-rejection branch builds [`AppleMusicErrorKind::Auth`], its
/// 404 branch builds [`AppleMusicErrorKind::NotFound`], its 429 branch builds
/// [`AppleMusicErrorKind::Throttled`], the audio backend's bounded
/// device-switch wait builds [`AppleMusicErrorKind::Timeout`], and a layer that
/// re-labels a failure's message keeps the kind it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppleMusicErrorKind {
    /// Apple Music rejected the request's authorization — a stale or revoked
    /// `MusicKit` user token, an expired developer token. The recovery is
    /// signing in again.
    Auth,
    /// The named library resource does not exist (an HTTP 404): a saved id
    /// whose song was deleted, say. The resource is gone rather than the
    /// request having failed, so a read-only id lookup can treat it as an
    /// absent row instead of failing the whole walk.
    NotFound,
    /// Apple Music counted too many requests from this token and answered
    /// HTTP 429, asking the client to back off. The failure is transient: the
    /// recovery is waiting a bit and retrying (the browse panel's Retry
    /// button), not signing in again.
    Throttled,
    /// The backend missed its bounded wait for an answer. Unlike the other
    /// failures this does not prove the operation was refused: the request may
    /// still be queued and complete later, so a consumer must not report it as
    /// a rejection.
    Timeout,
    /// Every other failure: a transport error, an unreadable or oversized
    /// response body, a non-success status that is neither a missing resource,
    /// an auth rejection, nor a rate limit, an invalid id, a failed sign-in
    /// flow.
    Other,
}

impl std::fmt::Display for AppleMusicError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for AppleMusicError {}

// The constructor is reached by every id-taking query (including
// `play_track` and `resolve_song`) through `ensure_id_is_valid`, by the REST
// client, by the audio backend, and by the sign-in flow, and is public so
// those modules can report a failure through the seam, so it is live
// and needs no `dead_code` allowance. The transport stubs in `apple_music` still carry
// theirs; a *newly* dead private item elsewhere still triggers the compiler's
// `dead_code` warning. (A `pub` item in a `pub mod` is reachable from the
// crate root and so is never reported as dead.)
impl AppleMusicError {
    /// Builds a failure whose [`Display`](std::fmt::Display) output is
    /// `message` — the human-readable cause. The wrapped message is private,
    /// so this constructor (rather than a struct literal) is how the REST
    /// client, the audio backend and the sign-in flow report a failure from
    /// another module through the seam.
    /// `impl Into<String>` accepts both `&str` and `String`.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: AppleMusicErrorKind::Other,
        }
    }

    /// Builds a failure whose [`Display`](std::fmt::Display) output is
    /// `message` and whose [`kind`](AppleMusicError::kind) is
    /// [`AppleMusicErrorKind::Auth`] — the constructor the REST transport
    /// uses for a 401/403 reply, where Apple Music rejected the request's
    /// authorization. The message text is unchanged from what a plain `new`
    /// would carry; only the kind differs, so `Display`-based reports read
    /// the same and kind-aware consumers can react.
    #[must_use]
    pub fn new_auth(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: AppleMusicErrorKind::Auth,
        }
    }

    /// Builds a failure whose [`Display`](std::fmt::Display) output is
    /// `message` and whose [`kind`](AppleMusicError::kind) is
    /// [`AppleMusicErrorKind::NotFound`] — the constructor the REST transport
    /// uses for a 404 reply, where the named resource no longer exists. The
    /// message text is unchanged from what a plain `new` would carry; only the
    /// kind differs, so `Display`-based reports read the same and kind-aware
    /// consumers can drop the absent row instead of failing the request.
    #[must_use]
    pub fn new_not_found(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: AppleMusicErrorKind::NotFound,
        }
    }

    /// Builds a failure whose [`Display`](std::fmt::Display) output is
    /// `message` and whose [`kind`](AppleMusicError::kind) is
    /// [`AppleMusicErrorKind::Throttled`] — the constructor the REST transport
    /// uses for a 429 reply, where Apple Music counted too many requests from
    /// this token and asks the client to back off. The message text is
    /// unchanged from what a plain `new` would carry; only the kind differs,
    /// so `Display`-based reports read the same and kind-aware consumers can
    /// react.
    #[must_use]
    pub fn new_throttled(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: AppleMusicErrorKind::Throttled,
        }
    }

    /// Builds a failure whose [`Display`](std::fmt::Display) output is
    /// `message` and whose [`kind`](AppleMusicError::kind) is
    /// [`AppleMusicErrorKind::Timeout`] — the constructor the audio backend
    /// uses when a device switch is not answered within its bound. The message
    /// text is unchanged from what a plain `new` would carry; only the kind
    /// differs.
    #[must_use]
    pub fn new_timeout(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: AppleMusicErrorKind::Timeout,
        }
    }

    /// Returns this failure with its [`Display`](std::fmt::Display) output
    /// replaced by `message` and its [`kind`](AppleMusicError::kind) kept.
    /// A layer that only adds context to a failure it passes through — the
    /// REST client's pagination naming the page a request failed on — re-labels
    /// it with this rather than rebuilding it through [`new`](AppleMusicError::new),
    /// so the classification a kind-aware consumer reads survives the re-wrap.
    #[must_use]
    pub(crate) fn with_message(self, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: self.kind,
        }
    }

    /// The failure's category. `Other` for every failure but a transport
    /// 401/403 reply (which is [`AppleMusicErrorKind::Auth`]), a transport 404
    /// reply (which is [`AppleMusicErrorKind::NotFound`]), a transport 429
    /// reply (which is [`AppleMusicErrorKind::Throttled`]), and a bounded wait
    /// that missed its deadline (which is [`AppleMusicErrorKind::Timeout`]).
    #[must_use]
    pub fn kind(&self) -> AppleMusicErrorKind {
        self.kind.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::AppleMusicError;
    use super::AppleMusicErrorKind;

    #[test]
    fn display_echoes_the_message() {
        let err = AppleMusicError::new("boom");
        assert_eq!(err.to_string(), "boom");
    }

    #[test]
    fn new_accepts_string_and_str() {
        let from_str = AppleMusicError::new("x");
        let from_string = AppleMusicError::new(String::from("x"));
        assert_eq!(from_str, from_string);
    }

    #[test]
    fn equality_and_clone() {
        let a = AppleMusicError::new("msg");
        let b = a.clone();
        assert_eq!(a, b);
        assert_ne!(a, AppleMusicError::new("other"));
    }

    #[test]
    fn implements_std_error() {
        let err: &dyn std::error::Error = &AppleMusicError::new("e");
        assert_eq!(err.to_string(), "e");
    }

    // The kind is what the browse failure report reads to decide whether to
    // hint at signing in again, so the two constructors' kinds are pinned:
    // `new_auth` carries the auth kind a 401/403 reply is built with, and
    // `new` — the constructor every other failure path uses — stays `Other`.
    #[test]
    fn new_auth_carries_the_auth_kind_and_new_the_other_kind() {
        assert_eq!(
            AppleMusicError::new_auth("x").kind(),
            AppleMusicErrorKind::Auth
        );
        assert_eq!(AppleMusicError::new("x").kind(), AppleMusicErrorKind::Other);
    }

    // The kind must survive the clone and equality the seam's callers rely on
    // (stub replies are compared for equality in the transport tests), or an
    // auth classification would be lost when an error travels through the
    // seam.
    #[test]
    fn the_kind_survives_clone_and_equality() {
        let auth = AppleMusicError::new_auth("msg");
        assert_eq!(auth, auth.clone());
        assert_eq!(auth.clone().kind(), AppleMusicErrorKind::Auth);
        assert_eq!(
            AppleMusicError::new_auth("m"),
            AppleMusicError::new_auth("m")
        );
        let other = AppleMusicError::new("msg");
        assert_ne!(auth, other, "equal messages with different kinds differ");
        assert_ne!(auth.kind(), other.kind());
    }

    // The rate-limit twin of the auth pins below: the transport's 429 branch
    // builds `new_throttled`, so the throttle kind is pinned alongside the
    // other two, and `Display` stays bare so kind-aware reports read the same
    // message a plain failure would.
    #[test]
    fn new_throttled_carries_the_throttled_kind_and_renders_bare() {
        assert_eq!(
            AppleMusicError::new_throttled("x").kind(),
            AppleMusicErrorKind::Throttled
        );
        assert_eq!(AppleMusicError::new("x").kind(), AppleMusicErrorKind::Other);
        assert_eq!(
            AppleMusicError::new_throttled("HTTP 429").to_string(),
            "HTTP 429"
        );
    }

    // The throttle kind must survive the clone and equality the seam's
    // callers rely on, and must be distinguishable from both the auth kind
    // and the plain one.
    #[test]
    fn the_throttled_kind_survives_clone_and_equality() {
        let throttled = AppleMusicError::new_throttled("msg");
        assert_eq!(throttled, throttled.clone());
        assert_eq!(throttled.clone().kind(), AppleMusicErrorKind::Throttled);
        assert_eq!(
            AppleMusicError::new_throttled("m"),
            AppleMusicError::new_throttled("m")
        );
        let auth = AppleMusicError::new_auth("msg");
        let other = AppleMusicError::new("msg");
        assert_ne!(
            throttled, auth,
            "equal messages with different kinds differ"
        );
        assert_ne!(
            throttled, other,
            "equal messages with different kinds differ"
        );
        assert_ne!(throttled.kind(), auth.kind());
        assert_ne!(throttled.kind(), other.kind());
    }

    // The timed-out kind marks a missing answer, not a refusal, so it is
    // pinned on its own constructor and kept distinct from the other kinds.
    #[test]
    fn new_timeout_carries_the_timeout_kind_and_renders_bare() {
        assert_eq!(
            AppleMusicError::new_timeout("x").kind(),
            AppleMusicErrorKind::Timeout
        );
        assert_eq!(AppleMusicError::new("x").kind(), AppleMusicErrorKind::Other);
        assert_eq!(
            AppleMusicError::new_timeout("switching timed out").to_string(),
            "switching timed out"
        );
        assert_ne!(
            AppleMusicError::new_timeout("m"),
            AppleMusicError::new("m"),
            "equal messages with different kinds differ"
        );
    }

    // A 404 names a missing resource, not a failed request, so its kind is
    // distinct from a plain failure and its `Display` stays bare like the
    // other classified errors.
    #[test]
    fn new_not_found_carries_the_not_found_kind_and_renders_bare() {
        assert_eq!(
            AppleMusicError::new_not_found("x").kind(),
            AppleMusicErrorKind::NotFound
        );
        assert_eq!(AppleMusicError::new("x").kind(), AppleMusicErrorKind::Other);
        assert_eq!(
            AppleMusicError::new_not_found("HTTP 404").to_string(),
            "HTTP 404"
        );
    }

    // The kind is metadata, not message text: an auth-classified error's
    // `Display` output is the bare cause, unchanged from what a plain `new`
    // with the same message renders, so `Display`-based reports stay stable.
    #[test]
    fn an_auth_errors_display_is_its_bare_message() {
        assert_eq!(
            AppleMusicError::new_auth("HTTP 401").to_string(),
            "HTTP 401"
        );
    }
}
