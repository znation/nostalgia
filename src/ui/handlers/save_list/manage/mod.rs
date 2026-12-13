//! Renaming, deleting, moving, and editing stored lists: the Playlists context
//! menu's rows, the naming panel's rename and delete modes, and the Apple Music
//! rename that mirrors a local rename.
//!
//! Each flow lives in its own child module: renaming in [`rename`], deleting in
//! [`delete`], moving in [`move_list`], editing a list's songs and locating the
//! showing saved list in [`songs`], and a local edit's remote resync in
//! [`sync`]. The panel's shared open path and the stored-list lookups live in
//! the parent [`super`]; saving a list lives in [`super::save`].

use super::*;

mod delete;
mod move_list;
mod rename;
mod songs;
mod sync;

pub(in crate::ui) use self::delete::*;
pub(in crate::ui) use self::move_list::*;
pub(in crate::ui) use self::rename::*;
pub(in crate::ui) use self::songs::*;
pub(in crate::ui) use self::sync::*;

/// Remove the saved list at `index` together with the state keyed to it:
/// cancel the pending resolution recorded under `name`, drop the entry from
/// [`WinampPlayer::saved_playlists`], and forget its Apple Music remote id under
/// the removed list's stored name. Callers keep their own panel and row
/// updates, which differ between the panel's `Delete` button and the Playlists
/// row's `Delete list`.
fn remove_saved_playlist(player: &mut WinampPlayer, index: usize, name: &str) {
    cancel_pending_resolution(player, name);
    let removed = player.saved_playlists.remove(index);
    forget_remote_id(player, &removed.name);
}

/// Forget the recorded Apple Music id for the saved list named `name`, in both
/// the live map and a pending re-sign-in flow's pre-flow snapshot. The snapshot
/// is what a failed flow restores and what the pending save publishes, so a
/// list deleted or renamed during the flow must update it too: otherwise a
/// failed flow resurrects an id for a list that is gone, and a new list saved
/// under that name inherits the old list's remote copy.
fn forget_remote_id(player: &mut WinampPlayer, name: &str) {
    player.saved_playlist_remotes.remove(name);
    if let Some(snapshot) = player.saved_playlist_remotes_before_sign_in.as_mut() {
        snapshot.remove(name);
    }
}

/// Move `from`'s recorded Apple Music id to `to` in the live map and a pending
/// re-sign-in flow's pre-flow snapshot, the rename twin of
/// [`forget_remote_id`]. The snapshot must follow a local rename for the same
/// reason: a failed flow restores it, and it is the map the pending save
/// publishes.
fn move_remote_id(player: &mut WinampPlayer, from: &str, to: &str) {
    if let Some(remote) = player.saved_playlist_remotes.remove(from) {
        player.saved_playlist_remotes.insert(to.to_string(), remote);
    }
    if let Some(snapshot) = player.saved_playlist_remotes_before_sign_in.as_mut()
        && let Some(remote) = snapshot.remove(from)
    {
        snapshot.insert(to.to_string(), remote);
    }
}
