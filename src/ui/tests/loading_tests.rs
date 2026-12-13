use super::*;
use crate::apple_music::AppleMusicError;

#[test]
fn await_or_timeout_returns_the_output_when_the_future_completes() {
    let output = futures::executor::block_on(await_or_timeout(
        "quick",
        std::time::Duration::from_secs(1),
        async { 7 },
    ));
    assert_eq!(output, 7);
}

// A task that never completes is the failure `await_or_timeout` exists to
// bound: without the timeout this test would hang forever, taking the whole
// suite with it. The panic names the awaited task, so the hang is diagnosable.
#[test]
#[should_panic(expected = "hung task did not complete within")]
fn await_or_timeout_fails_loudly_when_the_future_never_completes() {
    futures::executor::block_on(await_or_timeout(
        "hung",
        std::time::Duration::from_millis(10),
        futures::future::pending::<()>(),
    ));
}

#[tokio::test]
async fn boot_schedules_loading_the_artist_list() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service =
        AppleMusicService::with_transport(state.clone(), Box::new(StubTransport::returning("")));

    let (player, task) = boot(state, service, iced::window::Settings::default());
    assert_view(&player, CurrentView::Artists);

    // The batched task carries the artists fetch and the main window's open
    // action; the fetch's `LoadArtists` output is the first output the stream
    // yields (the open action is a window action, not an output).
    await_boot_artist_loads(task, false).await;
}

// The daemon opens no window itself, so `boot` must schedule the main
// window's open with the settings it is given and turn the open task's id into
// `WindowIdResolved`. Without this, the suite would stay green while the app
// started with no window at all.
#[tokio::test]
async fn boot_opens_the_main_window_and_resolves_its_id() {
    use futures::StreamExt;

    let state = Arc::new(Mutex::new(AppState::default()));
    let service =
        AppleMusicService::with_transport(state.clone(), Box::new(StubTransport::returning("")));
    let settings = iced::window::Settings {
        decorations: false,
        resizable: false,
        exit_on_close_request: false,
        ..Default::default()
    };

    let (_player, task) = boot(state, service, settings);
    let mut stream = iced_runtime::task::into_stream(task).expect("boot must schedule work");
    let mut opened = None;
    let mut resolved = None;
    while opened.is_none() || resolved.is_none() {
        let action = await_or_timeout("boot open window", TASK_TIMEOUT, stream.next())
            .await
            .expect("boot must open the main window and resolve its id");
        match action {
            iced_runtime::Action::Window(iced_runtime::window::Action::Open(
                id,
                window_settings,
                on_open,
            )) => {
                assert!(!window_settings.decorations);
                assert!(!window_settings.resizable);
                assert!(!window_settings.exit_on_close_request);
                let _ = on_open.send(id);
                opened = Some(id);
            }
            iced_runtime::Action::Output(Message::WindowIdResolved(Some(id))) => {
                resolved = Some(id);
            }
            _ => {}
        }
    }
    assert_eq!(resolved, opened);
}

// The startup sign-in runs on a background thread, so the first artists fetch
// can land before the session exists and answer from the sample library. The
// boot task must watch for the session and send `SessionReady` when it
// arrives, or a signed-in user keeps seeing the sample artists for the rest of
// the process. A regression that dropped that watch would exhaust the boot
// stream after the initial fetch, so [`await_boot_artist_loads`] would time
// out waiting for `SessionReady`.
#[tokio::test]
async fn boot_reloads_artists_after_the_startup_sign_in_stores_a_session() {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::new(state.clone());
    let sign_in_service = service.clone();

    let (player, task) = boot(state, service, iced::window::Settings::default());
    assert_view(&player, CurrentView::Artists);

    // Store the session from a background thread, as `init_service` does, so
    // the boot task observes a session that arrives after it started waiting.
    let sign_in = std::thread::spawn(move || {
        sign_in_service
            .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
            .expect("the stub sign-in must store its session");
    });

    // The batched task carries the initial fetch, the session wait, and the
    // main window's open action; drive until the wait's `SessionReady` lands.
    await_boot_artist_loads(task, true).await;
    sign_in.join().expect("the sign-in thread must not panic");
}

