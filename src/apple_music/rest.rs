//! The Apple Music REST browse client: turns a `MusicKit` session plus the
//! Apple Music REST API into the model's [`Artist`], [`Album`], [`Playlist`],
//! and [`Song`] lists.
//!
//! The client is synchronous and network-isolated behind [`HttpTransport`], so
//! its tests drive an in-memory stub instead of a live endpoint. The service
//! (`crate::apple_music`) decides when to call it, from the browse, search,
//! and playlist queries, once a `MusicKit` session is stored.
//!
//! `transport` holds the HTTP seam and its `ureq` implementation, `wire` holds
//! the API's response shapes and the parsing that decodes them, `wire::mapping`
//! translates a decoded resource onto the model, `paging` holds the paginated
//! fetch and the URL helpers, and this module holds the query methods that tie
//! them together.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use super::AppleMusicError;
use crate::library::{Album, Artist, Playlist, Song};
use crate::music_kit_auth::MusicKitSession;

mod paging;
mod transport;
mod wire;

use paging::encode_path_segment;
pub use transport::{HttpTransport, UreqTransport};
use wire::{
    Resource, add_playlist_tracks_body, create_playlist_body, parse_catalog_search_envelope,
    parse_created_playlist_id, parse_search_envelope, rename_playlist_body,
};

/// The Apple Music REST API root. The library endpoints are storefront-free,
/// so no storefront is fetched.
const API_BASE: &str = "https://api.music.apple.com/v1";

/// The page size [`RestLibrary::search_library`] and
/// [`RestLibrary::search_catalog`] ask for. Apple documents the search `limit`
/// maximum as 25 (default 5), so the request asks for the documented maximum: a
/// larger value is out of contract and can fail the whole search.
const SEARCH_PAGE_LIMIT: usize = 25;

/// The whole-library song durations, keyed by exact `(album title, artist
/// display name)`.
type AlbumDurations = HashMap<(String, String), u64>;

/// A library browse client: issues the library browse and search queries
/// over [`HttpTransport`] and maps each response onto the model.
pub struct RestLibrary {
    transport: Box<dyn HttpTransport>,
    /// The last whole-library duration totals this process read, shared so an
    /// album level can fill its rows without repeating the paginated songs
    /// read. [`Self::get_favorite_artists`] drops it: the artists fetch is the
    /// library refresh boot, Reload, and a new session issue, so the next
    /// album load reads fresh totals. `None` until the first album load or
    /// after a failed read.
    album_durations: Mutex<Option<Arc<AlbumDurations>>>,
    /// The last whole-library songs read this process made, shared so the All
    /// Songs, Genres, Years, and Composers levels do not each re-fetch and
    /// re-parse the same paginated collection, and so an album load's running
    /// times derive from the same rows instead of walking it again.
    /// [`Self::get_favorite_artists`] drops it with the album totals: boot,
    /// Reload, and a new session are the library refresh points. `None` until
    /// the first read or after a failed one.
    songs: Mutex<Option<Arc<Vec<Song>>>>,
    /// The last whole-library albums read this process made. The artists fetch
    /// reads this collection to count each artist's albums, so caching it lets
    /// a following All Albums open show the same rows without repeating the
    /// paginated request and sort. [`Self::get_favorite_artists`] drops it with
    /// the other whole-library reads: boot, Reload, and a new session are the
    /// library refresh points. `None` until the first read or after a failed
    /// one.
    all_albums: Mutex<Option<Arc<Vec<Album>>>>,
    /// Incremented by every library refresh, before any cache is cleared.
    /// A whole-library read snapshots this before it fetches and publishes its
    /// result only while the snapshot is still current, so a read that started
    /// before a refresh cannot repopulate a cache the refresh emptied.
    library_generation: AtomicU64,
}

impl RestLibrary {
    /// Builds a client over `transport`.
    #[must_use]
    pub fn new(transport: Box<dyn HttpTransport>) -> Self {
        Self {
            transport,
            album_durations: Mutex::new(None),
            songs: Mutex::new(None),
            all_albums: Mutex::new(None),
            library_generation: AtomicU64::new(0),
        }
    }

