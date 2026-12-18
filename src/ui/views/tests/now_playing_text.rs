//! Resolving the Now Playing bar's label, artist, playlist-number, total,
//! and elapsed/remaining strings from the known-track index.

use super::*;

#[test]
fn now_playing_label_shows_nothing_with_no_current_track() {
    assert_eq!(now_playing_label(&known_tracks(&[]), None), "Nothing");
}

#[test]
fn now_playing_label_resolves_known_track_to_title() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    assert_eq!(now_playing_label(&tracks, Some("song-1")), "Opening");
}

#[test]
fn now_playing_label_falls_back_to_id_when_track_not_in_tracks() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    assert_eq!(
        now_playing_label(&tracks, Some("no-such-song")),
        "no-such-song"
    );
}

#[test]
fn now_playing_label_falls_back_to_id_when_tracks_is_empty() {
    assert_eq!(
        now_playing_label(&known_tracks(&[]), Some("song-1")),
        "song-1"
    );
}

// A `url:`-prefixed synthetic stream id (the marker `AppleMusicService::play_url`
// commits, and which never enters the index) names the stream by its URL,
// not the raw id: the URL renders as the validated string itself.
#[test]
fn now_playing_label_names_a_url_stream_by_its_url() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    assert_eq!(
        now_playing_label(&tracks, Some("url:https://example.com/radio")),
        "https://example.com/radio"
    );
}

// The bare `url:` prefix with no remainder — unreachable through `play_url`,
// which validates a non-blank URL before commit — keeps the raw id verbatim,
// as does any other unknown id (pinned by the fallback tests above).
#[test]
fn now_playing_label_keeps_a_bare_url_prefix_verbatim() {
    assert_eq!(now_playing_label(&known_tracks(&[]), Some("url:")), "url:");
}

// The contract strips *exactly one* leading `url:` prefix: a doubly-prefixed
// id keeps its inner prefix in the display name. A repeated-strip
// implementation (`trim_start_matches("url:")`) would eat both and still
// pass the single-prefix and bare-prefix tests above.
#[test]
fn stream_url_strips_exactly_one_leading_prefix() {
    assert_eq!(
        stream_url("url:url:https://example.com/radio"),
        Some("url:https://example.com/radio")
    );
}

// The Now Playing bar renders `<artist> - <title>`; the artist resolves
// through the same id→track index as the title. Pin the known case, both
// fallbacks (unknown id and no current track), and — as with the label —
// that the known artist borrows from the caller's map rather than cloning
// per frame.
#[test]
fn now_playing_artist_resolves_known_track_to_artist() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    assert_eq!(
        now_playing_artist(&tracks, Some("song-1")),
        "The Sample Band"
    );
}

#[test]
fn now_playing_artist_is_empty_when_track_not_in_tracks() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    assert_eq!(now_playing_artist(&tracks, Some("no-such-song")), "");
}

#[test]
fn now_playing_artist_is_empty_with_no_current_track() {
    assert_eq!(now_playing_artist(&known_tracks(&[]), None), "");
}

#[test]
fn now_playing_artist_borrows_the_artist() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);

    let artist = now_playing_artist(&tracks, Some("song-1"));
    assert!(matches!(&artist, Cow::Borrowed(_)));
    assert_eq!(artist.as_ptr(), tracks["song-1"].artist.as_ptr());

    let artist = now_playing_artist(&tracks, None);
    assert!(matches!(&artist, Cow::Borrowed(_)));
}

// The Now Playing bar draws the cached playlist number prefix between its
// caption and the artist. Pin the known case, both empty fallbacks (unknown id
// and no current track), and that the known prefix borrows from the caller's
// map rather than cloning per frame.
#[test]
fn now_playing_number_resolves_known_track_to_its_cached_prefix() {
    let mut tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    tracks.get_mut("song-1").expect("seed track").number = "1. ".to_string();

    let number = now_playing_number(&tracks, Some("song-1"));
    assert_eq!(number, "1. ");
    assert!(matches!(&number, Cow::Borrowed(_)));
    assert_eq!(number.as_ptr(), tracks["song-1"].number.as_ptr());

    assert_eq!(now_playing_number(&tracks, Some("no-such-song")), "");
    assert_eq!(now_playing_number(&tracks, None), "");
}

#[test]
fn now_playing_time_resolves_known_track_to_cached_label() {
    let mut tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    tracks.get_mut("song-1").expect("seed track").time = "3:30".to_string();

    let time = now_playing_time(&tracks, Some("song-1"));
    assert_eq!(time, "3:30");
    assert!(matches!(&time, Cow::Borrowed(_)));
    assert_eq!(time.as_ptr(), tracks["song-1"].time.as_ptr());

    let missing = now_playing_time(&tracks, Some("no-such-song"));
    assert_eq!(missing, "--:--");
    assert!(matches!(&missing, Cow::Borrowed(_)));

    let none = now_playing_time(&tracks, None);
    assert_eq!(none, "--:--");
    assert!(matches!(&none, Cow::Borrowed(_)));
}

