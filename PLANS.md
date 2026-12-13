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

### Move the API error-cause tests out of `src/apple_music/rest/tests/transport.rs` into a focused `api_error_cause.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/transport.rs` (874 lines) holds the HTTP seam's behavioural
tests — timeouts, redirects, caps, methods — and, in one contiguous run near the top, the
network-free unit tests for `wire::api_error_cause`, the parser that turns Apple's error envelope
into the cause appended to a status message. Move that run verbatim into a new sibling
`src/apple_music/rest/tests/api_error_cause.rs`. No production code and no test body changes; the
transport behavioural tests and their helper `http_response` stay where they are.

**Ground truth verified this run.** The block is contiguous: it starts at the comment
"// The `api_error_cause` unit tests pin the parsing `UreqTransport::get`" and ends at the closing
brace of `api_error_cause_escapes_terminal_control_characters`, immediately before the comment
starting "// `ureq` turns a 4xx/5xx into a bare `Error::StatusCode`". In source order the eight
tests are `api_error_cause_prefers_the_detail`,
`api_error_cause_falls_back_to_the_title`,
`api_error_cause_skips_a_blank_detail_for_the_title`,
`api_error_cause_falls_through_a_causeless_entry_to_a_later_cause`,
`api_error_cause_prefers_an_earlier_entrys_title_to_a_later_detail`,
`api_error_cause_is_none_when_every_field_is_blank`,
`api_error_cause_is_none_without_an_envelope_or_cause`, and
`api_error_cause_escapes_terminal_control_characters`. The block defines no helper, fixture, or
constant. `api_error_cause` is imported into the parent `src/apple_music/rest/tests/mod.rs` by
`use super::wire::api_error_cause;`, so a sibling test file reaches it through `use super::*;`
exactly as `transport.rs` does today. No bullet in `docs/invariants.md` names any of the eight
tests (grepped), so no pin moves with them; the surviving
`a_post_401_is_the_auth_kind_and_carries_the_api_error_cause` pin stays in `transport.rs`.

**Approach and files.**

1. Create `src/apple_music/rest/tests/api_error_cause.rs`: a `//!` doc naming the subject (the
error-envelope cause parser the transport appends to a non-success status), then `use super::*;`,
then the eight cut tests in source order with their comments, attributes, inputs, and assertions
unchanged.
2. `src/apple_music/rest/tests/transport.rs`: cut the block, leaving the timeout, deadline,
redirect, agent-config, status-classification, retry-after, body-cap, and method tests in place.
3. `src/apple_music/rest/tests/mod.rs`: register `mod api_error_cause;` between `mod all_albums;`
and `mod browse_mappings;`, keeping the one-per-line alphabetical declarations.

**Acceptance criteria.**

- `src/apple_music/rest/tests/api_error_cause.rs` defines exactly the eight tests above with
their comments, `#[test]` attributes, inputs, and assertions unchanged;
`src/apple_music/rest/tests/transport.rs` defines none of them and its diff removes nothing
beyond the moved block.
- Test discovery lists each moved test once under `apple_music::rest::tests::api_error_cause`
with its original leaf name; `make test-one TEST=api_error_cause` runs them and passes; the
tests that stay still run and pass under `make test-one TEST=a_post_401`.
- `every_pinned_by_entry_names_a_test_its_file_defines` passes; since no pin names a moved test,
its path citations stay as they are.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md`, the other test
modules, test logic, fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/apple_music/rest/tests/` for each of the eight test names and for
`api_error_cause`: no Planned or Done entry moves these tests, and no such test module exists.
The landed `browse_mappings`, `whole_library`, and `search` splits took other subjects from this
folder. The pending empty-signed-in-library split edits `src/apple_music/tests/`, the visualizer
split edits `src/ui/views/tests/`, and the EQ argument split edits `src/cli/tests.rs`; none edits
`src/apple_music/rest/tests/`. Out of scope: production code, and the status-classification and
`a_post_401` tests that stay.

**Size.** About 85 lines of tests and comments moved verbatim, one module doc and declaration,
and no Pinned-by retargets — no production code, no test logic, and no fixture change.

## Done
