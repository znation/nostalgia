//! The in-memory stand-in for a real Apple Music library.
//!
//! The Apple Music service (`crate::apple_music`) answers a library query from
//! this shared library when no `MusicKit` session is stored — signed out, or
//! before the startup sign-in lands — and from the REST client otherwise. It
//! also gives the UI and its tests one shared library to agree on, so a test
//! needs no network. The module stays as the signed-out fallback rather than
//! being replaced by the REST client.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::library::{Album, Artist, Playlist, Song};

/// The in-memory stand-in for a real Apple Music library, kept in one place
/// so the browse flow and its tests agree on the data.
pub struct SampleLibrary {
    /// Every artist in the library, in the order the Artists view renders
    /// them.
    pub artists: Vec<Artist>,
    /// Albums of each artist, keyed by [`Album::artist_id`] — built once here
    /// so a browse query is an O(matches) lookup instead of rescanning the
    /// whole album list on every navigation.
    pub albums_by_artist: HashMap<String, Vec<Album>>,
    /// Songs of each album, keyed by [`Song::album_id`], as above.
    pub songs_by_album: HashMap<String, Vec<Song>>,
    /// Every playlist in the library, in the order the Playlists view renders
    /// them.
    pub playlists: Vec<Playlist>,
    /// Songs of each playlist, keyed by [`Playlist::id`], in the playlist's
    /// named order rather than library order.
    pub songs_by_playlist: HashMap<String, Vec<Song>>,
}

/// Groups `items` by the key each element yields, keeping each group in its
/// original order — the album-per-artist and song-per-album lookup tables,
/// built once at library construction so a browse query looks up its matches
/// rather than rescanning the whole list per query.
fn index_by<T: Clone>(items: &[T], key: impl Fn(&T) -> &str) -> HashMap<String, Vec<T>> {
    let mut index: HashMap<String, Vec<T>> = HashMap::new();
    for item in items {
        index
            .entry(key(item).to_string())
            .or_default()
            .push(item.clone());
    }
    index
}

/// The songs named by `ids`, in that order, cloned from `songs`. A playlist
/// keeps its own named order, which need not match the album order the songs
/// were built in, so its group cannot come from [`index_by`]. An id with no
/// matching song is skipped; the content test pins every group, so a missing
/// song cannot pass silently.
fn songs_in_named_order(songs: &[Song], ids: &[&str]) -> Vec<Song> {
    ids.iter()
        .filter_map(|id| songs.iter().find(|song| song.id == *id).cloned())
        .collect()
}