// The compact strips always show the plain cached total; the backend-reported
// position belongs to the LCD's time readout, never to this string.
#[test]
fn now_playing_time_returns_the_plain_total_even_with_a_position() {
    let mut tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    tracks.get_mut("song-1").expect("seed track").time = "3:30".to_string();

    assert_eq!(now_playing_time(&tracks, Some("song-1")), "3:30");
    assert_eq!(
        now_playing_elapsed(
            &tracks,
            Some("song-1"),
            Some(Duration::from_secs(192)),
            TimeDisplay::Elapsed,
        ),
        "03:12"
    );
    assert_eq!(now_playing_time(&tracks, Some("song-1")), "3:30");
}

#[test]
fn now_playing_elapsed_reads_placeholder_zero_or_position() {
    let mut tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    tracks.get_mut("song-1").expect("seed track").time = "3:30".to_string();

    let unknown = now_playing_elapsed(
        &tracks,
        Some("no-such-song"),
        Some(Duration::from_secs(53)),
        TimeDisplay::Elapsed,
    );
    assert_eq!(unknown, "--:--");
    assert!(matches!(&unknown, Cow::Borrowed(_)));

    let none = now_playing_elapsed(
        &tracks,
        None,
        Some(Duration::from_secs(53)),
        TimeDisplay::Elapsed,
    );
    assert_eq!(none, "--:--");
    assert!(matches!(&none, Cow::Borrowed(_)));

    let zero = now_playing_elapsed(&tracks, Some("song-1"), None, TimeDisplay::Elapsed);
    assert_eq!(zero, "00:00");
    assert!(matches!(&zero, Cow::Borrowed(_)));

    let position = now_playing_elapsed(
        &tracks,
        Some("song-1"),
        Some(Duration::from_secs(53)),
        TimeDisplay::Elapsed,
    );
    assert_eq!(position, "00:53");
    assert!(matches!(&position, Cow::Owned(_)));
}

#[test]
fn format_lcd_elapsed_pads_minutes_and_seconds() {
    assert_eq!(format_lcd_elapsed(0), "00:00");
    assert_eq!(format_lcd_elapsed(53_000), "00:53");
    assert_eq!(format_lcd_elapsed(192_000), "03:12");
    // Minutes stay unbounded, so an hour reads as 60:00 rather than rolling
    // over.
    assert_eq!(format_lcd_elapsed(3_600_000), "60:00");
}

#[test]
fn format_lcd_remaining_prefixes_a_minus_and_pads() {
    assert_eq!(format_lcd_remaining(0), "-00:00");
    assert_eq!(format_lcd_remaining(157_000), "-02:37");
    assert_eq!(format_lcd_remaining(3_600_000), "-60:00");
}

// The remaining mode counts down from the known track's own length, treating a
// missing position as zero; the length and position share milliseconds, so a
// position past the length saturates at -00:00 instead of underflowing. A
// known track with no length has nothing to count down from, and an unknown or
// absent track keeps the placeholder.
#[test]
fn now_playing_elapsed_remaining_counts_down_from_the_total() {
    let mut tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);
    tracks.get_mut("song-1").expect("seed track").duration_ms = 210_000;

    assert_eq!(
        now_playing_elapsed(
            &tracks,
            Some("song-1"),
            Some(Duration::from_secs(53)),
            TimeDisplay::Remaining,
        ),
        "-02:37"
    );
    assert_eq!(
        now_playing_elapsed(&tracks, Some("song-1"), None, TimeDisplay::Remaining),
        "-03:30"
    );
    assert_eq!(
        now_playing_elapsed(
            &tracks,
            Some("song-1"),
            Some(Duration::from_secs(300)),
            TimeDisplay::Remaining,
        ),
        "-00:00"
    );

    tracks.get_mut("song-1").expect("seed track").duration_ms = 0;
    let no_length = now_playing_elapsed(
        &tracks,
        Some("song-1"),
        Some(Duration::from_secs(53)),
        TimeDisplay::Remaining,
    );
    assert_eq!(no_length, "--:--");
    assert!(matches!(&no_length, Cow::Borrowed(_)));

    let unknown = now_playing_elapsed(
        &tracks,
        Some("no-such-song"),
        Some(Duration::from_secs(53)),
        TimeDisplay::Remaining,
    );
    assert_eq!(unknown, "--:--");
    assert!(matches!(&unknown, Cow::Borrowed(_)));
}

// The bar is rebuilt on every frame, and `now_playing_label` documents
// that the common cases borrow — the title straight out of the id→title
// index, or the static "Nothing" literal — so only the rare unknown-id
// fallback allocates. The value-equality tests above pass even if the
// function clones the title into a `Cow::Owned`, so pin the variants
// (and, for the known title, that the borrow points into the caller's
// map) here; otherwise a reintroduced clone would silently allocate per
// frame.
#[test]
fn now_playing_label_borrows_the_title_and_nothing_literal() {
    let tracks = known_tracks(&[("song-1", "The Sample Band", "Opening")]);

    let label = now_playing_label(&tracks, Some("song-1"));
    assert!(matches!(&label, Cow::Borrowed(_)));
    assert_eq!(label.as_ptr(), tracks["song-1"].title.as_ptr());

    let label = now_playing_label(&tracks, None);
    assert!(matches!(&label, Cow::Borrowed(_)));

    // The one allocating case stays owned: the unknown id is copied into
    // the fallback label.
    let label = now_playing_label(&tracks, Some("no-such-song"));
    assert!(matches!(&label, Cow::Owned(_)));
}
