# Plans

Planned features, written by the plan loop and implemented by the feature loop.
Each plan: goal, approach, files touched, acceptance criteria. Move finished plans to Done.

> **Steward drift note (2026-10-06; condensed 2026-10-23 by the steward role).** This note
> tracked the initial prompt's two commitments — a "very close if not pixel-perfect" classic
> Winamp UI and Apple Music as the library — while the build caught up. Both are now reflected
> in the shipped app and the usage reference: the Winamp chrome (base-skin palette,
> bevel layer, custom title bar, title bands, Now Playing LCD, browse selection and row
> styling, compact and mini transport strips) and the Apple Music library (REST browse and
> search behind the `AppleMusicService` seam with the sample library as fallback, and preview
> playback through the audio seam). The per-landing detail this note once carried is retired
> here; `PLANS-DONE.md` holds the individual entries, and no current brief-vs-build drift is
> known. Standing lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

### Move the row-removal tests out of `src/ui/browse/tests.rs` into a focused `remove_rows.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/browse/tests.rs` (789 lines) mixes row moves and sorting, row selection,
row removal, and the cached row text. Thirteen adjacent tests pin one subject: removing a row by
index, removing the selected row, removing duplicates, removing every row, and the no-op guards
those removals share with a loading or failed list. Move them verbatim into a new child module
`src/ui/browse/tests/remove_rows.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` above
`remove_row_at_drops_an_arbitrary_row_and_bumps_the_epoch`, immediately after the closing brace
of `move_selected_is_a_noop_without_a_selection_at_an_edge_or_while_loading`, and ends at the
closing brace of `remove_selected_row_is_a_noop_without_a_selection_while_loading_or_failed`,
immediately before the `#[test]` above `sort_leaves_a_failed_list_holding_rows_untouched`. In
source order the thirteen tests are `remove_row_at_drops_an_arbitrary_row_and_bumps_the_epoch`,
`remove_selected_row_drops_the_selection_and_bumps_the_epoch`,
`remove_selected_row_drops_the_cached_text_with_the_row`,
`removing_a_sorted_row_restores_library_order_minus_it`,
`removing_from_an_unreordered_list_leaves_no_permutation_to_adjust`,
`remove_duplicates_keeps_the_first_copy_and_bumps_the_epoch`,
`remove_duplicate_rows_with_no_duplicates_is_a_noop`,
`removing_duplicates_after_a_reorder_keeps_the_restore_a_permutation`,
`removing_several_duplicates_keeps_every_buffer_and_the_permutation_aligned`,
`remove_all_rows_empties_the_buffers_drops_the_selection_and_bumps_the_epoch`,
`remove_all_rows_twice_sees_the_second_clear_noop`,
`remove_all_rows_is_a_noop_while_loading_or_failed`, and
`remove_selected_row_is_a_noop_without_a_selection_while_loading_or_failed`. The block defines no
helper, fixture, or constant of its own: each test calls the file-private `loaded` helper (or
`BrowseList::new` plus `store_with_row_text` for the cached-text test), which a child module
reaches through `use super::*;` exactly as `src/settings/tests/bookmarks.rs` reaches its parent.
`docs/invariants.md` pins all thirteen under the browse row-removal section (the three
`remove_all_rows_*` bullets and the ten `remove_*`/`removing_*` bullets) with `(in
`src/ui/browse/tests.rs`)` bullets; the guarantee prose names `BrowseList::remove_*` and the
handlers, not this file.

**Approach and files.**

1. Create `src/ui/browse/tests/remove_rows.rs`: a `//!` doc naming the subject (removing a row,
the selected row, duplicates, or every row, with its epoch bump and the no-op guards for a
loading or failed list), then `use super::*;`, then the thirteen cut tests in source order with
their comments, `#[test]` attributes, inputs, and assertions unchanged.
2. `src/ui/browse/tests.rs`: cut the block; leave the move, sort, select-row, cache-note, and
`restore_library_order` tests in place.
3. `src/ui/browse/tests.rs`: add `mod remove_rows;` immediately after the `loaded` helper and
before the first `#[test]`, matching the one-declaration-per-line style of
`src/settings/tests.rs`.
4. `docs/invariants.md`: retarget every Pinned-by bullet for a moved test from
`src/ui/browse/tests.rs` to `src/ui/browse/tests/remove_rows.rs`. No guarantee wording changes,
and nothing visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/`
comparison do not apply.

**Acceptance criteria.**

- `src/ui/browse/tests/remove_rows.rs` defines exactly the thirteen tests above with their
comments, `#[test]` attributes, inputs, and assertions unchanged, in source order;
`src/ui/browse/tests.rs` defines none of them, still defines `loaded`,
`sort_leaves_a_failed_list_holding_rows_untouched`, the select-row tests, and the move tests, and
its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `ui::browse::tests::remove_rows` with its
original leaf name; `make test-one TEST=ui::browse::tests::remove_rows` runs them and passes, and
`make test-one TEST=ui::browse::tests::sort_leaves_a_failed_list_holding_rows_untouched` still
runs and passes.
- Every `Pinned by` bullet for a moved test cites `src/ui/browse/tests/remove_rows.rs`, and no
remaining bullet cites `src/ui/browse/tests.rs` for a moved test, so
`every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/browse/` for each of the thirteen test names and for
`remove_rows`: no Planned or pending entry moves these tests, and no such module exists. The
archive records only where these tests were first added or pinned. The in-flight EQ-arguments
split edits `src/cli/tests.rs`, the empty-library split edits `src/apple_music/tests/`, and the
pending API error-cause split edits `src/apple_music/rest/tests/`; none edits `src/ui/browse/` or
the browse row-removal section of `docs/invariants.md`. Out of scope: production code, the
ordering/move and select-row tests that stay, and `docs/usage.md`.

