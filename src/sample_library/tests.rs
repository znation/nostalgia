//! Tests for the in-memory sample library: its construction order, its indexed
//! lookups, and its content contract.

use super::*;

/// Asserts that `items` yield exactly the expected `(id, label)` pairs, in
/// order. The content-contract tests each pin one browse list's (id, label)
/// pairs — the top-level artists and every album- and song-group in the
/// indexed library — and would otherwise repeat the same map-to-pairs-then-
/// compare chain, so it lives here once and each test only names its items
/// and expected pairs.
fn assert_id_label_pairs<T>(
    items: &[T],
    id: impl Fn(&T) -> &str,
    label: impl Fn(&T) -> &str,
    expected: &[(&str, &str)],
) {
    let pairs: Vec<(&str, &str)> = items.iter().map(|item| (id(item), label(item))).collect();
    assert_eq!(pairs, expected);
}

#[test]
fn sample_library_is_non_empty() {
    let library = sample_library();
    assert!(!library.artists.is_empty());
    assert!(!library.albums_by_artist.is_empty());
    assert!(!library.songs_by_album.is_empty());
    assert!(!library.playlists.is_empty());
    assert!(!library.songs_by_playlist.is_empty());
}

// The surface with no track of its own (the Preferences title preview) reads
// the library's first artist's first album's first song, pinned here so a
// reordering of the fixture cannot silently change what that surface shows.
#[test]
fn first_song_is_the_first_artists_first_albums_first_song() {
    let song = sample_library()
        .first_song()
        .expect("the library has songs");
    assert_eq!(song.id, "song-1");
    assert_eq!(song.title, "Opening");
}

// The browse views render these exact names, so the library's content is
// the data contract the UI depends on. The service tests reach the same
// data but assert ids only, so a renamed or reordered artist in this
// source of truth would pass every existing test while showing wrong
// names on screen. Pin the ids and names together, in order.
#[test]
fn sample_library_exposes_the_expected_artists_in_order() {
    assert_id_label_pairs(
        &sample_library().artists,
        |artist| artist.id.as_str(),
        |artist| artist.name.as_str(),
        &[
            ("artist-1", "The Sample Band"),
            ("artist-2", "Echo Chamber"),
            ("artist-3", "Mono Tones"),
        ],
    );
}

#[test]
fn sample_library_artists_carry_their_album_counts() {
    let counts: Vec<usize> = sample_library()
        .artists
        .iter()
        .map(|artist| artist.album_count)
        .collect();
    assert_eq!(counts, vec![2, 1, 0]);
}

// `index_by` inserts only groups that exist, so an artist without albums
// (artist-3) gets no key — never an empty group. The key set is exactly
// the two artists that have albums, and each group is complete and in
// library order; the ids and titles are the content the albums view
// renders.
#[test]
fn albums_are_indexed_by_artist_in_library_order_with_no_empty_groups() {
    let library = sample_library();

    assert_eq!(library.albums_by_artist.len(), 2);
    assert!(!library.albums_by_artist.contains_key("artist-3"));

    assert_id_label_pairs(
        &library.albums_by_artist["artist-1"],
        |album| album.id.as_str(),
        |album| album.title.as_str(),
        &[("album-1", "First Record"), ("album-2", "Second Record")],
    );

    assert_id_label_pairs(
        &library.albums_by_artist["artist-2"],
        |album| album.id.as_str(),
        |album| album.title.as_str(),
        &[("album-3", "Debut")],
    );
}

// The album rows render each album's running time from `Album::duration_ms`,
// and these totals are user-visible when no Apple Music session is stored.
// Pin the three derived totals in artist order so a changed song duration
// or album grouping cannot silently make a row show a wrong time. The
// expected values are the sums of the sample songs' durations above:
// 210+240+180 seconds, 95 seconds, and 200 seconds.
#[test]
fn albums_carry_their_songs_total_durations() {
    let library = sample_library();

    assert_eq!(library.albums_by_artist["artist-1"][0].duration_ms, 630_000);
    assert_eq!(library.albums_by_artist["artist-1"][1].duration_ms, 95_000);
    assert_eq!(library.albums_by_artist["artist-2"][0].duration_ms, 200_000);
}

