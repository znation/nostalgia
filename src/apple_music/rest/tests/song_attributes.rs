use super::*;

// A track the API returns without `attributes.durationInMillis` (an older or
// partial resource) must map to the model's `0` "no duration supplied"
// sentinel rather than failing the whole response, so the Now Playing bar
// shows `--:--` for it instead of dropping the song.
#[test]
fn songs_from_album_maps_a_missing_duration_to_zero() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening"}"#),
        Song {
            id: "song-1".to_string(),
            title: "Opening".to_string(),
            artist: String::new(),
            album: String::new(),
            year: None,
            genre: String::new(),
            track_number: None,
            disc_number: None,
            composer: String::new(),
            content_rating: None,
            album_id: "album-9".to_string(),
            duration_ms: 0,
            preview_url: None,
            artwork_url: None,
        }
    );
}

// A negative, fractional, or above-`u64` duration is as unusable as an absent
// one. Like a missing duration it must map to the model's `0` sentinel instead
// of failing the whole album response, which would hide every song on the
// album.
#[test]
fn songs_from_album_maps_an_unusable_duration_to_zero() {
    for attributes in [
        r#"{"name":"Opening","durationInMillis":-1}"#,
        r#"{"name":"Opening","durationInMillis":1234.5}"#,
        r#"{"name":"Opening","durationInMillis":18446744073709551616}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).duration_ms, 0);
    }
}

// A track the API returns without `attributes.artistName` (or with a blank
// one) must map to the model's `""` "no artist supplied" sentinel rather than
// failing the whole response, so the Now Playing bar falls back to the title
// alone instead of dropping the song or rendering a blank artist.
#[test]
fn songs_from_album_maps_a_missing_or_blank_artist_to_empty() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","artistName":""}"#,
        r#"{"name":"Opening","artistName":"   "}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).artist, "");
    }
}

// The album name is optional on a song: `attributes.albumName` maps onto
// `Song::album`, and a missing or blank name uses the same `""` "source
// supplied none" sentinel as the artist, so the File info panel can omit the
// album line.
#[test]
fn songs_from_album_maps_the_album_name() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","albumName":"First Record"}"#).album,
        "First Record"
    );
}

#[test]
fn songs_from_album_maps_the_composer() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","composerName":"Jane Doe"}"#).composer,
        "Jane Doe"
    );
}

#[test]
fn songs_from_album_maps_the_content_rating() {
    use crate::library::ContentRating::{Clean, Explicit};
    for (raw, expected) in [
        ("explicit", Explicit),
        ("clean", Clean),
        (" Explicit ", Explicit),
    ] {
        let attributes = format!(r#"{{"name":"Opening","contentRating":"{raw}"}}"#);
        assert_eq!(
            song_from_attributes(&attributes).content_rating,
            Some(expected)
        );
    }
}

#[test]
fn songs_from_album_maps_a_missing_blank_or_unknown_content_rating_to_none() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","contentRating":null}"#,
        r#"{"name":"Opening","contentRating":""}"#,
        r#"{"name":"Opening","contentRating":"   "}"#,
        r#"{"name":"Opening","contentRating":"notExplicit"}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).content_rating, None);
    }
}

#[test]
fn songs_from_album_maps_a_missing_or_blank_composer_to_empty() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","composerName":null}"#,
        r#"{"name":"Opening","composerName":""}"#,
        r#"{"name":"Opening","composerName":"   "}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).composer, "");
    }
}

#[test]
fn songs_from_album_maps_a_missing_or_blank_album_name_to_empty() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","albumName":""}"#,
        r#"{"name":"Opening","albumName":"   "}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).album, "");
    }
}

