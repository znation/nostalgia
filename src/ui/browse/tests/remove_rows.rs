//! Browse row-removal tests: dropping a row, the selected row, duplicates, or
//! every row, each with its epoch bump, and the no-op guards a loading or failed
//! list shares.

use super::*;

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
