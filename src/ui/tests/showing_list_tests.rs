use super::*;

/// The selection index each browse list holds, in the same order as
/// [`every_browse_view`] so a case's position names its list.
fn selections(player: &WinampPlayer) -> [Option<usize>; 11] {
    [
        player.artists.selected(),
        player.albums.selected(),
        player.songs.selected(),
        player.all_songs.selected(),
        player.all_albums.selected(),
        player.recently_added.selected(),
        player.recently_played.selected(),
        player.playlists.selected(),
        player.genres.selected(),
        player.years.selected(),
        player.composers.selected(),
    ]
}

/// The browse levels, in the order [`selections`] returns their lists.
fn every_browse_view() -> [CurrentView; 11] {
    [
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::RecentlyPlayed,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ]
}

/// Gives every browse list one loaded row, so a handler that acts on the
/// wrong list selects a different list's row instead of failing harmlessly on
/// an empty one.
fn player_with_one_row_in_every_list() -> WinampPlayer {
    let (mut player, _state) = test_player();
    player.artists.items = vec![sample_artist()];
    player.albums.items = vec![sample_album()];
    player.songs.items = vec![sample_song()];
    player.all_songs.items = vec![sample_song()];
    player.all_albums.items = vec![sample_album()];
    player.recently_added.items = vec![sample_album()];
    player.recently_played.items = vec![sample_song()];
    player.playlists.items = vec![sample_playlist()];
    player.genres.items = group_by_genre(vec![sample_song()]);
    player.years.items = group_by_year(vec![sample_song()]);
    player.composers.items = group_by_composer(vec![sample_song()]);
    player
}

// Every browse row handler resolves the pressed rows against the list the
// current view shows through one `showing_list` match. A swapped or dropped
// arm would select a row in another list (or nowhere), so pin every arm: each
// list has its own row, and a press on each view must select that view's row
// and leave every other list unselected.
#[test]
fn a_row_press_selects_the_row_in_the_list_the_current_view_shows() {
    for (position, view) in every_browse_view().into_iter().enumerate() {
        let mut player = player_with_one_row_in_every_list();
        player.current_view = view;
        assert!(
            selections(&player).iter().all(Option::is_none),
            "the fixture must start with nothing selected"
        );

        let _ = update(&mut player, Message::SelectRow { epoch: 0, index: 0 });

        let mut selected = selections(&player);
        assert_eq!(
            selected[position],
            Some(0),
            "{:?} did not select its own first row",
            player.current_view
        );
        selected[position] = None;
        assert!(
            selected.iter().all(Option::is_none),
            "{:?} selected a row in another list: {selected:?}",
            player.current_view
        );
    }
}
