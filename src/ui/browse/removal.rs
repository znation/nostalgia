//! The destructive row removals of a [`BrowseList`]: Remove selected, Remove
//! all, Remove duplicates, and Crop (keep only the selected row). Each drops
//! rows and the cached titles and labels beside them, adjusts the recorded
//! library permutation so a later restore yields library order minus the
//! removed rows, and bumps the epoch so a press rendered before the removal is
//! rejected. The reversible row-order operations (Sort, reverse, shuffle, the
//! row moves, and the restore to library order) live beside this module in
//! [`super::ordering`].

use super::BrowseList;

/// Removes every element of `values` whose slot is marked in `removed`, in
/// one pass that keeps the survivors' order. `removed` is one flag per value.
fn remove_masked_rows<T>(values: &mut Vec<T>, removed: &[bool]) {
    debug_assert_eq!(values.len(), removed.len());
    let mut index = 0;
    values.retain(|_| {
        let keep = !removed[index];
        index += 1;
        keep
    });
}

impl<T> BrowseList<T> {
    /// Removes the showing list's selected row, with [`Self::remove_row_at`]'s
    /// whole effect: the row and its cached title and label drop, the epoch
    /// bumps, and the selection is dropped because no index names the removed
    /// row any more. Returns whether anything was removed: `false` with no
    /// selection, on a loading or failed list, or on an empty list (also when
    /// an out-of-range selection is somehow recorded; `select_row` keeps the
    /// index in range, so this is a defensive guard, not a state the handlers
    /// can produce). A one-row list with its only row selected is emptied,
    /// epoch and all.
    pub(in crate::ui) fn remove_selected_row(&mut self) -> bool {
        let Some(index) = self.selected else {
            return false;
        };
        self.remove_row_at(index)
    }

    /// Removes the row at `index` and its cached title and label, recording
    /// the removal for [`Self::restore_library_order`] so a later restore
    /// yields library order *minus* the removed row rather than re-inserting
    /// it. The caller names the row; [`Self::remove_selected_row`] passes the
    /// selection, and a caller holding a row's sentinel index (the saved-list
    /// sentinel row a saved list's last song removes) passes that index.
    ///
    /// One-shot like the reorders: the epoch is bumped because a row index
    /// that survived the removal now names a different entry, so a press
    /// rendered before the removal is rejected, and the selection is dropped
    /// because no index names the removed row any more. The removal is local
    /// to this list: the other lists, the current view, and playback are the
    /// caller's concerns. For library order the removal must keep
    /// `library_positions` a bijection over the remaining rows: entry `i` is
    /// dropped (its library index `p` leaves the list), and every remaining
    /// entry greater than `p` is decremented so the rest of the permutation
    /// still names its own row's library index. A list whose rows are still
    /// in library order keeps `library_positions: None` — there is no
    /// permutation to adjust, and [`Self::restore_library_order`]'s no-op on
    /// `None` already restores the shortened list.
    ///
    /// Returns whether anything was removed, like [`Self::move_selected`]'s
    /// observable change: `false` on a loading or failed list or on an
    /// out-of-range index.
    pub(in crate::ui) fn remove_row_at(&mut self, index: usize) -> bool {
        if self.loading || self.error.is_some() || index >= self.items.len() {
            return false;
        }
        self.items.remove(index);
        if !self.titles.is_empty() {
            // The caches turn null when the rows carry their own text (the
            // artists list), and their length follows `items` in every
            // transition that populates them, so the same index drops
            // wherever they are populated.
            self.titles.remove(index);
        }
        if !self.labels.is_empty() {
            self.labels.remove(index);
        }
        if let Some(mut positions) = self.library_positions.take() {
            let removed = positions.remove(index);
            for entry in positions.iter_mut() {
                // The removed row's library index no longer exists; the
                // surviving rows' own library indices shrink to stay a
                // permutation of `0..len`, or the inverse
                // `restore_library_order` builds would index past it.
                if *entry > removed {
                    *entry -= 1;
                }
            }
            self.library_positions = Some(positions);
        }
        // The removed index named an entry that no longer exists.
        self.selected = None;
        self.epoch = self.epoch.wrapping_add(1);
        true
    }

    /// Empties the loaded rows in place, Winamp's playlist editor's "Remove
    /// all" beside [`Self::remove_selected_row`]'s "Remove selected":
    /// `items`, `titles`, and `labels` clear together in the same lockstep
    /// [`Self::clear`] keeps (the caches' length follows `items` in every
    /// transition), the selection is dropped because no index names a row any
    /// more, and the epoch is bumped, so a row press rendered before the
    /// clear is rejected.
    ///
    /// Like the reorders the clear is one-shot, but it is not a rewrite —
    /// there is nothing to compose into [`Self::restore_library_order`]: an
    /// emptied list is trivially back in library order, so
    /// `library_positions` returns to `None` instead of packing a permutation
    /// that would restore over nothing. A list that is loading or failed is
    /// a no-op like [`Self::sort_rows_by_text`]'s guard, and so is an already
    /// empty list; the guard rejects their `loading`/`error` set, so a
    /// cleared list is simply neither loading nor failed. The request
    /// generation is left alone, like the reorder one-shots: a later fetch
    /// for this level keeps its own staleness protection (`clear()` before
    /// `begin_fetch` still runs on navigation). The clear is local to this
    /// list — the other lists, the current view, and playback are the
    /// caller's concerns. Nothing persists: a refetch or reopening the list
    /// rebuilds the rows.
    ///
    /// Returns whether anything was removed, like
    /// [`Self::remove_selected_row`]'s observable change.
    pub(in crate::ui) fn remove_all_rows(&mut self) -> bool {
        if !self.has_loaded_rows() {
            return false;
        }
        self.items.clear();
        self.titles.clear();
        self.labels.clear();
        // An emptied list is trivially in library order; no permutation
        // survives to be restored over it.
        self.library_positions = None;
        self.selected = None;
        // A rendered row's index now names an entry that no longer exists.
        self.epoch = self.epoch.wrapping_add(1);
        true
    }