// As with albums: every album with songs gets exactly one group keyed by
// its id, in library order, and the group holds the titles the songs
// view renders.
#[test]
fn songs_are_indexed_by_album_in_library_order_with_no_empty_groups() {
    let library = sample_library();

    assert_eq!(library.songs_by_album.len(), 3);

    assert_id_label_pairs(
        &library.songs_by_album["album-1"],
        |song| song.id.as_str(),
        |song| song.title.as_str(),
        &[
            ("song-1", "Opening"),
            ("song-2", "Middle"),
            ("song-3", "Ending"),
        ],
    );

    assert_id_label_pairs(
        &library.songs_by_album["album-2"],
        |song| song.id.as_str(),
        |song| song.title.as_str(),
        &[("song-4", "B-side")],
    );

    assert_id_label_pairs(
        &library.songs_by_album["album-3"],
        |song| song.id.as_str(),
        |song| song.title.as_str(),
        &[("song-5", "Headliner")],
    );
}

// Playlists render in their own order, and each playlist's songs keep the
// order the playlist names, which deliberately differs from album order
// (playlist-1 interleaves album-1 and album-2 songs). Pin every group's ids
// and titles so a reordered or dropped group cannot pass.
#[test]
fn playlists_are_indexed_with_their_songs_in_named_order() {
    let library = sample_library();

    assert_id_label_pairs(
        &library.playlists,
        |playlist| playlist.id.as_str(),
        |playlist| playlist.name.as_str(),
        &[
            ("playlist-1", "Morning Drive"),
            ("playlist-2", "Focus"),
            ("playlist-3", "Sample Favorites"),
        ],
    );

    assert_eq!(library.songs_by_playlist.len(), 3);
    assert!(
        library
            .songs_by_playlist
            .values()
            .all(|songs| !songs.is_empty())
    );

    assert_id_label_pairs(
        &library.songs_by_playlist["playlist-1"],
        |song| song.id.as_str(),
        |song| song.title.as_str(),
        &[("song-1", "Opening"), ("song-4", "B-side")],
    );

    assert_id_label_pairs(
        &library.songs_by_playlist["playlist-2"],
        |song| song.id.as_str(),
        |song| song.title.as_str(),
        &[("song-2", "Middle"), ("song-5", "Headliner")],
    );

    assert_id_label_pairs(
        &library.songs_by_playlist["playlist-3"],
        |song| song.id.as_str(),
        |song| song.title.as_str(),
        &[
            ("song-1", "Opening"),
            ("song-2", "Middle"),
            ("song-3", "Ending"),
        ],
    );
}

/// Every song in `library`, in library order: all of `album-1`'s songs,
/// then `album-2`'s, then `album-3`'s. The two content tests below walk the
/// whole library in this order to pin one song field at a time, and both
/// would otherwise repeat the same album-id list and `flat_map` chain; it
/// lives here once so adding or reordering an album touches one place.
fn songs_in_library_order(library: &SampleLibrary) -> impl Iterator<Item = &Song> {
    ["album-1", "album-2", "album-3"]
        .iter()
        .flat_map(|album_id| &library.songs_by_album[*album_id])
}

// The Now Playing bar formats a song's length from `Song::duration_ms`
// (see `ui::views::format_track_time`), and `sample_library` is what the
// app browses when no Apple Music session is stored, so these values are
// user-visible. The index tests above pin each song's id and title but
// never its duration, so a wrong or zero duration here would show a wrong
// (or `--:--`) time in the Now Playing bar while every existing test
// stayed green. Pin every song's duration, in library order.
#[test]
fn songs_carry_the_documented_durations() {
    let library = sample_library();
    let durations: Vec<(&str, u64)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.duration_ms))
        .collect();

    assert_eq!(
        durations,
        vec![
            ("song-1", 210_000u64),
            ("song-2", 240_000),
            ("song-3", 180_000),
            ("song-4", 95_000),
            ("song-5", 200_000),
        ]
    );
}

// The Now Playing bar renders `<artist> - <title>` from `Song::artist`,
// and `sample_library` is what the app browses when no Apple Music
// session is stored, so these values are user-visible. As with the
// duration test above, the index tests pin each song's id and title but
// never its artist, so a wrong or empty artist here would make the bar
// read a wrong name (or drop the artist) while every existing test stayed
// green. Pin every song's artist, in library order, matching its album's
// `artist_id`.
#[test]
fn songs_carry_the_documented_artists() {
    let library = sample_library();
    let artists: Vec<(&str, &str)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.artist.as_str()))
        .collect();

    assert_eq!(
        artists,
        vec![
            ("song-1", "The Sample Band"),
            ("song-2", "The Sample Band"),
            ("song-3", "The Sample Band"),
            ("song-4", "The Sample Band"),
            ("song-5", "Echo Chamber"),
        ]
    );
}