#[tokio::test]
async fn load_artists_fetches_favorite_artists_into_the_player() {
    let (mut player, _state) = test_player();

    let task = update(&mut player, Message::LoadArtists);
    drive_fetch_and_assert_loaded(
        &mut player,
        task,
        "load artists",
        |player| &mut player.artists.items,
        |artist| artist.id.as_str(),
        &["artist-1", "artist-2", "artist-3"],
    )
    .await;
}

// A failed artists fetch is a dead end: `boot` issues `LoadArtists` once and
// no navigation re-issues it, so the browse panel's Retry reaches the same
// fetch through `RetryBrowseList`. The arm must clear the stored failure
// before the re-fetch, or the view would keep showing the old error (and
// never "Loading…") while the retry is in flight. Pin the clear alongside the
// empty buffer and the loading flag.
#[test]
fn load_artists_clears_a_prior_failure_before_refetching() {
    let (mut player, _state) = test_player();
    player.artists.items = vec![sample_artist()];
    player.artists.error =
        Some("music-library fetch failed (loading favorite artists): boom".to_string());
    player.artists.loading = false;

    let _task = update(&mut player, Message::LoadArtists);

    assert!(player.artists.items.is_empty());
    assert!(player.artists.loading);
    assert!(player.artists.error.is_none());
}

// Retry on a flat list must behave exactly like reopening that list: clear
// only that list's failure and rows, mark it loading, issue its own fetch,
// and leave the current view alone. Seed each of the eight flat views with an
// error and a row, press Retry, and read that level's own buffer.
#[test]
fn retry_browse_list_refetches_the_failed_flat_list_in_place() {
    for view in [
        CurrentView::AllSongs,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::RecentlyPlayed,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        let level = format!("{view:?}");
        let (mut player, _state) = test_player();
        player.current_view = view;
        match view {
            CurrentView::AllSongs => {
                player.all_songs.items = vec![sample_song()];
                player.all_songs.error = Some("all songs failed".to_string());
            }
            CurrentView::AllAlbums => {
                player.all_albums.items = vec![sample_album()];
                player.all_albums.error = Some("all albums failed".to_string());
            }
            CurrentView::RecentlyAdded => {
                player.recently_added.items = vec![sample_album()];
                player.recently_added.error = Some("recently added failed".to_string());
            }
            CurrentView::RecentlyPlayed => {
                player.recently_played.items = vec![sample_song()];
                player.recently_played.error = Some("recently played failed".to_string());
            }
            CurrentView::Playlists => {
                player.playlists.items = vec![sample_playlist()];
                player.playlists.error = Some("playlists failed".to_string());
            }
            CurrentView::Genres => {
                player.genres.items = group_by_genre(vec![sample_song()]);
                player.genres.error = Some("genres failed".to_string());
            }
            CurrentView::Years => {
                player.years.items = group_by_year(vec![sample_song()]);
                player.years.error = Some("years failed".to_string());
            }
            CurrentView::Composers => {
                player.composers.items = group_by_composer(vec![sample_song()]);
                player.composers.error = Some("composers failed".to_string());
            }
            _ => unreachable!("{level} is not a flat list"),
        }

        let task = update(&mut player, Message::RetryBrowseList);

        assert_eq!(player.current_view, view, "{level} must stay showing");
        assert!(
            iced_runtime::task::into_stream(task).is_some(),
            "{level} Retry must issue that list's fetch"
        );
        match view {
            CurrentView::AllSongs => {
                assert!(player.all_songs.loading, "{level} must show Loading");
                assert!(player.all_songs.error.is_none());
                assert!(player.all_songs.items.is_empty());
            }
            CurrentView::AllAlbums => {
                assert!(player.all_albums.loading, "{level} must show Loading");
                assert!(player.all_albums.error.is_none());
                assert!(player.all_albums.items.is_empty());
            }
            CurrentView::RecentlyAdded => {
                assert!(player.recently_added.loading, "{level} must show Loading");
                assert!(player.recently_added.error.is_none());
                assert!(player.recently_added.items.is_empty());
            }
            CurrentView::RecentlyPlayed => {
                assert!(player.recently_played.loading, "{level} must show Loading");
                assert!(player.recently_played.error.is_none());
                assert!(player.recently_played.items.is_empty());
            }
            CurrentView::Playlists => {
                assert!(player.playlists.loading, "{level} must show Loading");
                assert!(player.playlists.error.is_none());
                assert!(player.playlists.items.is_empty());
            }
            CurrentView::Genres => {
                assert!(player.genres.loading, "{level} must show Loading");
                assert!(player.genres.error.is_none());
                assert!(player.genres.items.is_empty());
            }
            CurrentView::Years => {
                assert!(player.years.loading, "{level} must show Loading");
                assert!(player.years.error.is_none());
                assert!(player.years.items.is_empty());
            }
            CurrentView::Composers => {
                assert!(player.composers.loading, "{level} must show Loading");
                assert!(player.composers.error.is_none());
                assert!(player.composers.items.is_empty());
            }
            _ => unreachable!("{level} is not a flat list"),
        }
    }
}

