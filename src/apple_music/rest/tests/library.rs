use super::*;

/// A two-page query is read in full: `first` answers the initial request and
/// its same-origin `next` link is followed to `second`. The library search and
/// the four flat-list and playlist-track pagination tests all run this
/// scaffold, differing only in the response bodies, the followed URL, and the
/// expected ids.
pub(super) fn assert_follows_next_page<T>(
    first: &str,
    second: &str,
    next_url: &str,
    query: impl FnOnce(&RestLibrary) -> Result<Vec<T>, AppleMusicError>,
    id: impl Fn(&T) -> &str,
    expected: &[&str],
) {
    let stub = StubTransport::returning_bodies(&[first, second]);
    let library = library_over(&stub);

    let items = query(&library).unwrap();

    assert_ids(&items, id, expected);
    let calls = stub.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].0, next_url);
}

// One library song by id fetches the same `library-songs` resource shape at
// the id-scoped endpoint: the URL pins the id in the path, and the mapped
// song pins the fields the model reads, with the empty `album_id` a library
// song carries.
#[test]
fn get_library_song_maps_the_single_resource() {
    let stub = StubTransport::returning(
        r#"{"data":[{"id":"song-1","attributes":{"name":"Opening","artistName":"The Sample Band","durationInMillis":210000,"previews":[{"url":"https://example.test/preview.m4a"}]}}]}"#,
    );
    let library = library_over(&stub);

    let song = library.get_library_song(&rest_session(), "song-1").unwrap();

    assert_eq!(
        song,
        Some(Song {
            id: "song-1".to_string(),
            title: "Opening".to_string(),
            artist: "The Sample Band".to_string(),
            album: String::new(),
            year: None,
            genre: String::new(),
            track_number: None,
            disc_number: None,
            composer: String::new(),
            content_rating: None,
            album_id: String::new(),
            duration_ms: 210_000,
            preview_url: Some(PREVIEW_URL.to_string()),
            artwork_url: None,
        })
    );
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/song-1",
    );
}

// An unknown id — one that names no library song of this user's — answers as
// `Ok(None)` rather than an error, because the id is merely unknown: the same
// envelope the collection endpoints answer with for an empty library.
#[test]
fn get_library_song_reports_none_for_an_empty_collection() {
    let stub = StubTransport::returning(EMPTY_DATA_BODY);
    let library = library_over(&stub);

    let song = library.get_library_song(&rest_session(), "song-9").unwrap();

    assert_eq!(song, None);
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/song-9",
    );
}

#[test]
fn encode_path_segment_leaves_unreserved_bytes_and_encodes_the_rest() {
    assert_eq!(encode_path_segment("i.abc-123_~"), "i.abc-123_~");
    assert_eq!(encode_path_segment("a b/c?d#e"), "a%20b%2Fc%3Fd%23e");
    assert_eq!(encode_path_segment("caf\u{e9}"), "caf%C3%A9");
}

// The example test above pins a handful of bytes; the RFC 3986 rule covers
// all of them. Sweep the whole ASCII range so every byte's branch — the
// unreserved passthrough, the reserved/control escape, and the uppercase hex
// digits — is pinned, not just the samples a hand-written list happened to
// include. A regression that, say, lowercased the hex or forgot `~` would
// clear the example test's three inputs but fail here.
#[test]
fn encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte() {
    for byte in 0x00u8..=0x7F {
        let input = char::from(byte).to_string();
        let expected = if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
        {
            input.clone()
        } else {
            format!("%{byte:02X}")
        };
        assert_eq!(
            encode_path_segment(&input),
            expected,
            "ASCII byte {byte:#04X} must encode to {expected:?}"
        );
    }
}
