//! The track-id resolution handlers: turning a recorded Apple Music track id
//! into a `Song` through the service's library seam, and recording the answer.
//! Three question-and-reply pairs serve the relaunch — the stopped transport's
//! replay of the restored last-played id, the restored current track's Now
//! Playing title resolution, and the signed-out Recently Played restore — and
//! the first pair's lookup is also the transport Play/Pause fallback's seam call.
//!
//! Nothing here plays on its own except the replay's reply, which routes
//! through [`begin_play`] so the restored track and a row press sound
//! identically; the other replies record names or restore rows only.

use std::sync::atomic::Ordering;

use super::begin_play;
use crate::apple_music::AppleMusicService;
use crate::library::Song;
use crate::ui::loading::session_query_into;
use crate::ui::loading::{query_into, replay_failure_report, replay_missing_report};
use crate::ui::{CurrentView, Message, ReplayLookup, WinampPlayer, views};
use iced::Task;

/// Resolves the replay id through the service's library seam. A failed
/// lookup is reported to stderr with [`replay_failure_report`] and carried as
/// [`ReplayLookup::Failed`], so [`replay_resolved`] does not add the false
/// claim that the library lacks the row; an id the library does not know is
/// [`ReplayLookup::Missing`], which that handler reports as nothing to replay.
pub(in crate::ui) async fn resolve_replay_song(
    service: AppleMusicService,
    track_id: String,
) -> ReplayLookup {
    match service.get_song_by_id(&track_id).await {
        Ok(Some(song)) => ReplayLookup::Song(Box::new(song)),
        Ok(None) => ReplayLookup::Missing,
        Err(error) => {
            eprintln!("{}", replay_failure_report(&track_id, &error));
            ReplayLookup::Failed
        }
    }
}

/// An id replay's reply: `lookup` is what the restored id resolved to (a
/// library song, a missing library row, or a lookup that already reported its
/// cause), and `generation` is the play generation the replay was issued
/// under. The reply is dropped when a newer selection has been issued (the
/// generation moved on), or when it no longer speaks for the boot restore: the
/// resolved id must still be the shared state's current track, and nothing may
/// be playing or loaded, so a track the user picked while the resolve was in
/// flight cannot be knocked out by the replay. A found song replays through
/// [`begin_play`] — the exact path a press on its row runs — so the restored
/// track comes back playing, from its saved resume position when the file
/// carries one and from its beginning otherwise, with its title in the Now
/// Playing bar; the replay names no row, so it keeps whatever playlist number
/// the id's existing entry carries (a Play after Stop keeps the row number the
/// press recorded, while a launch-restored id has none and stays blank).
pub(in crate::ui) fn replay_resolved(
    player: &mut WinampPlayer,
    track_id: &str,
    generation: u64,
    lookup: ReplayLookup,
) -> Task<Message> {
    // The generation check is the load-bearing one: a selection issued while
    // the resolve was in flight bumps the counter immediately, before its own
    // play has committed, so a check of `current_track` alone would let this
    // reply issue a newer play over that selection. The state and transport
    // reads are advisory: a shared-state lock the service is holding means a
    // transition is mid-write (a track is coming to play), so the reply is
    // treated as superseded — the transition's own completion re-renders, and
    // the next Play re-resolves. `try_lock` also keeps the handler off the
    // blocking path, so an async test runtime may drive it.
    let superseded = generation != player.plays_generation.load(Ordering::SeqCst)
        || match player.state.try_lock() {
            Ok(state) => state.current_track.as_deref() != Some(track_id) || state.is_playing,
            Err(_) => true,
        }
        || player.apple_music_service.has_loaded_preview();
    if superseded {
        return Task::none();
    }
    match lookup {
        ReplayLookup::Song(song) => begin_play(player, *song, None),
        ReplayLookup::Missing => {
            // The library answered and does not know the id: nothing
            // remembered the URL and there is nothing to replay, so the
            // transport stays stopped.
            eprintln!("{}", replay_missing_report(track_id));
            Task::none()
        }
        // The lookup failed and already reported its id and cause; saying the
        // library lacks the row would be false.
        ReplayLookup::Failed => Task::none(),
    }
}

