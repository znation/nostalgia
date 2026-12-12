//! A reply that outlives its session: it records the session-changed report
//! and clears only its own list's loading, without storing rows or clearing a
//! newer request.

use super::*;

use crate::ui::loading::SESSION_CHANGED_FETCH_REPORT;

// A browse reply is bound to the session it was issued under too. A fetch
// that started before a re-sign-in stored another session must not store the
// old account's rows or error after `SignInAgainFinished`, but the loading
// flag it left behind must still clear: otherwise the panel sits on
// "Loading…" with no reply ever coming. Replace the session after the fetch
// is issued but before its task is driven, which is the completion order a
// slow backend produces.
#[tokio::test]
async fn a_browse_reply_mapped_after_a_session_replacement_clears_loading_without_storing() {
    let (mut player, _state) = test_player();
    player.albums.clear();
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

    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();

    let reply = task_output(task, "albums fetch across a session replacement").await;
    assert!(
        matches!(&reply, Message::BrowseReply { reply, .. } if matches!(reply.as_ref(), Message::AlbumsLoadFailed(_))),
        "the mapped reply must still name its list, got {reply:?}"
    );

    let _ = update(&mut player, reply);
    assert!(player.albums.items.is_empty());
    assert!(!player.albums.loading, "the stale fetch must clear loading");
    assert_eq!(
        player.albums.error.as_deref(),
        Some(SESSION_CHANGED_FETCH_REPORT)
    );
}

// The session-changed reply must not clear a list that a newer request has
// already taken over: its own reply is still coming, and this stale one must
// leave that request loading. Issue a newer albums request after the session
// change, then deliver the old session's mapped reply.
#[tokio::test]
async fn a_session_changed_reply_does_not_clear_a_newer_request() {
    let (mut player, _state) = test_player();
    player.albums.clear();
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

    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .unwrap();
    let newer = player.albums.begin_fetch();

    let reply = task_output(task, "albums fetch across a session replacement").await;
    let _ = update(&mut player, reply);

    assert!(player.albums.items.is_empty());
    assert!(
        player.albums.loading,
        "a newer request must keep its own loading state"
    );
    assert!(player.albums.error.is_none());
    assert!(player.albums.is_current(newer.issued()));
}

// A reply mapped while its session was still current can land after a
// re-sign-in stored another session. `fail_session_changed_reply` names each
// reply variant's list in its own arm; a variant missing from that match
// leaves its list loading forever, the state the session-stale path exists to
// clear. Simulate the mapper-to-update window by stamping each reply with a
// session that has since been replaced, and assert the reply's own list — not
// another — stops loading with the session-changed report. The play and append
// variants all name the shared songs list.
#[test]
fn a_session_changed_reply_clears_the_list_its_variant_names() {
    let (mut player, _state) = test_player();
    player
        .apple_music_service
        .seed_session("ey2.dev.ey", "ey2.user.ey")
        .expect("the replacement session must be storable");

    macro_rules! assert_reply_clears_its_list {
        ($list:ident, $reply:expr) => {{
            player.$list.clear();
            let generation = player.$list.begin_fetch();
            let _ = update(
                &mut player,
                Message::BrowseReply {
                    issued: generation.issued(),
                    session: 0,
                    reply: Box::new($reply),
                },
            );
            assert!(
                !player.$list.loading,
                concat!(
                    stringify!($list),
                    " stayed loading after a session-changed reply"
                )
            );
            assert_eq!(
                player.$list.error.as_deref(),
                Some(SESSION_CHANGED_FETCH_REPORT),
                concat!(
                    stringify!($list),
                    " did not record the session-changed report"
                )
            );
            assert!(player.$list.items.is_empty());
        }};
    }

    assert_reply_clears_its_list!(artists, Message::ArtistsLoaded(vec![sample_artist()]));
    assert_reply_clears_its_list!(albums, Message::AlbumsLoaded(vec![sample_album()]));
    assert_reply_clears_its_list!(songs, Message::SongsLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(songs, Message::AlbumPlaybackLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(songs, Message::ArtistPlaybackLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(songs, Message::PlaylistPlaybackLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(songs, Message::UserPlaylistLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(
        songs,
        Message::UserPlaylistPlaybackLoaded(vec![sample_song()])
    );
    assert_reply_clears_its_list!(songs, Message::AlbumSongsToAddLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(songs, Message::ArtistSongsToAddLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(all_songs, Message::AllSongsLoaded(vec![sample_song()]));
    assert_reply_clears_its_list!(all_albums, Message::AllAlbumsLoaded(vec![sample_album()]));
    assert_reply_clears_its_list!(
        recently_added,
        Message::RecentlyAddedLoaded(vec![sample_album()])
    );
    assert_reply_clears_its_list!(
        recently_played,
        Message::RecentlyPlayedLoaded(vec![sample_song()])
    );
    assert_reply_clears_its_list!(playlists, Message::PlaylistsLoaded(vec![sample_playlist()]));
    assert_reply_clears_its_list!(
        genres,
        Message::GenresLoaded(group_by_genre(vec![sample_song()]))
    );
    assert_reply_clears_its_list!(
        years,
        Message::YearsLoaded(group_by_year(vec![sample_song()]))
    );
    assert_reply_clears_its_list!(
        composers,
        Message::ComposersLoaded(group_by_composer(vec![sample_song()]))
    );
}