**Size.** About 285 lines of tests and comments moved verbatim, one module doc and declaration,
and thirteen Pinned-by path retargets — no production code, no test logic, and no fixture change.

### Move the display and window preference round-trip tests out of `src/settings/tests.rs` into a focused `display_and_window_fields.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` still mixes the per-line preference round trips with the
snapshot, preset, list, and token tests. Five adjacent tests pin one subject: the display choices
(the elapsed/remaining time readout and the visualizer mode with its legacy boolean) and the
window choices (autoscroll, panel visibility, and always-on-top), including how each falls back
when its saved word is malformed or unknown. Move them verbatim into a new sibling
`src/settings/tests/display_and_window_fields.rs`. No production code and no test-body changes;
`to_text_round_trips_every_field`, `from_text_ignores_a_leading_utf8_bom`, `shade_*`, and every
other test stay where they are.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]`
attribute above `time_display_round_trips_both_words_and_ignores_unknown_values`, immediately
after the closing brace of `to_text_round_trips_every_field`, and ends at the closing brace of
`always_on_top_round_trips_and_ignores_malformed_values`, immediately before the `#[test]` above
`from_text_ignores_a_leading_utf8_bom`. In source order the five tests are
`time_display_round_trips_both_words_and_ignores_unknown_values`,
`visualizer_mode_round_trips_and_reads_the_legacy_boolean`,
`autoscroll_round_trips_and_ignores_malformed_values`,
`panel_visibility_round_trips_and_ignores_malformed_values`, and
`always_on_top_round_trips_and_ignores_malformed_values`. The block defines no helper, fixture,
or constant of its own; the tests call only `Settings` and `VisualizerMode`, both of which reach
a sibling through `use super::*;` exactly as `src/settings/tests/bookmarks.rs` does. They do not
use `state_with_every_field_set` or the parent's `saved_playlist` import, which stay in
`src/settings/tests.rs` for the tests that remain.

`docs/invariants.md` names four of the five in `**Pinned by.**` bullets that cite
`src/settings/tests.rs` — `time_display_round_trips_both_words_and_ignores_unknown_values`,
`visualizer_mode_round_trips_and_reads_the_legacy_boolean`,
`panel_visibility_round_trips_and_ignores_malformed_values`, and
`always_on_top_round_trips_and_ignores_malformed_values` — and names the fifth,
`autoscroll_round_trips_and_ignores_malformed_values`, only in the settings persistence prose
that says where the autoscroll choice pinning lives, also citing `src/settings/tests.rs`. No
guarantee wording depends on this file.

**Approach and files.**

1. Create `src/settings/tests/display_and_window_fields.rs`: a `//!` doc naming the subject (the
time readout, visualizer mode, autoscroll, panel visibility, and always-on-top settings fields
and their malformed-value fallbacks), then `use super::*;`, then the five cut tests in source
order with their `#[test]` attributes, inputs, and assertions unchanged.
2. `src/settings/tests.rs`: cut the block, leaving `to_text_round_trips_every_field`,
`from_text_ignores_a_leading_utf8_bom`, `shade_round_trips_and_ignores_malformed_values`,
`state_with_every_field_set`, and every other test and helper in place; remove nothing else from
the file.
3. `src/settings/tests.rs`: register `mod display_and_window_fields;` between `mod bookmarks;` and
`mod line_breaks;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that cite `src/settings/tests.rs` for
these tests, and the autoscroll prose mention, to cite
`src/settings/tests/display_and_window_fields.rs`. No guarantee wording changes, and nothing
visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do not
apply.

**Acceptance criteria.**

- `src/settings/tests/display_and_window_fields.rs` defines exactly the five tests above with their
`#[test]` attributes, inputs, and assertions unchanged, in source order;
`src/settings/tests.rs` defines none of them and still defines
`to_text_round_trips_every_field`, `from_text_ignores_a_leading_utf8_bom`,
`shade_round_trips_and_ignores_malformed_values`, `state_with_every_field_set`, and the existing
sibling `mod` declarations, and its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under
`settings::tests::display_and_window_fields` with its original leaf name;
`make test-one TEST=display_and_window_fields` runs them and passes, and the tests that stay still
run and pass under `make test-one TEST=from_text_ignores_a_leading_utf8_bom`.
- Every `Pinned by` bullet for a moved test and the autoscroll prose mention cite
`src/settings/tests/display_and_window_fields.rs`, and no remaining bullet cites
`src/settings/tests.rs` for a moved test, so
`every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/settings/` for each of the five test names and for
`display_and_window_fields`: no Planned or Done entry moves these tests, and no such module
exists. The landed `bookmarks`, `line_breaks`, `parse_reports`, `resume_and_notes`, `saved_lists`,
and `window_state` splits took other blocks; the `window_state` entry left panel visibility and
always-on-top explicitly in place, and those five tests have stayed since. The pending
`eq_arguments` and `api_error_cause` feature changes edit `src/cli/tests.rs` and
`src/apple_music/rest/tests/`, and the two in-flight EQ branches edit only the `## Command line`
section of `docs/invariants.md`; the pending `remove_rows` plan adds a browse-tests entry and
edits no settings file. None edits `src/settings/tests.rs` or the settings persistence sections.
Out of scope: production code, the tests that stay, and every other `src/settings/tests.rs`
subject.

**Size.** About 135 lines of tests moved verbatim, one module doc and declaration, and five path
retargets in `docs/invariants.md` — no production code, no test logic, and no fixture change.

## Done
