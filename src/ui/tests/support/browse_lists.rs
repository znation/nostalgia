//! Shared browse-list fixtures and inspection helpers: the seven-list
//! "loaded" seeder and empty assertion, row-id extractors, browse snapshots,
//! list ids and epochs, and artist fixtures, selection, and sort-locality
//! seeders.

use super::*;

/// Seeds `player`'s browse buffers with the shared [`sample_artist`],
/// [`sample_album`], [`sample_song`], and [`sample_playlist`] fixtures plus a
/// sample genre row — the "loaded" browse shape. Suites build this same
/// seven-list setup before exercising their own contract, so it lives here
/// once.
pub(in crate::ui::tests) fn seed_browse_lists(player: &mut WinampPlayer) {
    player.artists.items = vec![sample_artist()];
    player.albums.items = vec![sample_album()];
    player.songs.items = vec![sample_song()];
    player.all_songs.items = vec![sample_song()];
    player.all_albums.items = vec![sample_album()];
    player.playlists.items = vec![sample_playlist()];
    player.genres.items = vec![Genre {
        name: "Sample Genre".to_string(),
        songs: vec![sample_song()],
    }];
}

/// Asserts the player has no rows in any of its eleven browse buffers. A test
/// that clears them all and a test that begins with them all empty both pin
/// this same "nothing loaded" shape, so the field check lives here once.
pub(in crate::ui::tests) fn assert_browse_lists_empty(player: &WinampPlayer) {
    assert!(player.artists.items.is_empty());
    assert!(player.albums.items.is_empty());
    assert!(player.songs.items.is_empty());
    assert!(player.all_songs.items.is_empty());
    assert!(player.all_albums.items.is_empty());
    assert!(player.recently_added.items.is_empty());
    assert!(player.recently_played.items.is_empty());
    assert!(player.playlists.items.is_empty());
    assert!(player.genres.items.is_empty());
    assert!(player.years.items.is_empty());
    assert!(player.composers.items.is_empty());
}

/// The ids of `list`'s rows in stored order, for order assertions.
pub(in crate::ui::tests) fn song_ids(list: &BrowseList<Song>) -> Vec<&str> {
    list.items.iter().map(|song| song.id.as_str()).collect()
}

/// The ids of `list`'s rows in stored order, owned, so a captured order stays
/// readable after the list is mutated.
pub(in crate::ui::tests) fn song_ids_owned(list: &BrowseList<Song>) -> Vec<String> {
    song_ids(list).into_iter().map(str::to_string).collect()
}

/// The ids stored in `saved`, in stored order.
pub(in crate::ui::tests) fn saved_ids(saved: &crate::settings::SavedPlaylist) -> Vec<&str> {
    saved.song_ids.iter().map(String::as_str).collect()
}

/// The browse rows, selection, and search state a presentation-only control
/// must leave untouched, captured as one comparable value.
type BrowseSnapshot = (usize, usize, Option<usize>, Option<usize>, String, bool);

/// Captures the browse and search state so the panel toggle tests compare one
/// field list instead of rebuilding the same tuple at every before-and-after
/// site.
pub(in crate::ui::tests) fn browse_snapshot(player: &WinampPlayer) -> BrowseSnapshot {
    (
        player.artists.items.len(),
        player.songs.items.len(),
        player.artists.selected(),
        player.songs.selected(),
        player.search_query.clone(),
        player.search_active,
    )
}

/// The ids in each browse list, in the order Artists, Albums, Songs, All
/// Songs, All Albums, Playlists.
pub(in crate::ui::tests) fn browse_list_ids(player: &WinampPlayer) -> [Vec<String>; 6] {
    [
        player
            .artists
            .items
            .iter()
            .map(|row| row.id.clone())
            .collect(),
        player
            .albums
            .items
            .iter()
            .map(|row| row.id.clone())
            .collect(),
        player
            .songs
            .items
            .iter()
            .map(|row| row.id.clone())
            .collect(),
        player
            .all_songs
            .items
            .iter()
            .map(|row| row.id.clone())
            .collect(),
        player
            .all_albums
            .items
            .iter()
            .map(|row| row.id.clone())
            .collect(),
        player
            .playlists
            .items
            .iter()
            .map(|row| row.id.clone())
            .collect(),
    ]
}

