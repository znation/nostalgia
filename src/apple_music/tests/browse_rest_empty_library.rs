//! A signed-in account whose library is empty gets an ordinary empty result
//! from each browse query — never the sample library and never an error.

use super::*;

// A signed-in account with an empty library is an ordinary empty result, not
// the sample fallback: the sample library answers only when no session is
// stored, so a regression that treated "no artists came back" as "fall back
// to the samples" would show a signed-in user music they do not own. With no
// artists there is nothing to count, so the albums collection is not read;
// the pinned single call and empty body prove the load answers with an empty
// list rather than an error.
#[tokio::test]
async fn get_favorite_artists_returns_no_artists_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let artists = service.get_favorite_artists().await.unwrap();

    assert!(
        artists.is_empty(),
        "an empty signed-in library must not fall back to the sample artists: {artists:?}"
    );
    // No artists means no rows to fill, so the albums collection is not read.
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/artists"],
    );
}

// The empty signed-in library is an ordinary empty result for the whole-library
// queries too, not the sample fallback: a regression that treated an empty
// collection as "no session" would show a signed-in user playlists they do not
// own. The pinned URL proves the answer came from the signed-in collection.
#[tokio::test]
async fn get_playlists_returns_no_playlists_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let playlists = service.get_playlists().await.unwrap();

    assert!(
        playlists.is_empty(),
        "an empty signed-in library must not fall back to the sample playlists: {playlists:?}"
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/playlists");
}

// The All Songs twin: the sample library has songs, so an empty signed-in
// collection that fell back would fill the flat view with music the user does
// not own. The URL pins the signed-in songs collection as the source.
#[tokio::test]
async fn get_all_songs_returns_no_songs_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_all_songs().await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in library must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// The All Albums twin: the load reads the album collection, then — when there
// are albums to fill — the songs collection for the running times. The empty
// signed-in library stays empty rather than falling back to the sample albums,
// and with no albums there is nothing to fill, so the songs request is not
// made at all. The single pinned call pins the skip.
#[tokio::test]
async fn get_all_albums_returns_no_albums_for_an_empty_signed_in_library() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_all_albums().await.unwrap();

    assert!(
        albums.is_empty(),
        "an empty signed-in library must not fall back to the sample albums: {albums:?}"
    );
    assert_call_urls(&stub, &["https://api.music.apple.com/v1/me/library/albums"]);
}

// The per-artist Albums view reads its albums, then — when there are albums to
// fill — the whole-library songs collection for the running times. An empty
// signed-in album result is an ordinary empty result, not the sample fallback:
// `artist-1` has two sample albums, so a regression that fell back on an empty
// result would return them. There are no rows to fill, so the songs request is
// not made at all; the single pinned call pins the skip.
#[tokio::test]
async fn get_albums_by_artist_returns_no_albums_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let albums = service.get_albums_by_artist("artist-1").await.unwrap();

    assert!(
        albums.is_empty(),
        "an empty signed-in album result must not fall back to the sample albums: {albums:?}"
    );
    assert_call_urls(
        &stub,
        &["https://api.music.apple.com/v1/me/library/artists/artist-1/albums"],
    );
}

// The per-album Songs view's empty signed-in result is an ordinary empty
// result, not the sample fallback: `album-1` has three sample songs, so a
// regression that treated "no tracks came back" as "fall back to the samples"
// would show a signed-in user music they do not own. The pinned URL proves the
// answer came from the album's tracks endpoint.
#[tokio::test]
async fn get_songs_from_album_returns_no_songs_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_songs_from_album("album-1").await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in album result must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/albums/album-1/tracks",
    );
}

// The per-playlist twin of the album test above: `playlist-1` has two sample
// songs, so an empty signed-in playlist result that fell back would return
// them. The URL pins the playlist's tracks endpoint as the source.
#[tokio::test]
async fn get_songs_from_playlist_returns_no_songs_for_an_empty_signed_in_result() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let service = signed_in_service(&stub);

    let songs = service.get_songs_from_playlist("playlist-1").await.unwrap();

    assert!(
        songs.is_empty(),
        "an empty signed-in playlist result must not fall back to the sample songs: {songs:?}"
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/playlists/playlist-1/tracks",
    );
}
