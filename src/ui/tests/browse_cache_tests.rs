//! The offline browse cache's UI wiring: a successful `*Loaded` fetch writes
//! its level's rows beside the settings file, and a `*LoadFailed` fetch
//! serves those rows with the cached-library note instead of the report —
//! unless the cache holds nothing usable, which leaves the report unchanged.
//! The file format, path derivation, and corrupt-file fallback are pinned in
//! `src/settings/cache/tests.rs`; these tests pin the handlers around them.

use crate::settings::cache::{self, BrowseCache, CACHED_LIBRARY_NOTE};
use crate::ui::loading::AUTH_RECOVERY_HINT;
use std::path::Path;

use super::*;
use support::test_player;

// A unique private scratch directory the cache can be pointed at, removed by
// the caller after its test.
use crate::test_support::scratch_dir as scratch_root;

fn player_cached_at(root: &Path) -> WinampPlayer {
    let (mut player, _state) = test_player();
    player.browse_cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    player
}

// A successful artists fetch writes its rows beside the settings file; a
// later failed fetch serves them with the note appended, so a dead network
// still shows the library's shape — never mistaken for live rows.
#[test]
fn a_loaded_artists_fetch_writes_the_cache_and_a_later_failure_serves_it() {
    let root = scratch_root("serve");
    let mut player = player_cached_at(&root);

    let mut artist = sample_artist();
    artist.album_count = 2;
    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist]));
    player.browse_cache.flush();
    assert!(
        root.join(cache::CACHE_FILE_NAME).exists(),
        "the loaded fetch wrote the cache file"
    );

    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));

    // The rows come back through the artists store path (album counts are
    // derived display data the file skips, so they read back zeroed and the
    // labels are recomposed from that), and the note marks them stale.
    assert_eq!(
        player
            .artists
            .items
            .iter()
            .map(|artist| artist.id.as_str())
            .collect::<Vec<_>>(),
        ["artist-1"]
    );
    assert_eq!(player.artists.note.as_deref(), Some(CACHED_LIBRARY_NOTE));
    assert!(!player.artists.loading);
    assert!(
        player.artists.error.is_none(),
        "a served cache is not a failure: the report does not replace the rows"
    );
}

// Signing out drops the previous account's cached rows too. A signed-out
// fetch that fails (the catalog search is the deterministic one, because it
// has no sample fallback) must report the missing sign-in instead of serving
// the account that just signed out; without the sign-out clear,
// `fail_serving_cache` finds A's last songs level and shows it.
#[tokio::test]
async fn signing_out_drops_the_previous_accounts_cached_rows() {
    let root = scratch_root("sign-out");
    let mut player = player_cached_at(&root);
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.browse_cache.flush();
    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Song>(cache::LEVEL_SONGS)
            .map(|rows| rows.len()),
        Some(3),
        "the signed-in songs fetch wrote the cache"
    );

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(&mut player, Message::SignOut);
    player.browse_cache.flush();
    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Song>(cache::LEVEL_SONGS),
        None,
        "a sign-out must drop the previous account's cached rows"
    );

    // A catalog search needs a session, so it fails while signed out. Its
    // failure must keep the sign-in report and no rows, not A's cached songs.
    let _ = update(&mut player, Message::SearchChanged("hit".to_string()));
    let task = update(&mut player, Message::CatalogSearchSubmitted);
    let message = task_output(task, "catalog search after a sign-out").await;
    let _ = update(&mut player, message);
    assert!(
        player.songs.items.is_empty(),
        "a signed-out search must not serve the signed-in account's cached songs"
    );
    assert!(
        player
            .songs
            .error
            .as_deref()
            .is_some_and(|report| report.contains("catalog search needs an Apple Music sign-in")),
        "the signed-out search must report the sign-in need, got {:?}",
        player.songs.error
    );
}

