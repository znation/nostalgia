//! Request-generation stale-reply tests: a browse or play reply that outlives
//! the request that issued it is dropped — on the executor thread, at the
//! UI-thread store, or by the playback counter — so it cannot overwrite a newer
//! list or track.

use super::*;

// A browse reply can complete out of order: the user picks artist-1, then
// artist-2, and artist-1's slower fetch lands last. Storing that reply would
// replace artist-2's albums with artist-1's, showing the wrong artist's list.
// The per-list request generation rejects the superseded reply. This test
// holds the first task and drives it after the second has landed, which is
// the completion order a slow backend produces.
#[tokio::test]
async fn a_slow_stale_browse_reply_does_not_overwrite_the_newer_list() {
    let (mut player, _state) = test_player();
    player.artists.items = sample_library().artists.clone();

    // Issue two album fetches: artist-1 (index 0), then artist-2 (index 1).
    // The artists list is not replaced, so both presses carry epoch 0.
    let first = update(&mut player, Message::ArtistSelected { epoch: 0, index: 0 });
    let second = update(&mut player, Message::ArtistSelected { epoch: 0, index: 1 });

    // The newer request's reply lands first; the older one, landing late,
    // must be dropped and leave artist-2's albums in place.
    assert_stale_album_reply_is_dropped(&mut player, second, first, &["album-3"]).await;
}

// The stale-reply test above pins a superseded *success*; this pins the
// failure case. `fetch_into` checks the request generation before it matches
// the result, so a slow backend error is dropped exactly like a slow success:
// without that placement, a stale failure would run `BrowseList::fail` and
// wipe the newer artist's albums and record its error against them, so the
// panel would show the wrong artist's failure. Drive the failing request's
// task after the newer one has landed.
#[tokio::test]
async fn a_slow_stale_browse_failure_does_not_overwrite_the_newer_list_or_error() {
    let (mut player, _state) = test_player();
    // Index 0 is an artist whose blank id the service seam rejects, so its
    // fetch fails; index 1 is a real artist whose fetch succeeds.
    player.artists.items = vec![
        Artist {
            id: String::new(),
            name: "Blank".to_string(),
            album_count: 0,
        },
        sample_artist(),
    ];

    // Issue two album fetches: the failing artist-0, then the valid artist-1.
    // The artists list is not replaced, so both presses carry epoch 0.
    let first = update(&mut player, Message::ArtistSelected { epoch: 0, index: 0 });
    let second = update(&mut player, Message::ArtistSelected { epoch: 0, index: 1 });

    // The newer, successful reply lands first; the older request's failure
    // must be dropped rather than wiping the newer list and recording its
    // error against it.
    assert_stale_album_reply_is_dropped(&mut player, second, first, &["album-1", "album-2"]).await;
}

// The stale-reply tests above hold a reply in its task until after a newer
// request has landed, so `fetch_into`'s generation check on iced's executor
// thread already sees the reply as stale. This covers the narrower window
// that check cannot: the mapper runs while the reply is still current, and a
// newer request is issued on the UI thread before `update` processes the
// stamped reply. Re-checking the generation at store time must drop it, or the
// cleared list is repopulated with the superseded reply and the panel shows
// the previous level's rows.
#[tokio::test]
async fn a_reply_superseded_between_the_mapper_and_update_is_not_stored() {
    let (mut player, _state) = test_player();

    // Issue the first artists fetch and drive it to completion while it is
    // still current, so the mapper stamps its reply as current.
    let generation = player.artists.begin_fetch();
    let task = fetch_into(
        &player.apple_music_service,
        "loading favorite artists".to_string(),
        generation,
        std::time::Duration::from_secs(1),
        |service| async move { service.get_favorite_artists().await },
        Message::ArtistsLoaded,
        Message::ArtistsLoadFailed,
    );
    let reply = task_output(task, "first artists fetch").await;

    // A newer request for the same list is issued before `update` processes
    // the reply.
    let _ = update(&mut player, Message::LoadArtists);

    // The reply the newer request superseded must not be stored: the list
    // stays cleared and loading for the newer fetch.
    let _ = update(&mut player, reply);
    assert!(player.artists.items.is_empty());
    assert!(player.artists.loading);
}

