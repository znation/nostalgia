use super::flat_lists_tests::{
    assert_back_returns_to_artists, assert_group_opens_its_songs_and_back_unwinds,
    assert_loaded_stores_rows_with_song_count_labels, assert_navigation_clears_the_search,
    assert_play_group_plays_first_song_and_back_returns,
    assert_play_group_with_an_empty_group_starts_nothing,
    assert_play_group_without_a_selection_is_a_no_op,
    assert_show_fetches_the_list_and_switches_view, assert_stale_group_press_does_nothing,
    assert_view_footer_counts_and_totals, empty_group_row,
};
use super::*;

/// Two zydeco songs (a genre with no EQ preset, so playing one leaves AUTO
/// alone) and one blank-genre song, in library order.
fn genre_songs() -> Vec<Song> {
    let mut songs = stepping_songs();
    songs[0].genre = "Zydeco".to_string();
    songs[1].genre = String::new();
    songs[2].genre = "zydeco".to_string();
    songs
}

/// A player showing the Genres list loaded from [`genre_songs`]: `Zydeco`
/// (songs 0 and 2), then `Unknown` (song 1).
fn player_with_genres() -> WinampPlayer {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(genre_songs())),
    );
    player
}

// The Genres button groups the library's songs by genre and shows them under
// their own view, leaving the other browse buffers alone.
#[tokio::test]
async fn show_genres_fetches_and_switches_view() {
    assert_show_fetches_the_list_and_switches_view(
        Message::ShowGenres,
        "load library genres",
        |player| &mut player.genres.items,
        |genre| genre.name.as_str(),
        &["Alternative", "Electronic", "Rock"],
        CurrentView::Genres,
    )
    .await;
}

#[test]
fn genres_loaded_stores_rows_with_song_count_labels() {
    let player = player_with_genres();
    assert_loaded_stores_rows_with_song_count_labels(
        &player,
        |player| &player.genres,
        &["Zydeco", "Unknown"],
        &["2 songs - 5:05", "1 song - 2:05"],
    );
}

#[test]
fn show_genres_clears_an_active_search() {
    assert_navigation_clears_the_search(Message::ShowGenres, CurrentView::Genres);
}

#[test]
fn back_from_genres_returns_to_the_artists_list() {
    assert_back_returns_to_artists(CurrentView::Genres);
}

// Opening a genre shows exactly its songs under the Songs view, and Back
// steps to Genres and then to Artists.
#[test]
fn genre_selected_shows_that_genres_songs_and_back_returns_to_genres() {
    let player = player_with_genres();
    let epoch = player.genres.epoch;
    assert_group_opens_its_songs_and_back_unwinds(
        player,
        epoch,
        |epoch, index| Message::GenreSelected { epoch, index },
        CurrentView::Genres,
        SongsOrigin::Genre,
    );
}

#[test]
fn a_stale_genre_press_does_nothing() {
    let player = player_with_genres();
    let epoch = player.genres.epoch;
    assert_stale_group_press_does_nothing(
        player,
        epoch,
        |epoch, index| Message::GenreSelected { epoch, index },
        CurrentView::Genres,
    );
}

// A song in an opened genre plays through the ordinary TrackSelected path.
#[tokio::test]
async fn a_track_selected_in_a_genre_plays_it() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(genre_songs())),
    );
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::GenreSelected { epoch, index: 0 });
    let songs_epoch = player.songs.epoch;

    drive_task(
        update(
            &mut player,
            Message::TrackSelected {
                epoch: songs_epoch,
                index: 1,
            },
        ),
        "playback",
        |message| match message {
            Message::TrackPlayed { committed, .. } => assert!(committed),
            other => panic!("unexpected playback task output: {other:?}"),
        },
    )
    .await;

    assert_eq!(state.lock().await.current_track.as_deref(), Some("song-3"));
}

#[tokio::test]
async fn play_genre_plays_the_selected_genres_first_song_and_back_returns_to_genres() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(genre_songs())),
    );
    let epoch = player.genres.epoch;

    assert_play_group_plays_first_song_and_back_returns(
        (player, state),
        epoch,
        CurrentView::Genres,
        SongsOrigin::Genre,
        |player| player.genres.selected(),
        Message::PlayGroupSelected,
    )
    .await;
}

#[tokio::test]
async fn remote_play_group_plays_the_selected_genres_first_song() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::ShowGenres);
    let _ = update(
        &mut player,
        Message::GenresLoaded(group_by_genre(genre_songs())),
    );
    let epoch = player.genres.epoch;

    assert_play_group_plays_first_song_and_back_returns(
        (player, state),
        epoch,
        CurrentView::Genres,
        SongsOrigin::Genre,
        |player| player.genres.selected(),
        crate::ipc::Command::PlayGroup
            .message()
            .expect("action commands map to a player message"),
    )
    .await;
}

#[test]
fn play_group_is_a_no_op_without_a_selected_genre_on_another_view_or_for_an_empty_group() {
    let mut player = player_with_genres();
    assert_play_group_without_a_selection_is_a_no_op(&mut player);

    player.genres.items = vec![empty_group_row("Empty")];
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    assert_eq!(player.genres.selected(), Some(0));
    assert_play_group_with_an_empty_group_starts_nothing(&mut player, SongsOrigin::Genre);

    let mut player = player_with_genres();
    let epoch = player.genres.epoch;
    let _ = update(&mut player, Message::SelectRow { epoch, index: 0 });
    player.current_view = CurrentView::Artists;
    assert_play_group_without_a_selection_is_a_no_op(&mut player);
}

#[test]
fn genres_view_footer_counts_genres_and_totals_their_songs() {
    let player = player_with_genres();
    assert_view_footer_counts_and_totals(&player, CurrentView::Genres, "2 genres - 7:10");
}