// A sign-in flow (the panel's `Sign in`/`Sign in again`, offered after a
// sign-out, after a failed launch sign-in, or to replace a stale session)
// drops the previous account's cached rows, so a fetch that fails after
// signing in as another account cannot serve them. The clear publishes an
// empty file rather than removing it, so another player's earlier snapshot is
// invalidated by the changed stamp.
#[test]
fn a_sign_in_flow_drops_the_previous_accounts_cached_rows() {
    let root = scratch_root("sign-in");
    let mut player = player_cached_at(&root);

    let _ = update(&mut player, Message::ArtistsLoaded(vec![sample_artist()]));
    player.browse_cache.flush();
    assert!(
        root.join(cache::CACHE_FILE_NAME).exists(),
        "the loaded fetch wrote the cache file"
    );

    let _ = update(&mut player, Message::SignInAgain);
    player.browse_cache.flush();

    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Artist>(cache::LEVEL_ARTISTS),
        None,
        "the sign-in flow drops the cached rows"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(cache::CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the cache file is empty too"
    );
}

// The remote `clear-cache` command empties the offline browse cache without
// signing out: the same queued clear a sign-in flow runs, so a failed fetch
// afterwards reports the failure instead of serving the stale rows, and the
// file beside the settings becomes the empty cache document.
#[test]
fn remote_clear_cache_drops_the_cached_rows_and_a_later_failure_serves_nothing() {
    let root = scratch_root("clear-cache");
    let mut player = player_cached_at(&root);

    let _ = update(&mut player, Message::ArtistsLoaded(vec![sample_artist()]));
    player.browse_cache.flush();
    assert!(
        root.join(cache::CACHE_FILE_NAME).exists(),
        "the loaded fetch wrote the cache file"
    );

    let _ = update(&mut player, Message::ClearCache);
    player.browse_cache.flush();

    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Artist>(cache::LEVEL_ARTISTS),
        None,
        "the remote clear drops the cached rows"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(cache::CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the cache file is empty too"
    );

    // A failed fetch after the clear reports the failure: no served rows and
    // no cached-library note.
    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));
    assert!(player.artists.items.is_empty());
    assert_eq!(player.artists.error.as_deref(), Some("boom"));
    assert_eq!(player.artists.note, None);
}

// With no settings path resolved the cache is disabled: the remote clear is
// still accepted — the running player answers ok like every other action —
// and changes nothing, because `BrowseCache::clear` returns early on a `None`
// path.
#[test]
fn remote_clear_cache_without_a_settings_path_changes_nothing() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ClearCache);
    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Artist>(cache::LEVEL_ARTISTS),
        None,
        "a disabled cache holds no rows before or after the clear"
    );
    assert!(player.artists.items.is_empty());
    assert_eq!(player.artists.error, None);
    assert_eq!(player.artists.note, None);
}

const CLEAR_COVER_URL: &str = "https://example.test/clear-cover.jpg";

/// A minimal valid PNG the artwork dimension guard accepts, so the re-fetch
/// after the clear decodes through the real fetch body's guard.
fn cover_png() -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(&13_u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&300_u32.to_be_bytes());
    bytes.extend_from_slice(&300_u32.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    bytes
}

