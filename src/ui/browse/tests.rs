//! Tests for [`BrowseList`]: row storage, the cached row text and labels, the
//! selection epoch, and the row-order operations the `ordering` submodule supplies.

use super::{BrowseList, RowEdge};

/// A loaded list of `items`, with the epoch [`BrowseList::store`] gives it.
fn loaded(items: &[&str]) -> BrowseList<String> {
    let mut list = BrowseList::new(false);
    list.store(items.iter().map(|item| item.to_string()).collect());
    list
}

#[test]
fn move_selected_swaps_with_the_neighbour_and_keeps_the_selection() {
    let mut list = loaded(&["a", "b", "c"]);
    list.selected = Some(1);
    list.move_selected(true);
    assert_eq!(list.items, ["a", "c", "b"]);
    assert_eq!(list.selected(), Some(2));
    list.move_selected(false);
    list.move_selected(false);
    assert_eq!(list.items, ["b", "a", "c"]);
    assert_eq!(list.selected(), Some(0));
    let _ = list.restore_library_order();
    assert_eq!(list.items, ["a", "b", "c"]);
}

// Ctrl+Up/Down's selection step cannot leave the list: at either edge the
// step is a no-op and the selection stays, and a loading or failed list or
// an empty selection is one too.
#[test]
fn move_selection_keeps_the_selection_at_the_edges_and_on_no_selection() {
    let mut list = loaded(&["a", "b", "c"]);
    list.selected = Some(0);
    assert_eq!(list.move_selection(false), None);
    assert_eq!(list.selected(), Some(0));
    list.selected = Some(2);
    assert_eq!(list.move_selection(true), None);
    assert_eq!(list.selected(), Some(2));

    list.selected = None;
    assert_eq!(list.move_selection(true), None);
    assert_eq!(list.move_selection(false), None);
    assert_eq!(list.selected(), None);

    list.selected = Some(1);
    list.loading = true;
    assert_eq!(list.move_selection(true), None);
    assert_eq!(list.selected(), Some(1));
    list.loading = false;
    list.error = Some("fetch failed".to_string());
    assert_eq!(list.move_selection(false), None);
    assert_eq!(list.selected(), Some(1));
}

#[test]
fn move_selected_swaps_cached_text_and_still_restores_library_order() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["a".to_string(), "b".to_string(), "c".to_string()],
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    list.selected = Some(2);
    list.move_selected(false);
    list.move_selected(false);
    assert_eq!(list.items, ["c", "a", "b"]);
    assert_eq!(list.titles, ["title-c", "title-a", "title-b"]);
    assert_eq!(list.labels, ["label-c", "label-a", "label-b"]);

    let _ = list.restore_library_order();

    assert_eq!(list.items, ["a", "b", "c"]);
    assert_eq!(list.titles, ["title-a", "title-b", "title-c"]);
    assert_eq!(list.labels, ["label-a", "label-b", "label-c"]);
}

/// Sort records a permutation; a later move has to swap two entries inside
/// it, not replace or drop it, or Back would return the sorted order rather
/// than library order.
#[test]
fn move_after_a_sort_composes_so_restore_still_returns_library_order() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["b".to_string(), "a".to_string(), "c".to_string()],
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    list.sort_rows_by_text(|item| item.clone(), false);
    assert_eq!(list.items, ["a", "b", "c"]);
    list.selected = Some(1);

    list.move_selected(true);

    // The moved list is neither the sorted order nor library order, so
    // the restore below cannot pass without undoing the move too.
    assert_eq!(list.items, ["a", "c", "b"]);
    assert_eq!(list.titles, ["title-a", "title-c", "title-b"]);
    assert_eq!(list.labels, ["label-a", "label-c", "label-b"]);

    let _ = list.restore_library_order();

    // Library order is the order the rows were stored in, not the sorted
    // one: "b" first, so Back undoes the sort as well as the move.
    assert_eq!(list.items, ["b", "a", "c"]);
    assert_eq!(list.titles, ["title-b", "title-a", "title-c"]);
    assert_eq!(list.labels, ["label-b", "label-a", "label-c"]);
}

