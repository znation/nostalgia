//! Browse and search queries for [`AppleMusicService`].

use std::collections::HashMap;
use std::sync::Arc;

use super::rest;
use super::sample::{
    lookup, sample_all_albums, sample_all_playlists, sample_all_songs,
    sample_recently_added_albums, sample_recently_played_songs, sample_songs_matching,
};
use super::threads::off_thread;
use super::validation::{IdKind, ensure_id_is_valid};
use super::{AppleMusicError, AppleMusicErrorKind, AppleMusicService};
use crate::library::{Album, Artist, Playlist, Song, album_counts_by_artist};
use crate::music_kit_auth::{MusicKitSession, user_token_storefront};
use crate::sample_library::sample_library;

/// How many of [`AppleMusicService::resolve_songs`]'s lookups may be in flight
/// at once. Each lookup is a separate library request; overlapping a few keeps
/// a large saved list from waiting for one round trip per row, while the bound
/// avoids opening an unbounded burst of connections against the library.
pub(super) const RESOLVE_CONCURRENCY: usize = 8;

/// The id count above which a resolve reads the whole library once before
/// falling back to individual lookups. A whole-library read is at most
/// [`rest::MAX_PAGES`] pages, while one per-id chunk is one round trip per
/// [`RESOLVE_CONCURRENCY`] ids, so a batch larger than this would otherwise
/// need more sequential round trips than the whole-library walk's worst case.
const WHOLE_LIBRARY_RESOLVE_THRESHOLD: usize = rest::MAX_PAGES * RESOLVE_CONCURRENCY;

/// Reads the whole-library song durations and fills each of `albums` from
/// them, returning the albums. The durations map is keyed by the exact
/// `(album title, artist display name)` pair the whole-library songs read
/// groups by; a miss — no song reported that album — sets `0`, which the row
/// renders as the `--:--` placeholder. The lookup clones the key's two parts
/// because the map owns its strings while `albums` borrows its own.
///
/// The totals are the client's cached read (see
/// [`rest::RestLibrary::get_album_durations`]), so browsing from one artist's
/// albums to another reuses the last library walk instead of repeating its
/// paginated songs request; a boot, Reload, or new session refreshes them.
/// The read is skipped entirely when `albums` is empty: nothing could be
/// filled, so the paginated collection and its parse would be pure overhead.
fn with_album_durations(
    rest: &rest::RestLibrary,
    session: &MusicKitSession,
    mut albums: Vec<Album>,
) -> Result<Vec<Album>, AppleMusicError> {
    // Nothing to fill: skip the whole-library songs read entirely. A list of
    // no albums would otherwise pay a paginated collection (up to
    // `MAX_PAGES` requests) plus a full parse and map for zero rows.
    if albums.is_empty() {
        return Ok(albums);
    }
    let durations = rest.cached_album_durations(session)?;
    for album in &mut albums {
        album.duration_ms = durations
            .get(&(album.title.clone(), album.artist.clone()))
            .copied()
            .unwrap_or(0);
    }
    Ok(albums)
}

impl AppleMusicService {
    /// All favorite artists: the signed-in user's library artists when a
    /// session is stored, and every sample-library artist otherwise.
    ///
    /// A signed-in load also reads the whole albums collection (one extra
    /// paginated request) and counts its albums by exact [`Album::artist`]
    /// display name, because `get_all_albums` deliberately leaves
    /// [`Album::artist_id`] empty. That read fills the whole-library albums
    /// cache, so opening All Albums after this refresh reuses it instead of
    /// walking the collection again. An artist whose name matches no album gets
    /// a count of `0`. With no artists to count the whole read is skipped, so
    /// an empty library does not pay for it. Either request failing surfaces
    /// as this query's [`AppleMusicError`], which the UI's existing Retry path
    /// handles.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when either signed-in request fails; with
    /// no session the sample-library lookup never fails.
    pub async fn get_favorite_artists(&self) -> Result<Vec<Artist>, AppleMusicError> {
        self.browse(
            |rest, session| {
                let mut artists = rest.get_favorite_artists(session)?;
                // Nothing to fill: skip the whole albums read, which exists
                // only to count the albums each artist's display name owns.
                if artists.is_empty() {
                    return Ok(artists);
                }
                let albums = rest.get_all_albums(session)?;
                let counts = album_counts_by_artist(&albums);
                for artist in &mut artists {
                    artist.album_count = counts.get(artist.name.as_str()).copied().unwrap_or(0);
                }
                Ok(artists)
            },
            || sample_library().artists.clone(),
        )
        .await
    }