// The remote clear-cache's full job, through the handler's `clear_cache_with`
// seam — the process-wide `artwork::disk::global()` store's first wiring
// wins, so a test cannot point it at a scratch directory: the browse rows,
// the cover-art disk file, and the in-memory cover cache clear together. The
// disk file is gone, the browse file is the empty document, the in-memory
// cache answers None, and the open panel's post-update rebuild draws no
// artwork container; the next File info open schedules the fetch again, the
// fetch body runs a new download against the cleared disk store, and the
// settled cover draws again.
#[test]
fn clear_cache_empties_all_three_caches_and_the_next_open_redraws_the_cover() {
    let root = scratch_root("clear-cache-artwork");
    let (mut player, state) = test_player();
    player.browse_cache = BrowseCache::beside_settings(Some(&root.join("settings.ini")));
    let disk = crate::artwork::disk::ArtworkDisk::beside_settings(Some(&root.join("settings.ini")));
    let artwork_file = root.join(crate::artwork::disk::CACHE_FILE_NAME);

    // The browse rows the clear must drop, and the covers both tiers hold.
    let _ = update(&mut player, Message::ArtistsLoaded(vec![sample_artist()]));
    player.browse_cache.flush();
    assert!(
        root.join(cache::CACHE_FILE_NAME).exists(),
        "the loaded fetch wrote the cache file"
    );
    disk.store(CLEAR_COVER_URL, &cover_png());
    assert!(
        artwork_file.exists(),
        "the disk cache holds the track's cover"
    );
    seed_current_title(&mut player, &state, "Playing");
    player.known_tracks.get_mut("song-1").unwrap().artwork_url = Some(CLEAR_COVER_URL.to_string());
    player.artwork.record(
        CLEAR_COVER_URL.to_string(),
        Some(iced::widget::image::Handle::from_bytes(vec![1; 4])),
    );
    player.file_info_visible = true;
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_some(),
        "the open panel must draw the cached cover before the clear"
    );

    super::handlers::browse::clear_cache::clear_cache_with(&mut player, &disk);
    player.browse_cache.flush();

    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Artist>(cache::LEVEL_ARTISTS),
        None,
        "the clear drops the cached rows"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(cache::CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the browse cache file is the empty document"
    );
    assert!(
        !artwork_file.exists(),
        "the clear must remove the cover-art disk cache file"
    );
    assert_eq!(
        player.artwork.get(CLEAR_COVER_URL),
        None,
        "the in-memory cover cache must answer None after the clear"
    );
    assert_eq!(
        player.file_info_artwork(),
        None,
        "the open panel's track must no longer resolve a cover"
    );
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_none(),
        "the view rebuilt from the emptied cache must drop the artwork container"
    );

    // The next File info open runs the fetch again: the close, then the
    // reopen schedules it, because the cleared URL is claimable once more.
    let _ = update(&mut player, Message::ToggleFileInfo);
    let task = update(&mut player, Message::ToggleFileInfo);
    assert!(
        iced_runtime::task::into_stream(task).is_some(),
        "the reopen must schedule the cover fetch again"
    );

    // The fetch body against the cleared disk store: a miss downloads — the
    // counter proves a new one ran — and the settled cover draws again.
    let mut downloads = 0usize;
    let handle = crate::artwork::fetch_with(CLEAR_COVER_URL, &disk, |_| {
        downloads += 1;
        Ok(cover_png())
    })
    .expect("the re-fetch must decode the downloaded cover");
    assert_eq!(downloads, 1, "the re-fetch must run a new download");
    let _ = super::handlers::file_info::artwork_loaded(
        &mut player,
        CLEAR_COVER_URL.to_string(),
        Ok(handle.clone()),
    );
    assert_eq!(player.file_info_artwork(), Some(handle));
    assert!(
        captured_root_view_container(&player, views::ARTWORK_ID).is_some(),
        "the re-fetched cover must draw again"
    );
}

// With no settings path resolved the artwork clear is a silent no-op beside
// the browse cache's: the disabled disk store has no file to remove and
// creates none, the in-memory cache still clears, and nothing panics.
#[test]
fn clear_cache_without_a_settings_path_leaves_the_artwork_clear_silent() {
    let (mut player, _state) = test_player();
    let disk = crate::artwork::disk::ArtworkDisk::beside_settings(None);
    player.artwork.record(
        CLEAR_COVER_URL.to_string(),
        Some(iced::widget::image::Handle::from_bytes(vec![2; 4])),
    );
    super::handlers::browse::clear_cache::clear_cache_with(&mut player, &disk);
    assert_eq!(
        player.artwork.get(CLEAR_COVER_URL),
        None,
        "the in-memory cover cache clears like any other"
    );
    assert_eq!(
        disk.get(CLEAR_COVER_URL),
        None,
        "the disabled disk store holds nothing before or after"
    );
}

// A fetch that lands while the browser flow is waiting still belongs to the
// account that was signed in when it started, because the fresh session is
// only stored when the flow finishes. Its rows therefore write the cache
// after the press cleared it, and a fetch that fails after the new account
// signs in would serve them as that account's library. The successful reply
// must drop them before its refetch, not leave them for the next failure;
// the clear publishes an empty file rather than removing it.
#[test]
fn a_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_rows_cached() {
    let root = scratch_root("sign-in-mid-flow");
    let mut player = player_cached_at(&root);

    let _ = update(&mut player, Message::SignInAgain);
    // The old session is still stored while the flow waits, so a browse reply
    // can still arrive and write its rows after the press-time clear.
    let _ = update(&mut player, Message::ArtistsLoaded(vec![sample_artist()]));
    player.browse_cache.flush();
    assert!(
        root.join(cache::CACHE_FILE_NAME).exists(),
        "the during-flow reply repopulated the cache"
    );

    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));
    player.browse_cache.flush();

    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Artist>(cache::LEVEL_ARTISTS),
        None,
        "the successful flow drops rows the previous account wrote while it waited"
    );
    assert_eq!(
        std::fs::read_to_string(root.join(cache::CACHE_FILE_NAME)).unwrap(),
        "{}",
        "the cache file is empty too"
    );
}

