use super::super::file_info::{ARTWORK_ID, ARTWORK_SIZE, NOTE_EDIT_LINE_BREAK_NOTE};
use super::*;

fn file_info_element(
    track: &KnownTrack,
    format: Option<PlaybackFormat>,
    note: Option<&'static str>,
) -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_file_info_overlay(base, track.clone(), format, note, None, None, None)
}

/// The panel with explicit navigation targets for the `Artist:` and `Album:`
/// lines, as the File info branch of `ui::screen::overlay` resolves them.
fn file_info_element_with_targets(
    track: &KnownTrack,
    artist_target: Option<(u64, usize)>,
    album_target: Option<(u64, usize)>,
) -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_file_info_overlay(
        base,
        track.clone(),
        None,
        None,
        None,
        artist_target,
        album_target,
    )
}

fn sample_known_track(artist: &str) -> KnownTrack {
    KnownTrack {
        title: "Opening".to_string(),
        artist: artist.to_string(),
        album: "First Record".to_string(),
        year: None,
        genre: String::new(),
        track_number: None,
        disc_number: None,
        composer: String::new(),
        content_rating: None,
        number: "1. ".to_string(),
        time: "3:30".to_string(),
        duration_ms: 210_000,
        artwork_url: None,
    }
}

fn file_info_artwork_container_drawn(height: f32) -> bool {
    #[derive(Default)]
    struct CapturedArtwork {
        bounds: Option<Rectangle>,
    }
    impl Operation for CapturedArtwork {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }

        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if id == Some(&Id::new(ARTWORK_ID)) {
                self.bounds = Some(bounds);
            }
        }
    }

    let track = sample_known_track("The Sample Band");
    let mut element = super::super::view_file_info_overlay(
        fill_base(),
        track,
        None,
        None,
        Some(iced::widget::image::Handle::from_bytes(vec![0_u8; 4])),
        None,
        None,
    );
    let mut captured = CapturedArtwork::default();
    layout_capture::operate(
        &mut element,
        &layout_capture::headless_renderer(),
        &mut captured,
    );
    captured
        .bounds
        .is_some_and(|bounds| (bounds.height - height).abs() < 0.5)
}

fn file_info_texts(track: &KnownTrack, format: Option<PlaybackFormat>) -> Vec<String> {
    file_info_texts_with_note(track, format, None)
}

fn file_info_texts_with_note(
    track: &KnownTrack,
    format: Option<PlaybackFormat>,
    note: Option<&'static str>,
) -> Vec<String> {
    let mut element = file_info_element(track, format, note);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    capture.texts().map(str::to_owned).collect()
}

fn assert_no_file_info_line(texts: &[String], prefix: &str) {
    assert!(
        texts.iter().all(|text| !text.starts_with(prefix)),
        "the panel must draw no {prefix:?} line: {texts:?}"
    );
}

#[test]
fn file_info_overlay_draws_the_title_artist_album_and_length() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    for expected in [
        "FILE INFO",
        "Title: Opening",
        "Artist: The Sample Band",
        "Album: First Record",
        "Length: 3:30",
        "Close",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "the File info overlay must draw {expected:?}: {texts:?}"
        );
    }

    let artistless = sample_known_track("");
    let texts = file_info_texts(&artistless, None);
    assert_no_file_info_line(&texts, "Artist:");
}

#[test]
fn file_info_overlay_omits_the_album_line_when_the_source_supplied_none() {
    let mut track = sample_known_track("The Sample Band");
    track.album = String::new();
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Album:");
}

#[test]
fn file_info_overlay_draws_the_tracks_year() {
    let mut track = sample_known_track("The Sample Band");
    track.year = Some(2001);
    let texts = file_info_texts(&track, None);
    let album_at = texts
        .iter()
        .position(|text| text == "Album: First Record")
        .unwrap();
    let year_at = texts.iter().position(|text| text == "Year: 2001").unwrap();
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    assert!(
        album_at < year_at && year_at < length_at,
        "the year line must sit between Album and Length: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_year_line_without_one() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Year:");
}