#[test]
fn storing_row_text_bumps_the_epoch_that_revises_cached_rows() {
    // The browse row cache keys on the epoch instead of rescanning each
    // row's title and label every view, so a text change must revise the
    // epoch. `store_with_row_text` and `store_with_labels` are the two
    // paths that install cached text for a freshly loaded list.
    let mut songs = BrowseList::new(false);
    let before = songs.epoch;
    songs.store_with_row_text(
        vec!["a".to_string()],
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    let stored = songs.epoch;
    assert_ne!(stored, before, "storing a loaded list revises its epoch");

    songs.store_with_row_text(
        vec!["a".to_string()],
        |_| "another title".to_string(),
        |_| "another label".to_string(),
    );
    assert_ne!(
        songs.epoch, stored,
        "changed cached row text revises the epoch"
    );

    let mut artists = BrowseList::new(false);
    let before = artists.epoch;
    artists.store_with_labels(vec!["a".to_string()], |_| "1 album".to_string());
    assert_ne!(
        artists.epoch, before,
        "storing cached labels revises the epoch"
    );
}

#[test]
fn reordering_moves_rows_without_cloning_them() {
    // Reorder paths used to rebuild every buffer by cloning each row, so
    // they required `T: Clone`. A row that deliberately does not implement
    // Clone proves they now move the rows through the permutation instead.
    #[derive(Debug, PartialEq)]
    struct Unclonable(String);

    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec![
            Unclonable("b".to_string()),
            Unclonable("a".to_string()),
            Unclonable("c".to_string()),
        ],
        |row| format!("title-{}", row.0),
        |row| format!("label-{}", row.0),
    );

    list.sort_rows_by_text(|row| row.0.clone(), false);
    assert_eq!(
        list.items,
        ["a", "b", "c"].map(|value| Unclonable(value.to_string()))
    );
    assert_eq!(list.titles, ["title-a", "title-b", "title-c"]);
    assert_eq!(list.labels, ["label-a", "label-b", "label-c"]);

    list.reverse_rows();
    assert_eq!(
        list.items,
        ["c", "b", "a"].map(|value| Unclonable(value.to_string()))
    );
    assert_eq!(list.titles, ["title-c", "title-b", "title-a"]);

    let _ = list.restore_library_order();
    assert_eq!(
        list.items,
        ["b", "a", "c"].map(|value| Unclonable(value.to_string()))
    );
    assert_eq!(list.titles, ["title-b", "title-a", "title-c"]);
    assert_eq!(list.labels, ["label-b", "label-a", "label-c"]);
}

#[test]
fn sort_walks_disjoint_cycles_and_keeps_cached_text_aligned() {
    // The sort key sends each row to a position with this source order:
    // [0, 3, 1, 2, 5, 4, 6] — fixed points at 0 and 6, a 3-cycle over
    // 1..=3, and a 2-cycle over 4 and 5. A reorder that swapped each slot
    // with `order[slot]` once instead of walking the cycles would leave
    // this list wrong, even though smaller single-cycle reorders pass.
    let rank = |item: &str| match item {
        "a" => 0,
        "c" => 2,
        "d" => 3,
        "b" => 1,
        "f" => 5,
        "e" => 4,
        "g" => 6,
        other => panic!("unexpected item {other}"),
    };
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["a", "c", "d", "b", "f", "e", "g"]
            .into_iter()
            .map(str::to_string)
            .collect(),
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );

    list.sort_rows_by_text(|item| rank(item).to_string(), false);

    assert_eq!(list.items, ["a", "b", "c", "d", "e", "f", "g"]);
    assert_eq!(
        list.titles,
        [
            "title-a", "title-b", "title-c", "title-d", "title-e", "title-f", "title-g"
        ]
    );
    assert_eq!(
        list.labels,
        [
            "label-a", "label-b", "label-c", "label-d", "label-e", "label-f", "label-g"
        ]
    );

    let _ = list.restore_library_order();

    assert_eq!(list.items, ["a", "c", "d", "b", "f", "e", "g"]);
    assert_eq!(
        list.titles,
        [
            "title-a", "title-c", "title-d", "title-b", "title-f", "title-e", "title-g"
        ]
    );
    assert_eq!(
        list.labels,
        [
            "label-a", "label-c", "label-d", "label-b", "label-f", "label-e", "label-g"
        ]
    );
}

