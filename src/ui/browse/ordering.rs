//! The row-order operations of a [`BrowseList`]: Sort, reverse, shuffle, move all the way to an
//! edge, and the restore to library order, plus the permutation helpers they share — and the
//! destructive siblings [`BrowseList::remove_selected_row`], [`BrowseList::remove_all_rows`],
//! [`BrowseList::remove_duplicate_rows`], and [`BrowseList::retain_selected_row`], which drop the
//! selected row, empty the list, keep only the first copy of each row, or keep only the selected
//! row instead of moving its rows.
//!
//! Each reorder is one-shot over the loaded rows and their cached titles and
//! labels: it bumps the list's epoch because a rendered row's index now names
//! a different entry, and it composes into the permutation
//! [`BrowseList::restore_library_order`] later inverts. The fetch, selection,
//! loading, and failure state machine lives in the parent module.

use super::BrowseList;

/// Applies the permutation `order` to `values` in place: entry `i` takes the
/// value that was at `order[i]`. Each cycle is walked once, swapping the
/// values into place, so no element is cloned; `visited` is scratch marking
/// the slots already placed and is reset before each buffer. The caller passes
/// the same `order` for the rows and their cached text, so all three stay
/// index-aligned.
///
/// `order` must be a permutation of `0..values.len()`; every caller builds one
/// (a stable sort's index order, a reversal, [`shuffled_order`], or the
/// composition/inverse of those in [`BrowseList::apply_reorder`] and
/// [`BrowseList::restore_library_order`]).
fn apply_permutation<T>(values: &mut [T], order: &[usize], visited: &mut [bool]) {
    debug_assert_eq!(values.len(), order.len());
    debug_assert_eq!(values.len(), visited.len());
    visited.fill(false);
    for start in 0..values.len() {
        if visited[start] {
            continue;
        }
        let mut current = start;
        loop {
            visited[current] = true;
            let source = order[current];
            if source == start {
                break;
            }
            values.swap(current, source);
            current = source;
        }
    }
}

