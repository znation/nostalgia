//! How an absent, blank, or unusable wire field becomes the library model's
//! "source supplied none" sentinel, and why a blank id or name is rejected
//! rather than mapped to an empty or unpressable row.

use super::super::super::AppleMusicError;
use super::super::Artwork;
use crate::library::ContentRating;

/// The cover-art URL an optional `artwork` object carries, with Apple's
/// `{w}x{h}` size template resolved to the fixed `300x300` size the File info
/// panel draws, or `None` when the object or its URL is absent or blank.
///
/// Apple returns a template such as
/// `.../{w}x{h}bb.jpg`, so the same asset can be requested at any size. The
/// wire object's own `width`/`height` describe the source image, not the panel,
/// so they do not choose the size. A URL without the template is returned
/// unchanged; surrounding whitespace is trimmed first so a blank URL maps to
/// the same `None` sentinel as an absent one.
pub(super) fn artwork_url(artwork: Option<Artwork>) -> Option<String> {
    let url = artwork?.url?;
    let url = url.trim();
    if url.is_empty() {
        return None;
    }
    Some(url.replace("{w}x{h}", "300x300"))
}

/// Maps the raw `contentRating` to a [`ContentRating`], ignoring ASCII case and surrounding
/// whitespace; an absent, blank, or unknown value is `None`.
pub(super) fn content_rating_from(raw: Option<String>) -> Option<ContentRating> {
    let raw = raw?;
    let raw = raw.trim();
    if raw.eq_ignore_ascii_case("explicit") {
        Some(ContentRating::Explicit)
    } else if raw.eq_ignore_ascii_case("clean") {
        Some(ContentRating::Clean)
    } else {
        None
    }
}

/// The usable 1-based position (track or disc number) an optional JSON number carries.
///
/// An API-reported non-positive number is not a usable position, so it maps to the same `None`
/// sentinel an absent number does. A value too large for the model's `u32` — or even outside
/// `i64` — is just as unusable, and must not fail the whole response either. `as_u64` only accepts
/// a non-negative integer, so a fractional or exponent form (which no longer fails the parse) is
/// unusable the same way.
pub(super) fn positive_position(number: Option<serde_json::Number>) -> Option<u32> {
    number
        .and_then(|number| number.as_u64())
        .filter(|number| *number > 0)
        .and_then(|number| u32::try_from(number).ok())
}

/// The usable length in milliseconds an optional `durationInMillis` carries.
///
/// An absent duration, a non-positive one, a fractional one, or one too large for `u64` is not a
/// length any track can have, so it maps to `0` — the `Song::duration_ms` and `Album::duration_ms`
/// "source supplied no duration" sentinel. One unusable value therefore never fails a whole
/// collection response. Shared by [`Resource::into_song`](super::Resource::into_song),
/// which stores it on both a song and the album total derived from it, so a
/// useless length drops the same way.
pub(super) fn duration_millis(duration: Option<serde_json::Number>) -> u64 {
    duration.and_then(|number| number.as_u64()).unwrap_or(0)
}

/// The release year at the start of an Apple Music `releaseDate`, or `None`
/// when the date is absent or malformed.
///
/// Apple documents `releaseDate` as `YYYY-MM-DD` but also returns `YYYY` and `YYYY-MM`, so only the
/// first four bytes must be ASCII digits; the rest of the date does not affect the year. A blank,
/// short, non-numeric, or `0000`-dated source has no usable year and maps to `None`,
/// matching [`Song::year`](crate::library::Song::year)'s "source supplied none"
/// sentinel. The date is trimmed first so surrounding whitespace does not hide a
/// valid year.
pub(super) fn release_year(date: &str) -> Option<u16> {
    let year = date.trim().get(..4)?;
    // `u16::from_str` also accepts a leading `+`, so the digits are checked
    // explicitly rather than trusted to `parse`.
    if !year.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    match year.parse::<u16>() {
        // `0000` names no real calendar year, so a date carrying it is as
        // malformed as a non-numeric one.
        Ok(year) if year > 0 => Some(year),
        _ => None,
    }
}

/// The artist display name an optional `artistName` carries, mapping an absent
/// or whitespace-only name to `""` — [`Album::artist`](crate::library::Album::artist)'s
/// and [`Song::artist`](crate::library::Song::artist)'s "source supplied no artist"
/// sentinel. Shared by [`Resource::into_album`](super::Resource::into_album) and
/// [`Resource::into_song`](super::Resource::into_song) so both drop a useless name
/// the same way.
pub(super) fn artist_or_empty(name: Option<String>) -> String {
    name.filter(|name| !name.trim().is_empty())
        .unwrap_or_default()
}

/// The first non-blank genre name an optional `genreNames` array carries, trimmed, or
/// `""` when the array is absent, empty, or all blank —
/// [`Song::genre`](crate::library::Song::genre)'s "source supplied none" sentinel.
/// Apple lists an umbrella genre alongside the specific one (`["Rock", "Music"]`),
/// so only the first real entry is kept; skipping blank entries means a stray
/// `""` never hides a later real genre.
pub(super) fn primary_genre(genres: Option<Vec<String>>) -> String {
    genres
        .into_iter()
        .flatten()
        .find_map(|genre| {
            let genre = genre.trim();
            (!genre.is_empty()).then(|| genre.to_string())
        })
        .unwrap_or_default()
}

/// The non-blank id `id`, or an [`AppleMusicError`] naming `kind`.
///
/// The id names the resource: the model links rows together by it, and the
/// seam later uses it to browse or play. A blank id (empty or only whitespace)
/// can name nothing, so the response is rejected rather than mapped to a row
/// the UI would render but that errors when pressed — the same reason
/// [`required_name`] rejects a blank name.
pub(super) fn required_id(id: String, kind: &str) -> Result<String, AppleMusicError> {
    if id.trim().is_empty() {
        return Err(AppleMusicError::new(format!(
            "response carried {kind} with a blank id (got {id:?})"
        )));
    }
    Ok(id)
}

/// The non-blank name `name`, or an [`AppleMusicError`] naming `kind` and the
/// resource's `id`.
///
/// A resource whose `attributes.name` is absent or only whitespace is rejected
/// rather than mapped to a blank row the UI would render empty. `id` is only
/// used in the report, so it can be the already-validated id.
pub(super) fn required_name(
    name: Option<String>,
    id: &str,
    kind: &str,
) -> Result<String, AppleMusicError> {
    match name {
        Some(name) if !name.trim().is_empty() => Ok(name),
        _ => Err(AppleMusicError::new(format!(
            "response carried {kind} {id:?} without a name"
        ))),
    }
}