// The edge move swaps through the stretch between the row and the edge
// with the one-place move's exact pattern, so every buffer and the library
// permutation shift in step and the selection lands on the moved row.
#[test]
fn move_selected_to_edge_shifts_rows_cached_text_and_permutation_in_step() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec![
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
            "d".to_string(),
        ],
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    list.selected = Some(1);
    let epoch = list.epoch;

    list.move_selected_to_edge(RowEdge::Top);

    assert_eq!(list.items, ["b", "a", "c", "d"]);
    assert_eq!(list.titles, ["title-b", "title-a", "title-c", "title-d"]);
    assert_eq!(list.labels, ["label-b", "label-a", "label-c", "label-d"]);
    assert_eq!(list.selected(), Some(0));
    assert_eq!(list.library_positions, Some(vec![1, 0, 2, 3]));
    assert_eq!(list.epoch, epoch.wrapping_add(1));

    list.selected = Some(2);
    list.move_selected_to_edge(RowEdge::Bottom);
    assert_eq!(list.items, ["b", "a", "d", "c"]);
    assert_eq!(list.titles, ["title-b", "title-a", "title-d", "title-c"]);
    assert_eq!(list.selected(), Some(3));
    assert_eq!(list.library_positions, Some(vec![1, 0, 3, 2]));

    let _ = list.restore_library_order();
    assert_eq!(list.items, ["a", "b", "c", "d"]);
}

#[test]
fn move_selected_to_edge_is_a_noop_without_a_selection_at_an_edge_while_loading_or_failed() {
    let mut list = loaded(&["a", "b", "c"]);
    let epoch = list.epoch;
    list.move_selected_to_edge(RowEdge::Bottom);
    assert_eq!((list.epoch, list.selected()), (epoch, None));
    list.selected = Some(0);
    list.move_selected_to_edge(RowEdge::Top);
    list.selected = Some(2);
    list.move_selected_to_edge(RowEdge::Bottom);
    list.selected = Some(5);
    list.move_selected_to_edge(RowEdge::Top);
    assert_eq!(list.items, ["a", "b", "c"]);
    assert_eq!(list.library_positions, None);
    assert_eq!(list.epoch, epoch);
    list.selected = Some(1);
    list.loading = true;
    list.move_selected_to_edge(RowEdge::Top);
    list.loading = false;
    list.error = Some("offline".to_string());
    list.move_selected_to_edge(RowEdge::Bottom);
    assert_eq!(list.items, ["a", "b", "c"]);
    assert_eq!((list.epoch, list.selected()), (epoch, Some(1)));
}

// A press whose row already sits at the target edge allocates and swaps
// nothing, so a held second press after the first is itself a no-op.
#[test]
fn move_selected_to_edge_repeats_noop_once_the_row_is_at_the_edge() {
    let mut list = loaded(&["a", "b", "c", "d"]);
    list.selected = Some(3);
    list.move_selected_to_edge(RowEdge::Top);
    assert_eq!(list.items, ["d", "a", "b", "c"]);
    list.selected = Some(0);
    list.move_selected_to_edge(RowEdge::Top);
    let epoch = list.epoch;
    let positions = list.library_positions.clone();
    list.move_selected_to_edge(RowEdge::Top);
    assert_eq!(list.items, ["d", "a", "b", "c"]);
    assert_eq!(list.library_positions, positions);
    assert_eq!((list.epoch, list.selected()), (epoch, Some(0)));

    // The same held-repeat no-op guards the bottom edge: the first press
    // after the top move still moves, the repeat does not.
    list.selected = Some(0);
    list.move_selected_to_edge(RowEdge::Bottom);
    assert_eq!(list.items, ["a", "b", "c", "d"]);
    let epoch = list.epoch;
    list.move_selected_to_edge(RowEdge::Bottom);
    assert_eq!(list.items, ["a", "b", "c", "d"]);
    assert_eq!((list.epoch, list.selected()), (epoch, Some(3)));
}