    /// Albums by the given artist: the signed-in user's library albums when a
    /// session is stored, and the sample library's matching albums otherwise
    /// (unknown artists yield an empty list).
    ///
    /// A blank `artist_id` — empty or only whitespace — or one carrying a
    /// terminal control character is rejected with an [`AppleMusicError`]
    /// instead of looked up: no artist has a blank id, so a blank id is a
    /// caller bug, and returning the empty list would report it as the
    /// ordinary "no albums" case. The same id guard
    /// [`AppleMusicService::play_track`] applies to its track id.
    ///
    /// A signed-in load also reads the whole-library songs collection (one
    /// extra paginated request) and fills each album's [`Album::duration_ms`]
    /// from the songs' summed durations; a failed songs request fails the
    /// whole album load through the existing Retry path. With no albums to fill
    /// the songs request is skipped, so an empty result does not pay for it. The
    /// signed-out sample library's albums already carry their durations.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `artist_id` is blank (empty or only
    /// whitespace), carries a control character, or either signed-in request
    /// fails.
    pub async fn get_albums_by_artist(
        &self,
        artist_id: &str,
    ) -> Result<Vec<Album>, AppleMusicError> {
        ensure_id_is_valid(artist_id, IdKind::Artist)?;
        let id = artist_id.to_string();
        self.browse(
            move |rest, session| {
                let albums = rest.get_albums_by_artist(session, &id)?;
                with_album_durations(rest, session, albums)
            },
            || lookup(&sample_library().albums_by_artist, artist_id),
        )
        .await
    }