// The songs twin of `a_reply_superseded_between_the_mapper_and_update_is_not_stored`.
// The songs browse level had no superseded-reply test at all, and
// `BrowseReply`'s UI-thread re-check names the songs list in its own match
// arm: without that arm a reply from the album the user browsed away from
// would repopulate the cleared songs buffer with the previous album's songs.
// Issue the first songs fetch and drive it to completion while it is still
// current, issue a newer songs request before `update` processes the reply,
// and assert the stamped reply is dropped.
#[tokio::test]
async fn a_stale_songs_reply_superseded_before_update_is_not_stored() {
    let (mut player, _state) = test_player();
    // Clear the songs buffer and mark it loading, as `AlbumSelected` does
    // before issuing a fetch, so the dropped reply's effect on `loading` is
    // observable below.
    player.songs.clear();

    // Issue the first songs fetch and drive it to completion while it is
    // still current, so the mapper stamps its reply as current rather than
    // dropping it as `Ignored` before it reaches the `BrowseReply` arm.
    let generation = player.songs.begin_fetch();
    let task = fetch_into(
        &player.apple_music_service,
        "loading songs from album \"album-1\"".to_string(),
        generation,
        std::time::Duration::from_secs(1),
        |service| async move { service.get_songs_from_album("album-1").await },
        Message::SongsLoaded,
        Message::SongsLoadFailed,
    );
    let reply = task_output(task, "first songs fetch").await;
    assert!(
        matches!(&reply, Message::BrowseReply { reply, .. } if matches!(reply.as_ref(), Message::SongsLoaded(_))),
        "the driven fetch must produce a stamped songs reply, got {reply:?}"
    );

    // A newer songs request is issued before `update` processes the reply.
    let _ = player.songs.begin_fetch();

    // The reply the newer request superseded must not be stored: the songs
    // buffer stays empty and loading for the newer fetch.
    let _ = update(&mut player, reply);
    assert!(player.songs.items.is_empty());
    assert!(player.songs.loading);
}

// The albums twin of `a_stale_songs_reply_superseded_before_update_is_not_stored`.
// `BrowseReply`'s UI-thread re-check names the albums list in its own match
// arm: without that arm a reply from the artist the user browsed away from
// would repopulate the cleared albums buffer with the previous artist's
// albums. Issue the first albums fetch and drive it to completion while it is
// still current, issue a newer albums request before `update` processes the
// reply, and assert the stamped reply is dropped.
#[tokio::test]
async fn a_stale_albums_reply_superseded_before_update_is_not_stored() {
    let (mut player, _state) = test_player();
    // Clear the albums buffer and mark it loading, as `ArtistSelected` does
    // before issuing a fetch, so the dropped reply's effect on `loading` is
    // observable below.
    player.albums.clear();

    // Issue the first albums fetch and drive it to completion while it is
    // still current, so the mapper stamps its reply as current rather than
    // dropping it as `Ignored` before it reaches the `BrowseReply` arm.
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
    let reply = task_output(task, "first albums fetch").await;
    assert!(
        matches!(&reply, Message::BrowseReply { reply, .. } if matches!(reply.as_ref(), Message::AlbumsLoaded(albums) if !albums.is_empty())),
        "the driven fetch must produce a stamped non-empty albums reply, got {reply:?}"
    );

    // A newer albums request is issued before `update` processes the reply.
    let _ = player.albums.begin_fetch();

    // The reply the newer request superseded must not be stored: the albums
    // buffer stays empty and loading for the newer fetch.
    let _ = update(&mut player, reply);
    assert!(player.albums.items.is_empty());
    assert!(player.albums.loading);
}