// Retry retains its Artists behavior: it clears the stored failure and
// re-fetches the artists list without changing the current view.
#[test]
fn retry_browse_list_clears_a_failed_artists_fetch() {
    let (mut player, _state) = test_player();
    player.artists.items = vec![sample_artist()];
    player.artists.error =
        Some("music-library fetch failed (loading favorite artists): boom".to_string());
    player.artists.loading = false;

    let task = update(&mut player, Message::RetryBrowseList);

    assert_eq!(player.current_view, CurrentView::Artists);
    assert!(player.artists.items.is_empty());
    assert!(player.artists.loading);
    assert!(player.artists.error.is_none());
    assert!(iced_runtime::task::into_stream(task).is_some());
}

// Albums and Songs are fetched through a parent row, so their failures
// recover by Back and reopening and Retry must leave both buffers untouched.
#[test]
fn retry_browse_list_is_a_noop_on_an_album_or_song_list() {
    for view in [CurrentView::Albums, CurrentView::Songs] {
        let level = format!("{view:?}");
        let (mut player, _state) = test_player();
        player.current_view = view;
        player.albums.items = vec![sample_album()];
        player.albums.error = Some("albums failed".to_string());
        player.songs.items = vec![sample_song()];
        player.songs.error = Some("songs failed".to_string());

        let task = update(&mut player, Message::RetryBrowseList);

        assert_eq!(player.current_view, view, "{level} must stay showing");
        assert_eq!(player.albums.items.len(), 1, "{level} must keep albums");
        assert_eq!(
            player.albums.error.as_deref(),
            Some("albums failed"),
            "{level} must keep the albums error"
        );
        assert_eq!(player.songs.items.len(), 1, "{level} must keep songs");
        assert_eq!(
            player.songs.error.as_deref(),
            Some("songs failed"),
            "{level} must keep the songs error"
        );
        assert_no_task(task);
    }
}

// `fetch_into` schedules the fetch as an iced `Task`; the arm itself only
// builds it, so the real behavior lives in the returned task. Drive that
// task to completion and assert the mapped `*Loaded` message, as the
// load-path arms would produce it.
#[tokio::test]
async fn fetch_into_schedules_fetch_and_maps_result_to_loaded_message() {
    let (player, _state) = test_player();

    let generation = test_generation();
    let task = fetch_into(
        &player.apple_music_service,
        "loading favorite artists".to_string(),
        generation,
        std::time::Duration::from_secs(1),
        |service| async move { service.get_favorite_artists().await },
        Message::ArtistsLoaded,
        Message::ArtistsLoadFailed,
    );
    drive_task(task, "fetch", |message| {
        assert!(matches!(
            browse_reply(message),
            Message::ArtistsLoaded(artists) if !artists.is_empty()
        ));
    })
    .await;
}