// Sort records a permutation and the edge move swaps into it, so the
// restore that Back performs returns to library order, and one more move
// afterwards still composes with the saved permutation.
#[test]
fn sort_then_edge_moves_restore_library_order_with_one_more_move_still_composing() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        ["pear", "apple", "mango", "kiwi"]
            .iter()
            .map(|item| (*item).to_string())
            .collect(),
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    list.sort_rows_by_text(|item| item.clone(), false);
    assert_eq!(list.items, ["apple", "kiwi", "mango", "pear"]);

    list.selected = Some(2);
    list.move_selected_to_edge(RowEdge::Top);
    assert_eq!(list.items, ["mango", "apple", "kiwi", "pear"]);
    list.selected = Some(3);
    list.move_selected_to_edge(RowEdge::Top);
    assert_eq!(list.items, ["pear", "mango", "apple", "kiwi"]);

    // A neighbour swap composes with the saved permutation.
    list.selected = Some(1);
    list.move_selected(true);

    assert_eq!(list.restore_library_order(), Some(2));
    assert_eq!(list.items, ["pear", "apple", "mango", "kiwi"]);
    assert_eq!(list.selected(), Some(2));
    assert_eq!(list.items[2], "mango");
}

#[test]
fn move_selected_is_a_noop_without_a_selection_at_an_edge_or_while_loading() {
    let mut list = loaded(&["a", "b", "c"]);
    let epoch = list.epoch;
    list.move_selected(true);
    assert_eq!((list.epoch, list.selected()), (epoch, None));
    list.selected = Some(0);
    list.move_selected(false);
    list.selected = Some(2);
    list.move_selected(true);
    assert_eq!(list.items, ["a", "b", "c"]);
    assert_eq!((list.epoch, list.selected()), (epoch, Some(2)));
    list.selected = Some(1);
    list.loading = true;
    list.move_selected(true);
    assert_eq!(list.items, ["a", "b", "c"]);
    assert_eq!((list.epoch, list.selected()), (epoch, Some(1)));
}

#[test]
fn remove_row_at_drops_an_arbitrary_row_and_bumps_the_epoch() {
    let mut list = loaded(&["a", "b", "c"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 2), Some(false));

    assert!(list.remove_row_at(1));

    assert_eq!(list.items, ["a", "c"]);
    assert_eq!(list.selected(), None);
    assert_eq!(list.epoch, epoch.wrapping_add(1));

    // An index past the shortened list is the same defensive no-op the
    // selected-row removal guards.
    assert!(!list.remove_row_at(2));
    assert_eq!(list.items, ["a", "c"]);
    assert_eq!(list.epoch, epoch.wrapping_add(1));
}

#[test]
fn remove_selected_row_drops_the_selection_and_bumps_the_epoch() {
    let mut list = loaded(&["a", "b", "c"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 1), Some(false));

    assert!(list.remove_selected_row());

    assert_eq!(list.items, ["a", "c"]);
    assert_eq!(list.selected(), None);
    assert_eq!(list.epoch, epoch.wrapping_add(1));
    // The rows were still in library order, so the removal left no
    // materialized permutation to adjust.
    assert_eq!(list.library_positions, None);

    // A one-row list empties: the last row is removably there.
    let mut list = loaded(&["only"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));
    assert!(list.remove_selected_row());
    assert!(list.items.is_empty());
    assert_eq!(list.epoch, epoch.wrapping_add(1));
}

#[test]
fn remove_selected_row_drops_the_cached_text_with_the_row() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["a".to_string(), "b".to_string(), "c".to_string()],
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    assert_eq!(list.select_row(list.epoch, 1), Some(false));

    list.remove_selected_row();

    assert_eq!(list.titles, ["title-a", "title-c"]);
    assert_eq!(list.labels, ["label-a", "label-c"]);
}

