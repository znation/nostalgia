//! The saved library view: which `library_view=` line a view change records,
//! how a launch reopens the saved list, and the flat list a sign-in refetches.

use super::*;

fn saved_library_view(store: &MemorySettingsStore) -> crate::settings::library_view::LibraryView {
    store
        .snapshots()
        .last()
        .expect("a snapshot must have been saved")
        .library_view()
}

#[test]
fn library_view_reaches_the_saved_snapshot() {
    use crate::settings::library_view::LibraryView;

    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    let _ = update(&mut player, Message::ShowAllSongs);
    assert_eq!(saved_library_view(&store), LibraryView::AllSongs);

    let _ = update(&mut player, Message::ShowPlaylists);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Playlist;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Playlists);

    player.songs_origin = SongsOrigin::Album;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Artists);

    // Leave Artists first so the artist-owned songs view writes a changed
    // value rather than passing on an unchanged snapshot.
    let _ = update(&mut player, Message::ShowAllSongs);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Artist;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Artists);

    let _ = update(&mut player, Message::ShowAllAlbums);
    assert_eq!(saved_library_view(&store), LibraryView::AllAlbums);
    player.search_active = true;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Artists);
    player.search_active = false;

    let _ = update(&mut player, Message::ShowGenres);
    assert_eq!(saved_library_view(&store), LibraryView::Genres);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Genre;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Genres);

    let _ = update(&mut player, Message::ShowYears);
    assert_eq!(saved_library_view(&store), LibraryView::Years);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Year;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Years);

    let _ = update(&mut player, Message::ShowComposers);
    assert_eq!(saved_library_view(&store), LibraryView::Composers);
    player.current_view = CurrentView::Songs;
    player.songs_origin = SongsOrigin::Composer;
    let _ = update(&mut player, Message::Ignored);
    assert_eq!(saved_library_view(&store), LibraryView::Composers);
}

#[test]
fn restore_view_opens_the_saved_list() {
    use crate::settings::library_view::LibraryView;

    let (mut player, _state) = test_player();
    let _ =
        crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::RecentlyAdded);
    assert_eq!(player.current_view, CurrentView::RecentlyAdded);
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Artists);
    assert_eq!(player.current_view, CurrentView::RecentlyAdded);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Artists);
    assert_eq!(player.current_view, CurrentView::Artists);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Genres);
    assert_eq!(player.current_view, CurrentView::Genres);
    assert!(player.genres.loading);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Years);
    assert_eq!(player.current_view, CurrentView::Years);
    assert!(player.years.loading);

    let (mut player, _state) = test_player();
    let _ = crate::ui::handlers::browse::lists::restore_view(&mut player, LibraryView::Composers);
    assert_eq!(player.current_view, CurrentView::Composers);
    assert!(player.composers.loading);
}

#[test]
fn session_ready_refetches_only_the_flat_list_showing() {
    let (mut player, _state) = test_player();
    player.current_view = CurrentView::AllAlbums;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::AllAlbums);
    assert!(player.all_albums.loading);
    assert!(player.artists.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Genres;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Genres);
    assert!(player.genres.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Years;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Years);
    assert!(player.years.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Composers;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Composers);
    assert!(player.composers.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::Albums;
    player.artists.loading = false;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::Albums);
    assert!(player.artists.loading);

    let (mut player, _state) = test_player();
    player.current_view = CurrentView::AllSongs;
    player.search_active = true;
    let _ = update(&mut player, Message::SessionReady);
    assert_eq!(player.current_view, CurrentView::AllSongs);
    assert!(player.search_active);
}