// `attributes.releaseDate` maps onto `Song::year`, keeping only its leading
// four-digit year. Apple documents `YYYY-MM-DD` but also returns `YYYY` and
// `YYYY-MM`, so all three shapes name the same year, and surrounding
// whitespace is trimmed before the year is read.
#[test]
fn release_date_maps_to_the_song_year() {
    for date in ["2001-06-05", "2001", "2001-06", " 2001-06-05 "] {
        assert_eq!(
            song_from_attributes(&format!(r#"{{"name":"Opening","releaseDate":"{date}"}}"#)).year,
            Some(2001)
        );
    }
}

// A missing release date, or one with no usable leading year, maps to the
// `None` "source supplied none" sentinel so the File info panel omits the
// year line rather than drawing a bogus year. `0000` names no real calendar
// year, so a date carrying it is malformed too.
#[test]
fn release_date_absent_or_malformed_maps_to_no_year() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","releaseDate":""}"#,
        r#"{"name":"Opening","releaseDate":"   "}"#,
        r#"{"name":"Opening","releaseDate":"20"}"#,
        r#"{"name":"Opening","releaseDate":"20x1-06-05"}"#,
        r#"{"name":"Opening","releaseDate":"not-a-date"}"#,
        r#"{"name":"Opening","releaseDate":"0000"}"#,
        r#"{"name":"Opening","releaseDate":"0000-00-00"}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).year, None);
    }
}

/// The [`Song`] `get_songs_from_album` maps from one resource carrying
/// `attributes` — the id (`song-1`) and album (`album-9`) are fixed, so a
/// caller varies only the attribute subset it probes. The duration, artist,
/// composer, and preview tests each assert one mapped field of the same
/// resource, so this builder holds the JSON envelope and the fetch in one
/// place.
fn song_from_attributes(attributes: &str) -> Song {
    let stub = StubTransport::returning(&format!(
        r#"{{"data":[{{"id":"song-1","attributes":{attributes}}}]}}"#
    ));
    let library = library_over(&stub);
    library
        .get_songs_from_album(&rest_session(), "album-9")
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
}

// The audio-output decision (QUESTIONS.md `## Answered`, 2026-10-08) scopes
// playback to the Apple Music preview asset, so the browse client must carry
// the preview's URL onto `Song`. The cases below differ only in the resource's
// `attributes`, so they build it through `song_from_attributes` and read the
// mapped `preview_url` here.
fn preview_url_from(attributes: &str) -> Option<String> {
    song_from_attributes(attributes).preview_url
}

// The primary genre is optional on a song: `attributes.genreNames` maps onto
// `Song::genre`, taking the first non-blank entry Apple lists so the umbrella
// genre doesn't win, and a missing or all-blank array uses the same `""`
// "source supplied none" sentinel as the artist.
#[test]
fn songs_from_album_maps_the_genre() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","genreNames":["Rock","Music"]}"#).genre,
        "Rock"
    );
    // A non-blank entry keeps its trimmed form, not the surrounding whitespace.
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","genreNames":[" Rock "]}"#).genre,
        "Rock"
    );
}

#[test]
fn songs_from_album_maps_a_missing_or_blank_genre_to_empty() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","genreNames":[]}"#,
        r#"{"name":"Opening","genreNames":[""]}"#,
        r#"{"name":"Opening","genreNames":["  "]}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).genre, "");
    }
    // A blank entry is skipped rather than ending the search, so a later real
    // genre still reaches the model.
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","genreNames":["","Rock"]}"#).genre,
        "Rock"
    );
}

#[test]
fn songs_from_album_maps_the_track_number() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","trackNumber":3}"#).track_number,
        Some(3)
    );
}

// A missing, null, or zero track number maps to the `None` "source supplied
// none" sentinel so the File info panel omits the track-number line rather
// than drawing a bogus position.
#[test]
fn songs_from_album_maps_a_missing_or_zero_track_number_to_none() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","trackNumber":null}"#,
        r#"{"name":"Opening","trackNumber":0}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).track_number, None);
    }
}

// A negative track number is just as unusable as zero, and `Song` documents
// every non-positive number as `None`. It must not make the whole album fetch
// fail: one bad position would hide every song on the album.
#[test]
fn songs_from_album_maps_a_negative_track_number_to_none() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","trackNumber":-1}"#).track_number,
        None
    );
}

// A track number too large for the model's `u32` is just as unusable as a
// non-positive one, and must not fail the whole album fetch. The last value is
// outside the `i64` range, so a signed wire field would reject it too.
#[test]
fn songs_from_album_maps_an_oversized_track_number_to_none() {
    for attributes in [
        r#"{"name":"Opening","trackNumber":4294967296}"#,
        r#"{"name":"Opening","trackNumber":18446744073709551616}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).track_number, None);
    }
}