#[test]
fn removing_a_sorted_row_restores_library_order_minus_it() {
    // The removal must keep `library_positions` a permutation of the
    // remaining rows: deleting a middle entry and then restoring has to
    // yield the library order without the removed row, not a collapsed or
    // out-of-bounds permutation.
    let mut list = loaded(&["banana", "apple", "cherry"]);
    list.sort_rows_by_text(|item| item.clone(), false);
    assert_eq!(list.items, ["apple", "banana", "cherry"]);
    assert_eq!(list.selected(), None);
    assert_eq!(list.select_row(list.epoch, 0), Some(false));

    list.remove_selected_row();

    assert_eq!(list.items, ["banana", "cherry"]);
    let _ = list.restore_library_order();
    assert_eq!(list.items, ["banana", "cherry"]);
}

#[test]
fn removing_from_an_unreordered_list_leaves_no_permutation_to_adjust() {
    let mut list = loaded(&["a", "b", "c"]);
    assert!(list.library_positions.is_none());
    assert_eq!(list.select_row(list.epoch, 1), Some(false));

    list.remove_selected_row();

    assert_eq!(list.items, ["a", "c"]);
    // The rows are still in library order, so no materialized permutation
    // appears; restore's no-op on `None` already yields the shortened
    // order.
    assert!(list.library_positions.is_none());
    let _ = list.restore_library_order();
    assert_eq!(list.items, ["a", "c"]);
}

#[test]
fn remove_duplicates_keeps_the_first_copy_and_bumps_the_epoch() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["b", "a", "b", "c", "a"]
            .into_iter()
            .map(String::from)
            .collect(),
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 1), Some(false));

    assert!(list.remove_duplicate_rows(|item| item.clone()));

    assert_eq!(list.items, ["b", "a", "c"]);
    assert_eq!(list.titles, ["title-b", "title-a", "title-c"]);
    assert_eq!(list.labels, ["label-b", "label-a", "label-c"]);
    assert_eq!(list.selected(), None);
    // Each dropped copy is a row removal, and every row removal bumps the
    // epoch: two later copies dropped means two bumps.
    assert_eq!(list.epoch, epoch.wrapping_add(2));
    assert_eq!(list.library_positions, None);
}

#[test]
fn remove_duplicate_rows_with_no_duplicates_is_a_noop() {
    let mut list = loaded(&["a", "b", "c"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 1), Some(false));

    assert!(!list.remove_duplicate_rows(|item| item.clone()));

    assert_eq!(list.items, ["a", "b", "c"]);
    assert_eq!(list.epoch, epoch);
    assert_eq!(list.selected(), Some(1));

    // The guard rejects a loading or failed list and a list too short to hold
    // a duplicate, without touching rows, selection, or epoch.
    let mut list = loaded(&["a", "a"]);
    list.selected = Some(1);
    let epoch = list.epoch;
    list.loading = true;
    assert!(!list.remove_duplicate_rows(|item| item.clone()));
    list.loading = false;
    list.error = Some("boom".to_string());
    assert!(!list.remove_duplicate_rows(|item| item.clone()));
    assert_eq!(list.items, ["a", "a"]);
    assert_eq!(list.selected(), Some(1));
    assert_eq!(list.epoch, epoch);

    let mut list = loaded(&["only"]);
    let epoch = list.epoch;
    assert!(!list.remove_duplicate_rows(|item| item.clone()));
    assert_eq!(list.items, ["only"]);
    assert_eq!(list.epoch, epoch);
}

#[test]
fn removing_duplicates_after_a_reorder_keeps_the_restore_a_permutation() {
    // Reverse then dedupe drops the first copy in the showing order, which is
    // the library's first "a": restoring yields library order minus the copy
    // the dedupe dropped, with no row lost or duplicated.
    let mut list = loaded(&["a", "b", "c", "a"]);
    list.reverse_rows();
    assert_eq!(list.items, ["a", "c", "b", "a"]);

    assert!(list.remove_duplicate_rows(|item| item.clone()));

    assert_eq!(list.items, ["a", "c", "b"]);
    let _ = list.restore_library_order();
    assert_eq!(list.items, ["b", "c", "a"]);
}