// The late half of the same gap: a fetch that started under the old account
// can be mapped to a reply before the flow stores the new session and still be
// pending when the successful reply runs. The panel's refetch names only the
// artists list and the showing flat list, so an Albums reply is still current
// by its per-list generation after the sign-in finishes. Without binding the
// reply to the session it was issued under, it stores the old account's rows
// and writes them back to the cache the finished flow just cleared.
#[test]
fn a_browse_reply_that_started_before_a_re_sign_in_cannot_write_its_rows_after_it_finishes() {
    let root = scratch_root("sign-in-after-finish");
    let mut player = player_cached_at(&root);

    // Issue an Albums fetch under the old session and drive it to a stamped
    // reply while its list generation is still current. The sample library
    // supplies the rows because no session is stored yet.
    let generation = player.albums.begin_fetch();
    let task = fetch_into(
        &player.apple_music_service,
        "loading albums for artist \"artist-1\"".to_string(),
        generation,
        std::time::Duration::from_secs(1),
        |service| async move { service.get_albums_by_artist("artist-1").await },
        Message::AlbumsLoaded,
        Message::AlbumsLoadFailed,
    );
    let reply = futures::executor::block_on(task_output(task, "albums fetch before sign-in"));
    assert!(
        matches!(
            &reply,
            Message::BrowseReply { reply, .. }
                if matches!(reply.as_ref(), Message::AlbumsLoaded(albums) if !albums.is_empty())
        ),
        "the driven fetch must produce a stamped non-empty albums reply, got {reply:?}"
    );

    // The press clears the cache, the flow stores account B, and its success
    // refetches Artists and the showing flat list — not Albums.
    let _ = update(&mut player, Message::SignInAgain);
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));
    player.browse_cache.flush();

    // The old account's Albums reply lands after the flow finished. It must
    // neither show its rows nor put them back in the cache.
    let _ = update(&mut player, reply);
    assert!(
        player.albums.items.is_empty(),
        "a reply issued before the re-sign-in stored the old account's rows"
    );
    assert_eq!(
        player
            .browse_cache
            .read_level::<crate::library::Album>(cache::LEVEL_ALBUMS),
        None,
        "a reply issued before the re-sign-in wrote the old account's rows back to the cache"
    );
}

// Without a cache (none written, disabled, or a corrupt file) the failure
// report is unchanged: empty buffer, report stored, no note.
#[test]
fn a_failure_without_usable_cache_keeps_the_report() {
    // Disabled entirely (the pre-cache behavior every other test still runs
    // through `test_player`).
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));
    assert!(player.artists.items.is_empty());
    assert_eq!(player.artists.error.as_deref(), Some("boom"));
    assert_eq!(player.artists.note, None);

    // An empty cached level counts as no cache: an empty fetch is written,
    // and the failure still reads as the report, not as an empty library.
    let root = scratch_root("empty");
    let mut player = player_cached_at(&root);
    let _ = update(&mut player, Message::ArtistsLoaded(Vec::new()));
    player.browse_cache.flush();
    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));
    assert!(player.artists.items.is_empty());
    assert_eq!(player.artists.error.as_deref(), Some("boom"));
    assert_eq!(player.artists.note, None);

    // A corrupt cache file falls back to the report too.
    let root = scratch_root("corrupt");
    std::fs::write(root.join(cache::CACHE_FILE_NAME), "not json").unwrap();
    let mut player = player_cached_at(&root);
    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));
    assert!(player.artists.items.is_empty());
    assert_eq!(player.artists.error.as_deref(), Some("boom"));
    assert_eq!(player.artists.note, None);
}