/// Zips the restored last-played track id into its title: what does the id
/// the boot `apply_to` restored name? The relaunch starts with an empty
/// `known_tracks` index, so the Now Playing bar and the window title degrade
/// to the raw id until a name is recorded; this issues the service's
/// read-only `resolve_song` (a sample-library id resolves immediately with no
/// session and no network; an Apple Music id resolves once a session is
/// stored) and routes the answer to [`current_track_resolved`].
///
/// Nothing here plays, loads, or changes transport state: the restored track
/// stays stopped.
///
/// The `Some`-then-`contains_key` guard keeps the re-issues free that
/// `session_ready` makes: once the track resolved, every later issue finds it
/// in `known_tracks` and schedules nothing — and after a Replay, it keeps the
/// `track_selected` entry with its playlist number. No current track at all
/// schedules nothing too.
///
/// The lookup is bound to the session it was issued under: a lookup issued
/// while account A was signed in can land after a re-sign-in stored account
/// B, and its answer names A's track. Such a stale reply maps to
/// [`Message::Ignored`] instead of [`Message::CurrentTrackResolved`], so it
/// cannot put the previous account's title back on the bar after the success
/// arm dropped the known-track entry.
pub(in crate::ui) fn resolve_current_track(player: &mut WinampPlayer) -> Task<Message> {
    let Some(id) = player.state.blocking_lock().current_track.clone() else {
        return Task::none();
    };
    if player.known_tracks.contains_key(&id) {
        return Task::none();
    }
    // The future must own its inputs, so iced can run it after this handler
    // returns: the query captures the id, and the reply builder keeps its own
    // copy of the id it was issued for.
    let id_for_lookup = id.clone();
    session_query_into(
        &player.apple_music_service,
        move |service| async move { service.resolve_song(&id_for_lookup).await },
        move |song| Message::CurrentTrackResolved {
            id: id.clone(),
            song,
        },
    )
}

/// Records the restored track's resolution: the reply carries the id it was
/// issued for, and the handler answers only when that id is still the state's
/// current track (re-checked under the lock, then dropped), the resolution
/// succeeded, and no entry for the id exists yet. Otherwise it changes nothing
/// — a resolution can never overwrite an entry the user's own play recorded
/// (even a play of the same restored id, whose `track_selected` entry carries
/// the playlist number prefix), and a failed or stale one simply leaves the
/// id-fallback bar text standing.
///
/// The mapping is the play path's [`views::KnownTrack::from_song`] with a
/// blank `number`: the restored track's row position in whatever past list
/// selected it is not persisted. The blank-number entry resets the marquee
/// the same fresh-line reset `track_selected` applies — the bar moves from a
/// short id line to a long title line at the next message, and
/// `WinampPlayer::needs_marquee` re-evaluates on that rebuild. The transport,
/// the elapsed readout, `current_track`, and the play path are never touched:
/// the restored track stays stopped.
pub(in crate::ui) fn current_track_resolved(
    player: &mut WinampPlayer,
    id: String,
    song: Option<Song>,
) -> Task<Message> {
    let Some(song) = song else {
        return Task::none();
    };
    let still_current = player.state.blocking_lock().current_track.as_deref() == Some(id.as_str());
    if !still_current || player.known_tracks.contains_key(&id) {
        return Task::none();
    }
    player
        .known_tracks
        .insert(id, views::KnownTrack::from_song(&song, String::new()));
    player.marquee_offset = 0;
    player.title_drag = None;
    Task::none()
}