#[test]
fn file_info_overlay_draws_the_tracks_genre() {
    let mut track = sample_known_track("The Sample Band");
    track.year = Some(2001);
    track.genre = "Rock".to_string();
    let texts = file_info_texts(&track, None);
    let year_at = texts.iter().position(|text| text == "Year: 2001").unwrap();
    let genre_at = texts.iter().position(|text| text == "Genre: Rock").unwrap();
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    assert!(
        year_at < genre_at && genre_at < length_at,
        "the genre line must sit between Year and Length: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_genre_line_when_the_source_supplied_none() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Genre:");
}

#[test]
fn file_info_overlay_draws_the_tracks_track_number() {
    let mut track = sample_known_track("The Sample Band");
    track.year = Some(2001);
    track.genre = "Rock".to_string();
    track.track_number = Some(3);
    let texts = file_info_texts(&track, None);
    let genre_at = texts.iter().position(|text| text == "Genre: Rock").unwrap();
    let number_at = texts.iter().position(|text| text == "Track #: 3").unwrap();
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    assert!(
        genre_at < number_at && number_at < length_at,
        "the track-number line must sit between Genre and Length: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_track_number_line_when_the_source_supplied_none() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Track #:");
}

#[test]
fn file_info_overlay_draws_the_tracks_disc_number() {
    let mut track = sample_known_track("The Sample Band");
    track.track_number = Some(3);
    track.disc_number = Some(2);
    track.composer = "Jane Doe".to_string();
    let texts = file_info_texts(&track, None);
    let number_at = texts.iter().position(|text| text == "Track #: 3").unwrap();
    let disc_at = texts.iter().position(|text| text == "Disc #: 2").unwrap();
    let composer_at = texts
        .iter()
        .position(|text| text == "Composer: Jane Doe")
        .unwrap();
    assert!(
        number_at < disc_at && disc_at < composer_at,
        "the disc line must sit between Track # and Composer: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_disc_number_line_when_the_source_supplied_none() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Disc #:");
}

#[test]
fn file_info_overlay_draws_the_tracks_composer() {
    let mut track = sample_known_track("The Sample Band");
    track.track_number = Some(3);
    track.composer = "Jane Doe".to_string();
    let texts = file_info_texts(&track, None);
    let number_at = texts.iter().position(|text| text == "Track #: 3").unwrap();
    let composer_at = texts
        .iter()
        .position(|text| text == "Composer: Jane Doe")
        .unwrap();
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    assert!(
        number_at < composer_at && composer_at < length_at,
        "the composer line must sit between Track # and Length: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_composer_line_when_the_source_supplied_none() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Composer:");
}

#[test]
fn file_info_overlay_draws_the_loaded_previews_format() {
    let track = sample_known_track("The Sample Band");
    let stereo = PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    };
    let texts = file_info_texts(&track, Some(stereo));
    let format_line = "Format: 256 KBPS  44 KHZ STEREO";
    assert!(
        texts.iter().any(|text| text == format_line),
        "a loaded stereo preview must draw {format_line:?}: {texts:?}"
    );
    let format_at = texts.iter().position(|text| text == format_line).unwrap();
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    let close_at = texts.iter().position(|text| text == "Close").unwrap();
    assert!(
        length_at < format_at && format_at < close_at,
        "the format line must sit after Length and before Close: {texts:?}"
    );

    let mono = PlaybackFormat {
        sample_rate_hz: 48_000,
        channels: 1,
        bitrate_kbps: None,
    };
    let texts = file_info_texts(&track, Some(mono));
    assert!(
        texts.iter().any(|text| text == "Format: 48 KHZ MONO"),
        "a mono preview without a computed bitrate must omit the bitrate: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_format_line_without_a_loaded_preview() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Format:");
}

