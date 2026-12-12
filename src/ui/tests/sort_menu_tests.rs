use super::super::message::{SortField, SortOrder};
use super::*;

// The Sort panel: which rows each browse level gets, what a row does to the
// showing list, and how the panel opens and closes. The row-order mechanics
// themselves (epoch bumps, locality, the restore to library order) are pinned
// in `sort_tests.rs`; these tests pin the panel's per-level field list, the
// per-field keys, the descending direction, and the panel flag.

/// Three songs deliberately out of length, track-number, album, and artist
/// order: ids `long`, `mid`, `short` with lengths 300s, 60s, and unknown (0),
/// track numbers 3, 1, none, and albums "Zebra", "apple", "Mango".
fn sortable_songs() -> Vec<Song> {
    let song =
        |id: &str, artist: &str, album: &str, track_number: Option<u32>, duration_ms: u64| Song {
            id: id.to_string(),
            title: id.to_string(),
            artist: artist.to_string(),
            album: album.to_string(),
            track_number,
            duration_ms,
            ..sample_song()
        };
    vec![
        song("long", "Zulu", "Zebra", Some(3), 300_000),
        song("mid", "alpha", "apple", Some(1), 60_000),
        song("short", "Mike", "Mango", None, 0),
    ]
}

fn seed_songs(player: &mut WinampPlayer) {
    player.current_view = CurrentView::Songs;
    player.songs.items = sortable_songs();
    player.songs.loading = false;
    player.songs.error = None;
}

fn song_ids(player: &WinampPlayer) -> Vec<String> {
    player
        .songs
        .items
        .iter()
        .map(|song| song.id.clone())
        .collect()
}

/// Sorts the seeded shared songs list through the panel's message and reports
/// the row order.
fn sort_songs(player: &mut WinampPlayer, field: SortField, order: SortOrder) -> Vec<String> {
    let _ = update(player, Message::SortFieldSelected(field, order));
    song_ids(player)
}

#[test]
fn sort_rows_for_lists_each_levels_fields_in_both_directions() {
    let labels = |view: &CurrentView| -> Vec<&'static str> {
        views::sort_rows_for(view)
            .into_iter()
            .map(|row| row.label)
            .collect()
    };
    assert_eq!(
        labels(&CurrentView::Songs),
        [
            "Title: Asc",
            "Title: Desc",
            "Artist: Asc",
            "Artist: Desc",
            "Album: Asc",
            "Album: Desc",
            "Track #: Asc",
            "Track #: Desc",
            "Length: Asc",
            "Length: Desc",
        ]
    );
    assert_eq!(
        labels(&CurrentView::Albums),
        [
            "Title: Asc",
            "Title: Desc",
            "Artist: Asc",
            "Artist: Desc",
            "Year: Asc",
            "Year: Desc",
            "Length: Asc",
            "Length: Desc",
        ]
    );
    // The artist, playlist, and group levels carry a name and no song fields,
    // and name their one field `Name`, not `Title`.
    for view in [
        &CurrentView::Artists,
        &CurrentView::Playlists,
        &CurrentView::Genres,
        &CurrentView::Years,
        &CurrentView::Composers,
    ] {
        assert_eq!(labels(view), ["Name: Asc", "Name: Desc"], "{view:?}");
    }
    // The flat song and album lists get their level's rows, not a subset.
    assert_eq!(labels(&CurrentView::AllSongs).len(), 10);
    assert_eq!(labels(&CurrentView::RecentlyPlayed).len(), 10);
    assert_eq!(labels(&CurrentView::AllAlbums).len(), 8);
    assert_eq!(labels(&CurrentView::RecentlyAdded).len(), 8);
}

#[test]
fn sort_field_label_names_each_field_and_direction() {
    // The Name field reads `Title` over a song or album list and `Name` over a
    // group level; every other field's word is the same either way.
    assert_eq!(
        views::sort_field_label(SortField::Name, SortOrder::Ascending, false),
        "Title: Asc"
    );
    assert_eq!(
        views::sort_field_label(SortField::Name, SortOrder::Descending, true),
        "Name: Desc"
    );
    assert_eq!(
        views::sort_field_label(SortField::TrackNumber, SortOrder::Ascending, false),
        "Track #: Asc"
    );
    assert_eq!(
        views::sort_field_label(SortField::Year, SortOrder::Descending, true),
        "Year: Desc"
    );
}

