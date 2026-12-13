//! The music-library data model — `Artist`, `Album`, `Song`, and `Playlist` —
//! shared by the Apple Music service and the UI.
//!
//! The types live outside `apple_music` because both the integration seam
//! (which populates them) and the presentation layer (which renders them)
//! depend on them; the service module alone is not their owner. Keeping them
//! here, beside the shared `state` module, lets the service answer from either
//! the REST library or the sample stub without touching the model or the UI.

use std::borrow::Cow;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// An artist in the user's library.
#[derive(Debug, Clone, PartialEq, Hash, Serialize, Deserialize)]
pub struct Artist {
    /// The artist's stable identifier; an [`Album::artist_id`] refers to it.
    pub id: String,
    /// The display name the Artists view renders.
    pub name: String,
    /// The number of albums the loaded library holds for this artist, and `0`
    /// when it holds none. Derived display data rather than an Apple Music
    /// field, so it is skipped by serde and deserializes to `0`; the service
    /// fills it from the library's albums.
    #[serde(skip)]
    pub album_count: usize,
}

/// An album by an [`Artist`], linked to it by [`Album::artist_id`].
#[derive(Debug, Clone, PartialEq, Hash, Serialize, Deserialize)]
pub struct Album {
    /// The album's stable identifier; a [`Song::album_id`] refers to it.
    pub id: String,
    /// The display title the Albums view renders.
    pub title: String,
    /// The [`Artist::id`] of the artist this album belongs to.
    pub artist_id: String,
    /// The performing artist's display name; `""` means the source supplied
    /// no artist. Album rows render `<artist> - <title>` when it is non-empty.
    #[serde(default)]
    pub artist: String,
    /// The summed duration of the songs the library reports for this album in
    /// milliseconds, and `0` when it reports none. Derived display data
    /// rather than an Apple Music field, so it is skipped by serde and
    /// deserializes to `0`; the service fills it from the library's songs.
    #[serde(skip)]
    pub duration_ms: u64,
    /// The album's release year, parsed from the source's release date; `None`
    /// means the source supplied no usable release date.
    #[serde(default)]
    pub year: Option<u16>,
    /// The album resource's cover-art URL, with Apple's `{w}x{h}` size
    /// template resolved to the fixed 300x300 size the UI requests; `None`
    /// means the source supplied none. `#[serde(default)]` keeps a payload
    /// without the field deserializable.
    #[serde(default)]
    pub artwork_url: Option<String>,
}

impl Album {
    /// The text an album row renders: `<artist> - <title>` when the source
    /// supplied an artist, and just the title when [`Self::artist`] is empty.
    /// Presentation-only; the serialized model is unchanged. The title is
    /// borrowed in the artist-less case so a view refresh of a large library
    /// does not allocate for it.
    pub fn display_title(&self) -> Cow<'_, str> {
        display_title_for(&self.artist, &self.title)
    }
}

/// A user-created playlist in the library.
#[derive(Debug, Clone, PartialEq, Hash, Serialize, Deserialize)]
pub struct Playlist {
    /// The playlist's stable identifier; the browse query that loads its
    /// songs takes it.
    pub id: String,
    /// The display name the Playlists view renders.
    pub name: String,
    /// The number of song ids a saved list's row stands for, or `None` when
    /// the source reports none (every library playlist). Derived display
    /// data, not an Apple Music field, so it is skipped by serde.
    #[serde(skip)]
    pub song_count: Option<usize>,
}

/// A song's content rating as Apple Music reports it (`attributes.contentRating`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentRating {
    /// The song carries explicit content.
    Explicit,
    /// The song is the edited, clean version.
    Clean,
}

impl ContentRating {
    /// The word the File info panel shows after `Rating: `.
    pub fn label(self) -> &'static str {
        match self {
            ContentRating::Explicit => "Explicit",
            ContentRating::Clean => "Clean",
        }
    }
}