    /// Keeps only the showing list's selected row, Winamp's playlist editor's
    /// `Crop` beside [`Self::remove_selected_row`]'s "Remove selected" and
    /// [`Self::remove_all_rows`]'s "Remove all": every other row drops in one
    /// pass through [`Self::remove_rows_at`], so the survivors keep their
    /// order (there is exactly one), the cached titles and labels and the
    /// `library_positions` bijection follow the same rules as repeated
    /// [`Self::remove_row_at`] calls, and the epoch bumps once per dropped row,
    /// so a press rendered before the crop is rejected. The surviving row is
    /// now the first row, so the selection is set to `Some(0)` and stays
    /// selected at the top, unlike the other removals, which drop the
    /// selection.
    ///
    /// Returns whether anything changed, like [`Self::remove_selected_row`]'s
    /// observable change: `false` with no selection, on a loading or failed
    /// list, on a list with fewer than two rows, or on a defensively
    /// out-of-range selection, with the epoch untouched. The crop is local to
    /// this list: the other lists, the current view, and playback are the
    /// caller's concerns.
    pub(in crate::ui) fn retain_selected_row(&mut self) -> bool {
        let Some(keep) = self.selected else {
            return false;
        };
        if self.loading || self.error.is_some() || self.items.len() < 2 || keep >= self.items.len()
        {
            return false;
        }
        let removed: Vec<usize> = (0..self.items.len())
            .filter(|&index| index != keep)
            .collect();
        self.remove_rows_at(&removed);
        // The crop leaves one row, now at the top; keep it selected so the
        // user can act on it again.
        self.selected = Some(0);
        true
    }

    /// Drops every row after the first whose `key` equals an earlier row's,
    /// keeping the first copy of each and the surviving rows in their current
    /// order. All the duplicates are removed in one pass over the rows and
    /// their cached titles and labels, with the library permutation adjusted
    /// from one sort of the removed library indices, instead of the
    /// `Vec::remove` shifts and full permutation sweep each duplicate used to
    /// cost. The result is exactly what removing each duplicate through
    /// [`Self::remove_row_at`] in descending index order produced: the same
    /// survivors and library permutation, and one epoch bump per dropped row,
    /// so a press rendered before the shrink is still rejected.
    ///
    /// One-shot and local to this list, like [`Self::remove_all_rows`]: the
    /// other lists, the current view, and playback are the caller's concerns.
    /// Returns whether any row was dropped; a list with no duplicate keys, or
    /// one that is loading, failed, or has fewer than two rows, changes
    /// nothing — epoch included.
    pub(in crate::ui) fn remove_duplicate_rows(&mut self, key: impl Fn(&T) -> String) -> bool {
        if self.loading || self.error.is_some() || self.items.len() < 2 {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        let mut duplicates = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            if !seen.insert(key(item)) {
                duplicates.push(index);
            }
        }
        self.remove_rows_at(&duplicates)
    }

    /// Removes the rows at `removed` — ascending, unique, in range — in one
    /// pass over each buffer. The survivors keep their order, the cached
    /// titles and labels drop at the same indices, and `library_positions`
    /// keeps the same bijection that repeated [`Self::remove_row_at`] calls
    /// would leave: each surviving row's library index drops by the number of
    /// removed library positions below it. `removed` is empty for a no-op.
    fn remove_rows_at(&mut self, removed: &[usize]) -> bool {
        if removed.is_empty() {
            return false;
        }
        let mut removed_mask = vec![false; self.items.len()];
        for &index in removed {
            removed_mask[index] = true;
        }
        remove_masked_rows(&mut self.items, &removed_mask);
        if !self.titles.is_empty() {
            remove_masked_rows(&mut self.titles, &removed_mask);
        }
        if !self.labels.is_empty() {
            remove_masked_rows(&mut self.labels, &removed_mask);
        }
        if let Some(positions) = self.library_positions.as_mut() {
            // The library indices of the removed rows, ascending, so a
            // surviving row's shift is the count of them below its own
            // library index. Read before the positions buffer is filtered.
            let mut removed_positions: Vec<usize> =
                removed.iter().map(|&index| positions[index]).collect();
            removed_positions.sort_unstable();
            remove_masked_rows(positions, &removed_mask);
            for position in positions.iter_mut() {
                *position -= removed_positions.partition_point(|&removed| removed < *position);
            }
        }
        self.selected = None;
        // One bump per removed row, matching the repeated-removal rule a
        // rendered index's validity depends on.
        self.epoch = self.epoch.wrapping_add(removed.len() as u64);
        true
    }
}
