//! The browse-list state machine: one level of the browse hierarchy's rows
//! plus the state that guards them.
//!
//! The `WinampPlayer` holds one `BrowseList<T>` per level. The rows, the
//! cached row titles and labels, the epoch that makes an index-carrying selection message
//! safe, the loading flag the view reads for its "Loading…" placeholder, the
//! failure report it shows instead, and the request counter that drops a
//! superseded reply all live together here, so an `update` arm names the
//! transition (`store`, `store_with_row_text`, `store_with_labels`, `clear`,
//! `fail`, `begin_fetch`)
//! instead of spelling out the parallel-field bookkeeping at each site.
//!
//! A loaded list reaches `store`, `store_with_row_text`, or
//! `store_with_labels` — whichever cached text its rows draw — so each row's
//! display title and formatted length or running time are composed once per
//! load. A failed fetch records its report through `fail_serving_cache`, which
//! serves cached rows when it can and otherwise calls `fail`. The navigation
//! arms and `SearchSubmitted` start their fetch through the event loop's
//! `fetch_level`, which calls `clear` before `begin_fetch`. Every row-press
//! selection message resolves through `select`/`select_row`, so a stale epoch
//! cannot select the wrong row.
//!
//! The reversible row-order operations (Sort, reverse, shuffle, move one
//! place, and the restore to library order) and the permutation helpers they
//! share live in the `ordering` submodule; the destructive removals (Remove
//! selected, Remove all, Remove duplicates, and Crop) live beside it in the
//! `removal` submodule. Both sit beside the state machine they change. The
//! state machine's own unit tests live in the `tests` submodule.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use super::loading::RequestGeneration;

pub(super) mod ordering;
mod removal;

/// Which end of a browse list a row edge move lands on, beside the one-place
/// step's up/down direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum RowEdge {
    /// The list's first row.
    Top,
    /// The list's last row.
    Bottom,
}