/// A permutation of `0..len` from a Fisher–Yates shuffle driven by splitmix64
/// seeded with `seed`. Pure: the same `len` and `seed` always give the same
/// order, and `len` 0 and 1 give `[]` and `[0]`.
pub(in crate::ui) fn shuffled_order(len: usize, seed: u64) -> Vec<usize> {
    let mut state = seed;
    let mut draw = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut order: Vec<usize> = (0..len).collect();
    for i in (1..len).rev() {
        let pick = draw().checked_rem(i as u64 + 1).unwrap_or(0) as usize;
        order.swap(i, pick);
    }
    order
}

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
    /// Reorders the loaded rows by the text `key` returns, compared lowercased
    /// so the order ignores case, in `descending` order when that flag holds.
    /// Keys that compare equal keep their current (library) order: the sort is
    /// stable in whichever direction is asked for, so a descending sort is the
    /// exact reverse of the ascending one wherever the keys differ. Cached
    /// titles and labels follow the rows, the epoch is bumped, and the
    /// permutation composes into
    /// the one [`Self::restore_library_order`] inverts — a descending sort is
    /// one reorder, not a sort chained with a reversal, so restoring after it
    /// stays one step.
    pub(in crate::ui) fn sort_rows_by_text(
        &mut self,
        key: impl Fn(&T) -> String,
        descending: bool,
    ) {
        self.reorder_with(|items| {
            let keys: Vec<Option<String>> = items
                .iter()
                .map(|item| Some(key(item).to_lowercase()))
                .collect();
            Self::sorted_indices(&keys, descending)
        });
    }

    /// Reorders the loaded rows by the ordering `key` returns, one-shot like
    /// [`Self::sort_rows_by_text`]; a `None` key — a row with no reported
    /// length, track number, or year — sorts last in either direction.
    pub(in crate::ui) fn sort_rows_by_optional_key<K>(
        &mut self,
        key: impl Fn(&T) -> Option<K>,
        descending: bool,
    ) where
        K: Ord,
    {
        self.reorder_with(|items| {
            let keys: Vec<Option<K>> = items.iter().map(key).collect();
            Self::sorted_indices(&keys, descending)
        });
    }

    /// The stable index order of `keys`: entry `i` names the row that moves to
    /// position `i`. A `None` key sorts last whichever way `descending` goes,
    /// and equal keys keep their current (library) order.
    fn sorted_indices<K: Ord>(keys: &[Option<K>], descending: bool) -> Vec<usize> {
        let mut order: Vec<usize> = (0..keys.len()).collect();
        if descending {
            order.sort_by(|&left, &right| {
                match (keys[left].as_ref(), keys[right].as_ref()) {
                    // Both known: largest first. A missing key never outranks
                    // a known one, so the missing rows stay at the end.
                    (Some(left), Some(right)) => right.cmp(left),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                }
            });
        } else {
            order.sort_by(
                |&left, &right| match (keys[left].as_ref(), keys[right].as_ref()) {
                    (Some(left), Some(right)) => left.cmp(right),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                },
            );
        }
        order
    }

    /// Reverses the loaded rows in place, one-shot like [`Self::sort_rows_by_text`]:
    /// the cached titles and labels follow the rows, the epoch is bumped, the
    /// selection is dropped, and the reversal composes into the permutation
    /// [`Self::restore_library_order`] undoes. A list with fewer than two
    /// rows or one still loading or failed is a no-op.
    pub(in crate::ui) fn reverse_rows(&mut self) {
        self.reorder_with(|items| (0..items.len()).rev().collect());
    }

    /// Shuffles the loaded rows in place by [`shuffled_order`]`(len, seed)`,
    /// one-shot like [`Self::reverse_rows`]: cached titles and labels follow
    /// the rows, the epoch is bumped (even when the permutation happens to be
    /// the identity), the selection is dropped, and the shuffle composes into
    /// the permutation [`Self::restore_library_order`] undoes. A list with
    /// fewer than two rows or one still loading or failed is a no-op.
    pub(in crate::ui) fn shuffle_rows(&mut self, seed: u64) {
        self.reorder_with(|items| shuffled_order(items.len(), seed));
    }

    /// Moves the selected row one place up (`down` false) or down, keeping it
    /// selected at its new index so repeated calls keep moving it. One-shot
    /// like [`Self::reverse_rows`]: cached titles and labels follow the rows,
    /// the epoch is bumped, and the swap composes with [`Self::sort_rows_by_text`],
    /// [`Self::reverse_rows`], and [`Self::shuffle_rows`] into the permutation
    /// [`Self::restore_library_order`] undoes. With nothing selected, the
    /// selected row already at the edge it would move past, or the list
    /// loading or failed, nothing changes.
    ///
    /// The move swaps the row and its cached title and label in place, and
    /// swaps the two entries in the saved library permutation, rather than
    /// rebuilding the whole list through a permutation like Sort and Shuffle
    /// do. Only the first move after a store allocates the identity
    /// permutation it then keeps in step; every later move of a held key is a
    /// constant number of swaps, so moving a row in a large library does not
    /// deep-copy every row's strings on each key repeat.
    pub(in crate::ui) fn move_selected(&mut self, down: bool) {
        let Some(from) = self.selected else {
            return;
        };
        let to = if down {
            from.saturating_add(1)
        } else {
            match from.checked_sub(1) {
                Some(to) => to,
                None => return,
            }
        };
        if self.loading || self.error.is_some() || to >= self.items.len() {
            return;
        }
        self.items.swap(from, to);
        if !self.titles.is_empty() {
            self.titles.swap(from, to);
        }
        if !self.labels.is_empty() {
            self.labels.swap(from, to);
        }
        match &mut self.library_positions {
            Some(positions) => positions.swap(from, to),
            None => {
                let mut positions: Vec<usize> = (0..self.items.len()).collect();
                positions.swap(from, to);
                self.library_positions = Some(positions);
            }
        }
        // The moved row is now at `to`, and the epoch bump invalidates every
        // press rendered from the old order.
        self.selected = Some(to);
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// Moves the selected row all the way to the first row (`bottom` false) or
    /// the last row, Winamp's Shift+Alt+Up/Down edge move beside
    /// [`Self::move_selected`]'s one-place move. One-shot like
    /// [`Self::move_selected`]: cached titles and labels follow the rows, the
    /// epoch is bumped (once, for the whole crossing), the selection stays on
    /// the moved row now at the edge, and the crossing composes with
    /// [`Self::sort_rows_by_text`], [`Self::reverse_rows`], and
    /// [`Self::shuffle_rows`] into the permutation
    /// [`Self::restore_library_order`] undoes. With nothing selected, the
    /// selected row already at the target edge, a selection outside the rows,
    /// or the list loading or failed, nothing changes — so a held-key repeat
    /// after the first press is itself a no-op.
    ///
    /// The crossing walks the stretch between the row and the edge one place
    /// at a time with [`Self::move_selected`]'s exact swap pattern, so the
    /// cached-titles-and-labels / library-permutation lockstep is kept by
    /// construction: the identity permutation is allocated once before the
    /// walk when it is `None`, like [`Self::move_selected`]'s on-demand
    /// allocation, and swapped in step with `items` and the caches. The walk
    /// is O(rows crossed) and one-shot, unlike the one-place move's O(1) per
    /// repeat: a press already at the edge allocates and swaps nothing.
    pub(in crate::ui) fn move_selected_to_edge(&mut self, bottom: bool) {
        let Some(from) = self.selected else {
            return;
        };
        let to = if bottom {
            self.items.len().saturating_sub(1)
        } else {
            0
        };
        if self.loading || self.error.is_some() || from >= self.items.len() || from == to {
            return;
        }
        // One allocation for the whole crossing, like [`Self::move_selected`]'s
        // first move, then swapped in step through the walk.
        let mut positions = self
            .library_positions
            .take()
            .unwrap_or_else(|| (0..self.items.len()).collect());
        let sign = if bottom { 1 } else { -1 };
        let mut current = from as i64;
        let target = to as i64;
        while current != target {
            let next = current + sign;
            self.items.swap(current as usize, next as usize);
            if !self.titles.is_empty() {
                self.titles.swap(current as usize, next as usize);
            }
            if !self.labels.is_empty() {
                self.labels.swap(current as usize, next as usize);
            }
            positions.swap(current as usize, next as usize);
            current = next;
        }
        self.library_positions = Some(positions);
        // The moved row is now at the edge, and the epoch bump invalidates
        // every press rendered from the old order.
        self.selected = Some(to);
        self.epoch = self.epoch.wrapping_add(1);
    }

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

    /// Applies the permutation `order` computes from the rows, unless the list
    /// has fewer than two rows or is still loading or failed, in which case
    /// nothing changes.
    fn reorder_with(&mut self, order: impl FnOnce(&[T]) -> Vec<usize>) {
        // A loading list's rows are being replaced by a fetch, so reordering
        // them would be undone (or raced) by the reply; the documented
        // guarantee is that Sort while loading changes nothing. The app's
        // transitions empty the rows in `clear` before setting `loading`, but
        // this check pins the guarantee independently of that ordering. The
        // same holds for a failed list, whose rows `fail` clears today.
        if self.items.len() < 2 || self.loading || self.error.is_some() {
            return;
        }
        let order = order(&self.items);
        self.apply_reorder(order);
    }

    /// Applies the permutation `order` (entry `i` names the current row that
    /// moves to position `i`) and records it for [`Self::restore_library_order`].
    fn apply_reorder(&mut self, order: Vec<usize>) {
        // Keep the total permutation back to library order: a later reorder
        // composes with it instead of overwriting it, so restoring after any
        // number of reorders still yields the order the rows were stored in.
        self.library_positions = Some(match self.library_positions.take() {
            Some(positions) => order.iter().map(|&index| positions[index]).collect(),
            None => order.clone(),
        });
        // The selection names a row in the old order, which this reorder (and
        // the epoch bump) just invalidated.
        self.selected = None;
        self.reorder_rows(&order);
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// Whether the rows are in library order: true exactly while none of
    /// [`Self::sort_rows_by_text`], [`Self::reverse_rows`], [`Self::shuffle_rows`], or
    /// [`Self::move_selected`] has reordered them since they were stored. The
    /// Playlists list reads this as "the saved sentinel rows are in
    /// `saved_playlists` order", since [`Self::restore_library_order`] treats
    /// the same `None` permutation as already in library order.
    pub(in crate::ui) fn in_library_order(&self) -> bool {
        self.library_positions.is_none()
    }

    /// Undoes every [`Self::sort_rows_by_text`], [`Self::reverse_rows`], [`Self::shuffle_rows`],
    /// and [`Self::move_selected`] since the rows were stored, putting `items` (and
    /// the cached titles and labels) back in library order and
    /// bumping the epoch because the indices a rendered row emits now name
    /// other entries. The selection follows the row it named to that row's
    /// restored position. Returns the restored index of the selected row, or
    /// `None` when nothing is selected, so a caller can reveal it; a list that
    /// is not sorted — or whose rows have since been replaced — returns the
    /// current in-range selection without reordering, so callers can restore
    /// unconditionally.
    pub(in crate::ui) fn restore_library_order(&mut self) -> Option<usize> {
        let current_selection = self.selected.filter(|&index| index < self.items.len());
        let Some(positions) = self.library_positions.take() else {
            return current_selection;
        };
        if positions.len() != self.items.len() {
            return current_selection;
        }
        // `positions[i]` is the library index of the row at `i`; invert it to
        // rebuild library order from the reordered buffers.
        let mut inverse = vec![0; positions.len()];
        for (current, &library) in positions.iter().enumerate() {
            inverse[library] = current;
        }
        // The selected index names a row in the old order; `positions` maps it
        // to that same row's library position before the rows move.
        let restored_selection = self
            .selected
            .and_then(|index| positions.get(index).copied());
        self.selected = restored_selection;
        self.reorder_rows(&inverse);
        self.epoch = self.epoch.wrapping_add(1);
        restored_selection
    }

    /// Reorders `items`, and the cached `titles` and `labels` when they are
    /// populated, by the permutation `order`: entry `i` of each buffer takes
    /// the value that was at `order[i]`. Reordering all three together keeps
    /// each row's cached title and label beside it. [`Self::apply_reorder`] and
    /// [`Self::restore_library_order`] both go through this, so neither can
    /// forget one of the caches.
    ///
    /// The rows move through the permutation's cycles in place. The earlier
    /// rebuild cloned every row and both cached strings, so a sort or Back's
    /// restore of a whole-library list deep-copied every owned field (each
    /// song's id, title, artist, album, and preview URL) just to reorder it.
    fn reorder_rows(&mut self, order: &[usize]) {
        let mut visited = vec![false; order.len()];
        apply_permutation(&mut self.items, order, &mut visited);
        if !self.titles.is_empty() {
            apply_permutation(&mut self.titles, order, &mut visited);
        }
        if !self.labels.is_empty() {
            apply_permutation(&mut self.labels, order, &mut visited);
        }
    }
}