// The saved user note draws one `Notes:` line between the format line (or the
// length, when no format draws) and the button row, and a track with no note
// draws no line — the absence must not leave a stale note from a previously
// opened panel.
#[test]
fn file_info_overlay_draws_the_saved_note_and_omits_it_without_one() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts_with_note(&track, None, Some("Great take"));
    assert!(
        texts.iter().any(|text| text == "Notes: Great take"),
        "the panel must draw the saved note: {texts:?}"
    );
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    let notes_at = texts
        .iter()
        .position(|text| text == "Notes: Great take")
        .unwrap();
    assert!(
        length_at < notes_at,
        "the note must draw after the length: {texts:?}"
    );

    // With a loaded preview the note follows the format line, so the selected
    // row's shorter panel and the current track's longer one both end with the
    // note just above the buttons.
    let stereo = PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    };
    let texts = file_info_texts_with_note(&track, Some(stereo), Some("Great take"));
    let format_at = texts
        .iter()
        .position(|text| text == "Format: 256 KBPS  44 KHZ STEREO")
        .expect("the loaded preview's format line must draw");
    let notes_at = texts
        .iter()
        .position(|text| text == "Notes: Great take")
        .expect("the saved note must draw beside the format line");
    let close_at = texts.iter().position(|text| text == "Close").unwrap();
    assert!(
        format_at < notes_at && notes_at < close_at,
        "the note must draw after the format line and before the buttons: {texts:?}"
    );

    let texts = file_info_texts_with_note(&track, None, None);
    assert_no_file_info_line(&texts, "Notes:");
}

// The Edit note naming panel draws its heading and the `Save`/`Close` row,
// and no `Delete` row — a cleared box submitted is the deletion. The box's
// value renders through the input widget, not the text capture (the headless
// renderer shows the placeholder only when the box is empty), so the prefill
// itself is pinned by the handler test
// `edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it`.
#[test]
fn note_edit_overlay_draws_its_heading_and_row() {
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_note_edit_overlay(base, "Great take", None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<String> = capture.texts().map(str::to_owned).collect();
    for expected in ["EDIT NOTE", "Save", "Close"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "the Edit note panel must draw {expected:?}: {texts:?}"
        );
    }
    assert!(
        texts.iter().all(|text| text != "Delete"),
        "the Edit note panel must draw no Delete row: {texts:?}"
    );
}

// A refused submit keeps the box open with its reason under the box, so the
// panel says why the note was not saved.
#[test]
fn note_edit_overlay_draws_a_stored_refusal_note() {
    let base: Element<'_, Message> = fill_base();
    let mut element =
        super::super::view_note_edit_overlay(base, "Great\ntake", Some(NOTE_EDIT_LINE_BREAK_NOTE));
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<String> = capture.texts().map(str::to_owned).collect();
    assert!(
        texts.iter().any(|text| text == NOTE_EDIT_LINE_BREAK_NOTE),
        "the refused Edit note panel must draw its reason: {texts:?}"
    );
}

// The File info panel's `Edit note` button publishes `Message::ToggleNoteEdit`
// (the shared naming panel's `Close`/backdrop chrome publishes it too), while
// `Close` keeps publishing `ToggleFileInfo` and the panel's chrome stays
// inert.
#[test]
fn file_info_overlay_closes_from_close_and_backdrop_but_ignores_its_chrome() {
    let track = sample_known_track("The Sample Band");
    let mut renderer = layout_capture::headless_renderer();
    for target in ["Close", "Title: Opening", "BACKDROP"] {
        let messages = click_text(file_info_element(&track, None, None), &mut renderer, target);
        let toggles = messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleFileInfo))
            .count();
        if target == "Title: Opening" {
            assert_eq!(toggles, 0, "the panel's chrome must not dismiss it");
            assert!(
                matches!(messages.as_slice(), [Message::Ignored]),
                "the panel must swallow the press with Ignored: {messages:?}"
            );
        } else {
            assert_eq!(
                toggles, 1,
                "{target} must publish exactly one ToggleFileInfo: {messages:?}"
            );
        }
    }
}

