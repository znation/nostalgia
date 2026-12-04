//! A string the settings snapshot holds but keeps out of its `Debug` output.
//!
//! The saved `MusicKit` sign-in user token is a bearer credential: whatever
//! prints a [`super::Settings`] snapshot — an `assert_eq!` failure in a test, a
//! `tracing` line, a panic message — would otherwise print it in full, and the
//! settings file is already published owner-only (`0o600`, see
//! [`super::atomic_write`]) because it carries the same bytes.
//! [`crate::music_kit_auth::MusicKitSession`] takes the same stance for the
//! live session; this is the persisted copy of it.

use std::fmt;

/// A string value held by reference and by value like an `Option<String>`, but
/// rendered as `Some("<redacted>")` / `None` by `Debug`. Equality and cloning
/// still see the real value, so a snapshot comparison and a round trip behave
/// exactly as they would with a plain field.
#[derive(Clone, PartialEq, Eq, Default)]
pub(super) struct Secret(Option<String>);

impl Secret {
    /// A secret holding no value.
    #[must_use]
    pub(super) fn none() -> Self {
        Self(None)
    }

    /// The stored value, if any — the caller is the code that uses the token,
    /// never a formatting path.
    #[must_use]
    pub(super) fn as_deref(&self) -> Option<&str> {
        self.0.as_deref()
    }

    /// The stored value by reference, for the settings text codec.
    #[must_use]
    pub(super) fn as_ref(&self) -> Option<&String> {
        self.0.as_ref()
    }

    /// Replace the stored value.
    pub(super) fn set(&mut self, value: Option<String>) {
        self.0 = value;
    }
}

impl From<Option<String>> for Secret {
    fn from(value: Option<String>) -> Self {
        Self(value)
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Some(_) => formatter.write_str("Some(\"<redacted>\")"),
            None => formatter.write_str("None"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_secret_never_prints_its_value() {
        let secret = Secret::from(Some("sensitive-value".to_string()));
        let printed = format!("{secret:?}");
        assert_eq!(printed, "Some(\"<redacted>\")");
        assert!(!printed.contains("sensitive-value"));
        assert_eq!(secret.as_deref(), Some("sensitive-value"));
    }

    #[test]
    fn an_absent_secret_prints_as_none_and_stays_comparable() {
        assert_eq!(format!("{:?}", Secret::none()), "None");
        assert_eq!(Secret::none(), Secret::from(None));
        assert_ne!(
            Secret::from(Some("a".to_string())),
            Secret::from(Some("b".to_string()))
        );
        let mut secret = Secret::none();
        secret.set(Some("a".to_string()));
        assert_eq!(secret, Secret::from(Some("a".to_string())));
        assert_eq!(secret.as_ref(), Some(&String::from("a")));
    }
}
