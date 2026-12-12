use super::*;

// The id lookup routes through the REST library when a session is stored, so
// a signed-in user's restored last-played id resolves against their real
// library rather than the sample one: the stub returns a song whose id is not
// a sample id, so the hit can only have come from the REST collection, and a
// sample id that the library does not carry answers `None`.
//
// `assert_single_call` also pins the shape of the request: the lookup asks
// the id-scoped endpoint for the one resource, so it never follows the
// whole-library songs collection's pages (which would be a second call, and
// up to `MAX_PAGES` of them).
#[tokio::test]
async fn get_song_by_id_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let found = service.get_song_by_id(REST_SONG_ID).await.unwrap();

    assert_eq!(found, Some(rest_song()));
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/rest-song",
    );

    // A signed-in library that answers a different song than the id asked for
    // stays empty rather than falling back to the sample songs or returning
    // the wrong song.
    let found = service.get_song_by_id("song-1").await.unwrap();
    assert!(
        found.is_none(),
        "an id outside the signed-in library must not fall back to the sample songs: {found:?}"
    );
}

// A signed-in id lookup that the library refuses — a stale id Apple answers
// 404 for — surfaces the error rather than quietly returning a sample song:
// the caller's replay path logs it and leaves the transport stopped, so a
// silent fallback would play the wrong track. The id asked for is a sample
// id, so a fallback-on-error regression would return the sample song
// "Opening".
#[tokio::test]
async fn get_song_by_id_fails_when_the_signed_in_lookup_fails() {
    let stub = StubTransport::failing("song lookup down");
    let service = signed_in_service(&stub);

    let error = service.get_song_by_id("song-1").await.unwrap_err();

    assert_eq!(error.to_string(), "song lookup down");
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/song-1",
    );
}

// A signed-in service resolves a non-sample id through the REST client: the
// stub's song owns a non-sample id, so the answer can only have come from the
// library lookup, and the URL pins the id-scoped endpoint.
#[tokio::test]
async fn resolve_song_uses_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let song = service.resolve_song(REST_SONG_ID).await;

    assert_eq!(song, Some(rest_song()));
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/rest-song",
    );
}

// Without a session the sample library answers, and the transport is never
// touched: the offline launch resolves a saved sample id with no network.
#[tokio::test]
async fn resolve_song_falls_back_to_the_sample_library_without_a_session() {
    let stub = StubTransport::failing("must not be called");
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(stub.clone()),
    );

    let song = service.resolve_song("song-2").await;

    assert_eq!(song.as_ref().map(|song| song.id.as_str()), Some("song-2"));
    assert!(stub.calls().is_empty());
}

// A sample id answers before the REST library would: sample ids and Apple
// Music ids never collide, so a signed-in user launching offline-still gets
// the sample song immediately, with no request.
#[tokio::test]
async fn resolve_song_answers_a_sample_id_before_the_rest_library_when_signed_in() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let song = service.resolve_song("song-1").await;

    assert_eq!(song.as_ref().map(|song| song.id.as_str()), Some("song-1"));
    assert!(stub.calls().is_empty());
}

// A failed fetch — a transport failure, such as being offline with a session
// stored — folds to a quiet `None` rather than an error: resolution is a
// read-only courtesy lookup, not a browse error surface.
#[tokio::test]
async fn resolve_song_returns_none_when_the_request_fails() {
    let stub = StubTransport::failing("library song down");
    let service = signed_in_service(&stub);

    let song = service.resolve_song(REST_SONG_ID).await;

    assert_eq!(song, None);
}

// A 404 names a song the library no longer holds, so a saved-list walk drops
// that row and still succeeds; the 404 is the one lookup failure that is not a
// failed list.
#[tokio::test]
async fn try_resolve_songs_keeps_a_not_found_id_as_an_absent_row() {
    let stub = StubTransport::returning_results(&[Err(
        crate::music_error::AppleMusicError::new_not_found("HTTP 404 Not Found"),
    )]);
    let service = signed_in_service(&stub);

    let songs = service.try_resolve_songs(&[REST_SONG_ID.to_string()]).await;

    assert_eq!(songs, Ok(vec![None]));
    assert_single_call(
        &stub,
        "https://api.music.apple.com/v1/me/library/songs/rest-song",
    );
}

// Every other lookup failure is reported rather than folded to an absent row:
// otherwise opening a saved list on a failing network would show a silently
// shortened list with no error. The cause names the id the walk failed on.
#[tokio::test]
async fn try_resolve_songs_reports_a_transport_failure_with_its_id() {
    let stub = StubTransport::failing("library song down");
    let service = signed_in_service(&stub);

    let error = service
        .try_resolve_songs(&[REST_SONG_ID.to_string()])
        .await
        .unwrap_err();

    assert_eq!(error.kind(), crate::music_error::AppleMusicErrorKind::Other);
    assert_eq!(
        error.to_string(),
        "library song down (resolving song id \"rest-song\")"
    );
}