    /// Songs on the given album: the signed-in user's library songs when a
    /// session is stored, and the sample library's matching songs otherwise
    /// (unknown albums yield an empty list).
    ///
    /// A blank `album_id` — empty or only whitespace — or one carrying a
    /// terminal control character is rejected with an [`AppleMusicError`], the
    /// album-query twin of [`AppleMusicService::get_albums_by_artist`].
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `album_id` is blank (empty or only
    /// whitespace), carries a control character, or the signed-in request
    /// fails.
    pub async fn get_songs_from_album(&self, album_id: &str) -> Result<Vec<Song>, AppleMusicError> {
        ensure_id_is_valid(album_id, IdKind::Album)?;
        let id = album_id.to_string();
        self.browse(
            move |rest, session| rest.get_songs_from_album(session, &id),
            || lookup(&sample_library().songs_by_album, album_id),
        )
        .await
    }

    /// Every song on the given artist's albums, in album order and then each
    /// album's own order: the signed-in user's library songs when a session is
    /// stored, and the sample library's matching songs otherwise (unknown
    /// artists yield an empty list).
    ///
    /// A signed-in load reads the artist's album list once, then each album's
    /// tracks in the order the album list returned them, concatenating the
    /// results; the album read is the only request beyond one per album. Any
    /// album's failure fails the whole call, so a partial artist play is never
    /// reported as complete. A blank `artist_id` — empty or only whitespace —
    /// or one carrying a terminal control character is rejected with an
    /// [`AppleMusicError`], the same artist id guard
    /// [`AppleMusicService::get_albums_by_artist`] applies.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `artist_id` is blank (empty or only
    /// whitespace), carries a control character, or any signed-in request
    /// fails.
    pub async fn get_songs_by_artist(&self, artist_id: &str) -> Result<Vec<Song>, AppleMusicError> {
        ensure_id_is_valid(artist_id, IdKind::Artist)?;
        let id = artist_id.to_string();
        self.browse(
            move |rest, session| {
                let mut songs = Vec::new();
                for album in rest.get_albums_by_artist(session, &id)? {
                    songs.extend(rest.get_songs_from_album(session, &album.id)?);
                }
                Ok(songs)
            },
            || {
                let library = sample_library();
                lookup(&library.albums_by_artist, artist_id)
                    .iter()
                    .flat_map(|album| lookup(&library.songs_by_album, &album.id))
                    .collect()
            },
        )
        .await
    }

    /// Every playlist in the library: the signed-in user's whole Apple Music
    /// library when a session is stored, and every sample-library playlist
    /// otherwise.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the signed-in request fails; with
    /// no session the sample-library answer never fails.
    pub async fn get_playlists(&self) -> Result<Vec<Playlist>, AppleMusicError> {
        self.browse(
            |rest, session| rest.get_all_playlists(session),
            sample_all_playlists,
        )
        .await
    }

    /// Songs in the given playlist, in the playlist's named order: the
    /// signed-in user's Apple Music library when a session is stored, and the
    /// sample library otherwise (unknown playlists yield an empty list).
    ///
    /// A blank `playlist_id` — empty or only whitespace — or one carrying a
    /// control character is rejected with an [`AppleMusicError`], the
    /// playlist-query twin of
    /// [`AppleMusicService::get_songs_from_album`].
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `playlist_id` is blank (empty or
    /// only whitespace) or carries a control character, or when the
    /// signed-in request fails; the sample-library lookup otherwise never
    /// fails.
    pub async fn get_songs_from_playlist(
        &self,
        playlist_id: &str,
    ) -> Result<Vec<Song>, AppleMusicError> {
        ensure_id_is_valid(playlist_id, IdKind::Playlist)?;
        let id = playlist_id.to_string();
        self.browse(
            move |rest, session| rest.get_songs_from_playlist(session, &id),
            || lookup(&sample_library().songs_by_playlist, playlist_id),
        )
        .await
    }

    /// Every song in the library: the signed-in user's whole Apple Music
    /// library when a session is stored, and every sample-library song
    /// otherwise.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the signed-in request fails; with
    /// no session the sample-library lookup never fails.
    pub async fn get_all_songs(&self) -> Result<Vec<Song>, AppleMusicError> {
        self.browse(
            |rest, session| rest.get_all_songs(session),
            sample_all_songs,
        )
        .await
    }

    /// The whole-library songs behind an `Arc`, for a caller that only reads
    /// them: a large saved-list resolve indexes these rows to answer its ids,
    /// so sharing the client's cached collection avoids cloning every song
    /// into a private copy first. The signed-out sample list is cloned once
    /// into a fresh `Arc`, keeping the signature uniform; the resolve only
    /// reaches this path when a session is stored.
    pub(crate) async fn all_songs_shared(&self) -> Result<Arc<Vec<Song>>, AppleMusicError> {
        match self.session() {
            Some(session) => {
                let rest = Arc::clone(&self.rest);
                off_thread(move || rest.cached_all_songs(&session)).await
            }
            None => Ok(Arc::new(sample_all_songs())),
        }
    }

    /// One song by id, looked up for a caller that holds a track id it has no
    /// row for — the last-played track restored at launch above all. The
    /// signed-in answer pays the id-scoped read the Now Playing title lookup
    /// makes (`GET /me/library/songs/<id>`, one request for the one resource)
    /// rather than the paginated read the All Songs view pays; the signed-out
    /// answer scans the sample library's flat song list. A library song whose
    /// id differs from the one asked for is discarded rather than returned.
    /// `None` means the id names no song in the library — a stale id for a
    /// deleted track or foreign import — and the caller treats it as nothing
    /// to replay rather than an error. Apple answers an unknown library id
    /// with a 404, so a signed-in stale id usually arrives as an
    /// [`AppleMusicError`] the caller folds to the same nothing-to-replay
    /// report.
    ///
    /// A blank `track_id` — empty or only whitespace — or one carrying a
    /// terminal control character is rejected with an [`AppleMusicError`],
    /// the track-query twin of [`AppleMusicService::get_songs_from_album`].
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `track_id` is blank (empty or only
    /// whitespace), carries a control character, or the signed-in song
    /// request fails.
    pub async fn get_song_by_id(&self, track_id: &str) -> Result<Option<Song>, AppleMusicError> {
        ensure_id_is_valid(track_id, IdKind::Track)?;
        let Some(session) = self.session() else {
            return Ok(sample_all_songs()
                .into_iter()
                .find(|song| song.id == track_id));
        };
        let rest = Arc::clone(&self.rest);
        let id = track_id.to_string();
        let song = off_thread(move || rest.get_library_song(&session, &id)).await?;
        Ok(song.filter(|song| song.id == track_id))
    }

    /// The song the given id names, as a read-only courtesy lookup for the
    /// restored last-played track: it answers what the id is called so the
    /// Now Playing bar can name the restored track without playing it.
    ///
    /// The answer order is deliberate. A blank `track_id` — empty or only
    /// whitespace — or one carrying a terminal control character is rejected
    /// (its [`ensure_id_is_valid`] rejection caught) as `None`, since no
    /// library song has such an id. Then the sample library answers first: a
    /// saved sample-library id is resolved immediately at launch, with no
    /// session and no network, and sample ids (`"song-N"`) and Apple Music
    /// ids never collide, so one rule covers both regimes. Finally, when a
    /// session is stored, the id is looked up once through
    /// [`rest::RestLibrary::get_library_song`], run on a worker thread through
    /// `off_thread` like every other signed-in call; a failed or not-found
    /// request folds to `None`. With no session and no sample match it
    /// returns `None`.
    ///
    /// Errors are deliberately swallowed: this is a read-only courtesy
    /// lookup, not a browse query, so a name the launch cannot fetch just
    /// keeps today's id-fallback bar text and the browse Retry path stays
    /// untouched. Resolution never panics, never returns a song for another
    /// id, and never blocks iced's executor. A caller that must tell a
    /// transport failure from an absent song uses
    /// [`Self::try_resolve_songs`] instead.
    pub async fn resolve_song(&self, id: &str) -> Option<Song> {
        self.lookup_song(id).await.ok().flatten()
    }

    /// The blocking body [`Self::resolve_song`] and [`Self::try_resolve_songs`]
    /// share: the sample library first, then the stored session's library.
    /// An invalid id is `Ok(None)`, matching `resolve_song`'s documented
    /// drop, while a failed request stays an error its caller can surface or
    /// swallow.
    async fn lookup_song(&self, id: &str) -> Result<Option<Song>, AppleMusicError> {
        if ensure_id_is_valid(id, IdKind::Track).is_err() {
            return Ok(None);
        }
        if let Some(song) = sample_all_songs().into_iter().find(|song| song.id == id) {
            return Ok(Some(song));
        }
        let Some(session) = self.session() else {
            return Ok(None);
        };
        let rest = Arc::clone(&self.rest);
        let lookup_id = id.to_string();
        off_thread(move || rest.get_library_song(&session, &lookup_id))
            .await
            .map(|song| song.filter(|song| song.id == id))
    }

    /// The signed-in library's whole-library songs, shared from the client's
    /// cache, for a batch large enough that one whole-library read beats a
    /// request per row; `None` when the batch is small, no session is stored,
    /// or the read fails, so the caller falls back to individual lookups. A
    /// whole-library read is capped at the library collection's page bound, so
    /// this is only a fast path: ids it omits still get their own lookup.
    async fn whole_library_songs(&self, ids: &[String]) -> Option<Arc<Vec<Song>>> {
        if ids.len() <= WHOLE_LIBRARY_RESOLVE_THRESHOLD || self.session().is_none() {
            return None;
        }
        self.all_songs_shared().await.ok()
    }

    /// Resolves `ids` like [`Self::resolve_song`], keeping one entry per id —
    /// `None` where the library cannot answer — so a caller that needs each
    /// answer at its id's position (the signed-out Recently Played restore)
    /// can line the two up, while a caller that wants only the answered rows
    /// (a saved list) flattens the result. Every id is attempted, so a bad id
    /// cannot abort the walk. A request failure is swallowed here, like
    /// `resolve_song`'s; a caller that needs it reported uses
    /// [`Self::try_resolve_songs`].
    ///
    /// A batch above [`WHOLE_LIBRARY_RESOLVE_THRESHOLD`] first resolves
    /// against one whole-library read and requests only the ids that read
    /// omits, so a long saved list does not pay one round trip per row. At
    /// most [`RESOLVE_CONCURRENCY`] lookups run at once, and the results stay
    /// in `ids` order.
    pub async fn resolve_songs(&self, ids: &[String]) -> Vec<Option<Song>> {
        self.resolve_batch(ids, false).await.unwrap_or_default()
    }

    /// [`Self::resolve_songs`]' twin that reports a lookup failure instead of
    /// folding it to an absent song, so opening a saved list cannot show a
    /// silently shortened list when the network fails. A 404 names a song the
    /// library no longer holds and stays `None`; any other failure — a
    /// transport error, a timeout, an unreadable reply — fails the whole walk
    /// with the id it failed on named in the cause. A large batch takes the
    /// same whole-library fast path as [`Self::resolve_songs`].
    pub(crate) async fn try_resolve_songs(
        &self,
        ids: &[String],
    ) -> Result<Vec<Option<Song>>, AppleMusicError> {
        self.resolve_batch(ids, true).await
    }

    /// The shared body of [`Self::resolve_songs`] and
    /// [`Self::try_resolve_songs`]: a large batch is answered from one
    /// whole-library read where possible, and every id that read omits is
    /// looked up individually in order, with `report_errors` choosing whether
    /// a failed lookup fails the walk or becomes an absent row.
    async fn resolve_batch(
        &self,
        ids: &[String],
        report_errors: bool,
    ) -> Result<Vec<Option<Song>>, AppleMusicError> {
        let library = self.whole_library_songs(ids).await;
        let mut songs: Vec<Option<Song>> = vec![None; ids.len()];
        let mut missing = Vec::new();
        match library.as_deref() {
            Some(library) => {
                // The index borrows the shared rows and their ids, so answering
                // the batch clones only the matched songs into the result.
                let index: HashMap<&str, &Song> = library
                    .iter()
                    .map(|song| (song.id.as_str(), song))
                    .collect();
                for (position, id) in ids.iter().enumerate() {
                    match index.get(id.as_str()) {
                        Some(song) => songs[position] = Some((*song).clone()),
                        None => missing.push(position),
                    }
                }
            }
            None => missing.extend(0..ids.len()),
        }
        for chunk in missing.chunks(RESOLVE_CONCURRENCY) {
            let results = iced::futures::future::join_all(
                chunk
                    .iter()
                    .map(|&position| self.lookup_song(&ids[position])),
            )
            .await;
            for (&position, result) in chunk.iter().zip(results) {
                match result {
                    Ok(song) => songs[position] = song,
                    Err(error) if error.kind() == AppleMusicErrorKind::NotFound => {
                        songs[position] = None;
                    }
                    Err(error) if report_errors => {
                        let id = &ids[position];
                        let message = format!("{error} (resolving song id {id:?})");
                        return Err(error.with_message(message));
                    }
                    Err(_) => songs[position] = None,
                }
            }
        }
        Ok(songs)
    }

    /// Every album in the library: the signed-in user's whole Apple Music
    /// library when a session is stored, and every sample-library album
    /// otherwise.
    ///
    /// The signed-in albums collection is cached per library refresh, and the
    /// artists fetch reads the same collection for its album counts, so opening
    /// All Albums after boot, Reload, or a sign-in reuses that paginated read
    /// instead of walking the collection again.
    ///
    /// A signed-in load reads the albums collection first and the whole-library
    /// songs collection second (one extra paginated request), then fills each
    /// album's [`Album::duration_ms`] from the songs' summed durations; a
    /// failed songs request fails the whole album load through the existing
    /// Retry path. With no albums to fill the songs request is skipped, so an
    /// empty library does not pay for it. The signed-out sample library's
    /// albums already carry their durations.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when either signed-in request fails; with
    /// no session the sample-library lookup never fails.
    pub async fn get_all_albums(&self) -> Result<Vec<Album>, AppleMusicError> {
        self.browse(
            |rest, session| {
                let albums = rest.get_all_albums(session)?;
                with_album_durations(rest, session, albums)
            },
            sample_all_albums,
        )
        .await
    }

    /// The library's recently added albums, newest first: the signed-in user's
    /// `recently-added` library albums when a session is stored, and the
    /// sample library's albums in reverse order otherwise.
    ///
    /// Like [`AppleMusicService::get_all_albums`], a signed-in load also reads the
    /// whole-library songs collection (one extra paginated request) to fill each
    /// album's [`Album::duration_ms`]; a failed songs request fails the whole load
    /// through the existing Retry path. With no albums to fill the songs request
    /// is skipped, so an empty library does not pay for it.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when either signed-in request fails; with
    /// no session the sample-library lookup never fails.
    pub async fn get_recently_added_albums(&self) -> Result<Vec<Album>, AppleMusicError> {
        self.browse(
            |rest, session| {
                let albums = rest.get_recently_added_albums(session)?;
                with_album_durations(rest, session, albums)
            },
            sample_recently_added_albums,
        )
        .await
    }

    /// The songs the user played most recently: the signed-in user's Apple Music play history
    /// when a session is stored, and the sample library's songs in reverse order otherwise.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when the signed-in request fails; with
    /// no session the sample-library lookup never fails.
    pub async fn get_recently_played_songs(&self) -> Result<Vec<Song>, AppleMusicError> {
        self.browse(
            |rest, session| rest.get_recently_played_songs(session),
            sample_recently_played_songs,
        )
        .await
    }

    /// Songs in the library matching `query`: every song whose title, artist, album title, genre,
    /// composer, or release year contains `query` case-insensitively, in library order.
    ///
    /// A signed-in service answers from the signed-in user's Apple Music
    /// library through [`rest::RestLibrary::search_library`]; a signed-out one
    /// filters the in-memory sample library. A blank `query` — empty or only
    /// whitespace — is rejected with an [`AppleMusicError`] instead of answered
    /// with the whole library: a blank search has nothing to match, and
    /// returning every song would report the caller's empty input as an
    /// ordinary "everything matches" result. The query guard is the browse
    /// queries' id guard's twin (see [`ensure_id_is_valid`]).
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `query` is blank (empty or only
    /// whitespace), or when the signed-in search request fails.
    pub async fn search_songs(&self, query: &str) -> Result<Vec<Song>, AppleMusicError> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Err(AppleMusicError::new(format!(
                "search query must not be blank (got {query:?})"
            )));
        }
        let term = trimmed.to_string();
        self.browse(
            move |rest, session| rest.search_library(session, &term),
            || sample_songs_matching(trimmed),
        )
        .await
    }

    /// Songs in Apple Music's catalog matching `query`, in the storefront the
    /// user token names.
    ///
    /// A signed-in service answers from the storefront-scoped catalog through
    /// [`RestLibrary::search_catalog`](crate::apple_music::rest::RestLibrary::search_catalog);
    /// the storefront comes from the stored user token's `storefront` claim
    /// (see [`user_token_storefront`]). Unlike a library search, a signed-out
    /// service answers nothing: the catalog is not the sample library, so
    /// falling back to it would show the user their own library's rows as if
    /// they were catalog hits, and the sample library carries no previews to
    /// stand in for catalog songs. A blank `query` — empty or only whitespace
    /// — is rejected with an [`AppleMusicError`], exactly as a library search
    /// rejects one.
    ///
    /// # Errors
    ///
    /// Returns an [`AppleMusicError`] when `query` is blank, no session is
    /// stored, the user token carries no readable `storefront` claim, or the
    /// catalog search request fails.
    pub async fn search_catalog_songs(&self, query: &str) -> Result<Vec<Song>, AppleMusicError> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Err(AppleMusicError::new(format!(
                "search query must not be blank (got {query:?})"
            )));
        }
        let session = self.session().ok_or_else(|| {
            AppleMusicError::new(
                "catalog search needs an Apple Music sign-in: sign in, then search the catalog",
            )
        })?;
        let storefront = user_token_storefront(&session.user_token)?;
        let term = trimmed.to_string();
        let rest = Arc::clone(&self.rest);
        off_thread(move || rest.search_catalog(&session, &storefront, &term)).await
    }

    /// Answers a browse query from the signed-in REST library when a session
    /// is stored, and from `sample` otherwise.
    ///
    /// `call` runs on a worker thread through `off_thread`, so the REST
    /// client's blocking HTTP request never stalls iced's executor; `sample`
    /// runs on the caller's thread and only when no session is stored, so the
    /// offline path never touches the REST client.
    async fn browse<T: Send + 'static>(
        &self,
        call: impl FnOnce(&rest::RestLibrary, &MusicKitSession) -> Result<Vec<T>, AppleMusicError>
        + Send
        + 'static,
        sample: impl FnOnce() -> Vec<T>,
    ) -> Result<Vec<T>, AppleMusicError> {
        match self.session() {
            Some(session) => {
                let rest = Arc::clone(&self.rest);
                off_thread(move || call(&rest, &session)).await
            }
            None => Ok(sample()),
        }
    }
}
