//! The browse message handlers: the artist → album → song hierarchy, the
//! flat whole-library lists, and the Back, Open, Top, Sort, and Reload
//! navigation over every level. The row presses live in [`selection`], the
//! Artist-view lists and Back in [`lists`], and the row-order edits in
//! [`ordering`]; the initial load and the fetch results that fill the lists
//! in [`fetch`], the list's scroll operations in [`scroll`], and the library
//! search and its Clear button in [`search`]; the right-click context menu and
//! its action rows in [`context`]; the re-authentication flow behind the
//! browse panel's `Sign in again` button in [`sign_in`]. The two transitions every
//! replaced list goes through live here: the switch that leaves the search
//! behind, and the scroll that follows each replaced list.

use std::future::Future;

use iced::Task;

use crate::apple_music::{AppleMusicError, AppleMusicService};
use crate::ui::browse::BrowseList;
use crate::ui::loading::fetch_level;
use crate::ui::{CurrentView, Message, WinampPlayer};

pub(in crate::ui) mod context;
pub(in crate::ui) mod fetch;
pub(in crate::ui) mod lists;
pub(in crate::ui) mod ordering;
pub(in crate::ui) mod scroll;
pub(in crate::ui) mod search;
pub(in crate::ui) mod selection;
pub(in crate::ui) mod sign_in;

/// Switches the browse view from a navigation action: shows `view`, leaves any
/// active search behind, and closes Jump to File. A replaced list's rows must
/// not stay reachable through Back or the panel, and the search's songs are
/// about to be replaced, so neither can still be treated as current.
pub(super) fn switch_view(player: &mut WinampPlayer, view: CurrentView) {
    player.search_active = false;
    player.current_view = view;
    player.jump_file_visible = false;
}

/// Navigation replaces the visible list, so leaving the new level at the
/// previous list's scroll offset would hide its first rows; batching the
/// scroll with the fetch keeps the two one operation from the update loop.
pub(super) fn fetch_at_top(task: Task<Message>) -> Task<Message> {
    Task::batch([task, scroll::scroll_browse_to_top()])
}

/// Fetches one browse level and lands the replaced list scrolled to its first
/// row: [`fetch_level`]'s clear-then-issue-then-fetch, batched with
/// [`fetch_at_top`]'s scroll as one update-loop operation. Every navigation
/// and search arm that replaces the visible level repeats exactly this
/// composition — twelve call sites: the artist/album/playlist opens in
/// [`selection`], the Artist-view flat and grouped lists in [`lists`], and the
/// library search's submit in [`search`] — so the ordering lives here once.
/// The Artists-level load (`fetch::load_artists`) stays unwrapped: boot and
/// Retry fill a list that is already showing, and only `Reload`, which also
/// switches the view, batches the scroll itself.
pub(super) fn fetch_level_at_top<T, Fut>(
    list: &mut BrowseList<T>,
    service: &AppleMusicService,
    context: String,
    fetch: impl FnOnce(AppleMusicService) -> Fut + Send + 'static,
    loaded: impl Fn(Vec<T>) -> Message + Send + 'static,
    failed: impl Fn(String) -> Message + Send + 'static,
) -> Task<Message>
where
    T: Send + 'static,
    Fut: Future<Output = Result<Vec<T>, AppleMusicError>> + Send + 'static,
{
    fetch_at_top(fetch_level(list, service, context, fetch, loaded, failed))
}
