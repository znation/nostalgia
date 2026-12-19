//! The remote `clear-cache` command: empty every cache the player keeps —
//! the offline browse cache and both cover-art tiers — without signing out.

use iced::Task;

use crate::artwork::disk::ArtworkDisk;
use crate::ui::{Message, WinampPlayer};

/// Empty every persistent cache the player keeps.
///
/// [`crate::settings::cache::BrowseCache::clear`] drops the offline browse
/// cache's in-memory snapshot, queues the empty-file publish behind the
/// writes already queued, and gates cached reads until it finishes, so a
/// failed fetch reports the failure instead of serving stale rows. With no
/// settings path resolved the cache is disabled and the clear is a no-op.
/// Beside it, [`ArtworkDisk::clear`] removes the cover-art disk cache file
/// (`artwork-cache.bin`) and [`crate::artwork::ArtworkCache::clear`] empties
/// the in-memory cover cache, so the one command clears every persistent
/// cache the player keeps: the next File info open fetches its cover again,
/// and a cover fetch already running when the clear lands may still store its
/// cover afterwards — a stored cover is always the cover of its own URL, and
/// a later clear removes it again. Sign-out keeps its current behavior:
/// covers are public album art keyed by URL, not account-bound data like
/// browse rows, so the sign-out privacy design is unchanged. The command
/// touches no playback, selection, panel, sign-in, saved-list, or note
/// state, and the rows on screen stay until the next fetch replaces them.
pub(in crate::ui) fn clear_cache(player: &mut WinampPlayer) -> Task<Message> {
    clear_cache_with(player, crate::artwork::disk::global());
    Task::none()
}

/// The testable body of [`clear_cache`]: the same three clears against a
/// caller-supplied disk store, so a test can point the artwork clear at a
/// scratch directory instead of the process-wide `artwork::disk::global()`
/// store, whose first wiring wins and a test cannot rewire.
pub(in crate::ui) fn clear_cache_with(player: &mut WinampPlayer, disk: &ArtworkDisk) {
    player.browse_cache.clear();
    disk.clear();
    player.artwork.clear();
}