#[test]
fn removing_several_duplicates_keeps_every_buffer_and_the_permutation_aligned() {
    // Reversed, the first copy of each id in showing order is its last copy in
    // library order, so dedupe drops a, b, and c's earlier copies. All three
    // cached buffers must drop the same rows, the epoch must bump once per
    // dropped copy, and restoring must yield library order minus the dropped
    // copies — with no survivor lost or duplicated.
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["a", "b", "c", "d", "a", "b", "c"]
            .into_iter()
            .map(String::from)
            .collect(),
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    list.reverse_rows();
    let epoch = list.epoch;

    assert!(list.remove_duplicate_rows(|item| item.clone()));

    assert_eq!(list.items, ["c", "b", "a", "d"]);
    assert_eq!(list.titles, ["title-c", "title-b", "title-a", "title-d"]);
    assert_eq!(list.labels, ["label-c", "label-b", "label-a", "label-d"]);
    assert_eq!(list.epoch, epoch.wrapping_add(3));
    let _ = list.restore_library_order();
    assert_eq!(list.items, ["d", "a", "b", "c"]);
    assert_eq!(list.titles, ["title-d", "title-a", "title-b", "title-c"]);
    assert_eq!(list.labels, ["label-d", "label-a", "label-b", "label-c"]);
}

#[test]
fn remove_all_rows_empties_the_buffers_drops_the_selection_and_bumps_the_epoch() {
    let mut list = BrowseList::new(false);
    list.store_with_row_text(
        vec!["a".to_string(), "b".to_string(), "c".to_string()],
        |item| format!("title-{item}"),
        |item| format!("label-{item}"),
    );
    // Sort first so there is a materialized permutation to drop and a
    // selection into the reordered rows.
    list.sort_rows_by_text(|item| item.clone(), false);
    assert_eq!(list.select_row(list.epoch, 2), Some(false));
    assert!(list.library_positions.is_some());
    let epoch = list.epoch;

    assert!(list.remove_all_rows());

    assert_eq!(list.titles, Vec::<String>::new());
    assert_eq!(list.labels, Vec::<String>::new());
    assert_eq!(list.selected(), None);
    assert!(!list.loading);
    assert_eq!(list.error, None);
    // An emptied list is trivially back in library order: no permutation
    // survives to be restored over nothing.
    assert_eq!(list.library_positions, None);
    assert_eq!(list.epoch, epoch.wrapping_add(1));
}

#[test]
fn remove_all_rows_twice_sees_the_second_clear_noop() {
    let mut list = loaded(&["a", "b"]);
    list.sort_rows_by_text(|item| item.clone(), false);
    assert!(list.remove_all_rows());
    let epoch = list.epoch;

    assert!(!list.remove_all_rows());

    assert_eq!(list.epoch, epoch);
    assert_eq!(list.items, Vec::<String>::new());
}

#[test]
fn remove_all_rows_is_a_noop_while_loading_or_failed() {
    let mut list = loaded(&["a", "b"]);
    list.selected = Some(1);
    let epoch = list.epoch;

    list.loading = true;
    assert!(!list.remove_all_rows());
    assert_eq!(list.items, ["a", "b"].map(String::from));
    assert_eq!(list.selected(), Some(1));
    assert_eq!(list.epoch, epoch);

    list.loading = false;
    list.error = Some("boom".to_string());
    assert!(!list.remove_all_rows());
    assert_eq!(list.items, ["a", "b"].map(String::from));
    assert_eq!(list.selected(), Some(1));
    assert_eq!(list.epoch, epoch);
}

#[test]
fn remove_selected_row_is_a_noop_without_a_selection_while_loading_or_failed() {
    let mut list = loaded(&["a", "b"]);
    let epoch = list.epoch;
    assert!(!list.remove_selected_row());
    assert_eq!((list.items.len(), list.epoch), (2, epoch));

    list.selected = Some(1);
    list.loading = true;
    assert!(!list.remove_selected_row());
    assert_eq!(list.items, ["a", "b"]);
    assert_eq!(list.selected(), Some(1));
    assert_eq!(list.epoch, epoch);

    list.loading = false;
    list.error = Some("boom".to_string());
    assert!(!list.remove_selected_row());
    assert_eq!(list.items, ["a", "b"]);
    assert_eq!(list.selected(), Some(1));
    assert_eq!(list.epoch, epoch);
    assert_eq!(list.library_positions, None);
}

