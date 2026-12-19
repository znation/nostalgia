//! The reversible row-order operations of a [`BrowseList`]: Sort, reverse,
//! shuffle, move one place or all the way to an edge, move one row to another
//! row's place, and the restore to library order, plus the permutation
//! helpers they share.
//!
//! Each reorder is one-shot over the loaded rows and their cached titles and
//! labels: it bumps the list's epoch because a rendered row's index now names
//! a different entry, and it composes into the permutation
//! [`BrowseList::restore_library_order`] later inverts. The destructive row
//! removals live beside this module in [`super::removal`]; the fetch,
//! selection, loading, and failure state machine lives in the parent module.

use super::{BrowseList, RowEdge};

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
        if !self.is_loaded() || to >= self.items.len() {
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

    /// Moves the selected row all the way to the first ([`RowEdge::Top`]) or
    /// last ([`RowEdge::Bottom`]) row, Winamp's Shift+Alt+Up/Down edge move
    /// beside [`Self::move_selected`]'s one-place move. One-shot like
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
    pub(in crate::ui) fn move_selected_to_edge(&mut self, edge: RowEdge) {
        let Some(from) = self.selected else {
            return;
        };
        let to = match edge {
            RowEdge::Top => 0,
            RowEdge::Bottom => self.items.len().saturating_sub(1),
        };
        if !self.is_loaded() || from >= self.items.len() || from == to {
            return;
        }
        // One allocation for the whole crossing, like [`Self::move_selected`]'s
        // first move, then swapped in step through the walk.
        let mut positions = self
            .library_positions
            .take()
            .unwrap_or_else(|| (0..self.items.len()).collect());
        let sign = match edge {
            RowEdge::Top => -1,
            RowEdge::Bottom => 1,
        };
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

    /// Moves the row at `from` to `to`, the drag-reorder counterpart of
    /// [`Self::move_selected_to_edge`]'s crossing: the stretch between the two
    /// rows shifts one place at a time with the exact same swap pattern, so
    /// `items`, the cached titles and labels, and the library permutation move
    /// in lockstep, the identity permutation is allocated once before the walk
    /// when it is `None`, the selection lands on the moved row at `to`, and one
    /// call bumps the epoch once for the whole move. The crossing composes with
    /// [`Self::sort_rows_by_text`], [`Self::reverse_rows`], and
    /// [`Self::shuffle_rows`] into the permutation [`Self::restore_library_order`]
    /// undoes, like every other reorder. An out-of-range `from` or `to`, a
    /// loading or failed list, and `from == to` change nothing and bump
    /// nothing.
    pub(in crate::ui) fn move_row_from_to(&mut self, from: usize, to: usize) {
        if !self.is_loaded() || from >= self.items.len() || to >= self.items.len() || from == to {
            return;
        }
        // One allocation for the whole crossing, like
        // [`Self::move_selected_to_edge`]'s, then swapped in step through the
        // walk.
        let mut positions = self
            .library_positions
            .take()
            .unwrap_or_else(|| (0..self.items.len()).collect());
        let sign = if to > from { 1 } else { -1 };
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
        // The moved row is now at `to`, and the epoch bump invalidates every
        // press rendered from the old order.
        self.selected = Some(to);
        self.epoch = self.epoch.wrapping_add(1);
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
        if self.items.len() < 2 || !self.is_loaded() {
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
