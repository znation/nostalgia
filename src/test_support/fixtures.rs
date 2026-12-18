//! Sample model values, stepping fixtures, sessions, and the `"Rock"` preset shared by the crate's
//! tests.

use crate::equalizer::{PRESETS, Preset};
use crate::library::{Album, Artist, Playlist, Song};
use crate::music_kit_auth::MusicKitSession;
use crate::settings::SavedPlaylist;

/// The preview asset URL tests load and assert on, and map a browse resource
/// to. It lives here once so a change to the placeholder reaches every suite
/// that names it instead of drifting between per-file copies.
pub(crate) const PREVIEW_URL: &str = "https://example.test/preview.m4a";

/// The three songs on `album-1`, in play order, that tests step and shuffle
/// through. Building this list independently in each suite would let a rename
/// or reorder in one fixture silently diverge from another, so it lives here
/// once, next to the other shared fixtures, and is compiled only for tests.
pub(crate) fn stepping_songs() -> Vec<Song> {
    vec![
        Song {
            id: "song-1".to_string(),
            title: "One".to_string(),
            duration_ms: 210_000,
            ..sample_song()
        },
        Song {
            id: "song-2".to_string(),
            title: "Two".to_string(),
            duration_ms: 125_000,
            ..sample_song()
        },
        Song {
            id: "song-3".to_string(),
            title: "Three".to_string(),
            duration_ms: 95_000,
            ..sample_song()
        },
    ]
}

/// A one-song album, for the Next and Previous edge cases on a one-element
/// list. Building it independently in each suite would let a rename in one
/// fixture silently diverge from another, so it lives here once, next to
/// [`stepping_songs`], and is compiled only for tests.
pub(crate) fn single_song_album() -> Vec<Song> {
    vec![Song {
        id: "song-1".to_string(),
        title: "Only".to_string(),
        duration_ms: 180_000,
        ..sample_song()
    }]
}

/// The one-song album tests land on after leaving `album-1`: album-2's
/// "song-4" / "B-side"; the shared play-then-browse setup reaches it through
/// `play_song_1_then_browse_to_album_2`. A retitle or id change in one copy
/// would silently diverge from the others, so it lives here once, next to
/// [`single_song_album`], and is compiled only for tests.
pub(crate) fn second_album_songs() -> Vec<Song> {
    vec![Song {
        id: "song-4".to_string(),
        title: "B-side".to_string(),
        album: "Second Record".to_string(),
        album_id: "album-2".to_string(),
        duration_ms: 95_000,
        ..sample_song()
    }]
}

/// Four songs in two contiguous albums — `a1`, `a2` on "First Record" and
/// `b1`, `b2` on "Second Record", all by one artist — the fixture the
/// album-step tests (both the remote-control message arm and the track-id
/// functions behind it) step through. Building it independently in each
/// suite would let a retitle or reorder in one copy silently diverge from
/// the other, so it lives here once, next to [`second_album_songs`], and is
/// compiled only for tests.
pub(crate) fn two_album_songs() -> Vec<Song> {
    vec![
        Song {
            id: "a1".to_string(),
            album: "First Record".to_string(),
            ..sample_song()
        },
        Song {
            id: "a2".to_string(),
            album: "First Record".to_string(),
            ..sample_song()
        },
        Song {
            id: "b1".to_string(),
            album: "Second Record".to_string(),
            ..sample_song()
        },
        Song {
            id: "b2".to_string(),
            album: "Second Record".to_string(),
            ..sample_song()
        },
    ]
}

/// A single representative artist, album, and song. Many suites need these
/// same objects; building them independently would let a retitle or id change
/// in one fixture silently diverge from another, so they live here once, next
/// to [`stepping_songs`], and each test only names which one it wants. Tests
/// that map a browse query to a row reuse these, setting the artist or album
/// id from the query where the browse supplies one.
pub(crate) fn sample_artist() -> Artist {
    Artist {
        id: "artist-1".to_string(),
        name: "The Sample Band".to_string(),
        album_count: 0,
    }
}

/// The representative album fixture; [`sample_song`] belongs to it.
pub(crate) fn sample_album() -> Album {
    Album {
        id: "album-1".to_string(),
        title: "First Record".to_string(),
        artist_id: "artist-1".to_string(),
        artist: "The Sample Band".to_string(),
        duration_ms: 0,
        year: None,
        artwork_url: None,
    }
}