#[test]
fn file_info_overlay_draws_the_tracks_content_rating() {
    let mut track = sample_known_track("The Sample Band");
    track.composer = "Jane Doe".to_string();
    track.content_rating = Some(crate::library::ContentRating::Explicit);
    let texts = file_info_texts(&track, None);
    let composer_at = texts
        .iter()
        .position(|text| text == "Composer: Jane Doe")
        .unwrap();
    let rating_at = texts
        .iter()
        .position(|text| text == "Rating: Explicit")
        .unwrap();
    let length_at = texts
        .iter()
        .position(|text| text == "Length: 3:30")
        .unwrap();
    assert!(
        composer_at < rating_at && rating_at < length_at,
        "the rating line must sit between Composer and Length: {texts:?}"
    );
}

#[test]
fn file_info_overlay_omits_the_content_rating_line_when_the_source_supplied_none() {
    let track = sample_known_track("The Sample Band");
    let texts = file_info_texts(&track, None);
    assert_no_file_info_line(&texts, "Rating:");
}

// The cover the File info panel draws comes from the artwork fetch's handle;
// without one the panel stays text-only. The image widget carries the
// ARTWORK_ID container so the test can tell the image was laid out beside the
// metadata, at the fixed size the panel asks for.
#[test]
fn file_info_overlay_draws_the_cover_art_when_a_handle_is_available() {
    assert!(file_info_artwork_container_drawn(ARTWORK_SIZE));
}

// The `Artist:` and `Album:` lines draw as navigation buttons only when a
// target resolves: the button's label is byte-identical to the plain line's
// text, and its press publishes the epoch/index the line names. The resolvers
// that answer those targets live in `player::presentation`; the view's half of
// the contract is the button-vs-text branch and the message it carries.
#[test]
fn file_info_overlay_draws_resolved_artist_and_album_lines_as_navigation_buttons() {
    let track = sample_known_track("The Sample Band");
    let mut renderer = layout_capture::headless_renderer();

    let mut element = file_info_element_with_targets(&track, Some((3, 1)), Some((5, 2)));
    let texts = layout_capture::capture_text(&mut element, &renderer)
        .texts()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for expected in ["Artist: The Sample Band", "Album: First Record"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "the panel must draw the resolved {expected:?} line: {texts:?}"
        );
    }

    let artist_messages = click_text(
        file_info_element_with_targets(&track, Some((3, 1)), Some((5, 2))),
        &mut renderer,
        "Artist: The Sample Band",
    );
    assert!(
        artist_messages
            .iter()
            .any(|message| matches!(message, Message::FileInfoArtist { epoch: 3, index: 1 })),
        "the artist line must publish its target: {artist_messages:?}"
    );
    let album_messages = click_text(
        file_info_element_with_targets(&track, Some((3, 1)), Some((5, 2))),
        &mut renderer,
        "Album: First Record",
    );
    assert!(
        album_messages
            .iter()
            .any(|message| matches!(message, Message::FileInfoAlbum { epoch: 5, index: 2 })),
        "the album line must publish its target: {album_messages:?}"
    );
}

// Without a target the lines stay the plain text they have always been: the
// label still draws, and a press on either line publishes no navigation
// message — the panel never draws a control that does nothing.
#[test]
fn file_info_overlay_keeps_unresolved_artist_and_album_lines_plain_text() {
    let track = sample_known_track("The Sample Band");
    let mut renderer = layout_capture::headless_renderer();

    let mut element = file_info_element_with_targets(&track, None, None);
    let texts = layout_capture::capture_text(&mut element, &renderer)
        .texts()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for expected in ["Artist: The Sample Band", "Album: First Record"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "the panel must draw the plain {expected:?} line: {texts:?}"
        );
    }

    for (target, kind) in [
        ("Artist: The Sample Band", "artist"),
        ("Album: First Record", "album"),
    ] {
        let messages = click_text(
            file_info_element_with_targets(&track, None, None),
            &mut renderer,
            target,
        );
        assert!(
            !messages.iter().any(|message| matches!(
                message,
                Message::FileInfoArtist { .. } | Message::FileInfoAlbum { .. }
            )),
            "the plain {kind} line must publish no navigation message: {messages:?}"
        );
    }
}
