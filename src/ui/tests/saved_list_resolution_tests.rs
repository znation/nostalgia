//! Saved-list id resolution: a saved list's ids resolve through the network
//! one by one, bounded like a browse fetch, and a hung or failed lookup fails
//! the songs list with a report instead of leaving it loading or short.

use super::*;

/// A REST transport that answers only after `delay`, the shape of a network
/// that accepts a connection and then stalls — the fault the resolution bound
/// exists to catch.
struct StalledTransport {
    delay: std::time::Duration,
}

impl crate::apple_music::rest::HttpTransport for StalledTransport {
    fn get(
        &self,
        _url: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }

    fn post(
        &self,
        _url: &str,
        _body: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }

    fn delete(
        &self,
        _url: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }

    fn patch(
        &self,
        _url: &str,
        _body: &str,
        _session: &crate::music_kit_auth::MusicKitSession,
    ) -> Result<String, crate::apple_music::AppleMusicError> {
        std::thread::sleep(self.delay);
        Ok(crate::test_support::EMPTY_DATA_BODY.to_string())
    }
}

/// A signed-in player whose every REST request stalls, so a saved list's
/// resolution takes the hung-network path instead of answering from the
/// sample library. The ids it resolves must not be sample-library ids.
fn hung_rest_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(
        state.clone(),
        Box::new(StalledTransport {
            delay: std::time::Duration::from_millis(300),
        }),
    );
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
    (WinampPlayer::new(state.clone(), service), state)
}

// A saved list's ids resolve through the network one by one when the player
// is signed in, and nothing bounded that whole walk: the REST client bounds
// each request (30s) but a saved list of many ids against a stalled network
// kept the songs panel on "Loading…" for the whole list with no report and no
// way back. `resolve_into` races the whole resolution against one bound, so
// the hang lands as the songs list's failure report — which the view shows —
// exactly like a browse fetch that timed out.
#[tokio::test]
async fn a_hung_saved_list_resolution_reports_a_failed_songs_list() {
    let (mut player, _state) = hung_rest_player();
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["i.1".to_string(), "i.2".to_string()],
    });
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;
    // The handler's clear-then-issue step, so the reply's stamp is the one the
    // songs list still accepts.
    let _ = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    assert!(player.songs.loading);

    // Drive the same resolution with a short bound: each stub request sleeps
    // 300 ms, so the first id already runs past 50 ms and the bound expires
    // with the list unresolved.
    let generation = player.songs.begin_fetch();
    let task = handlers::save_list::resolve_into(
        &player.apple_music_service,
        player.saved_playlists[0].song_ids.clone(),
        generation,
        std::time::Duration::from_millis(50),
        "Morning Drive".to_string(),
    );
    let reply = task_output(task, "hung saved-list resolution").await;
    let report = match &reply {
        Message::BrowseReply { reply, .. } => match reply.as_ref() {
            Message::SongsLoadFailed(report) => report.clone(),
            other => panic!("a hung resolution must fail the songs list, got {other:?}"),
        },
        other => panic!("the resolution reply must carry a browse stamp, got {other:?}"),
    };
    // The report must name the list the user pressed and the bound that
    // expired, as every fetch timeout's does.
    assert!(
        report.contains("opening saved song list \"Morning Drive\"")
            && report.contains("timed out after 50ms"),
        "the report must name the saved list and the bound, got {report:?}"
    );

    let _ = update(&mut player, reply);
    // The panel is no longer loading and shows the report: a user sees a
    // failed list, not a permanent spinner.
    assert!(!player.songs.loading);
    assert!(player.songs.error.is_some());
    assert!(player.songs.items.is_empty());
}

// A saved-list lookup that fails for a reason other than a deleted song — a
// transport failure here — must fail the songs list with a report naming the
// list and the cause, not open a silently shortened list: a 404 means the
// song is gone, but a network failure means the rows were never read.
#[tokio::test]
async fn a_failed_saved_list_lookup_fails_the_songs_list_instead_of_shortening_it() {
    let (mut player, _state, _stub) =
        signed_in_player_with(StubTransport::failing("library song down"));
    player.saved_playlists.push(crate::settings::SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["i.1".to_string(), "i.2".to_string()],
    });
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
    );
    let epoch = player.playlists.epoch;

    let task = update(&mut player, Message::PlaylistSelected { epoch, index: 1 });
    let reply = task_output(task, "failed saved-playlist open").await;
    let report = match &reply {
        Message::BrowseReply { reply, .. } => match reply.as_ref() {
            Message::SongsLoadFailed(report) => report.clone(),
            other => panic!("a failed resolution must fail the songs list, got {other:?}"),
        },
        other => panic!("the resolution reply must carry a browse stamp, got {other:?}"),
    };
    assert!(
        report.contains("opening saved song list \"Morning Drive\"")
            && report.contains("library song down"),
        "the report must name the saved list and the cause, got {report:?}"
    );

    let _ = update(&mut player, reply);
    assert!(!player.songs.loading);
    assert!(player.songs.error.is_some());
    assert!(player.songs.items.is_empty());
}

// The bound the production path applies is the browse fetches' one, so a
// saved list gets no looser a budget than any other browse request. Format
// the report with it to pin the seconds the shipped path states.
#[test]
fn the_saved_list_resolution_shares_the_browse_fetch_bound() {
    assert_eq!(
        handlers::save_list::SAVED_LIST_RESOLVE_TIMEOUT,
        std::time::Duration::from_secs(30)
    );
    let report = crate::ui::loading::fetch_timeout_report(
        "opening saved song list \"Morning Drive\"",
        handlers::save_list::SAVED_LIST_RESOLVE_TIMEOUT,
    );
    assert_eq!(
        report,
        "music-library fetch failed (opening saved song list \"Morning Drive\"); timed out after 30s"
    );
}