// The File info panel draws a `Year:` line from `Song::year`, and
// `sample_library` is what the app browses when no Apple Music session is
// stored, so these values are user-visible. As with the duration and
// artist tests above, the index tests pin each song's id and title but
// never its year, so a missing or wrong year here would drop the line (or
// show a wrong one) while every existing test stayed green. Pin every
// song's year, in library order.
#[test]
fn songs_carry_the_documented_years() {
    let library = sample_library();
    let years: Vec<(&str, Option<u16>)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.year))
        .collect();

    assert_eq!(
        years,
        vec![
            ("song-1", Some(2001u16)),
            ("song-2", Some(2001)),
            ("song-3", Some(2001)),
            ("song-4", Some(2003)),
            ("song-5", Some(2005)),
        ]
    );
}

// The File info panel draws a `Genre:` line from `Song::genre`, and
// `sample_library` is what the app browses when no Apple Music session is
// stored, so these values are user-visible. The index tests pin each song's
// id and title but never its genre, so a missing or wrong genre here would
// drop the line (or show a wrong one) while every existing test stayed
// green. Pin every song's genre, in library order.
#[test]
fn songs_carry_the_documented_genres() {
    let library = sample_library();
    let genres: Vec<(&str, &str)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.genre.as_str()))
        .collect();

    assert_eq!(
        genres,
        vec![
            ("song-1", "Rock"),
            ("song-2", "Rock"),
            ("song-3", "Rock"),
            ("song-4", "Alternative"),
            ("song-5", "Electronic"),
        ]
    );
}

// The File info panel draws a `Track #:` line from `Song::track_number`,
// and `sample_library` is what the app browses when no Apple Music session
// is stored, so these values are user-visible. The index tests pin each
// song's id and title but never its track number, so a missing or wrong
// number here would drop the line (or show a wrong one) while every
// existing test stayed green. Pin every song's number, in library order.
#[test]
fn songs_carry_the_documented_track_numbers() {
    let library = sample_library();
    let numbers: Vec<(&str, Option<u32>)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.track_number))
        .collect();

    assert_eq!(
        numbers,
        vec![
            ("song-1", Some(1u32)),
            ("song-2", Some(2)),
            ("song-3", Some(3)),
            ("song-4", Some(1)),
            ("song-5", Some(1)),
        ]
    );
}

// The File info panel draws a `Disc #:` line from `Song::disc_number`, so
// the sample library shows both the line and its omission. Pin every
// song's disc number, in library order.
#[test]
fn songs_carry_the_documented_disc_numbers() {
    let library = sample_library();
    let discs: Vec<(&str, Option<u32>)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.disc_number))
        .collect();

    assert_eq!(
        discs,
        vec![
            ("song-1", Some(1u32)),
            ("song-2", Some(1)),
            ("song-3", Some(1)),
            ("song-4", None),
            ("song-5", None),
        ]
    );
}

// The File info panel draws a `Composer:` line from `Song::composer`, so
// the sample library shows both the line and its omission. Pin every
// song's composer, in library order.
#[test]
fn songs_carry_the_documented_composers() {
    let library = sample_library();
    let composers: Vec<(&str, &str)> = songs_in_library_order(library)
        .map(|song| (song.id.as_str(), song.composer.as_str()))
        .collect();

    assert_eq!(
        composers,
        vec![
            ("song-1", "Sam Ample"),
            ("song-2", "Sam Ample"),
            ("song-3", "Sam Ample"),
            ("song-4", ""),
            ("song-5", ""),
        ]
    );
}

// `sample_library` is cached in a `OnceLock` so every browse query reads
// the same prebuilt instance instead of rebuilding the library (and its
// `String` allocations) per call. Pointer identity across calls is the
// observable guarantee of that caching.
#[test]
fn sample_library_is_cached_as_a_singleton() {
    assert!(std::ptr::eq(sample_library(), sample_library()));
}