impl SampleLibrary {
    /// Builds the sample library: three artists — two with one or two albums
    /// each, one with none — one to three songs per album, and three playlists
    /// drawing songs from those albums in their own order.
    fn new() -> Self {
        let mut albums = vec![
            Album {
                id: "album-1".to_string(),
                title: "First Record".to_string(),
                artist_id: "artist-1".to_string(),
                artist: "The Sample Band".to_string(),
                duration_ms: 0,
                year: Some(2001),
                artwork_url: None,
            },
            Album {
                id: "album-2".to_string(),
                title: "Second Record".to_string(),
                artist_id: "artist-1".to_string(),
                artist: "The Sample Band".to_string(),
                duration_ms: 0,
                year: Some(2003),
                artwork_url: None,
            },
            Album {
                id: "album-3".to_string(),
                title: "Debut".to_string(),
                artist_id: "artist-2".to_string(),
                artist: "Echo Chamber".to_string(),
                duration_ms: 0,
                year: Some(2005),
                artwork_url: None,
            },
        ];
        let album_count = |artist_id: &str| {
            albums
                .iter()
                .filter(|album| album.artist_id == artist_id)
                .count()
        };
        let artists = vec![
            Artist {
                id: "artist-1".to_string(),
                name: "The Sample Band".to_string(),
                album_count: album_count("artist-1"),
            },
            Artist {
                id: "artist-2".to_string(),
                name: "Echo Chamber".to_string(),
                album_count: album_count("artist-2"),
            },
            Artist {
                id: "artist-3".to_string(),
                name: "Mono Tones".to_string(),
                album_count: album_count("artist-3"),
            },
        ];
        let songs = vec![
            Song {
                id: "song-1".to_string(),
                title: "Opening".to_string(),
                artist: "The Sample Band".to_string(),
                album: "First Record".to_string(),
                year: Some(2001),
                genre: "Rock".to_string(),
                track_number: Some(1),
                disc_number: Some(1),
                composer: "Sam Ample".to_string(),
                content_rating: None,
                album_id: "album-1".to_string(),
                duration_ms: 210_000,
                preview_url: None,
                artwork_url: None,
            },
            Song {
                id: "song-2".to_string(),
                title: "Middle".to_string(),
                artist: "The Sample Band".to_string(),
                album: "First Record".to_string(),
                year: Some(2001),
                genre: "Rock".to_string(),
                track_number: Some(2),
                disc_number: Some(1),
                composer: "Sam Ample".to_string(),
                content_rating: None,
                album_id: "album-1".to_string(),
                duration_ms: 240_000,
                preview_url: None,
                artwork_url: None,
            },
            Song {
                id: "song-3".to_string(),
                title: "Ending".to_string(),
                artist: "The Sample Band".to_string(),
                album: "First Record".to_string(),
                year: Some(2001),
                genre: "Rock".to_string(),
                track_number: Some(3),
                disc_number: Some(1),
                composer: "Sam Ample".to_string(),
                content_rating: None,
                album_id: "album-1".to_string(),
                duration_ms: 180_000,
                preview_url: None,
                artwork_url: None,
            },
            Song {
                id: "song-4".to_string(),
                title: "B-side".to_string(),
                artist: "The Sample Band".to_string(),
                album: "Second Record".to_string(),
                year: Some(2003),
                genre: "Alternative".to_string(),
                track_number: Some(1),
                disc_number: None,
                composer: "".to_string(),
                content_rating: None,
                album_id: "album-2".to_string(),
                duration_ms: 95_000,
                preview_url: None,
                artwork_url: None,
            },
            Song {
                id: "song-5".to_string(),
                title: "Headliner".to_string(),
                artist: "Echo Chamber".to_string(),
                album: "Debut".to_string(),
                year: Some(2005),
                genre: "Electronic".to_string(),
                track_number: Some(1),
                disc_number: None,
                composer: "".to_string(),
                content_rating: None,
                album_id: "album-3".to_string(),
                duration_ms: 200_000,
                preview_url: None,
                artwork_url: None,
            },
        ];
        let playlists = vec![
            Playlist {
                id: "playlist-1".to_string(),
                name: "Morning Drive".to_string(),
                song_count: None,
            },
            Playlist {
                id: "playlist-2".to_string(),
                name: "Focus".to_string(),
                song_count: None,
            },
            Playlist {
                id: "playlist-3".to_string(),
                name: "Sample Favorites".to_string(),
                song_count: None,
            },
        ];
        let songs_by_playlist = HashMap::from([
            (
                "playlist-1".to_string(),
                songs_in_named_order(&songs, &["song-1", "song-4"]),
            ),
            (
                "playlist-2".to_string(),
                songs_in_named_order(&songs, &["song-2", "song-5"]),
            ),
            (
                "playlist-3".to_string(),
                songs_in_named_order(&songs, &["song-1", "song-2", "song-3"]),
            ),
        ]);
        // Each album's running time is the sum of the sample songs the
        // library reports for it, derived here rather than hardcoded so the
        // row's total follows the songs. `saturating_add` keeps a pathological
        // total from wrapping instead of wrapping to a nonsense short time.
        let songs_by_album = index_by(&songs, |song| &song.album_id);
        for album in &mut albums {
            if let Some(songs) = songs_by_album.get(&album.id) {
                album.duration_ms = songs
                    .iter()
                    .fold(0, |total, song| total.saturating_add(song.duration_ms));
            }
        }
        SampleLibrary {
            artists,
            albums_by_artist: index_by(&albums, |album| &album.artist_id),
            songs_by_album,
            playlists,
            songs_by_playlist,
        }
    }

    /// The first song of the first artist's first album — the metadata source
    /// for a surface that has no track of its own, like the Preferences
    /// panel's title-format preview at launch. `None` only if the library has
    /// no artist, album, or song; the built library never is.
    pub fn first_song(&self) -> Option<&Song> {
        let artist = self.artists.first()?;
        let album = self.albums_by_artist.get(&artist.id)?.first()?;
        self.songs_by_album.get(&album.id)?.first()
    }
}

/// The process-wide cache behind [`sample_library`].
static SAMPLE_LIBRARY: OnceLock<SampleLibrary> = OnceLock::new();

/// Returns the shared sample library, building it at most once.
///
/// Every browse query (favorite artists, albums by artist, songs from album,
/// every song, every album, every playlist, and songs from a playlist) reads
/// this on navigation, so it is cached in a [`OnceLock`] instead of being
/// reconstructed per call — building the library allocates every artist,
/// album, song, and playlist `String`, and the data never changes.
pub fn sample_library() -> &'static SampleLibrary {
    SAMPLE_LIBRARY.get_or_init(SampleLibrary::new)
}

#[cfg(test)]
mod tests;
