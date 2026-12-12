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

_None yet._

### Move the context menu's saved-playlist rows out of `browse_context_tests.rs` into a focused `browse_context_saved_list_rows_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_context_tests.rs` (1,227 lines) still mixes the right press, the
per-level menu contents, the Add-to-list rows, the saved-playlist rows, the closed-menu row, and
the right-press epoch tests. The saved-playlist rows are one subject: which Playlists-level rows
offer Rename, Delete, and the moves, and what the `Delete list` and `Rename list` rows do
(including their guards). Give that group a focused sibling module and keep shrinking the parent.
No production code and no test-body changes.

**Ground truth verified this run.** The five tests form one contiguous block. It starts at the
`#[test]` above `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`,
immediately after the closing brace of
`an_add_list_to_list_row_opens_the_panel_for_the_saved_lists_stored_ids`, and ends at the closing
brace of `a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection`, immediately before
the `#[test]` above `a_menu_row_on_a_closed_menu_still_runs_its_action`. The tests, in source
order, are `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`,
`a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu`,
`a_delete_list_row_changes_nothing_for_a_library_row_or_no_selection`,
`a_rename_list_row_opens_the_prefilled_naming_panel_and_closes_the_menu`, and
`a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection` (about 290 lines). The block
defines no helper function and no module-level `use`; its only closures are local to test bodies.
The helpers it calls, `right_press` and `run_context_action`, are `pub(super)` in the parent and
are still called by tests that stay (the Add-to-list rows, the closed-menu row, and the right-press
tests) and by the sibling `browse_context_*` modules, so they remain in the parent and arrive
through an import. `BrowseContextAction` comes from the parent's
`use super::super::message::BrowseContextAction;` header; `handlers`, `CurrentView`,
`test_player`, `sample_playlist`, `update`, `Message`, `assert_no_task`, and the fully qualified
`crate::settings::SavedPlaylist` arrive through `mod.rs`'s globs.

**Approach and files.**

1. `src/ui/tests/browse_context_tests.rs`: cut the one contiguous block from the `#[test]` above
   `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist` through the closing
   brace of `a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection`, keeping every
   comment and `#[test]` attribute. Leave every other test, helper, comment, and import in place;
   no visibility changes.
2. Create `src/ui/tests/browse_context_saved_list_rows_tests.rs`: a `//!` doc naming the subject
   (which Playlists-level context rows are offered for a saved list, and the Delete list and
   Rename list rows with their guards), then
   `use super::super::message::BrowseContextAction;`, then
   `use super::browse_context_tests::{right_press, run_context_action};`, then `use super::*;`,
   then the cut block verbatim.
3. `src/ui/tests/mod.rs`: register `mod browse_context_saved_list_rows_tests;` between
   `mod browse_context_row_action_tests;` and `mod browse_context_tests;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: retarget the eight Pinned-by bullets that name a moved test from
   `src/ui/tests/browse_context_tests.rs` to
   `src/ui/tests/browse_context_saved_list_rows_tests.rs`: in `## Browse row context menu` the
   bullets for `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`,
   `a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu`,
   `a_delete_list_row_changes_nothing_for_a_library_row_or_no_selection`,
   `a_rename_list_row_opens_the_prefilled_naming_panel_and_closes_the_menu`, and
   `a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection`; and in
   `## Saved playlists` the bullets for
   `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`,
   `a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu`, and
   `a_delete_list_row_changes_nothing_for_a_library_row_or_no_selection`. No prose sentence
   changes: the Saved-playlists prose that names `browse_context_tests.rs` cites the remote album
   and artist append tests, not these five, so it keeps that path. The pins of the staying tests
   keep `browse_context_tests.rs`, and `PLANS-DONE.md`/`BUGS-FIXED.md` history is untouched.

**Acceptance criteria.**

- `src/ui/tests/browse_context_saved_list_rows_tests.rs` defines exactly the five tests above with
  their comments, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/ui/tests/browse_context_tests.rs` defines none of them; the parent's diff removes nothing
  else beyond the moved block.
- Test discovery lists each moved test once under
  `ui::tests::browse_context_saved_list_rows_tests` with its original leaf name; `make test-one
  TEST=browse_context_saved_list_rows` runs them and passes; the browse-context tests that stay
  (`context_rows_for_lists_each_levels_actions`, the Add-to-list and Add list to list rows,
  `a_menu_row_on_a_closed_menu_still_runs_its_action`, and the right-press tests) still run.
- Behavior is unchanged: on `CurrentView::Playlists`, `context_rows_for` offers Delete list,
  Rename list, and the move rows only for a selected saved-list sentinel row with the right
  neighbours, and offers none of them on the other levels or for a selected library playlist row;
  a Delete list row removes the selected saved entry, leaves the fetched library row, clears the
  selection, and closes the menu; a Delete list message on no selection, a library row, or
  another view schedules no task and changes nothing; a Rename list row opens the naming panel
  prefilled with the saved name and the rename target and closes the menu; a Rename list message
  on no selection or a library row schedules no task, leaves the panel closed, and leaves the
  rename target unset.
- Every Pinned-by bullet naming a moved test cites
  `src/ui/tests/browse_context_saved_list_rows_tests.rs` in both sections, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `browse_context_tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/ui/tests/` for the five test names and `browse_context_saved_list_rows`: no such module
exists and no plan moves these tests. The finished `browse_context_play_add_tests.rs` split
explicitly left the saved-list Delete/Rename rows where they are, and the finished
`browse_context_row_action_tests.rs` split listed the saved-list rows as out of scope. The
pending plans move save-sync reply tests out of `save_list_tests.rs` and panel shortcut tests out
of `src/ui/shortcuts/tests.rs`; neither touches `browse_context_tests.rs`. Out of scope:
production code, the right-press tests, `context_rows_for_lists_each_levels_actions`, the
Add-to-list/Add-list/Add-all rows, the closed-menu row, the shared helpers, and any assertion or
wording change.

**Size.** Five adjacent tests plus their comments (about 290 lines) moved verbatim, one module doc
and registration, two helper imports, and eight documentation retargets — no production code, no
test logic, and no helper visibility change.

## Done
