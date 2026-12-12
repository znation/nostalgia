//! The re-authentication handlers: the `Sign in again` button the browse
//! panel offers after an auth-kind fetch failure, and the reply that stores
//! the fresh session and refetches.

use iced::Task;

use crate::apple_music::AppleMusicError;
use crate::ui::loading::query_into;
use crate::ui::{CurrentView, Message, WinampPlayer};

use super::{lists, switch_view};

/// The `Sign in again` button was pressed: re-run the blocking `MusicKit`
/// sign-in flow with the stored session's developer token. The flow opens the
/// browser and waits for the callback, so the service runs it on its named
/// sign-in thread and the task only awaits the outcome — the same shape every
/// browse fetch task already has. While one sign-in is pending a second press
/// schedules nothing: the browser flow must not run twice concurrently. The
/// pending flag clears on the `Message::SignInAgainFinished` reply, whatever
/// the outcome, so a failed flow never leaves the button dead.
pub(in crate::ui) fn sign_in_again(player: &mut WinampPlayer) -> Task<Message> {
    if player.sign_in_pending {
        return Task::none();
    }
    // A sign-in flow can end in a different Apple Music account than the
    // rows on disk came from — the panel offers it after a sign-out, after a
    // saved token stopped working, and to replace a stale stored session — so
    // drop the cached rows before the flow. Otherwise a fetch that fails
    // after signing in as another account would serve that account's rows out
    // of the cache. The startup saved-token reseed is not a flow and keeps
    // the cache, which belongs to the account the token was saved for.
    player.browse_cache.clear();
    // The recorded remote playlist ids are only as good as the account that
    // created them. Drop them before the browser waits too, so a command that
    // lands after the flow stores its new session cannot append, rename, or
    // delete a playlist in the previous account before the finished reply
    // runs. Keep them so a failed flow, which leaves that previous session
    // stored, can restore them; a successful flow drops the snapshot.
    player.saved_playlist_remotes_before_sign_in =
        Some(std::mem::take(&mut player.saved_playlist_remotes));
    player.sign_in_pending = true;
    query_into(
        &player.apple_music_service,
        |service| async move { service.sign_in_again().await },
        Message::SignInAgainFinished,
    )
}

/// The success half of [`sign_in_again_finished`]: drop the previous
/// account's snapshot, cached rows, and metadata, then refetch the root lists
/// under the fresh session.
fn sign_in_again_succeeded(player: &mut WinampPlayer) -> Task<Message> {
    player.saved_playlist_remotes_before_sign_in = None;
    // The press-time clear runs before the browser flow, but the old session
    // stays stored while the flow waits, so a save or resync reply can still
    // land during it and record its playlist id under that account. The id
    // names the previous account's playlist, so drop it again before the new
    // session's writes can use it.
    player.saved_playlist_remotes.clear();
    // A fresh session is always saved, even if this run signed out before
    // re-authenticating; the signed-out note no longer applies.
    player.signed_out = false;
    player.sign_out_saved = false;
    player.preferences_note = None;
    // The press-time clear runs before the browser flow, but the old session
    // stays stored while the flow waits, so a fetch can still land during it
    // and write its rows back. Those rows belong to the account that was signed
    // in when the fetch started, not the one just stored, so drop them again
    // before the refetch; a later failure must not serve them as the new
    // account's library.
    player.browse_cache.clear();
    // The known-track index caches the previous account's title, artist, album,
    // and other metadata for the current track. Drop it so the bar and window
    // title cannot keep naming A's track under B's session; `session_ready`'s
    // resolve then fills it from B (or leaves the raw-id fallback when B's
    // library does not hold it).
    player.known_tracks.clear();
    // A child level or an active search renders rows from the previous
    // account's library, and `session_ready` only refetches the root flat
    // lists. Drop both shared child buffers and return to Artists, so those rows
    // are neither shown nor reachable through a press on the showing level;
    // reopening an artist or album fetches it under the fresh session.
    if matches!(
        player.current_view,
        CurrentView::Albums | CurrentView::Songs
    ) {
        player.songs.clear();
        player.albums.clear();
        switch_view(player, CurrentView::Artists);
    }
    lists::session_ready(player)
}

/// The failure half of [`sign_in_again_finished`]: the previous session is
/// still stored, so restore the playlist-id snapshot the press cleared. A
/// mapping a save recorded during the flow wins over the snapshot's older one.
fn restore_playlist_remotes_after_failed_sign_in(player: &mut WinampPlayer) {
    let Some(previous) = player.saved_playlist_remotes_before_sign_in.take() else {
        return;
    };
    for (name, id) in previous {
        player.saved_playlist_remotes.entry(name).or_insert(id);
    }
}

/// The re-authentication sign-in finished: `Ok` means the service stored the
/// fresh session, so the showing level refetches through the same arms a
/// startup sign-in runs (`lists::session_ready` — the artists list, plus the
/// flat list showing, plus the restored-track resolve). It also clears the
/// latch and the Preferences panel's note, so a panel that signed out and
/// then signed back in drops the stale `Signed out; using the sample library`
/// line and saves the fresh token. A child level whose fetch named its parent
/// (Albums, Songs, a group's songs) or a search result list is reset to
/// Artists instead: its rows were loaded under the previous account, and
/// reopening the level refetches it against the fresh session. `Err` was
/// already reported by the service; clearing the pending flag is all the arm
/// adds, so the latch and the recovery row stay. No fresh session was stored,
/// so the previous session still names the account the press's snapshot came
/// from: the remote playlist ids the press cleared are restored rather than
/// lost, and a mapping a save created during the flow wins over the snapshot's
/// older one for the same list. A success drops the snapshot and clears the
/// map again, because a save or resync reply that landed while the flow waited
/// ran under the previous session and may have recorded its playlist id after
/// the press-time clear.
pub(in crate::ui) fn sign_in_again_finished(
    player: &mut WinampPlayer,
    result: Result<(), AppleMusicError>,
) -> Task<Message> {
    player.sign_in_pending = false;
    match result {
        Ok(()) => sign_in_again_succeeded(player),
        Err(_) => {
            restore_playlist_remotes_after_failed_sign_in(player);
            Task::none()
        }
    }
}
