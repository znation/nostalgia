use std::time::{Duration, Instant};

use super::paging::*;
use super::transport::{MAX_RESPONSE_BYTES, shared_agent};
use super::wire::api_error_cause;
use super::*;

use crate::test_support::{
    EMPTY_DATA_BODY, PREVIEW_URL, StubTransport, assert_call_urls, assert_ids, assert_single_call,
    gzip_empty_stored_blocks, gzip_zeros, loopback_listener, record_first_request, rest_session,
    sample_album, sample_artist, sample_playlist, sample_song, serve_one_response,
    serve_one_response_bytes, serve_one_response_capturing_request,
};

/// A [`RestLibrary`] over `stub`, plus the handle to inspect its calls.
fn library_over(stub: &StubTransport) -> RestLibrary {
    RestLibrary::new(Box::new(stub.clone()))
}

/// The [`Song`] the standard library stub resource maps to: id `song-1`,
/// `Opening` by `The Sample Band`, a 210-second duration, and the
/// [`PREVIEW_URL`] preview, with the empty `album` and `album_id` a library
/// song carries. The single-resource, playlist-track, library-search, and
/// whole-library mapping tests each assert this one result over their own
/// envelope shape.
fn mapped_library_song() -> Song {
    Song {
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
    }
}

/// The [`Album`] the standard library-album stub resource maps to: id
/// `album-1`, `First Record` by `The Sample Band`, with the empty `artist_id`
/// a library album carries in a collection response. The whole-library and
/// recently-added album mapping tests each assert this one result over their
/// own envelope shape.
fn mapped_library_album() -> Album {
    Album {
        id: "album-1".to_string(),
        title: "First Record".to_string(),
        artist_id: String::new(),
        artist: "The Sample Band".to_string(),
        duration_ms: 0,
        year: None,
        artwork_url: None,
    }
}

/// The error message `query` reports when the transport answers with `body`.
///
/// The malformed-body and rejected-resource tests all build the same single-page stub over `body`
/// and reduce their query's error to its `Display` string; this runs that scaffold once. `query`
/// names the browse method under test, so each test states only the response body and the expected
/// report.
fn error_over<T>(
    body: &str,
    query: impl FnOnce(&RestLibrary) -> Result<T, AppleMusicError>,
) -> String {
    let stub = StubTransport::returning(body);
    let library = library_over(&stub);
    query(&library).map(|_| ()).unwrap_err().to_string()
}

/// The error message `query` reports when the transport itself fails with
/// "network down".
///
/// The bare-cause tests all build the same failing stub and reduce their
/// query's error to its `Display` string; this runs that scaffold once.
fn transport_error_over<T>(
    query: impl FnOnce(&RestLibrary) -> Result<T, AppleMusicError>,
) -> String {
    let stub = StubTransport::failing("network down");
    let library = library_over(&stub);
    query(&library).map(|_| ()).unwrap_err().to_string()
}

mod all_albums;
mod api_error_cause;
mod browse_mappings;
mod error_reports;
mod library;
mod paging;
mod playlist_reads;
mod playlist_writes;
mod recently_added;
mod recently_played;
mod response_handling;
mod search;
mod song_attributes;
mod transport;
mod whole_library;