/// One browse level's rows plus the state that guards them.
pub(super) struct BrowseList<T> {
    /// The rows the view renders. Empty while a fetch for this level is in
    /// flight or after a failure.
    pub(super) items: Vec<T>,
    /// The primary title each row renders, cached when the rows are stored
    /// (see [`Self::store_with_row_text`]) so a view refresh does not re-join
    /// every artist and title. The song and album lists populate it;
    /// [`Self::store`] leaves it empty, and the row builder falls back to
    /// composing the title in that case. Every transition that changes `items`
    /// keeps the two in lockstep: `store` clears the titles,
    /// `store_with_row_text` rebuilds them beside the rows, and
    /// `clear`/`fail` drop them with the rows.
    pub(super) titles: Vec<String>,
    /// The secondary label each row renders, cached when the rows are stored
    /// (see [`Self::store_with_row_text`] and [`Self::store_with_labels`]) so a
    /// view refresh does not reformat every row. The song, album, and artist
    /// lists populate it; [`Self::store`] leaves it empty, and the row builder
    /// falls back to formatting in that case. Every transition that changes
    /// `items` keeps the two in lockstep: `store` clears the labels,
    /// `store_with_row_text` and `store_with_labels` rebuild them beside the
    /// rows, and `clear`/`fail` drop them with the rows.
    pub(super) labels: Vec<String>,
    /// Counts list replacements, bumped by [`Self::store`] whenever a fetched
    /// list replaces the rows. A selection message carries the epoch of the
    /// list that rendered its row, so [`Self::select`] can reject a press that
    /// outlived that list. A navigation clears the rows without touching the
    /// epoch (see [`Self::clear`]), so the replacing list's epoch is bumped
    /// past the cleared one's and differs from it.
    pub(super) epoch: u64,
    /// The row a single press last selected, or `None` while nothing is
    /// selected. [`Self::select_row`], [`Self::move_selection`], and the row
    /// moves in `ordering.rs` ([`Self::move_selected`],
    /// [`Self::move_selected_to_edge`]) set it; every transition that
    /// changes the rows ([`Self::replace_rows`], [`Self::clear`], [`Self::fail`])
    /// or their order ([`Self::sort_rows_by_text`], [`Self::reverse_rows`],
    /// [`Self::shuffle_rows`]) drops it, as do the row removals in
    /// `removal.rs` ([`Self::remove_selected_row`] and
    /// [`Self::remove_all_rows`]), because
    /// the index it stores names a row in the previous list or order.
    /// [`Self::restore_library_order`] instead remaps it to the row's restored
    /// position, so a parent list keeps the row Back returns to selected. The
    /// view paints the selected row with the blue `theme::row_highlight()` bar
    /// and white text; the `▶` marker stays tied to the playing track.
    selected: Option<usize>,
    /// The permutation [`Self::sort_rows_by_text`], [`Self::reverse_rows`],
    /// [`Self::shuffle_rows`], [`Self::move_selected`], and
    /// [`Self::move_selected_to_edge`] have applied to the rows, or `None`
    /// while they are in library order. Entry `i` is the library index of the
    /// row now at position `i`, so [`Self::restore_library_order`] can
    /// undo every reorder since the rows were stored. Any transition that
    /// replaces the rows ([`Self::store`], [`Self::store_with_row_text`],
    /// [`Self::store_with_labels`], [`Self::clear`], [`Self::fail`]) drops it:
    /// a freshly fetched list is already in library order.
    library_positions: Option<Vec<usize>>,
    /// True while a fetch for this level is waiting on a reply: it starts
    /// true for the artists fetch `boot` schedules, and [`Self::clear`] sets
    /// it whenever the rows are emptied for a new fetch. [`Self::store`]
    /// clears it. The view reads it to show "Loading…" instead of the
    /// list's empty wording (see `views::browse::rows::text::browse_placeholder`).
    pub(super) loading: bool,
    /// The formatted report of this level's most recent failed fetch, or
    /// `None` when it has not failed. [`Self::fail`] sets it (and clears
    /// `loading`); [`Self::clear`] drops it before a retry, and a successful
    /// reply clears it. The view shows it in place of the empty-list wording
    /// (see `views::browse::rows::text::browse_placeholder`), so a backend failure is not
    /// mistaken for an empty library — or, when the offline cache served the
    /// rows after an auth-kind failure, above those rows so the report's
    /// `Sign in again` button stays reachable (`handlers::browse::fetch`).
    pub(super) error: Option<String>,
    /// The note the offline-cache serve appended when this level's rows came
    /// from `crate::settings::cache` after a failed fetch, or `None` while the
    /// rows are live. The view appends it to the list's footer, so the user
    /// never mistakes stale rows for live ones. Set only by the cached-serve
    /// path in `handlers::browse::fetch`; every transition that replaces the
    /// rows or records a failure drops it, like `error`.
    pub(super) note: Option<String>,
    /// This level's browse-request counter, shared (`Arc`) with its fetch
    /// tasks so a reply that completes after a newer request for the same
    /// level is recognized as stale (see [`RequestGeneration`]) and does not
    /// overwrite the newer list.
    generation: Arc<AtomicU64>,
}