/// Restores the launch's saved signed-out Recently Played list: what do the
/// ids the snapshot's `recently_played=` line carried name?
/// `adopt_saved_settings` seeded them into the player, but the songs they
/// name live in the service, not the file: this resolves them one by one
/// (a sample-library id answers immediately with no session and no network;
/// an id no library holds answers `None`) and routes the answer to
/// [`recently_played_resolved`].
///
/// A stored session schedules nothing: with a session the Recently Played
/// view fetches the service's own list and the seeded ids' rows are
/// dropped, so resolving them would only race the fetch. `session_ready`
/// never re-issues this either, for the same reason — with a session stored
/// the rows are dead anyway, and even a persistence sweep that fails to
/// fire over them is harmless, because the seed holds snapshot parity and
/// writes nothing. Nothing here plays, loads, or changes view state: the
/// list stays put until the user opens Recently Played.
///
/// The resolves run sequentially inside one task, in save order, so the
/// reply's rows line up with the seeded ids and a batch of sample-library
/// ids costs no interleaving.
pub(in crate::ui) fn resolve_recently_played(player: &mut WinampPlayer) -> Task<Message> {
    if player.apple_music_service.session().is_some() {
        return Task::none();
    }
    if player.recently_played_seeded.is_empty() {
        return Task::none();
    }
    // The restore is in flight from now: a persist before the reply composes
    // the seed with any play committed since the boot, so the save cannot
    // erase the seed's rows while the walk decides what it can answer. The
    // reply clears the flag whatever it holds.
    player.recently_played_restore_pending = true;
    // The seed is owned by the handler, so the future copies it; the service
    // clone shares the session handle, like every fetch handler's clone. The
    // reply carries the session generation this resolve was issued under, so
    // a session stored or cleared while it runs cannot apply the restored
    // rows across the session boundary.
    let ids = player.recently_played_seeded.clone();
    let session = player.apple_music_service.session_generation();
    query_into(
        &player.apple_music_service,
        move |service| async move { service.resolve_songs(&ids).await },
        move |songs| Message::RecentlyPlayedResolved { session, songs },
    )
}

/// Records the restored list: each answered id's song funnels through
/// `PlayedSongs::record`, so a replay and the history cap are governed the
/// same way a live play is, and an unanswerable id simply contributes no
/// row — the next save shortens the list, exactly like a saved playlist's
/// stale id disappears. A sign-in racing the restore is skipped: the reply
/// carries the session generation the resolve was issued under, so a reply
/// that lands after a session was stored — even one signed out again before
/// the reply — cannot restore the old signed-out rows over the state that
/// followed it.
///
/// A launch that restored the Recently Played view opened it before this
/// answer landed (the boot's `restore_view` runs the show with the played
/// list still empty), so the showing list holds the sample stand-in or a
/// fetch still in flight: the answer restates it from the restored rows, the
/// same clear-then-store a reopen runs, and issues a newer request
/// generation so a sample-fetch reply that lands afterwards is dropped
/// instead of overwriting the restored rows. No fetch and no transport
/// state either way, and nothing restated when every saved id went
/// unanswerable.
pub(in crate::ui) fn recently_played_resolved(
    player: &mut WinampPlayer,
    session: u64,
    songs: Vec<Option<Song>>,
) -> Task<Message> {
    // One resolve, one flag: whatever this reply holds — an answer, no
    // usable answer, or a skip because a session landed under it (then the
    // view fetches the service's own list) — the boot restore is over.
    player.recently_played_restore_pending = false;
    // The resolve was issued signed out. A session stored while it ran — even
    // one signed out again before this reply arrives — moves the generation,
    // so the restored rows belong to the old signed-out state and must not
    // replace the rows of the state that followed.
    if !player.apple_music_service.session_is_current(session)
        || player.apple_music_service.session().is_some()
    {
        return Task::none();
    }
    // A play that committed while the resolve was in flight is newer than
    // every snapshot row, even when the snapshot does not name its song (so
    // the restore walk cannot re-record it at the top the way it re-records
    // the snapshot's newest row): the walk drops it to the list's oldest
    // end, and the next save would write the run's newest play as the
    // oldest. Snap the plays recorded since the boot back on top of the
    // walk's answer, oldest first, so `record` keeps their own play order
    // with the newest pinned last.
    let mid_flight_plays = player
        .played_songs
        .newest_first()
        .into_iter()
        .rev()
        .collect::<Vec<_>>();
    player.played_songs.restore(songs);
    for song in mid_flight_plays {
        player.played_songs.record(song);
    }
    if player.current_view == CurrentView::RecentlyPlayed && !player.played_songs.is_empty() {
        // The restatement replaces whatever the boot's show fetched, so the
        // in-flight request is superseded and its reply must not store.
        let _ = player.recently_played.begin_fetch();
        return crate::ui::handlers::browse::lists::show_recently_played(player);
    }
    Task::none()
}
