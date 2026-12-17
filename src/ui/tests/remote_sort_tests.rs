use super::*;
use crate::ipc::{Command, SortField as WireSortField};

// The remote `sort` and `sort-desc` commands run the Sort panel's own reorder
// through `Message::SortFieldRemote`: one-shot, epoch-bumped, selection-clearing,
// level-gated, and without touching the panel flag. These tests pin that
// remote-only difference; the field keys and per-level gating themselves are
// pinned in `sort_menu_tests.rs`.

/// Three songs deliberately out of artist order: ids `long`, `mid`, and
/// `short` by Zulu, alpha, and Mike, so ascending Artist reads mid, short,
/// long and descending reads long, short, mid.
fn sortable_songs() -> Vec<Song> {
    let song = |id: &str, artist: &str| Song {
        id: id.to_string(),
        title: id.to_string(),
        artist: artist.to_string(),
        ..sample_song()
    };
    vec![
        song("long", "Zulu"),
        song("mid", "alpha"),
        song("short", "Mike"),
    ]
}

fn seed_songs(player: &mut WinampPlayer) {
    player.current_view = CurrentView::Songs;
    player.songs.items = sortable_songs();
    player.songs.loading = false;
    player.songs.error = None;
}

#[test]
fn remote_sort_reorders_the_showing_list_and_leaves_the_panel_alone() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let epoch = player.songs.epoch;
    assert!(
        player.songs.select_row(epoch, 0).is_some(),
        "precondition: a row is selected before the remote sort"
    );

    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open, "precondition: the panel is open");

    let _ = update(
        &mut player,
        Command::SortDescending(WireSortField::Artist)
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(song_ids(&player.songs), ["long", "short", "mid"]);
    assert_eq!(player.songs.selected(), None);
    assert_ne!(player.songs.epoch, epoch);
    assert!(
        player.sort_menu_open,
        "a remote sort leaves an open panel open"
    );

    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(!player.sort_menu_open, "precondition: the panel is closed");
    let closed_epoch = player.songs.epoch;
    let _ = update(
        &mut player,
        Command::SortDescending(WireSortField::Name)
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(song_ids(&player.songs), ["long", "short", "mid"]);
    assert!(!player.sort_menu_open);
    assert_ne!(player.songs.epoch, closed_epoch);

    let _ = update(
        &mut player,
        Command::Sort(WireSortField::Artist)
            .message()
            .expect("action commands map to a player message"),
    );
    assert_eq!(song_ids(&player.songs), ["mid", "short", "long"]);
    assert!(!player.sort_menu_open);
}

#[test]
fn remote_sort_field_the_level_does_not_offer_is_a_noop() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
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
    ];
    player.artists.loading = false;
    let before: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|artist| artist.id.clone())
        .collect();
    let epoch = player.artists.epoch;

    // Year is an album-list field; the Artists level offers only Name.
    let _ = update(
        &mut player,
        Command::Sort(WireSortField::Year)
            .message()
            .expect("action commands map to a player message"),
    );

    let after: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|artist| artist.id.clone())
        .collect();
    assert_eq!(after, before);
    assert_eq!(
        player.artists.epoch, epoch,
        "a refused remote sort must not bump the epoch"
    );
}