// The success path above proves `fetch_into` delivers a `*Loaded` message
// for a successful fetch; this pins the error path — a fetch that returns
// `Err` must yield the matching `*LoadFailed` message carrying the formatted
// report (which names the failed query and includes the backend's cause),
// not a `*Loaded` message with an empty list that the panel would misread as
// an empty library. `fetch_failure_report` is tested in the reports test
// modules, but no test drives a failing fetch *through* `fetch_into` — the real
// service always succeeds, so the error path is reachable only by injecting a
// failing fetch closure, which is exactly what this does. A regression that
// swallowed the error would leave the browse panel claiming the library is
// empty, and only this test would catch it.
#[tokio::test]
async fn fetch_into_maps_a_failed_fetch_to_a_load_failed_message() {
    let (player, _state) = test_player();

    let generation = test_generation();
    let task = fetch_into(
        &player.apple_music_service,
        "loading albums for artist \"artist-1\"".to_string(),
        generation,
        std::time::Duration::from_secs(1),
        |_service| async { Err::<Vec<Album>, AppleMusicError>(AppleMusicError::new("boom")) },
        Message::AlbumsLoaded,
        Message::AlbumsLoadFailed,
    );
    drive_task(task, "failed fetch", |message| {
        assert!(matches!(
            browse_reply(message),
            Message::AlbumsLoadFailed(report)
                if report
                    == "music-library fetch failed (loading albums for artist \"artist-1\"): boom"
        ));
    })
    .await;
}

// A fetch that never answers is the failure `with_timeout` exists to bound:
// without it the browse panel stays on "Loading…" forever, because `loading`
// only clears when the reply lands. The real service always answers, so the
// hang is reachable only by injecting a pending fetch closure; the short
// timeout keeps the test fast. A timeout is reported through the `*LoadFailed`
// path, exactly like a returned error, so the panel names the failed fetch
// (and, for the top-level artists fetch, offers the Retry button) instead of
// misreading the hang as an empty library.
#[tokio::test]
async fn fetch_into_maps_a_hanging_fetch_to_a_failed_message() {
    let (player, _state) = test_player();

    let generation = test_generation();
    let task = fetch_into(
        &player.apple_music_service,
        "loading favorite artists".to_string(),
        generation,
        std::time::Duration::from_millis(50),
        |_service| std::future::pending::<Result<Vec<Artist>, AppleMusicError>>(),
        Message::ArtistsLoaded,
        Message::ArtistsLoadFailed,
    );
    drive_task(task, "hanging fetch", |message| {
        assert!(matches!(
            browse_reply(message),
            Message::ArtistsLoadFailed(report)
                if report
                    == "music-library fetch failed (loading favorite artists); timed out after 50ms"
        ));
    })
    .await;
}

// The play path has the same unbounded-wait failure as the browse path: a
// backend that never answers leaves the play's task pending forever, so its
// `TrackPlayed` completion never fires and `update`'s title-index prune never
// runs. `play_into` bounds the play with its `timeout`; the real service
// always answers, so the hang is reachable only by injecting a pending play
// closure. The short timeout keeps the test fast, and the completion must
// still arrive.
#[tokio::test]
async fn play_into_maps_a_hanging_play_to_a_completed_message() {
    let (player, _state) = test_player();
    let generation = test_generation();
    let expected = generation.issued();

    let task = play_into(
        &player.apple_music_service,
        "song-1".to_string(),
        generation,
        std::time::Duration::from_millis(50),
        |_service, _id, _generation| std::future::pending::<Result<(), String>>(),
        |_err| {},
    );
    assert_track_played(task, expected, false).await;
}

// The play path's error is handed to `play_into`'s injected reporter; the real
// service rejects only a blank id, which the `update`-level test covers, so
// this injects a failing play closure and pins that the reporter sees the
// error while the completion still arrives. A swallowed error would leave a
// rejected play looking like it worked.
#[tokio::test]
async fn play_into_reports_a_failed_play_and_still_completes() {
    let (player, _state) = test_player();
    let generation = test_generation();
    let expected = generation.issued();
    let (reported, received) = std::sync::mpsc::channel();

    let task = play_into(
        &player.apple_music_service,
        "song-1".to_string(),
        generation,
        std::time::Duration::from_secs(1),
        |_service, _id, _generation| async { Err::<(), String>("boom".to_string()) },
        move |err| {
            let _ = reported.send(err.clone());
        },
    );
    assert_track_played(task, expected, false).await;

    assert_eq!(received.try_recv().ok().as_deref(), Some("boom"));
}
