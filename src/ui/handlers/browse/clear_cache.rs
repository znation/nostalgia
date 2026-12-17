//! The remote `clear-cache` command: empty the offline browse cache without
//! signing out, the same queued clear the sign-in flows and the Preferences
//! `Sign out` row run.

use iced::Task;

use crate::ui::{Message, WinampPlayer};

/// Empty the offline browse cache:
/// [`crate::settings::cache::BrowseCache::clear`] drops the
/// in-memory snapshot, queues the empty-file publish behind the writes
/// already queued, and gates cached reads until it finishes, so a failed
/// fetch reports the failure instead of serving stale rows. With no settings
/// path resolved the cache is disabled and the clear is a no-op. The command
/// touches no playback, selection, panel, sign-in, saved-list, or note
/// state, and the rows on screen stay until the next fetch replaces them.
pub(in crate::ui) fn clear_cache(player: &mut WinampPlayer) -> Task<Message> {
    player.browse_cache.clear();
    Task::none()
}