// The wire field accepts any JSON number so one unusable position cannot fail
// the album fetch, so a fractional or exponent form — which used to be a type
// error — also maps to `None` rather than reaching the model as a rounded
// position.
#[test]
fn songs_from_album_maps_a_fractional_or_exponent_track_number_to_none() {
    for attributes in [
        r#"{"name":"Opening","trackNumber":2.5}"#,
        r#"{"name":"Opening","trackNumber":3.0}"#,
        r#"{"name":"Opening","trackNumber":1e2}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).track_number, None);
    }
}

#[test]
fn songs_from_album_maps_the_disc_number() {
    assert_eq!(
        song_from_attributes(r#"{"name":"Opening","discNumber":2}"#).disc_number,
        Some(2)
    );
}

// An absent, null, zero, negative, or oversized disc number maps to the `None`
// sentinel like the track number does, and never fails the album fetch. The
// last value is outside the `i64` range.
#[test]
fn songs_from_album_maps_a_missing_zero_negative_or_oversized_disc_number_to_none() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","discNumber":null}"#,
        r#"{"name":"Opening","discNumber":0}"#,
        r#"{"name":"Opening","discNumber":-1}"#,
        r#"{"name":"Opening","discNumber":4294967296}"#,
        r#"{"name":"Opening","discNumber":18446744073709551616}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).disc_number, None);
    }
}

#[test]
fn songs_from_album_maps_the_artwork_url_at_the_fixed_panel_size() {
    assert_eq!(
        song_from_attributes(
            r#"{"name":"Opening","artwork":{"url":"https://example.test/{w}x{h}bb.jpg","width":640,"height":640}}"#
        )
        .artwork_url,
        Some("https://example.test/300x300bb.jpg".to_string())
    );
}

#[test]
fn songs_from_album_maps_no_artwork_when_absent_or_blank() {
    for attributes in [
        r#"{"name":"Opening"}"#,
        r#"{"name":"Opening","artwork":{}}"#,
        r#"{"name":"Opening","artwork":{"url":""}}"#,
        r#"{"name":"Opening","artwork":{"url":"   "}}"#,
    ] {
        assert_eq!(song_from_attributes(attributes).artwork_url, None);
    }
}

#[test]
fn songs_from_album_keeps_an_artwork_url_without_the_size_template() {
    assert_eq!(
        song_from_attributes(
            r#"{"name":"Opening","artwork":{"url":"https://example.test/cover.jpg"}}"#
        )
        .artwork_url,
        Some("https://example.test/cover.jpg".to_string())
    );
}

#[test]
fn songs_from_album_maps_the_first_preview_url() {
    assert_eq!(
        preview_url_from(&format!(
            r#"{{"name":"Opening","previews":[{{"url":"{PREVIEW_URL}"}}]}}"#
        )),
        Some(PREVIEW_URL.to_string())
    );
}

#[test]
fn songs_from_album_maps_no_preview_when_previews_is_absent() {
    assert_eq!(preview_url_from(r#"{"name":"Opening"}"#), None);
}

#[test]
fn songs_from_album_maps_no_preview_when_previews_is_empty() {
    assert_eq!(
        preview_url_from(r#"{"name":"Opening","previews":[]}"#),
        None
    );
}

#[test]
fn songs_from_album_maps_no_preview_when_every_url_is_blank() {
    // A preview with no `url` key and one with a whitespace-only url are both
    // "blank": neither can play, so the resource maps to `None`.
    assert_eq!(
        preview_url_from(r#"{"name":"Opening","previews":[{"url":""},{}]}"#),
        None
    );
}

#[test]
fn songs_from_album_skips_a_blank_preview_url_for_the_next() {
    assert_eq!(
        preview_url_from(
            r#"{"name":"Opening","previews":[{"url":"   "},{"url":"https://example.test/second.m4a"}]}"#
        ),
        Some("https://example.test/second.m4a".to_string())
    );
}

#[test]
fn songs_from_album_keeps_a_padded_preview_url_verbatim() {
    // `Resource::into_song` compares each candidate trimmed, so a padded
    // URL counts as non-blank and is selected rather than skipped, but it is
    // returned exactly as the resource carried it. This is the reachable twin
    // of the whitespace-only skip above: whitespace-only is skipped, padded is
    // taken as-is (the padding is not normalized away).
    assert_eq!(
        preview_url_from(
            r#"{"name":"Opening","previews":[{"url":"  https://example.test/padded.m4a\t"}]}"#
        ),
        Some("  https://example.test/padded.m4a\t".to_string())
    );
}