#[test]
fn sort_by_length_orders_by_duration_with_unknown_length_last() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);

    // The acceptance case: three songs out of length order, shortest first.
    // `short` reports no length (duration_ms 0) and sorts last.
    assert_eq!(
        sort_songs(&mut player, SortField::Length, SortOrder::Ascending),
        ["mid", "long", "short"]
    );
    // Descending reverses the known lengths but keeps the unknown one last, so
    // it is not the mirror of the ascending order at its tail.
    assert_eq!(
        sort_songs(&mut player, SortField::Length, SortOrder::Descending),
        ["long", "mid", "short"]
    );
}

#[test]
fn sort_by_title_descending_is_the_reverse_of_ascending() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let ascending = sort_songs(&mut player, SortField::Name, SortOrder::Ascending);
    let descending = sort_songs(&mut player, SortField::Name, SortOrder::Descending);
    let mut reversed = ascending.clone();
    reversed.reverse();
    assert_eq!(descending, reversed);
    // The key is the row's rendered `artist - title` text, compared ignoring
    // case: artists alpha/Mike/Zulu, so ids mid/short/long.
    assert_eq!(ascending, ["mid", "short", "long"]);
}

#[test]
fn sort_by_artist_album_and_track_number_uses_those_fields() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    // Artist names alpha/Mike/Zulu, compared case-insensitively.
    assert_eq!(
        sort_songs(&mut player, SortField::Artist, SortOrder::Ascending),
        ["mid", "short", "long"]
    );
    // Album titles apple/Mango/Zebra, compared case-insensitively.
    assert_eq!(
        sort_songs(&mut player, SortField::Album, SortOrder::Ascending),
        ["mid", "short", "long"]
    );
    assert_eq!(
        sort_songs(&mut player, SortField::Album, SortOrder::Descending),
        ["long", "short", "mid"]
    );
    // Track numbers 3 and 1; the song with no track number sorts last either
    // way, so it is the length field's shape, not a numeric reverse.
    assert_eq!(
        sort_songs(&mut player, SortField::TrackNumber, SortOrder::Ascending),
        ["mid", "long", "short"]
    );
    assert_eq!(
        sort_songs(&mut player, SortField::TrackNumber, SortOrder::Descending),
        ["long", "mid", "short"]
    );
}

#[test]
fn sort_by_year_orders_albums_with_unknown_year_last() {
    let (mut player, _state) = test_player();
    let album = |id: &str, year: Option<u16>, duration_ms: u64| Album {
        id: id.to_string(),
        title: id.to_string(),
        artist_id: "artist-1".to_string(),
        artist: "Artist".to_string(),
        year,
        duration_ms,
        artwork_url: None,
    };
    player.current_view = CurrentView::Albums;
    player.albums.items = vec![
        album("new", Some(2001), 10),
        album("none", None, 30),
        album("old", Some(1999), 20),
    ];
    player.albums.loading = false;
    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Year, SortOrder::Ascending),
    );
    let ids: Vec<String> = player
        .albums
        .items
        .iter()
        .map(|album| album.id.clone())
        .collect();
    assert_eq!(ids, ["old", "new", "none"]);

    // The same list by Length: 10, 20, 30 ms.
    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Length, SortOrder::Ascending),
    );
    let ids: Vec<String> = player
        .albums
        .items
        .iter()
        .map(|album| album.id.clone())
        .collect();
    assert_eq!(ids, ["new", "old", "none"]);
}

#[test]
fn a_sort_field_the_showing_level_does_not_offer_changes_nothing() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let before = song_ids(&player);
    let epoch = player.songs.epoch;
    // Year is an album-list field; a stale song-list press must not reorder.
    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Year, SortOrder::Ascending),
    );
    assert_eq!(song_ids(&player), before);
    assert_eq!(
        player.songs.epoch, epoch,
        "a refused sort must not bump the epoch"
    );

    // The group levels match the field list too: every group arm builds the
    // name key regardless of the message's field, so an Artist press on the
    // artists level is only a no-op because the gate refuses it. Seed the list
    // name-ascending so a refused press that leaked through would visibly
    // reorder it, and check the accepted Name press does reorder it.
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    player.artists.items = vec![
        Artist {
            id: "a".to_string(),
            name: "alpha".to_string(),
            album_count: 0,
        },
        Artist {
            id: "b".to_string(),
            name: "Beta".to_string(),
            album_count: 0,
        },
    ];
    player.artists.loading = false;
    let epoch = player.artists.epoch;
    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Artist, SortOrder::Descending),
    );
    let names: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|a| a.name.clone())
        .collect();
    assert_eq!(
        names,
        ["alpha", "Beta"],
        "an Artist press on the artists level must not sort by name"
    );
    assert_eq!(
        player.artists.epoch, epoch,
        "a refused group-level sort must not bump the epoch"
    );

    // Name is that level's own field, so the same press with Name is accepted
    // and actually reorders the list.
    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Name, SortOrder::Descending),
    );
    let names: Vec<String> = player
        .artists
        .items
        .iter()
        .map(|a| a.name.clone())
        .collect();
    assert_eq!(names, ["Beta", "alpha"]);
    assert_eq!(
        player.artists.epoch,
        epoch.wrapping_add(1),
        "the accepted Name sort must bump the epoch"
    );
}