impl<T> BrowseList<T> {
    /// A list with no rows, the given initial loading flag, and a fresh
    /// request counter.
    pub(super) fn new(loading: bool) -> Self {
        Self {
            items: Vec::new(),
            titles: Vec::new(),
            labels: Vec::new(),
            epoch: 0,
            selected: None,
            library_positions: None,
            loading,
            error: None,
            note: None,
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Issues a request for this level and returns its generation guard, which
    /// the caller hands to `loading::fetch_into`.
    pub(super) fn begin_fetch(&mut self) -> RequestGeneration {
        RequestGeneration::issue(&self.generation)
    }

    /// Makes any request already in flight for this level stale without
    /// issuing a replacement. A caller that replaces the rows locally (see
    /// `show_recently_played`'s signed-out store) has no fetch for the new
    /// rows, but a reply for the old ones must still be dropped rather than
    /// overwrite the replacement.
    pub(super) fn cancel_fetch(&mut self) {
        let _ = RequestGeneration::issue(&self.generation);
    }

    /// Whether `generation` is still the latest request issued for this level.
    ///
    /// [`RequestGeneration::is_current`] makes the same comparison on iced's
    /// executor thread, when the fetch's result is mapped to a message, but
    /// `update` stores the reply later on the UI thread; a navigation in that
    /// window issues a newer request. Re-checking here, at the store, lets the
    /// `*Loaded`/`*LoadFailed` arm drop a reply the newer request superseded
    /// instead of overwriting the newer list (or its error).
    pub(super) fn is_current(&self, generation: u64) -> bool {
        self.generation.load(Ordering::SeqCst) == generation
    }

    /// The row a selection message names, or `None` when the press is stale.
    /// A selection message carries a row's index in the list that rendered it
    /// plus that list's epoch; `epoch` must still match this list's epoch (the
    /// list was not replaced after the row was rendered) and `index` must
    /// still name a row. Either failure means the press outlived its list and
    /// must be a no-op, so the epoch check and the bounds check live here once
    /// instead of in every selection arm.
    pub(super) fn select(&self, epoch: u64, index: usize) -> Option<&T> {
        if epoch != self.epoch {
            return None;
        }
        self.items.get(index)
    }

    /// Selects the row a browse-row press names without opening it.
    ///
    /// Returns `Some(false)` when the press selected the row, `Some(true)`
    /// when that row was already selected (the second press of a double-click,
    /// which opens it), and `None` when [`Self::select`] rejects a stale epoch
    /// or out-of-range index. A rejected press leaves the selection alone, so
    /// a stale message can neither select nor open the wrong row.
    pub(super) fn select_row(&mut self, epoch: u64, index: usize) -> Option<bool> {
        self.select(epoch, index)?;
        let already_selected = self.selected == Some(index);
        self.selected = Some(index);
        Some(already_selected)
    }

    /// Moves the selection bar one row down (`down`) or up over the showing
    /// list, the keyboard selection step Winamp's playlist editor offers on
    /// its arrow keys.
    ///
    /// Unlike [`Self::select_row`] this is not an index-carrying press, so it
    /// checks no epoch: a step relative to the selection names the showing
    /// list itself, and the selection it leaves lives at the same rows the
    /// next render paints. It returns the newly selected row's index, or
    /// `None` when the selection did not change — a loading or failed list,
    /// nothing selected, or a step that would leave the first (up) or last
    /// (down) row keeps the selection where it was, mirroring
    /// `move_selected`'s no-op rules without reordering anything.
    pub(super) fn move_selection(&mut self, down: bool) -> Option<usize> {
        if !self.is_loaded() {
            return None;
        }
        let index = self.selected?;
        let target = if down {
            index + 1
        } else {
            index.saturating_sub(1)
        };
        if target == index || target >= self.items.len() {
            return None;
        }
        self.selected = Some(target);
        Some(target)
    }

    /// The selected row, or `None` when nothing is selected. The view paints
    /// this row with the blue selection bar and white text.
    pub(super) fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The selected row's item, or `None` when nothing is selected or the
    /// selection names no row. The song-id readers use this so resolving a
    /// selection to its row lives here once instead of at each call site.
    pub(super) fn selected_item(&self) -> Option<&T> {
        self.selected.and_then(|index| self.items.get(index))
    }

    /// Whether this list's last fetch finished without a failure: it is not
    /// still loading and carries no failure report. Row edits and the
    /// selection step guard on this because the rows a fetch is about to
    /// replace, or that a failure cleared, are not the user's to change.
    /// Unlike [`Self::has_loaded_rows`], an empty list still qualifies.
    pub(super) fn is_loaded(&self) -> bool {
        !self.loading && self.error.is_none()
    }

    /// Whether the list holds usable rows: loaded, failed-free, and non-empty.
    /// Saving, appending, and clearing every row all require this state.
    pub(super) fn has_loaded_rows(&self) -> bool {
        self.is_loaded() && !self.items.is_empty()
    }

    /// Replaces the rows with a freshly fetched list, bumps the epoch, marks
    /// the list loaded, and clears any earlier fetch failure.
    ///
    /// The epoch bump is what makes the index-carrying selection messages
    /// safe: a row rendered from the old list carries the old epoch, so if the
    /// list is replaced before the press is processed, the epoch no longer
    /// matches and the stale press is ignored rather than resolving its index
    /// against the new list. A navigation clears the rows without resetting
    /// the epoch, so the replacing list's epoch is bumped past the cleared
    /// one's and differs from it.
    pub(super) fn store(&mut self, items: Vec<T>) {
        self.titles.clear();
        self.labels.clear();
        self.replace_rows(items);
    }

    /// Replaces the rows like [`Self::store`], and caches one primary title
    /// and one secondary label per row by running `title` and `label` once per
    /// item, in row order. The song lists use this so each track's display
    /// title and formatted length are composed when the list is loaded — once
    /// per fetch — instead of once per row on every view refresh, which for
    /// the whole-library list is an allocation per track per refresh. Both
    /// closures see the same items the rows will render, so the caches stay
    /// index-aligned with `items`.
    pub(super) fn store_with_row_text(
        &mut self,
        items: Vec<T>,
        title: impl Fn(&T) -> String,
        label: impl Fn(&T) -> String,
    ) {
        self.titles = items.iter().map(title).collect();
        self.labels = items.iter().map(label).collect();
        self.replace_rows(items);
    }

    /// Replaces the rows like [`Self::store`], and caches one secondary label
    /// per row by running `label` once per item, in row order, leaving the
    /// primary-title cache empty. The artists list uses this because its row
    /// title is borrowed straight from the artist name and only the
    /// album-count label is composed: caching the title too would clone every
    /// name for no view-time saving. [`Self::store_with_row_text`] covers the
    /// lists that need both caches.
    pub(super) fn store_with_labels(&mut self, items: Vec<T>, label: impl Fn(&T) -> String) {
        self.titles.clear();
        self.labels = items.iter().map(label).collect();
        self.replace_rows(items);
    }

    /// Replaces `items` and bumps the list state that a replacement changes,
    /// leaving the cached row text to the caller: [`Self::store`] clears both
    /// caches, [`Self::store_with_row_text`] rebuilds both, and
    /// [`Self::store_with_labels`] rebuilds only the labels.
    fn replace_rows(&mut self, items: Vec<T>) {
        self.items = items;
        self.selected = None;
        self.library_positions = None;
        self.epoch = self.epoch.wrapping_add(1);
        self.loading = false;
        self.error = None;
        self.note = None;
    }

    /// Empties the rows and marks the list loading before a new fetch for this
    /// level is issued, so the view never shows — or lets the user press — the
    /// previous selection's rows while the new fetch is in flight. `loading`
    /// makes the view show "Loading…" instead of the list's empty wording (see
    /// `views::browse::rows::text::browse_placeholder`); the epoch is deliberately left alone, so
    /// the reply that replaces the rows still gets a bumped epoch that differs
    /// from the cleared list's and a press rendered from the old rows cannot
    /// match the new list. Any earlier failure is cleared too, so the retry
    /// shows "Loading…" rather than the stale error.
    pub(super) fn clear(&mut self) {
        self.items.clear();
        self.titles.clear();
        self.labels.clear();
        self.selected = None;
        self.library_positions = None;
        self.loading = true;
        self.error = None;
        self.note = None;
    }

    /// Records a failed fetch's report: clears the rows (a navigation already
    /// emptied them via [`Self::clear`], but a failure must never leave stale
    /// rows behind), marks the list not-loading, and stores the report so the
    /// view can show it (see `views::browse::rows::text::browse_placeholder`).
    /// The offline-cache serve in `handlers::browse::fetch` stores rows through
    /// [`Self::store`] and sets [`Self::note`] instead, so it must drop any
    /// earlier note here too.
    pub(super) fn fail(&mut self, report: String) {
        self.items.clear();
        self.titles.clear();
        self.labels.clear();
        self.selected = None;
        self.library_positions = None;
        self.loading = false;
        self.error = Some(report);
        self.note = None;
    }

    /// Records `report` for a fetch that was superseded by a stored-session
    /// change, clearing the loading flag it left behind without touching a
    /// list that has since moved on. A newer request for this level, or a
    /// reply that already completed, must keep its own state, so only a list
    /// still loading on `issued` is failed.
    pub(super) fn fail_superseded_fetch(&mut self, issued: u64, report: &str) {
        if self.loading && self.is_current(issued) {
            self.fail(report.to_string());
        }
    }
}

#[cfg(test)]
mod tests;