// A successful load after a cached serve drops the note with the rows, so a
// refreshed live list does not keep the stale marker.
#[test]
fn a_successful_load_after_a_cached_serve_clears_the_note() {
    let root = scratch_root("clear");
    let mut player = player_cached_at(&root);
    let _ = update(&mut player, Message::ArtistsLoaded(vec![sample_artist()]));
    player.browse_cache.flush();
    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));
    assert_eq!(player.artists.note.as_deref(), Some(CACHED_LIBRARY_NOTE));

    let _ = update(&mut player, Message::ArtistsLoaded(vec![sample_artist()]));
    player.browse_cache.flush();
    assert_eq!(player.artists.note, None);
    assert_eq!(player.artists.error, None);
}

// The playlists cache holds the library's own playlists alone: the saved
// sentinel rows the success handler appends are not cached rows, so a cached
// serve after a failure shows only the library's rows with the note.
#[test]
fn a_cached_playlists_serve_carries_no_saved_sentinel_rows() {
    let root = scratch_root("playlists");
    let mut player = player_cached_at(&root);
    player
        .saved_playlists
        .push(saved_playlist("My list", &["song-1"]));

    load_sample_playlists(&mut player);
    player.browse_cache.flush();
    assert_eq!(
        player.playlists.items.len(),
        2,
        "the live load appends the saved sentinel row"
    );

    let _ = update(
        &mut player,
        Message::PlaylistsLoadFailed("boom".to_string()),
    );
    assert_eq!(
        player.playlists.items,
        vec![sample_playlist()],
        "the cached serve stores the library's rows alone"
    );
    assert_eq!(player.playlists.note.as_deref(), Some(CACHED_LIBRARY_NOTE));
}

// The note reaches the screen through the list's footer, appended to its
// count summary, so a cached list reads as stale at a glance.
#[test]
fn a_cached_serve_appends_the_note_to_the_list_footer() {
    let root = scratch_root("footer");
    let mut player = player_cached_at(&root);
    let mut artist = sample_artist();
    artist.album_count = 2;
    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist]));
    player.browse_cache.flush();
    let _ = update(&mut player, Message::ArtistsLoadFailed("boom".to_string()));
    player.current_view = crate::ui::CurrentView::Artists;

    let capture = support::captured_root_view_text_bounds(&player);
    assert!(
        capture
            .texts()
            .any(|text| text == format!("1 artist ({CACHED_LIBRARY_NOTE})")),
        "the cached-library note is missing from the laid-out footer: {:?}",
        capture.fragments()
    );
}

// An auth-kind failure is the one browse failure the panel can fix in place,
// so a cached serve must not hide it: the rows still serve with the note, and
// the report stays on the list so the root view draws the `Sign in again`
// button above the cached rows instead of leaving the stale token with no way
// out.
#[test]
fn a_cached_serve_keeps_an_auth_failure_report_and_offers_sign_in_again() {
    let root = scratch_root("cached-auth");
    let mut player = player_cached_at(&root);
    let mut artist = sample_artist();
    artist.album_count = 2;
    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist]));
    player.browse_cache.flush();

    let report = format!(
        "music-library fetch failed (loading favorite artists): HTTP 401 Unauthorized\
         {AUTH_RECOVERY_HINT}"
    );
    let _ = update(&mut player, Message::ArtistsLoadFailed(report.clone()));

    assert_eq!(player.artists.items.len(), 1, "the cached rows still serve");
    assert_eq!(player.artists.note.as_deref(), Some(CACHED_LIBRARY_NOTE));
    assert_eq!(
        player.artists.error.as_deref(),
        Some(report.as_str()),
        "the auth recovery report must survive the cached serve"
    );

    player.current_view = crate::ui::CurrentView::Artists;
    let capture = support::captured_root_view_text_bounds(&player);
    assert!(
        capture.texts().any(|text| text == "Sign in again"),
        "the cached rows must still offer Sign in again: {:?}",
        capture.fragments()
    );
}

