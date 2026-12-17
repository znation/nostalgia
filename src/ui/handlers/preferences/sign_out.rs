//! The Preferences panel's `Sign out` row and the remote `sign-out` command:
//! clear the stored session, the saved playlists' remote ids, and the offline
//! browse cache, then reload the sample library. The panel's open/close script
//! and the other rows live in the parent [`super`].

use iced::Task;

use crate::ui::handlers::browse::lists::reload_library;
use crate::ui::views::PREFERENCES_SIGNED_OUT_NOTE;
use crate::ui::{Message, WinampPlayer};

/// A press on the Preferences panel's `Sign out` row: clear the stored session
/// and latch the sign-out for the save path, then reload the sample library.
/// A no-op unless the panel is open and no `Sign in again` flow is pending —
/// signing out mid-flow would race the fresh session the flow is about to
/// store. The press touches no transport, volume, equalizer, or current-track
/// state; switching the browse to Artists and refetching it replaces the
/// signed-in rows with the sample library's. The recorded remote playlist ids
/// go too: they name playlists in the account just signed out of, and a later
/// sign-in may reach a different account. The offline browse cache is cleared
/// for the same reason: a signed-out fetch that fails (the catalog search,
/// which needs a session) must report the sign-in need rather than serve the
/// previous account's rows out of the cache.
pub(in crate::ui) fn sign_out(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open || player.sign_in_pending {
        return Task::none();
    }
    sign_out_effect(player)
}

/// The remote `sign-out` command: the row's effect without the panel, so a
/// script or headless session can drop the stored session without opening a
/// panel. A no-op with no stored session — never signed in, or already signed
/// out — or while a sign-in flow is pending, which would race the fresh
/// session the flow is about to store; both no-ops still answer the standard
/// ok reply, actions having no server-side refusal. The panel flag is never
/// read or written here: a panel left open stays open, and the command never
/// opens one.
pub(in crate::ui) fn sign_out_remote(player: &mut WinampPlayer) -> Task<Message> {
    if player.apple_music_service.session().is_none() || player.sign_in_pending {
        return Task::none();
    }
    sign_out_effect(player)
}

/// The sign-out effect both paths share: clear the session through the
/// service's single clear site, drop the recorded remote playlist ids and the
/// offline browse cache, latch the sign-out for the save path, note the sample
/// library, and reload it.
fn sign_out_effect(player: &mut WinampPlayer) -> Task<Message> {
    player.apple_music_service.sign_out();
    player.saved_playlist_remotes.clear();
    player.browse_cache.clear();
    player.signed_out = true;
    player.sign_out_saved = false;
    player.preferences_note = Some(PREFERENCES_SIGNED_OUT_NOTE.to_string());
    reload_library(player)
}