/// A song on an [`Album`], linked to it by [`Song::album_id`].
#[derive(Debug, Clone, PartialEq, Hash, Serialize, Deserialize)]
pub struct Song {
    /// The song's stable identifier; the shared `AppState` records it as the
    /// current track when the song plays.
    pub id: String,
    /// The track's title. The Songs view combines it with [`Self::artist`]
    /// through [`Self::display_title`] for its rows, and the Now Playing bar
    /// renders it beside the artist rather than on its own.
    pub title: String,
    /// The performing artist's display name; `""` means the source supplied
    /// no artist. Browse song rows and the Now Playing bar render
    /// `<artist> - <title>` when it is non-empty.
    pub artist: String,
    /// The album's title; `""` means the source supplied none. The File info
    /// panel draws an `Album:` line only when it is non-empty.
    /// `#[serde(default)]` keeps a payload without the field deserializable,
    /// as an older or partial response may omit it.
    #[serde(default)]
    pub album: String,
    /// The track's release year, parsed from the source's release date; `None`
    /// when the source supplied none or it was malformed. The File info panel
    /// draws a `Year:` line only while it is `Some`. `#[serde(default)]` keeps
    /// a payload without the field deserializable, as an older or partial
    /// response may omit it.
    #[serde(default)]
    pub year: Option<u16>,
    /// The track's primary genre name; `""` means the source supplied none
    /// (the same sentinel [`Self::album`] uses). The File info panel draws a
    /// `Genre:` line only when it is non-empty. `#[serde(default)]` keeps a
    /// payload without the field deserializable, as an older or partial
    /// response may omit it.
    #[serde(default)]
    pub genre: String,
    /// The track's 1-based position on its album; `None` when the source
    /// supplied none or reported a non-positive, fractional or exponent, or
    /// above-`u32::MAX` number. The File info panel draws a `Track #:` line
    /// only while it is `Some`. `#[serde(default)]` keeps a payload without
    /// the field deserializable, as an older or partial response may omit it.
    #[serde(default)]
    pub track_number: Option<u32>,
    /// The track's 1-based disc in its album's set; `None` when the source
    /// supplied none or reported a non-positive, fractional or exponent, or
    /// above-`u32::MAX` number. The File info panel draws a `Disc #:` line
    /// only while it is `Some`. `#[serde(default)]` keeps a payload without
    /// the field deserializable, as an older or partial response may omit it.
    #[serde(default)]
    pub disc_number: Option<u32>,
    /// The track's composer; `""` means the source supplied none (the same
    /// sentinel [`Self::album`] uses). The File info panel draws a `Composer:`
    /// line only when it is non-empty. `#[serde(default)]` keeps a payload
    /// without the field deserializable, as an older or partial response may
    /// omit it.
    #[serde(default)]
    pub composer: String,
    /// The track's content rating; `None` when the source supplied none. The
    /// File info panel draws a `Rating:` line only while it is `Some`.
    /// `#[serde(default)]` keeps a payload without the field deserializable,
    /// as an older or partial response may omit it.
    #[serde(default)]
    pub content_rating: Option<ContentRating>,
    /// The [`Album::id`] of the album this song belongs to.
    pub album_id: String,
    /// The track's length in milliseconds; `0` means the source supplied no
    /// duration.
    pub duration_ms: u64,
    /// The preview asset URL the audio output plays; `None` when the source
    /// supplied none. `#[serde(default)]` keeps a payload without the field
    /// deserializable, as an older or partial response may omit it.
    #[serde(default)]
    pub preview_url: Option<String>,
    /// The track's cover-art URL, with Apple's `{w}x{h}` size template
    /// resolved to the fixed 300x300 size the File info panel draws beside
    /// the metadata; `None` when the source supplied none. `#[serde(default)]`
    /// keeps a payload without the field deserializable.
    #[serde(default)]
    pub artwork_url: Option<String>,
}

impl Song {
    /// The text a browse row renders for this song: `<artist> - <title>` when
    /// the source supplied an artist, and just the title when
    /// [`Self::artist`] is empty. Presentation-only; the serialized model is
    /// unchanged. The title is borrowed in the artist-less case so a view
    /// refresh of a large library does not allocate for it.
    pub fn display_title(&self) -> Cow<'_, str> {
        display_title_for(&self.artist, &self.title)
    }
}

/// Joins an artist and title into the browse row's display text: the title alone
/// when the artist is empty, else `<artist> - <title>`. Shared by
/// [`Album::display_title`], [`Song::display_title`], and the Now Playing
/// marquee so they stay in sync.
pub fn display_title_for<'a>(artist: &'a str, title: &'a str) -> Cow<'a, str> {
    if artist.is_empty() {
        Cow::Borrowed(title)
    } else {
        Cow::Owned(format!("{} - {}", artist, title))
    }
}

/// The [`Song::id`] of every song in `songs`, in order, copied into a new
/// vector so the ids stay usable after the songs are dropped or their list is
/// mutated. Shared by the saved-list flows and the remote append so every
/// song-id list is built the same way.
pub fn song_ids(songs: &[Song]) -> Vec<String> {
    songs.iter().map(|song| song.id.clone()).collect()
}

/// Counts the albums each artist display name owns, skipping albums whose
/// [`Album::artist`] is empty (the source supplied no artist). The returned
/// map borrows its keys from `albums`, so callers can match an
/// [`Artist::name`] against it without allocating. This is the display-name
/// link a signed-in artists load uses because `get_all_albums` deliberately
/// leaves [`Album::artist_id`] empty.
pub fn album_counts_by_artist(albums: &[Album]) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for album in albums {
        if !album.artist.is_empty() {
            *counts.entry(album.artist.as_str()).or_insert(0) += 1;
        }
    }
    counts
}

#[cfg(test)]
mod tests;
