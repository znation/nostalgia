use super::*;

use super::sort_tests::album_ids;

// The reorder is one-shot: leaving a sorted parent list and returning with Back must show the
// library's order again (docs/usage.md, "reopening the list restores the library's order", and the
// "Browse row order" invariant). Back does not refetch the parent, so the list has to restore the
// order it had before Sort.
#[test]
fn back_restores_a_sorted_artists_list_to_library_order() {
    let (mut player, _state) = test_player();
    player.artists.items = vec![
        Artist {
            id: "zulu".to_string(),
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
    player.artists.loading = false;
    player.current_view = CurrentView::Artists;

    let _ = update(&mut player, Message::SortBrowse);
    assert_eq!(artist_names(&player), ["alpha", "bravo", "Zulu"]);
    // A second Sort must not lose the library order: the saved permutation
    // composes with the second reorder instead of being overwritten.
    let _ = update(&mut player, Message::SortBrowse);

    // Opening an artist replaces the albums list, not the artists one.
    player.current_view = CurrentView::Albums;
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::Back);

    assert_eq!(artist_names(&player), ["Zulu", "alpha", "bravo"]);
    assert_eq!(player.artists.epoch, epoch.wrapping_add(1));
}

// The same one-shot rule holds for the other in-memory parent list: songs
// opened from an album return to that album's list, whose library order Back
// must restore after a Sort.
#[test]
fn back_from_songs_restores_a_sorted_albums_list_to_library_order() {
    let mut player = player_in_albums();
    let _ = update(
        &mut player,
        Message::AlbumsLoaded(vec![
            Album {
                id: "zulu".to_string(),
                title: "Zulu".to_string(),
                artist_id: "artist-1".to_string(),
                artist: "Zulu".to_string(),
                duration_ms: 0,
                year: None,
                artwork_url: None,
            },
            Album {
                id: "alpha".to_string(),
                title: "alpha".to_string(),
                artist_id: "artist-1".to_string(),
                artist: "alpha".to_string(),
                duration_ms: 0,
                year: None,
                artwork_url: None,
            },
        ]),
    );
    let _ = update(&mut player, Message::SortBrowse);
    assert_eq!(player.albums.items[0].id, "alpha");

    let epoch = player.albums.epoch;
    let _ = update(&mut player, Message::AlbumSelected { epoch, index: 0 });
    assert_view(&player, CurrentView::Songs);
    let _ = update(&mut player, Message::Back);

    let ids = album_ids(&player.albums.items);
    assert_eq!(ids, ["zulu", "alpha"]);
}

// The flat All Albums list is the other parent Back can return to after a
// Sort: opening an album leaves it in memory, so Back must restore its
// library order rather than leave the sorted order showing.
#[test]
fn back_from_all_albums_songs_restores_a_sorted_flat_list_to_library_order() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::AllAlbums;
    player.all_albums.loading = false;
    player.all_albums.items = vec![
        Album {
            id: "zulu".to_string(),
            title: "Zulu".to_string(),
            artist_id: "artist-1".to_string(),
            artist: "Zulu".to_string(),
            duration_ms: 0,
            year: None,
            artwork_url: None,
        },
        Album {
            id: "alpha".to_string(),
            title: "alpha".to_string(),
            artist_id: "artist-1".to_string(),
            artist: "alpha".to_string(),
            duration_ms: 0,
            year: None,
            artwork_url: None,
        },
    ];

    let _ = update(&mut player, Message::SortBrowse);
    let sorted = album_ids(&player.all_albums.items);
    assert_eq!(sorted, ["alpha", "zulu"]);

    let epoch = player.all_albums.epoch;
    let _ = update(&mut player, Message::AlbumSelected { epoch, index: 0 });
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::AllAlbums);

    let _ = update(&mut player, Message::Back);

    let restored = album_ids(&player.all_albums.items);
    assert_view(&player, CurrentView::AllAlbums);
    assert_eq!(restored, ["zulu", "alpha"]);
}

// Playlists is the remaining in-memory parent Back restores: a sorted list
// whose playlist was opened must come back in library order.
#[test]
fn back_from_a_playlists_songs_restores_a_sorted_list_to_library_order() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Playlists;
    player.playlists.loading = false;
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

    let _ = update(&mut player, Message::SortBrowse);
    let sorted: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|playlist| playlist.id.as_str())
        .collect();
    assert_eq!(sorted, ["alpha", "zulu"]);

    let epoch = player.playlists.epoch;
    let _ = update(&mut player, Message::PlaylistSelected { epoch, index: 0 });
    assert_view(&player, CurrentView::Songs);
    assert_eq!(player.songs_origin, SongsOrigin::Playlist);

    let _ = update(&mut player, Message::Back);

    let restored: Vec<&str> = player
        .playlists
        .items
        .iter()
        .map(|playlist| playlist.id.as_str())
        .collect();
    assert_view(&player, CurrentView::Playlists);
    assert_eq!(restored, ["zulu", "alpha"]);
}
