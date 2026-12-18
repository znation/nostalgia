//! The iced window's title naming and the saved title-format tokens.

use super::window_tests::make_current_track_known;
use super::*;

// The iced window's title follows the Now Playing bar's known track: the same
// `known_tracks` entry the LCD names, with the row number and artist included
// only when they exist. Nothing current, or an id the index does not know,
// falls back to the plain app name, and Stop keeps the interrupted track
// (marked `[Stopped]`).
#[test]
fn window_title_names_the_current_track() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        views::KnownTrack {
            album: "First Record".to_string(),
            ..known_track("Opening", "The Sample Band", "1. ")
        },
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().is_playing = true;
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia"
    );

    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .number = String::new();
    assert_eq!(
        player.window_title(),
        "The Sample Band - Opening - nostalgia"
    );

    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .artist = String::new();
    assert_eq!(player.window_title(), "Opening - nostalgia");

    state.blocking_lock().current_track = Some("no-such-song".to_string());
    assert_eq!(player.window_title(), "nostalgia");

    state.blocking_lock().current_track = None;
    assert_eq!(player.window_title(), "nostalgia");

    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .number = "1. ".to_string();
    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .artist = "The Sample Band".to_string();
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().stop();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia [Stopped]"
    );
}

// A known track's title gains ` [Paused]` or ` [Stopped]` off the playing
// state; the plain fallback never does.
#[test]
fn window_title_marks_a_paused_or_stopped_track() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);

    state.blocking_lock().play();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia"
    );
    state.blocking_lock().pause();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia [Paused]"
    );
    state.blocking_lock().stop();
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia [Stopped]"
    );

    state.blocking_lock().current_track = None;
    assert_eq!(player.window_title(), "nostalgia");
    state.blocking_lock().pause();
    assert_eq!(player.window_title(), "nostalgia");
}

// A `url:`-prefixed stream the index does not know (the Play URL route never
// records one) titles the window by its URL, with the same ` - nostalgia` app
// suffix and the paused/stopped suffixes a known track gets. The bare `url:`
// prefix with no remainder — unreachable through `play_url`, which validates
// a non-blank URL before commit — and any other unknown id (pinned above)
// keep the plain title, never suffixed.
#[test]
fn window_title_names_a_stream_by_its_url_in_every_mode() {
    let (player, state) = test_player();
    state.blocking_lock().current_track = Some("url:https://example.com/radio".to_string());

    state.blocking_lock().play();
    assert_eq!(
        player.window_title(),
        "https://example.com/radio - nostalgia"
    );
    state.blocking_lock().pause();
    assert_eq!(
        player.window_title(),
        "https://example.com/radio - nostalgia [Paused]"
    );
    state.blocking_lock().stop();
    assert_eq!(
        player.window_title(),
        "https://example.com/radio - nostalgia [Stopped]"
    );

    state.blocking_lock().current_track = Some("url:".to_string());
    assert_eq!(player.window_title(), "nostalgia");
    state.blocking_lock().play();
    assert_eq!(player.window_title(), "nostalgia");
}

// A launch-restored stream — a saved `current_track=url:...` line restored
// stopped — names the plain URL with the stopped suffix, through the same
// fallback the live play takes.
#[test]
fn window_title_names_a_restored_stream_stopped_by_its_url() {
    let (player, state) = test_player();
    state.blocking_lock().current_track = Some("url:https://example.com/radio".to_string());
    assert_eq!(
        player.window_title(),
        "https://example.com/radio - nostalgia [Stopped]"
    );
}

// A saved `title_format=` line rewrites the track naming the title shows:
// the tokens render the known track's fields, and the ` - nostalgia` app
// suffix and the paused/stopped suffixes stay chrome around it. A line that
// spells the built-in naming's tokens reproduces its track portion.
#[test]
fn window_title_follows_the_title_format_tokens() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();

    player.title_format = Some("%t [%l]".to_string());
    assert_eq!(player.window_title(), "Opening [3:30] - nostalgia");

    player.title_format = Some("%n%a - %t".to_string());
    assert_eq!(
        player.window_title(),
        "1. The Sample Band - Opening - nostalgia",
        "the built-in naming's tokens must reproduce its track portion"
    );

    let track = player
        .known_tracks
        .get_mut("song-1")
        .expect("the current track is recorded");
    track.year = Some(2024);
    track.genre = "Rock".to_string();
    track.composer = "Jane Doe".to_string();
    track.disc_number = Some(2);
    track.content_rating = Some(crate::library::ContentRating::Explicit);
    player.title_format = Some("%b (%y) [%g] - %t".to_string());
    assert_eq!(
        player.window_title(),
        "First Record (2024) [Rock] - Opening - nostalgia",
        "the album, year, and genre tokens must render the known track's fields"
    );

    player.title_format = Some("%c|%d|%r".to_string());
    assert_eq!(
        player.window_title(),
        "Jane Doe|2|Explicit - nostalgia",
        "the composer, disc, and rating tokens must render the known track's fields"
    );

    state.blocking_lock().stop();
    player.title_format = Some("%t [%l]".to_string());
    assert_eq!(
        player.window_title(),
        "Opening [3:30] - nostalgia [Stopped]"
    );
}

// An unknown token, and a trailing lone `%`, render verbatim rather than
// failing, and no current track still reads the plain app name whatever the
// format says.
#[test]
fn window_title_renders_unknown_tokens_and_percents_verbatim() {
    let (mut player, state) = test_player();
    make_current_track_known(&mut player, &state);
    state.blocking_lock().play();

    player.title_format = Some("%x %q%% %t".to_string());
    assert_eq!(
        player.window_title(),
        "%x %q% Opening - nostalgia",
        "an unknown token and an escaped percent must render verbatim"
    );

    player.title_format = Some("%t%".to_string());
    assert_eq!(
        player.window_title(),
        "Opening% - nostalgia",
        "a trailing lone percent must render"
    );

    state.blocking_lock().current_track = None;
    assert_eq!(player.window_title(), "nostalgia");
}

// A track whose source supplied no album, year, or genre renders those three
// tokens as the empty string, with the literal text around them intact, while
// the older tokens keep their values and `%%` still renders one percent.
#[test]
fn window_title_renders_missing_album_year_and_genre_empty() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        known_track("Opening", "The Sample Band", "1. "),
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().play();

    player.title_format = Some("[%b][%y][%g]".to_string());
    assert_eq!(
        player.window_title(),
        "[][][] - nostalgia",
        "a missing album, year, or genre must render empty, not `None`"
    );

    player.title_format = Some("%a|%t|%n|%l|%%".to_string());
    assert_eq!(
        player.window_title(),
        "The Sample Band|Opening|1. |3:30|% - nostalgia",
        "the older tokens must keep rendering as before"
    );
}

// A track whose source supplied no composer, disc number, or rating renders
// those three tokens as the empty string, with the literal text around them
// intact, while the older tokens keep their values.
#[test]
fn window_title_renders_missing_composer_disc_and_rating_empty() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-1".to_string(),
        known_track("Opening", "The Sample Band", "1. "),
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    state.blocking_lock().play();

    player.title_format = Some("[%c][%d][%r]".to_string());
    assert_eq!(
        player.window_title(),
        "[][][] - nostalgia",
        "a missing composer, disc, or rating must render empty, not `None` or `0`"
    );

    player.title_format = Some("%a|%t|%n|%l|%%".to_string());
    assert_eq!(
        player.window_title(),
        "The Sample Band|Opening|1. |3:30|% - nostalgia",
        "the older tokens must keep rendering as before"
    );
}