#[test]
fn sort_leaves_a_failed_list_holding_rows_untouched() {
    let mut list = loaded(&["b", "a"]);
    list.error = Some("boom".to_string());
    let epoch = list.epoch;

    list.sort_rows_by_text(|item| item.clone(), false);

    assert_eq!(list.items, ["b", "a"]);
    assert_eq!(list.epoch, epoch);
    assert!(list.library_positions.is_none());
}

#[test]
fn select_row_records_a_press_and_reports_the_second_one() {
    let mut list = loaded(&["one", "two"]);
    let epoch = list.epoch;

    assert_eq!(list.selected(), None);
    assert_eq!(list.select_row(epoch, 1), Some(false));
    assert_eq!(list.selected(), Some(1));
    // The second press on the same row is the double-click's open.
    assert_eq!(list.select_row(epoch, 1), Some(true));
    assert_eq!(list.selected(), Some(1));
    // A press on another row moves the selection without opening.
    assert_eq!(list.select_row(epoch, 0), Some(false));
    assert_eq!(list.selected(), Some(0));
}

#[test]
fn select_row_rejects_a_stale_epoch_or_out_of_range_index() {
    let mut list = loaded(&["one", "two"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));

    // A stale epoch and an out-of-range index both leave the existing
    // selection untouched, so the press cannot move or open it.
    assert_eq!(list.select_row(epoch.wrapping_add(1), 0), None);
    assert_eq!(list.selected(), Some(0));
    assert_eq!(list.select_row(epoch, 9), None);
    assert_eq!(list.selected(), Some(0));
}

#[test]
fn replacing_clearing_or_failing_rows_drops_the_selection() {
    let mut list = loaded(&["one", "two"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));
    list.store(vec!["three".to_string()]);
    assert_eq!(list.selected(), None);

    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));
    list.clear();
    assert_eq!(list.selected(), None);

    list.store(vec!["four".to_string()]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));
    list.fail("boom".to_string());
    assert_eq!(list.selected(), None);
}

#[test]
fn restore_library_order_keeps_the_selected_row_selected() {
    let mut list = loaded(&["banana", "apple", "cherry"]);
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));

    list.sort_rows_by_text(|item| item.clone(), false);
    assert_eq!(list.selected(), None, "sorting drops the stale selection");
    assert_eq!(list.items, ["apple", "banana", "cherry"]);

    // Select "apple" in the sorted order, then restore: it stays selected at
    // its library position, and the returned index is that position.
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 0), Some(false));
    assert_eq!(list.restore_library_order(), Some(1));
    assert_eq!(list.items, ["banana", "apple", "cherry"]);
    assert_eq!(list.selected(), Some(1));
    assert_eq!(list.items[list.selected().unwrap()], "apple");

    // With no reorder pending, a restore returns the current selection
    // without touching the rows.
    let epoch = list.epoch;
    assert_eq!(list.select_row(epoch, 2), Some(false));
    assert_eq!(list.restore_library_order(), Some(2));
    assert_eq!(list.items, ["banana", "apple", "cherry"]);
    assert_eq!(list.selected(), Some(2));
}

// The offline-cache serve sets `note` beside the rows; every transition that
// replaces the rows or records a failure drops it, like `error`, so a stale
// "cached library" marker can never survive onto a later list.
#[test]
fn replacing_or_clearing_or_failing_a_list_drops_the_cache_note() {
    use crate::settings::cache::CACHED_LIBRARY_NOTE;

    let mut list = loaded(&["a", "b"]);
    list.note = Some(CACHED_LIBRARY_NOTE.to_string());

    list.store(vec!["live".to_string()]);
    assert_eq!(list.note, None, "a fresh live load is not a cached serve");

    list.note = Some(CACHED_LIBRARY_NOTE.to_string());
    list.clear();
    assert_eq!(list.note, None, "a navigation starts a fresh fetch");

    list.note = Some(CACHED_LIBRARY_NOTE.to_string());
    list.fail("boom".to_string());
    assert_eq!(list.note, None, "a failure without a cache has no note");
}