/// An album whose id and title are both `id`, by `artist-1` / "Band", for
/// list-order tests that only compare ids. It stays separate from
/// [`sample_album`], whose title and artist differ, because the randomize and
/// reverse suites rely on the id doubling as the title.
pub(crate) fn sample_album_with_id(id: &str) -> Album {
    Album {
        id: id.to_string(),
        title: id.to_string(),
        artist_id: "artist-1".to_string(),
        artist: "Band".to_string(),
        duration_ms: 0,
        year: None,
        artwork_url: None,
    }
}

/// The representative playlist fixture.
pub(crate) fn sample_playlist() -> Playlist {
    Playlist {
        id: "playlist-1".to_string(),
        name: "Morning Drive".to_string(),
        song_count: None,
    }
}

/// A saved list fixture in stored order, for seeding `saved_playlists`.
///
/// Saved lists carry only a name and their song ids; tests across the UI and
/// view suites seed the same shape, so they build it here.
pub(crate) fn saved_playlist(name: &str, ids: &[&str]) -> SavedPlaylist {
    SavedPlaylist {
        name: name.to_string(),
        song_ids: ids.iter().map(|id| (*id).to_string()).collect(),
    }
}

/// The representative song fixture; it belongs to [`sample_album`] by
/// [`sample_artist`].
pub(crate) fn sample_song() -> Song {
    Song {
        id: "song-1".to_string(),
        title: "Opening".to_string(),
        artist: "The Sample Band".to_string(),
        album: "First Record".to_string(),
        year: None,
        genre: String::new(),
        track_number: None,
        disc_number: None,
        composer: String::new(),
        content_rating: None,
        album_id: "album-1".to_string(),
        duration_ms: 210_000,
        preview_url: None,
        artwork_url: None,
    }
}

/// `count` songs with ids `song-0`… and titles `Song 0`…, for tests that need
/// a list longer than [`stepping_songs`], such as a ten-song jump.
pub(crate) fn numbered_songs(count: usize) -> Vec<Song> {
    (0..count)
        .map(|number| Song {
            id: format!("song-{number}"),
            title: format!("Song {number}"),
            ..sample_song()
        })
        .collect()
}

/// The session the browser sign-in flow returns in the tests, with
/// recognizable tokens so a test can assert the service stored exactly what
/// the flow produced. Suites that drive a sign-in build this same session, so
/// the token pair lives here once.
pub(crate) fn sign_in_session() -> MusicKitSession {
    MusicKitSession {
        developer_token: "dev-token".to_string(),
        user_token: "user-token".to_string(),
    }
}

/// The session a signed-in service stores, with recognizable tokens so a test
/// can assert the transport saw exactly these credentials. Tests that need a
/// signed-in service build it, so the token pair lives here once.
pub(crate) fn rest_session() -> MusicKitSession {
    MusicKitSession {
        developer_token: "developer-token".to_string(),
        user_token: "user-token".to_string(),
    }
}

/// A base64url encoding (no padding) of `bytes`, the shape a JWT's segments
/// carry. Only the test fixtures need the direction, so the table lives here.
fn base64url_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[n as usize & 63] as char);
        }
    }
    out
}

/// A `MusicKit`-shaped user token JWT whose payload claims `storefront`:
/// header, base64url payload JSON, and a signature stub, all base64url
/// segments, so the catalog tests exercise the claim's real decode rather
/// than a shortcut.
pub(crate) fn user_token_with_storefront(storefront: &str) -> String {
    let payload = base64url_encode(format!(r#"{{"storefront":"{storefront}"}}"#).as_bytes());
    format!("header.{payload}.signature")
}

/// A `MusicKit`-shaped user token JWT whose payload carries no `storefront`
/// claim: valid shape and valid JSON, so a test that gets past the shape and
/// parse checks fails on the claim itself.
pub(crate) fn user_token_without_storefront() -> String {
    let payload = base64url_encode(br#"{"iss":"test"}"#);
    format!("header.{payload}.signature")
}

/// The session a signed-in catalog search needs: the same shape as
/// [`rest_session`], with a user token whose payload claims the `us`
/// storefront, so the catalog tests pin the storefront the query reaches.
pub(crate) fn catalog_session() -> MusicKitSession {
    MusicKitSession {
        developer_token: "developer-token".to_string(),
        user_token: user_token_with_storefront("us"),
    }
}

/// The classic "Rock" preset from [`PRESETS`]. Each suite needs the same
/// `.find(|preset| preset.name == "Rock").expect(...)` lookup; without this
/// helper a rename in the table would fail at each call site, each repeating
/// the panic message, so the lookup lives here once and each test only names
/// the curve it wants.
pub(crate) fn rock_preset() -> Preset {
    *PRESETS
        .iter()
        .find(|preset| preset.name == "Rock")
        .expect("the preset table must contain Rock")
}