// `BrowseReply` names every browse list in its own match arm, but only the
// Artists, Songs, and Albums arms had their UI-thread re-check pinned. The
// three flat lists behind the Artists view's buttons are fetched the same
// way, and pressing Back then the button again issues a newer request before
// the first reply is stored. Without each list's arm the stale reply would
// fall through the `_ => true` catch-all and store the previous rows — or its
// error — over the list the newer request cleared. Pin both reply kinds for
// each flat list: a stale reply leaves the cleared list loading with no rows
// and no error, and that list's own current generation still stores or
// records its reply.
#[test]
fn stale_flat_list_replies_superseded_before_update_are_not_stored() {
    let (mut player, _state) = test_player();

    macro_rules! assert_list_rechecks_its_generation {
        ($list:ident, $loaded:expr, $failed:expr) => {{
            player.$list.clear();
            let stale = player.$list.begin_fetch();
            let current = player.$list.begin_fetch();

            let _ = update(
                &mut player,
                Message::BrowseReply {
                    issued: stale.issued(),
                    session: 0,
                    reply: Box::new($loaded),
                },
            );
            assert!(
                player.$list.items.is_empty(),
                concat!(stringify!($list), " stored a stale success reply")
            );
            assert!(player.$list.loading);
            assert!(player.$list.error.is_none());

            let _ = update(
                &mut player,
                Message::BrowseReply {
                    issued: stale.issued(),
                    session: 0,
                    reply: Box::new($failed("stale error".to_string())),
                },
            );
            assert!(
                player.$list.items.is_empty(),
                concat!(stringify!($list), " stored a stale failure reply")
            );
            assert!(player.$list.loading);
            assert!(player.$list.error.is_none());

            let _ = update(
                &mut player,
                Message::BrowseReply {
                    issued: current.issued(),
                    session: 0,
                    reply: Box::new($loaded),
                },
            );
            assert_eq!(
                player.$list.items.len(),
                1,
                concat!(stringify!($list), " dropped its current success reply")
            );
            assert!(!player.$list.loading);
            assert!(player.$list.error.is_none());

            let _ = update(
                &mut player,
                Message::BrowseReply {
                    issued: current.issued(),
                    session: 0,
                    reply: Box::new($failed("current error".to_string())),
                },
            );
            assert!(player.$list.items.is_empty());
            assert!(!player.$list.loading);
            assert_eq!(player.$list.error.as_deref(), Some("current error"));
        }};
    }

    assert_list_rechecks_its_generation!(
        all_songs,
        Message::AllSongsLoaded(vec![sample_song()]),
        Message::AllSongsLoadFailed
    );
    assert_list_rechecks_its_generation!(
        recently_played,
        Message::RecentlyPlayedLoaded(vec![sample_song()]),
        Message::RecentlyPlayedLoadFailed
    );
    assert_list_rechecks_its_generation!(
        all_albums,
        Message::AllAlbumsLoaded(vec![sample_album()]),
        Message::AllAlbumsLoadFailed
    );
    assert_list_rechecks_its_generation!(
        recently_added,
        Message::RecentlyAddedLoaded(vec![sample_album()]),
        Message::RecentlyAddedLoadFailed
    );
    assert_list_rechecks_its_generation!(
        genres,
        Message::GenresLoaded(group_by_genre(vec![sample_song()])),
        Message::GenresLoadFailed
    );
    assert_list_rechecks_its_generation!(
        years,
        Message::YearsLoaded(group_by_year(vec![sample_song()])),
        Message::YearsLoadFailed
    );
    assert_list_rechecks_its_generation!(
        composers,
        Message::ComposersLoaded(group_by_composer(vec![sample_song()])),
        Message::ComposersLoadFailed
    );
    assert_list_rechecks_its_generation!(
        playlists,
        Message::PlaylistsLoaded(vec![sample_playlist()]),
        Message::PlaylistsLoadFailed
    );
}

// A play reply can complete out of order just like a browse reply: the user
// clicks song-1, then song-2, and song-1's slower play lands last. The
// playback counter's guard, evaluated inside `play_track` under the state
// lock, rejects the superseded play so it cannot overwrite the newer track —
// without it the Now Playing bar would name song-1 after the user's last
// click was song-2. This drives the two `TrackSelected` tasks in the reverse
// of their issue order, the completion order a slow backend produces.
#[tokio::test]
async fn a_slow_stale_play_does_not_overwrite_the_newer_track() {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));

    // Issue two plays: song-1 (index 0), then song-2 (index 1). The songs
    // list is not replaced, so both presses carry epoch 1.
    let first = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });
    let second = update(&mut player, Message::TrackSelected { epoch: 1, index: 1 });

    // The newer play's reply lands first.
    drive_task(second, "newer play", |_| {}).await;
    assert_eq!(state.lock().await.current_track.as_deref(), Some("song-2"));

    // The older play's reply lands late and must be dropped, leaving the
    // newer track playing.
    drive_task(first, "stale play", |_| {}).await;
    assert_eq!(state.lock().await.current_track.as_deref(), Some("song-2"));
}