#[test]
fn a_sort_bumps_the_epoch_so_a_pre_sort_press_is_rejected() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let old_epoch = player.songs.epoch;

    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Length, SortOrder::Ascending),
    );

    assert_eq!(player.songs.epoch, old_epoch.wrapping_add(1));
    // The stale press names the row that held `long` before the sort; the
    // rejected select resolves nothing, so no row is selected and no song
    // plays.
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch: old_epoch,
            index: 0,
        },
    );
    assert_eq!(
        player.songs.selected(),
        None,
        "a press rendered before the sort selected a row"
    );
}

#[test]
fn a_sort_restoring_library_order_is_one_step_after_descending() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let before = song_ids(&player);
    // Descending by artist: the library order is long/mid/short by ids, the
    // artist order Zulu/alpha/Mike, so this reorders rows.
    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Artist, SortOrder::Descending),
    );
    assert_eq!(song_ids(&player), ["long", "short", "mid"]);
    // The restore inverts the composed permutation in one step: a descending
    // sort applied inside the reorder (not a sort chained with a reversal)
    // leaves the saved library permutation intact.
    let _ = player.songs.restore_library_order();
    assert_eq!(song_ids(&player), before);
}

#[test]
fn back_after_a_sorted_parent_selects_the_row_that_was_opened() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Artists;
    // Library order Beta, alpha, Gamma; sorting by name asc puts alpha first.
    player.artists.items = vec![artist("Beta"), artist("alpha"), artist("Gamma")];
    player.artists.loading = false;

    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Name, SortOrder::Ascending),
    );
    assert_eq!(artist_names(&player), ["alpha", "Beta", "Gamma"]);

    // Select the sorted first row ("alpha"), then open it.
    let epoch = player.artists.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    let _ = update(&mut player, Message::ArtistSelected { epoch, index: 0 });

    let _ = update(&mut player, Message::Back);

    assert_view(&player, CurrentView::Artists);
    assert_eq!(
        artist_names(&player),
        ["Beta", "alpha", "Gamma"],
        "Back must undo the one-shot sort"
    );
    assert_eq!(
        player.artists.selected(),
        Some(1),
        "the opened artist must keep its library-order selection"
    );
    assert_eq!(player.artists.items[1].name, "alpha");
}

#[test]
fn sort_button_opens_the_panel_without_reordering() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let before = song_ids(&player);
    let epoch = player.songs.epoch;

    let _ = update(&mut player, Message::ToggleSortMenu);

    assert!(player.sort_menu_open);
    assert_eq!(
        song_ids(&player),
        before,
        "opening the panel reordered rows"
    );
    assert_eq!(
        player.songs.epoch, epoch,
        "opening the panel bumped the epoch"
    );

    // Opening it again closes it, and it closes every other transient panel.
    let _ = update(&mut player, Message::ToggleAbout);
    assert!(
        !player.sort_menu_open,
        "ToggleAbout left the Sort panel open"
    );
    assert!(player.about_visible);
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(!player.about_visible, "the Sort panel left About open");
    assert!(player.sort_menu_open);

    // Escape dismisses it and reorders nothing.
    let _ = update(&mut player, Message::EscapePressed);
    assert!(!player.sort_menu_open);
    assert_eq!(song_ids(&player), before);
    assert_eq!(player.songs.epoch, epoch);
}

#[test]
fn a_sort_row_closes_the_panel() {
    let (mut player, _state) = test_player();
    seed_songs(&mut player);
    let _ = update(&mut player, Message::ToggleSortMenu);
    assert!(player.sort_menu_open);

    let _ = update(
        &mut player,
        Message::SortFieldSelected(SortField::Length, SortOrder::Ascending),
    );

    assert!(!player.sort_menu_open, "a Sort row left its panel open");
    assert_eq!(song_ids(&player), ["mid", "long", "short"]);
}
