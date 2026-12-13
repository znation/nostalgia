//! Mapping decoded Apple Music resources onto the library model: each
//! resource becomes an [`Artist`], [`Album`], [`Playlist`], or [`Song`], and
//! the field fallbacks in [`fields`] turn an absent or unusable wire field into
//! the model's "source supplied none" sentinel instead of failing the whole
//! response.
//!
//! The wire shapes themselves, and the parsing that decodes them, live in the
//! parent [`wire`](super) module.

use super::super::AppleMusicError;
use super::Resource;
use crate::library::{Album, Artist, Playlist, Song};

mod fields;
use fields::{
    artist_or_empty, artwork_url, content_rating_from, duration_millis, positive_position,
    primary_genre, release_year, required_id, required_name,
};

impl Resource {
    /// Whether Apple typed this resource `library-albums`, the only type
    /// [`Resource::into_album`] maps in a mixed-type collection.
    pub(in crate::apple_music::rest) fn is_library_album(&self) -> bool {
        self.kind.as_deref() == Some("library-albums")
    }

    /// Whether Apple typed this resource `songs` or `library-songs`, the two types
    /// `RestLibrary::get_recently_played_songs` maps.
    pub(in crate::apple_music::rest) fn is_song(&self) -> bool {
        matches!(self.kind.as_deref(), Some("songs" | "library-songs"))
    }

    /// Maps this resource to an [`Artist`], moving its id and name into the
    /// model instead of cloning them out of the parsed response.
    ///
    /// The id and name are required (see [`required_id`] and [`required_name`]): a blank id can
    /// name nothing, and a nameless resource would render as an empty row.
    pub(in crate::apple_music::rest) fn into_artist(self) -> Result<Artist, AppleMusicError> {
        let Resource { id, attributes, .. } = self;
        let id = required_id(id, "artist")?;
        let name = required_name(
            attributes.and_then(|attributes| attributes.name),
            &id,
            "artist",
        )?;
        Ok(Artist {
            id,
            name,
            album_count: 0,
        })
    }

    /// Maps this resource to an [`Album`] linked to `artist_id`, moving its id
    /// and title into the model (see [`Self::into_artist`]).
    ///
    /// The per-artist album query scopes its results to `artist_id`, so it
    /// passes the id it queried; the all-albums collection carries no artist
    /// id, so that caller passes `""` (see
    /// [`RestLibrary::get_all_albums`](super::super::RestLibrary::get_all_albums)).
    /// Either way the mapped album carries the argument as its `artist_id`.
    /// Its id and name are required, like an artist's.
    pub(in crate::apple_music::rest) fn into_album(
        self,
        artist_id: &str,
    ) -> Result<Album, AppleMusicError> {
        let Resource { id, attributes, .. } = self;
        let id = required_id(id, "album")?;
        let (title, artist_name, release_date, artwork) = match attributes {
            Some(attributes) => (
                attributes.name,
                attributes.artist_name,
                attributes.release_date,
                attributes.artwork,
            ),
            None => (None, None, None, None),
        };
        let title = required_name(title, &id, "album")?;
        let artist = artist_or_empty(artist_name);
        Ok(Album {
            id,
            title,
            artist_id: artist_id.to_string(),
            artist,
            duration_ms: 0,
            year: release_date.as_deref().and_then(release_year),
            artwork_url: artwork_url(artwork),
        })
    }

    /// Maps this resource to a [`Playlist`], moving its id and name into the
    /// model (see [`Self::into_artist`]).
    ///
    /// A playlist's id and name are required, like an artist's: a blank id
    /// can name nothing and a nameless playlist would render as an empty row.
    pub(in crate::apple_music::rest) fn into_playlist(self) -> Result<Playlist, AppleMusicError> {
        let Resource { id, attributes, .. } = self;
        let id = required_id(id, "playlist")?;
        let name = required_name(
            attributes.and_then(|attributes| attributes.name),
            &id,
            "playlist",
        )?;
        Ok(Playlist {
            id,
            name,
            song_count: None,
        })
    }

    /// Maps this resource to a [`Song`] linked to `album_id`, moving its id,
    /// title, artist, album name, primary genre, track number, disc number, composer, and
    /// preview URL into the model instead of cloning them.
    ///
    /// Only the album-track query passes a real id; every other song
    /// collection carries no album id and passes `""` — the whole library, one
    /// library song by id, recently played, playlist tracks, and search (see
    /// [`RestLibrary::get_all_songs`](super::super::RestLibrary::get_all_songs),
    /// [`get_library_song`](super::super::RestLibrary::get_library_song),
    /// [`get_recently_played_songs`](super::super::RestLibrary::get_recently_played_songs),
    /// [`get_songs_from_playlist`](super::super::RestLibrary::get_songs_from_playlist), and
    /// [`RestLibrary::search_library`](super::super::RestLibrary::search_library)). The id and
    /// title are required (see [`required_id`] and [`required_name`]); the artist, album name,
    /// genre, track number, disc number, composer, content rating, duration, and preview URL fall
    /// back to their "source supplied none" sentinels. The whole-library path maps up to
    /// [`MAX_PAGES`](super::super::paging::MAX_PAGES) pages of songs, so consuming the parsed
    /// resource avoids re-allocating every string it already owns.
    pub(in crate::apple_music::rest) fn into_song(
        self,
        album_id: &str,
    ) -> Result<Song, AppleMusicError> {
        let Resource { id, attributes, .. } = self;
        let id = required_id(id, "song")?;
        let (
            title,
            artist,
            album,
            genre_names,
            release_date,
            track_number,
            disc_number,
            composer_name,
            content_rating,
            duration_ms,
            previews,
            artwork,
        ) = match attributes {
            Some(attributes) => (
                attributes.name,
                attributes.artist_name,
                attributes.album_name,
                attributes.genre_names,
                attributes.release_date,
                attributes.track_number,
                attributes.disc_number,
                attributes.composer_name,
                attributes.content_rating,
                attributes.duration_in_millis,
                attributes.previews,
                attributes.artwork,
            ),
            None => (
                None, None, None, None, None, None, None, None, None, None, None, None,
            ),
        };
        let title = required_name(title, &id, "song")?;
        let artist = artist_or_empty(artist);
        // An absent or whitespace-only album name is the same "source supplied
        // none" sentinel the artist uses, so the File info panel can leave the
        // album line out.
        let album = album
            .filter(|album| !album.trim().is_empty())
            .unwrap_or_default();
        let genre = primary_genre(genre_names);
        // Like the album, an absent or whitespace-only composer is the
        // "source supplied none" sentinel.
        let composer = composer_name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_default();
        // A blank URL (empty or only whitespace) can play nothing, so skip it
        // in favor of a later preview; a non-blank URL is returned exactly as
        // the resource carried it.
        let preview_url = previews.and_then(|previews| {
            previews
                .into_iter()
                .find_map(|preview| preview.url.filter(|url| !url.trim().is_empty()))
        });
        Ok(Song {
            id,
            title,
            artist,
            album,
            year: release_date.as_deref().and_then(release_year),
            genre,
            track_number: positive_position(track_number),
            disc_number: positive_position(disc_number),
            composer,
            content_rating: content_rating_from(content_rating),
            album_id: album_id.to_string(),
            duration_ms: duration_millis(duration_ms),
            preview_url,
            artwork_url: artwork_url(artwork),
        })
    }
}