    /// Drops the whole-library reads this client cached, so the next query
    /// reads the library's current contents. Shared by the artists refresh and
    /// session replacement and kept in one place so the caches cannot be
    /// invalidated apart.
    pub(crate) fn clear_library_caches(&self) {
        // Invalidate before taking either cache lock: a read that is already
        // publishing holds one of those locks, and bumping the generation
        // first makes it see the refresh before it can store its older rows.
        self.library_generation.fetch_add(1, Ordering::SeqCst);
        *self
            .album_durations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        *self
            .all_albums
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        *self
            .songs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    }

    /// All favorite artists in the signed-in user's library.
    ///
    /// Dropping the cached whole-library reads first (songs, albums, and album
    /// durations) makes the next reads fetch the library's current contents,
    /// so Reload and a new sign-in do not keep serving the previous rows or
    /// totals.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_favorite_artists(
        &self,
        session: &MusicKitSession,
    ) -> Result<Vec<Artist>, AppleMusicError> {
        self.clear_library_caches();
        let url = format!("{API_BASE}/me/library/artists");
        self.fetch(&url, session, Resource::into_artist)
    }

    /// Albums by `artist_id` in the signed-in user's library.
    ///
    /// The query already scopes the results to `artist_id`, so every mapped
    /// [`Album`] carries it as its `artist_id`. The id is percent-encoded as
    /// one path segment, so an id carrying a reserved character cannot split
    /// the path or start a query.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_albums_by_artist(
        &self,
        session: &MusicKitSession,
        artist_id: &str,
    ) -> Result<Vec<Album>, AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/artists/{}/albums",
            encode_path_segment(artist_id)
        );
        self.fetch(&url, session, |resource| resource.into_album(artist_id))
    }

    /// Songs on `album_id` in the signed-in user's library.
    ///
    /// The query already scopes the results to `album_id`, so every mapped
    /// [`Song`] carries it as its `album_id`. The id is percent-encoded as one
    /// path segment, so an id carrying a reserved character cannot split the
    /// path or start a query.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_songs_from_album(
        &self,
        session: &MusicKitSession,
        album_id: &str,
    ) -> Result<Vec<Song>, AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/albums/{}/tracks",
            encode_path_segment(album_id)
        );
        self.fetch(&url, session, |resource| resource.into_song(album_id))
    }

    /// Every song in the signed-in user's library, in library order.
    ///
    /// The whole library is read through the same paginated collection
    /// helper the artist and album queries use, so a library larger than one
    /// page is read in full. A library song carries no album id, so every
    /// mapped [`Song`] leaves `album_id` empty.
    ///
    /// The result is cached for this process: the All Songs, Genres, Years,
    /// and Composers levels all read this same collection, and re-fetching its
    /// pages up to `MAX_PAGES` for each one repeats a whole-library walk for
    /// rows the client already has. [`Self::get_favorite_artists`] drops the
    /// cache when a boot, Reload, or new session refreshes the library, and a
    /// failed read is not cached, so Retry reads again.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_all_songs(&self, session: &MusicKitSession) -> Result<Vec<Song>, AppleMusicError> {
        self.cached_all_songs(session).map(|songs| (*songs).clone())
    }

    /// The cached whole-library songs, reading them through the paginated
    /// collection helper on the first call after a refresh. The cache is
    /// shared rather than cloned so holding it does not copy every song.
    fn cached_all_songs(
        &self,
        session: &MusicKitSession,
    ) -> Result<Arc<Vec<Song>>, AppleMusicError> {
        let generation = self.library_generation.load(Ordering::SeqCst);
        let cached = self
            .songs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(Arc::clone);
        if let Some(songs) = cached {
            return Ok(songs);
        }
        let url = format!("{API_BASE}/me/library/songs");
        let songs = Arc::new(self.fetch(&url, session, |resource| resource.into_song(""))?);
        let mut cache = self
            .songs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // The check and the store happen under the cache lock, while a
        // refresh bumps the generation before taking that lock, so either this
        // read publishes before the refresh clears it or it sees the bump and
        // leaves the empty cache alone.
        if self.library_generation.load(Ordering::SeqCst) == generation {
            *cache = Some(Arc::clone(&songs));
        }
        Ok(songs)
    }

    /// One library song by id: the signed-in user's library song whose id is
    /// `id`, or `None` when the collection answers empty (the id is known to
    /// Apple Music but names no library song of this user's).
    ///
    /// This backs the UI's read-only resolution of the restored last-played
    /// track id (see `AppleMusicService::resolve_song`); it is an ordinary
    /// fetch, so a transport failure or a parse failure (a wrong id's 404
    /// among them) surfaces as the [`AppleMusicError`] the caller folds to
    /// `None`. A library song carries no album id, so the mapped [`Song`]
    /// leaves `album_id` empty, exactly as [`RestLibrary::get_all_songs`]
    /// maps a collection song.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or the resource carries a blank id or no name.
    pub fn get_library_song(
        &self,
        session: &MusicKitSession,
        id: &str,
    ) -> Result<Option<Song>, AppleMusicError> {
        let url = format!("{API_BASE}/me/library/songs/{}", encode_path_segment(id));
        let songs = self.fetch(&url, session, |resource| resource.into_song("").map(Some))?;
        Ok(songs.into_iter().next().flatten())
    }

    /// The summed duration of each album in the signed-in user's library,
    /// keyed by its exact `(album title, artist display name)` pair.
    ///
    /// The totals are derived from [`Self::get_all_songs`]'s cached rows, so
    /// an album load and a flat song list share one whole-library read instead
    /// of each walking the collection: a library song carries its album's
    /// title in `attributes.albumName` rather than an album id, and the totals
    /// group the songs by that title and their `attributes.artistName` (the
    /// `""` sentinel for a missing or blank artist). Durations are summed with
    /// `saturating_add`. A song without a non-blank album name cannot be
    /// attributed to an album and is skipped rather than failing the request;
    /// an album with no matching song is simply absent from the map, which
    /// callers read as `0`. Because the rows come from the songs read, a
    /// resource that read rejects (a blank id or missing name) fails this
    /// request too.
    ///
    /// The result is cached for this process: subsequent calls reuse the
    /// totals the last library walk produced, and [`Self::get_favorite_artists`]
    /// drops the cache when a boot, Reload, or new session refreshes the
    /// library, so a browse between artists does not repeat the paginated
    /// songs read. A failed read is not cached, so a retry reads again.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the songs read fails, its response
    /// is not valid JSON, or a song carries a blank id or no name.
    pub fn get_album_durations(
        &self,
        session: &MusicKitSession,
    ) -> Result<HashMap<(String, String), u64>, AppleMusicError> {
        self.cached_album_durations(session)
            .map(|durations| (*durations).clone())
    }

    /// The cached whole-library duration totals, reading them through
    /// [`Self::read_album_durations`] on the first call after a refresh. The
    /// cache is shared rather than cloned, so a browse fill hands out the
    /// totals without copying every album's strings.
    pub(super) fn cached_album_durations(
        &self,
        session: &MusicKitSession,
    ) -> Result<Arc<AlbumDurations>, AppleMusicError> {
        let generation = self.library_generation.load(Ordering::SeqCst);
        let cached = self
            .album_durations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(Arc::clone);
        if let Some(durations) = cached {
            return Ok(durations);
        }
        let durations = Arc::new(self.read_album_durations(session)?);
        let mut cache = self
            .album_durations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.library_generation.load(Ordering::SeqCst) == generation {
            *cache = Some(Arc::clone(&durations));
        }
        Ok(durations)
    }

    /// Groups the cached whole-library songs by exact `(album title, artist
    /// display name)`; the uncached body of [`Self::get_album_durations`].
    /// Reading through [`Self::cached_all_songs`] means an album load that runs
    /// first also fills the flat lists' cache, and one that runs after a flat
    /// list reuses its rows.
    fn read_album_durations(
        &self,
        session: &MusicKitSession,
    ) -> Result<AlbumDurations, AppleMusicError> {
        let songs = self.cached_all_songs(session)?;
        let mut durations: AlbumDurations = HashMap::new();
        for song in songs.iter() {
            // A blank album name is the songs model's "source supplied none"
            // sentinel; it cannot be attributed to an album.
            if song.album.trim().is_empty() {
                continue;
            }
            let total = durations
                .entry((song.album.clone(), song.artist.clone()))
                .or_insert(0);
            *total = total.saturating_add(song.duration_ms);
        }
        Ok(durations)
    }

    /// Every album in the signed-in user's library, sorted by album title then
    /// artist, ignoring case.
    ///
    /// The whole library is read through the same paginated collection
    /// helper the artist and song queries use, so a library larger than one
    /// page is read in full. The returned list is sorted after pagination with
    /// [`slice::sort_by_cached_key`], so an album's position is the same on
    /// every response rather than whatever sequence the server happened to
    /// send; equal keys keep the server's order (the sort is stable). A
    /// library album carries no artist id in this collection response, so
    /// every mapped [`Album`] leaves `artist_id` empty — the same shape
    /// [`RestLibrary::get_all_songs`] gives its songs' `album_id`. The resource
    /// is mapped with [`Resource::into_album`], which moves its id and title
    /// into the model. Nothing that opens an all-albums row reads the artist id
    /// (`get_songs_from_album` uses only the album id). Recently Added is a
    /// different query ([`RestLibrary::get_recently_added_albums`]) and keeps
    /// Apple's newest-first order.
    ///
    /// The result is cached for this process like the whole-library songs read:
    /// the artists refresh
    /// ([`crate::apple_music::AppleMusicService::get_favorite_artists`]) reads
    /// this collection to count each artist's albums, and opening All Albums
    /// afterwards shows the same rows, so a second paginated walk for them
    /// would repeat request and sort work the client already did.
    /// [`Self::get_favorite_artists`] drops the cache when a boot, Reload, or
    /// new session refreshes the library, and a failed read is not cached, so
    /// Retry reads again.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_all_albums(&self, session: &MusicKitSession) -> Result<Vec<Album>, AppleMusicError> {
        self.cached_all_albums(session)
            .map(|albums| (*albums).clone())
    }

    /// The cached whole-library albums, reading them through the paginated
    /// collection helper on the first call after a refresh. The cache is
    /// shared rather than cloned so holding it does not copy every album.
    fn cached_all_albums(
        &self,
        session: &MusicKitSession,
    ) -> Result<Arc<Vec<Album>>, AppleMusicError> {
        let generation = self.library_generation.load(Ordering::SeqCst);
        let cached = self
            .all_albums
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(Arc::clone);
        if let Some(albums) = cached {
            return Ok(albums);
        }
        let url = format!("{API_BASE}/me/library/albums");
        let mut albums = self.fetch(&url, session, |resource| resource.into_album(""))?;
        albums
            .sort_by_cached_key(|album| (album.title.to_lowercase(), album.artist.to_lowercase()));
        let albums = Arc::new(albums);
        let mut cache = self
            .all_albums
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Same generation-guarded publish as `cached_all_songs`.
        if self.library_generation.load(Ordering::SeqCst) == generation {
            *cache = Some(Arc::clone(&albums));
        }
        Ok(albums)
    }

    /// The signed-in user's recently added library albums, newest first as Apple orders them.
    ///
    /// The `recently-added` endpoint mixes resource types, so only resources typed
    /// `library-albums` are mapped (with [`Resource::into_album`], leaving the artist id empty as
    /// [`RestLibrary::get_all_albums`] does); library playlists, catalog albums, stations and
    /// untyped resources are dropped. No `limit` is sent, because the endpoint's page size
    /// differs from the other collections'; later pages are followed through `next`.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a library album carries a blank id or no name.
    pub fn get_recently_added_albums(
        &self,
        session: &MusicKitSession,
    ) -> Result<Vec<Album>, AppleMusicError> {
        let url = format!("{API_BASE}/me/library/recently-added");
        let albums = self.fetch(&url, session, |resource| {
            if resource.is_library_album() {
                resource.into_album("").map(Some)
            } else {
                Ok(None)
            }
        })?;
        Ok(albums.into_iter().flatten().collect())
    }

    /// The signed-in user's recently played songs, most recent first as Apple orders them.
    ///
    /// The `recent/played/tracks` endpoint mixes resource types, so only resources typed `songs`
    /// or `library-songs` are mapped (with [`Resource::into_song`], leaving the album id empty as
    /// [`RestLibrary::get_all_songs`] does); music videos and untyped resources are dropped. No
    /// `limit` is sent; later pages are followed through `next`.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a song carries a blank id or no name.
    pub fn get_recently_played_songs(
        &self,
        session: &MusicKitSession,
    ) -> Result<Vec<Song>, AppleMusicError> {
        let url = format!("{API_BASE}/me/recent/played/tracks");
        let songs = self.fetch(&url, session, |resource| {
            if resource.is_song() {
                resource.into_song("").map(Some)
            } else {
                Ok(None)
            }
        })?;
        Ok(songs.into_iter().flatten().collect())
    }

    /// Every playlist in the signed-in user's library, in library order.
    ///
    /// The whole library is read through the same paginated collection
    /// helper the other browse queries use, so a library larger than one page
    /// is read in full. The resource is mapped with
    /// [`Resource::into_playlist`], which moves its id and name into the
    /// model.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_all_playlists(
        &self,
        session: &MusicKitSession,
    ) -> Result<Vec<Playlist>, AppleMusicError> {
        let url = format!("{API_BASE}/me/library/playlists");
        self.fetch(&url, session, Resource::into_playlist)
    }

    /// Songs in `playlist_id` in the signed-in user's library, in the
    /// playlist's named order.
    ///
    /// The id is percent-encoded as one path segment, so an id carrying a
    /// reserved character cannot split the path or start a query. A library
    /// playlist track carries no album id, so every mapped [`Song`] leaves
    /// `album_id` empty — the same shape [`RestLibrary::get_all_songs`] gives
    /// its songs.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn get_songs_from_playlist(
        &self,
        session: &MusicKitSession,
        playlist_id: &str,
    ) -> Result<Vec<Song>, AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/playlists/{}/tracks",
            encode_path_segment(playlist_id)
        );
        self.fetch(&url, session, |resource| resource.into_song(""))
    }

    /// Songs in the signed-in user's library matching `query`.
    ///
    /// Apple's library search returns its songs nested under
    /// `results.library-songs`; a query that matches nothing omits that key and
    /// maps to an empty list. The term is percent-encoded as one query value,
    /// so a space, `&`, or `#` in the query cannot split the parameter or start
    /// a fragment. A search result carries no album id, so every mapped
    /// [`Song`] leaves `album_id` empty.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn search_library(
        &self,
        session: &MusicKitSession,
        query: &str,
    ) -> Result<Vec<Song>, AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/search?term={}&types=library-songs&limit={SEARCH_PAGE_LIMIT}",
            encode_path_segment(query)
        );
        self.fetch_parsed(&url, session, parse_search_envelope, |resource| {
            resource.into_song("")
        })
    }

    /// Songs in Apple Music's catalog matching `query`, in `storefront`'s
    /// catalog.
    ///
    /// The catalog search reaches the same song resources as a library search
    /// — with playable `previews` the playback path resolves — but its songs
    /// sit under `results.songs` (parsed by
    /// `wire::parse_catalog_search_envelope`) and the endpoint is
    /// storefront-scoped: `storefront` is the code the user token's payload
    /// claims (see
    /// [`user_token_storefront`](crate::music_kit_auth::user_token_storefront)).
    /// The term is percent-encoded as one query value, like a library search's.
    /// A search result carries no album id, so every mapped [`Song`] leaves
    /// `album_id` empty.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, the response is
    /// not valid JSON, or a resource carries a blank id or no name.
    pub fn search_catalog(
        &self,
        session: &MusicKitSession,
        storefront: &str,
        query: &str,
    ) -> Result<Vec<Song>, AppleMusicError> {
        let url = format!(
            "{API_BASE}/catalog/{}/search?term={}&types=songs&limit={SEARCH_PAGE_LIMIT}",
            encode_path_segment(storefront),
            encode_path_segment(query)
        );
        self.fetch_parsed(&url, session, parse_catalog_search_envelope, |resource| {
            resource.into_song("")
        })
    }

    /// Creates a playlist named `name` in the signed-in user's library,
    /// holding `song_ids` in the order given, and returns the created
    /// playlist's id.
    ///
    /// This is the client's create write: a `POST /me/library/playlists` whose
    /// body ([`wire::create_playlist_body`]) carries the playlist's name and
    /// its tracks. The reply body is parsed by
    /// [`wire::parse_created_playlist_id`], so the caller can record which
    /// remote playlist this save created. Apple Music rejects the request with
    /// 401 when the developer token is not signed with the write scope; that
    /// arrives as the `Auth` kind and is reported verbatim rather than
    /// retried.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, including the
    /// `Auth` kind above and the `Throttled` kind for a 429, or when a
    /// successful reply carries no usable playlist id.
    pub fn create_playlist(
        &self,
        session: &MusicKitSession,
        name: &str,
        song_ids: &[String],
    ) -> Result<String, AppleMusicError> {
        let url = format!("{API_BASE}/me/library/playlists");
        let body = create_playlist_body(name, song_ids);
        let reply = self.transport.post(&url, &body, session)?;
        parse_created_playlist_id(&reply)
    }

    /// Deletes the signed-in user's library playlist `playlist_id`.
    ///
    /// This is the cleanup half of a save over a list that already has an
    /// Apple Music copy: after the replacement playlist is created, this
    /// `DELETE /me/library/playlists/{id}` removes the old one so re-saving
    /// keeps a single copy. The reply body is ignored — the endpoint's contract
    /// is the status, and an `Ok` means the remote playlist is gone. A 401
    /// (again a developer token without the write scope) arrives as the `Auth`
    /// kind, and the request is never retried.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, including the
    /// `Auth` kind above and the `Throttled` kind for a 429.
    pub fn delete_playlist(
        &self,
        session: &MusicKitSession,
        playlist_id: &str,
    ) -> Result<(), AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/playlists/{}",
            encode_path_segment(playlist_id)
        );
        self.transport.delete(&url, session)?;
        Ok(())
    }
    /// Adds `song_ids` to the signed-in user's library playlist `playlist_id`,
    /// keeping their order, without replacing the playlist.
    ///
    /// This is the append half of an `ADD TO LIST` on a mirrored saved list: a
    /// `POST /me/library/playlists/{id}/tracks` whose body
    /// ([`wire::add_playlist_tracks_body`]) carries the one `songs` entry per
    /// id. The reply body is ignored — the endpoint's contract is the status,
    /// and an `Ok` means the tracks were added. Apple Music rejects the request
    /// with 401 or 403 when the developer token lacks the write scope; that
    /// arrives as the `Auth` kind and is reported verbatim rather than retried.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, including the
    /// `Auth` kind above and the `Throttled` kind for a 429. The request is
    /// never retried.
    pub fn add_playlist_tracks(
        &self,
        session: &MusicKitSession,
        playlist_id: &str,
        song_ids: &[String],
    ) -> Result<(), AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/playlists/{}/tracks",
            encode_path_segment(playlist_id)
        );
        let body = add_playlist_tracks_body(song_ids);
        self.transport.post(&url, &body, session)?;
        Ok(())
    }

    /// Renames the signed-in user's library playlist `playlist_id` to `name`.
    ///
    /// This is a `PATCH /me/library/playlists/{id}` whose body
    /// ([`wire::rename_playlist_body`]) carries only the new name under
    /// `attributes.name`. The reply body is ignored — the endpoint's contract
    /// is the status, and an `Ok` means the remote playlist now carries the new
    /// name. A 401/403 reply (a developer token without the write scope, or a
    /// stale user token) arrives as the `Auth` kind, a 429 as the `Throttled`
    /// kind, and the request is never retried.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the request fails, including the
    /// `Auth` and `Throttled` kinds above.
    pub fn rename_playlist(
        &self,
        session: &MusicKitSession,
        playlist_id: &str,
        name: &str,
    ) -> Result<(), AppleMusicError> {
        let url = format!(
            "{API_BASE}/me/library/playlists/{}",
            encode_path_segment(playlist_id)
        );
        let body = rename_playlist_body(name);
        self.transport.patch(&url, &body, session)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