// A batch large enough to be worth a whole-library read resolves from that
// one collection request instead of one round trip per id: opening a long
// saved list would otherwise wait on hundreds of sequential chunks.
#[tokio::test]
async fn resolve_songs_reads_a_large_batch_from_one_whole_library_request() {
    let ids: Vec<String> = (0..100)
        .map(|index| format!("rest-batch-{index}"))
        .collect();
    let stub = StubTransport::returning(&collection_body(&ids));
    let service = signed_in_service(&stub);

    let songs = service.resolve_songs(&ids).await;

    let resolved: Vec<&str> = songs
        .iter()
        .map(|song| song.as_ref().expect("every batch id resolves").id.as_str())
        .collect();
    let expected: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// A large resolve indexes the client's cached whole-library rows instead of
// cloning every song into a private copy before answering only the ids it was
// asked for. The two shared reads must therefore name the same allocation,
// and the second must not fetch the collection again.
#[tokio::test]
async fn a_large_resolve_shares_the_cached_whole_library_songs() {
    let ids: Vec<String> = (0..100)
        .map(|index| format!("rest-batch-{index}"))
        .collect();
    let stub = StubTransport::returning(&collection_body(&ids));
    let service = signed_in_service(&stub);

    let first = service.all_songs_shared().await.unwrap();
    let second = service.all_songs_shared().await.unwrap();

    assert!(
        std::sync::Arc::ptr_eq(&first, &second),
        "the second whole-library read must share the cached rows"
    );
    assert_eq!(first.len(), ids.len());
    assert_single_call(&stub, "https://api.music.apple.com/v1/me/library/songs");
}

// The whole-library fast path is a shortcut, not a replacement: an id the
// capped collection read omits still gets its own lookup, in its original
// position, so a batch mixing answered and unread ids stays ordered.
#[tokio::test]
async fn try_resolve_songs_looks_up_an_id_the_whole_library_read_omits() {
    let ids: Vec<String> = (0..100)
        .map(|index| format!("rest-batch-{index}"))
        .collect();
    let omitted = "rest-batch-50";
    let present: Vec<String> = ids
        .iter()
        .filter(|id| id.as_str() != omitted)
        .cloned()
        .collect();
    let missing_body = format!(
        r#"{{"data":[{{"id":"{omitted}","attributes":{{"name":"Missing","artistName":"Artist"}}}}]}}"#
    );
    let stub = StubTransport::returning_results(&[Ok(collection_body(&present)), Ok(missing_body)]);
    let service = signed_in_service(&stub);

    let songs = service.try_resolve_songs(&ids).await.unwrap();

    assert_eq!(
        songs[50].as_ref().map(|song| song.id.as_str()),
        Some(omitted)
    );
    assert_eq!(songs.len(), ids.len());
    let calls = stub.calls();
    assert_eq!(
        calls.len(),
        2,
        "calls: {:?}",
        calls.iter().map(|(url, _)| url).collect::<Vec<_>>()
    );
    assert_eq!(
        calls[0].0,
        "https://api.music.apple.com/v1/me/library/songs"
    );
    assert_eq!(
        calls[1].0,
        "https://api.music.apple.com/v1/me/library/songs/rest-batch-50"
    );
}

/// The JSON collection body a library songs request returns for `ids`, so a
/// batch test can make the whole-library read answer exactly the ids it asks
/// about.
fn collection_body(ids: &[String]) -> String {
    let songs: Vec<String> = ids
        .iter()
        .map(|id| {
            format!(r#"{{"id":"{id}","attributes":{{"name":"Name {id}","artistName":"Artist"}}}}"#)
        })
        .collect();
    format!(r#"{{"data":[{}]}}"#, songs.join(","))
}

// A blank id, or one carrying a terminal control character, is rejected
// before any library is consulted: no song carries such an id, so the answer
// is `None` with no request.
#[tokio::test]
async fn resolve_song_rejects_a_blank_or_control_id_as_none() {
    let stub = StubTransport::returning(&rest_song_data());
    let service = signed_in_service(&stub);

    let blank = service.resolve_song("   ").await;
    let control = service.resolve_song("rest-song\u{0}").await;

    assert_eq!(blank, None);
    assert_eq!(control, None);
    assert!(stub.calls().is_empty());
}

// A batch of ids is looked up concurrently, so opening a saved list does not
// wait for one round trip per row, while the answers keep the ids' order. The
// transport pauses in every request and records how many overlapped, so a
// sequential walk (one request at a time) fails the overlap assertion.
#[tokio::test]
async fn resolve_songs_overlaps_lookups_and_keeps_id_order() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct OverlapTransport {
        in_flight: Arc<AtomicUsize>,
        peak: Arc<AtomicUsize>,
    }

    impl crate::apple_music::rest::HttpTransport for OverlapTransport {
        fn get(&self, url: &str, _session: &MusicKitSession) -> Result<String, AppleMusicError> {
            let active = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(active, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(30));
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            let id = url.rsplit('/').next().unwrap_or_default();
            Ok(format!(
                r#"{{"data":[{{"id":"{id}","attributes":{{"name":"Name {id}","artistName":"Artist"}}}}]}}"#
            ))
        }

        fn post(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never posts"))
        }

        fn delete(
            &self,
            _url: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never deletes"))
        }

        fn patch(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never patches"))
        }
    }

    let peak = Arc::new(AtomicUsize::new(0));
    let transport = OverlapTransport {
        in_flight: Arc::new(AtomicUsize::new(0)),
        peak: Arc::clone(&peak),
    };
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(transport),
    );
    service
        .authenticate_with("developer-token", &|_| Ok(rest_session()))
        .unwrap();

    let ids: Vec<String> = (0..8).map(|index| format!("rest-{index}")).collect();
    let songs = service.resolve_songs(&ids).await;

    let resolved: Vec<&str> = songs
        .iter()
        .map(|song| song.as_ref().map_or("<none>", |song| song.id.as_str()))
        .collect();
    let expected: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    assert!(
        peak.load(Ordering::SeqCst) > 1,
        "lookups overlapped at most {} request(s) at a time",
        peak.load(Ordering::SeqCst)
    );
}

// A batch longer than one chunk must still stay bounded: the doc comment
// promises at most `RESOLVE_CONCURRENCY` lookups in flight at once, and the
// ids after the first chunk must come back in order like the rest. The
// transport pauses every request and records the peak, so an unbounded walk
// (every id launched together) fails the cap assertion even though it keeps
// the order. The batch is two full chunks plus a partial one, so a regression
// that drops or repeats ids at a chunk boundary fails too.
#[tokio::test]
async fn resolve_songs_caps_a_long_batch_and_keeps_every_id_in_order() {
    use crate::apple_music::browse::RESOLVE_CONCURRENCY;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct BoundedTransport {
        in_flight: Arc<AtomicUsize>,
        peak: Arc<AtomicUsize>,
    }

    impl crate::apple_music::rest::HttpTransport for BoundedTransport {
        fn get(&self, url: &str, _session: &MusicKitSession) -> Result<String, AppleMusicError> {
            let active = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(active, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(30));
            self.in_flight.fetch_sub(1, Ordering::SeqCst);
            let id = url.rsplit('/').next().unwrap_or_default();
            Ok(format!(
                r#"{{"data":[{{"id":"{id}","attributes":{{"name":"Name {id}","artistName":"Artist"}}}}]}}"#
            ))
        }

        fn post(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never posts"))
        }

        fn delete(
            &self,
            _url: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never deletes"))
        }

        fn patch(
            &self,
            _url: &str,
            _body: &str,
            _session: &MusicKitSession,
        ) -> Result<String, AppleMusicError> {
            Err(AppleMusicError::new("a resolve never patches"))
        }
    }

    let peak = Arc::new(AtomicUsize::new(0));
    let transport = BoundedTransport {
        in_flight: Arc::new(AtomicUsize::new(0)),
        peak: Arc::clone(&peak),
    };
    let service = AppleMusicService::with_transport(
        Arc::new(Mutex::new(AppState::default())),
        Box::new(transport),
    );
    service
        .authenticate_with("developer-token", &|_| Ok(rest_session()))
        .unwrap();

    let ids: Vec<String> = (0..RESOLVE_CONCURRENCY * 2 + 2)
        .map(|index| format!("rest-{index}"))
        .collect();
    let songs = service.resolve_songs(&ids).await;

    let resolved: Vec<&str> = songs
        .iter()
        .map(|song| song.as_ref().map_or("<none>", |song| song.id.as_str()))
        .collect();
    let expected: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    let peak = peak.load(Ordering::SeqCst);
    assert!(peak > 1, "the lookups must overlap, saw at most {peak}");
    assert!(
        peak <= RESOLVE_CONCURRENCY,
        "at most {RESOLVE_CONCURRENCY} lookups may overlap, saw {peak}"
    );
}