/// The epochs of the six browse lists, in the same order as
/// [`browse_list_ids`].
pub(in crate::ui::tests) fn browse_list_epochs(player: &WinampPlayer) -> [u64; 6] {
    [
        player.artists.epoch,
        player.albums.epoch,
        player.songs.epoch,
        player.all_songs.epoch,
        player.all_albums.epoch,
        player.playlists.epoch,
    ]
}

/// Gives every browse list finished-loading rows in an order Sort would change,
/// so a locality test can tell sorting the current list from touching another.
pub(in crate::ui::tests) fn seed_lists_for_sort_locality(player: &mut WinampPlayer) {
    player.artists.items = vec![
        Artist {
            id: "Zulu".to_string(),
            name: "Zulu".to_string(),
            album_count: 0,
        },
        Artist {
            id: "alpha".to_string(),
            name: "alpha".to_string(),
            album_count: 0,
        },
        Artist {
            id: "bravo".to_string(),
            name: "bravo".to_string(),
            album_count: 0,
        },
    ];
    let albums = || {
        vec![
            Album {
                id: "zulu".to_string(),
                title: "Alpha".to_string(),
                artist_id: "artist-1".to_string(),
                artist: "Zulu".to_string(),
                duration_ms: 0,
                year: None,
                artwork_url: None,
            },
            Album {
                id: "alpha".to_string(),
                title: "Zulu".to_string(),
                artist_id: "artist-1".to_string(),
                artist: "alpha".to_string(),
                duration_ms: 0,
                year: None,
                artwork_url: None,
            },
        ]
    };
    player.albums.items = albums();
    player.songs.items = stepping_songs();
    player.all_songs.items = stepping_songs();
    player.all_albums.items = albums();
    player.playlists.items = vec![
        Playlist {
            id: "zulu".to_string(),
            name: "Zulu".to_string(),
            song_count: None,
        },
        Playlist {
            id: "alpha".to_string(),
            name: "alpha".to_string(),
            song_count: None,
        },
    ];
    player.artists.loading = false;
    player.albums.loading = false;
    player.songs.loading = false;
    player.all_songs.loading = false;
    player.all_albums.loading = false;
    player.playlists.loading = false;
}

/// The names the artists list shows, in row order.
pub(in crate::ui::tests) fn artist_names(player: &WinampPlayer) -> Vec<&str> {
    player
        .artists
        .items
        .iter()
        .map(|artist| artist.name.as_str())
        .collect()
}

/// A minimal [`Artist`] fixture: the name is also its id, and the album count
/// is empty.
pub(in crate::ui::tests) fn artist(name: &str) -> Artist {
    Artist {
        id: name.to_string(),
        name: name.to_string(),
        album_count: 0,
    }
}

/// A press naming `index` on the list `epoch` names, wired through `update`
/// the way a rendered row press arrives.
pub(in crate::ui::tests) fn select(player: &mut WinampPlayer, epoch: u64, index: usize) {
    let _ = update(player, Message::SelectRow { epoch, index });
}

/// A player whose Artists list holds twenty artists named `a00`..`a19` with
/// row 10 selected — tall enough that a row at the selection can sit below or
/// above a five-row viewport, which the scroll-into-view tests need.
pub(in crate::ui::tests) fn twenty_artists_with_row_ten_selected() -> WinampPlayer {
    let (mut player, _state) = test_player();
    let names: Vec<Artist> = (0..20).map(|i| artist(&format!("a{i:02}"))).collect();
    let _ = update(&mut player, Message::ArtistsLoaded(names));
    let epoch = player.artists.epoch;
    select(&mut player, epoch, 10);
    player
}