// The failure handlers and their level keys are eleven copy-paste pairs: a
// swapped key (say, the albums failure serving the songs cache) compiles and
// serves the wrong rows. Loading every level with distinguishable rows and
// failing every level in turn pins each handler to its own cache.
#[test]
fn each_failure_level_serves_its_own_cached_rows() {
    let root = scratch_root("pairs");
    let mut player = player_cached_at(&root);

    let artist = {
        let mut artist = sample_artist();
        artist.name = "Cached artist".to_string();
        artist
    };
    let album = |title: &str| {
        let mut album = sample_album();
        album.title = title.to_string();
        album
    };
    let song = |title: &str| {
        let mut song = sample_song();
        song.title = title.to_string();
        song
    };
    let playlist = |name: &str| Playlist {
        id: format!("playlist-{name}"),
        name: name.to_string(),
        song_count: None,
    };
    let group = |name: &str| crate::ui::song_groups::SongGroup {
        name: name.to_string(),
        songs: vec![song("group song")],
    };

    let _ = update(&mut player, Message::ArtistsLoaded(vec![artist]));
    let _ = update(
        &mut player,
        Message::AlbumsLoaded(vec![album("cached albums")]),
    );
    let _ = update(
        &mut player,
        Message::SongsLoaded(vec![song("cached songs")]),
    );
    let _ = update(
        &mut player,
        Message::AllSongsLoaded(vec![song("cached all songs")]),
    );
    let _ = update(
        &mut player,
        Message::AllAlbumsLoaded(vec![album("cached all albums")]),
    );
    let _ = update(
        &mut player,
        Message::RecentlyAddedLoaded(vec![album("cached recently added")]),
    );
    let _ = update(
        &mut player,
        Message::RecentlyPlayedLoaded(vec![song("cached recently played")]),
    );
    let _ = update(
        &mut player,
        Message::PlaylistsLoaded(vec![playlist("cached playlists")]),
    );
    let _ = update(
        &mut player,
        Message::GenresLoaded(vec![group("cached genres")]),
    );
    let _ = update(
        &mut player,
        Message::YearsLoaded(vec![group("cached years")]),
    );
    let _ = update(
        &mut player,
        Message::ComposersLoaded(vec![group("cached composers")]),
    );
    player.browse_cache.flush();

    for message in [
        Message::ArtistsLoadFailed("a".to_string()),
        Message::AlbumsLoadFailed("a".to_string()),
        Message::SongsLoadFailed("a".to_string()),
        Message::AllSongsLoadFailed("a".to_string()),
        Message::AllAlbumsLoadFailed("a".to_string()),
        Message::RecentlyAddedLoadFailed("a".to_string()),
        Message::RecentlyPlayedLoadFailed("a".to_string()),
        Message::PlaylistsLoadFailed("a".to_string()),
        Message::GenresLoadFailed("a".to_string()),
        Message::YearsLoadFailed("a".to_string()),
        Message::ComposersLoadFailed("a".to_string()),
    ] {
        let _ = update(&mut player, message);
    }

    assert_eq!(
        player
            .artists
            .items
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>(),
        ["Cached artist"]
    );
    assert_eq!(
        player
            .albums
            .items
            .iter()
            .map(|a| a.title.as_str())
            .collect::<Vec<_>>(),
        ["cached albums"]
    );
    assert_eq!(
        player
            .songs
            .items
            .iter()
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>(),
        ["cached songs"]
    );
    assert_eq!(
        player
            .all_songs
            .items
            .iter()
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>(),
        ["cached all songs"]
    );
    assert_eq!(
        player
            .all_albums
            .items
            .iter()
            .map(|a| a.title.as_str())
            .collect::<Vec<_>>(),
        ["cached all albums"]
    );
    assert_eq!(
        player
            .recently_added
            .items
            .iter()
            .map(|a| a.title.as_str())
            .collect::<Vec<_>>(),
        ["cached recently added"]
    );
    assert_eq!(
        player
            .recently_played
            .items
            .iter()
            .map(|s| s.title.as_str())
            .collect::<Vec<_>>(),
        ["cached recently played"]
    );
    assert_eq!(
        player
            .playlists
            .items
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["cached playlists"]
    );
    assert_eq!(
        player
            .genres
            .items
            .iter()
            .map(|g| g.name.clone())
            .collect::<Vec<_>>(),
        ["cached genres"]
    );
    assert_eq!(
        player
            .years
            .items
            .iter()
            .map(|g| g.name.clone())
            .collect::<Vec<_>>(),
        ["cached years"]
    );
    assert_eq!(
        player
            .composers
            .items
            .iter()
            .map(|g| g.name.clone())
            .collect::<Vec<_>>(),
        ["cached composers"]
    );
}
