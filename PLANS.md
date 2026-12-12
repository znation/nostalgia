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

### Move the Always On Top window-level tests out of `src/ui/tests/window_tests.rs` into a focused `always_on_top_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/window_tests.rs` (1,160 lines) still mixes boot placement and id
resolution, close requests, Always On Top, panel toggles, and shade/resize state. The Always On
Top rows are one subject: the toggle flips the flag and sets the level of every open window, a
newly opened playlist or visualization window inherits the level only while the flag holds, the
remote command flips it, and the toggle still flips with no resolved window id. Give that group a
focused sibling module and keep shrinking the parent. No production code and no test-body changes.

**Ground truth verified this run.** The seven tests form one contiguous block. It starts at the
`#[test]` immediately above `toggle_always_on_top_flips_the_flag_and_sets_the_window_level`, right
after the closing brace of `a_close_request_for_another_window_is_a_noop`, and ends at the closing
brace of `toggle_always_on_top_without_a_window_id_still_flips_the_flag`, immediately before the
`#[test]` above `toggle_about_shows_and_hides_the_panel_without_touching_playback`. The tests, in
source order, are `toggle_always_on_top_flips_the_flag_and_sets_the_window_level`,
`one_toggle_sets_the_level_of_every_open_window`,
`one_toggle_skips_a_playlist_window_waiting_for_its_close_confirmation`,
`window_opened_pins_a_playlist_window_only_while_always_on_top_holds`,
`visualization_window_opened_pins_it_only_while_always_on_top_holds`,
`remote_always_on_top_command_flips_the_flag_and_sets_the_window_level`, and
`toggle_always_on_top_without_a_window_id_still_flips_the_flag` (about 145 lines). The block has no
leading comment and defines no helper. The helpers it calls — `player_with_window_id`,
`test_player`, `assert_message_schedules_work`, `assert_message_schedules_no_work`, `update`, and
`Message` — are `pub(super)` in `src/ui/tests/support.rs` and arrive through `src/ui/tests/mod.rs`'s
`use support::*;`, which sibling modules already reach with `use super::*;`. One local helper,
`window_levels`, sits between `window_id_resolved_queries_the_main_window_position` and
`toggle_window_shade_without_a_window_id_still_flips_the_flag`; a grep of `src/` finds its only
calls at the moved block's `Message::ToggleAlwaysOnTop`, `WindowOpened`, and
`VisualizationWindowOpened` assertions, so it belongs with the group and moves too, doc comment
included.

**Approach and files.**

1. `src/ui/tests/window_tests.rs`: cut the block verbatim from the `#[test]` above
   `toggle_always_on_top_flips_the_flag_and_sets_the_window_level` through the closing brace of
   `toggle_always_on_top_without_a_window_id_still_flips_the_flag`, keeping every `#[test]`
   attribute and body. Also delete the `window_levels` helper and its doc comment from between
   `window_id_resolved_queries_the_main_window_position` and
   `toggle_window_shade_without_a_window_id_still_flips_the_flag`. Leave every other test, helper,
   comment, and import in place.
2. Create `src/ui/tests/always_on_top_tests.rs`: a `//!` doc naming the subject (the toggle sets
   the flag and every open window's level, a newly opened window inherits it only while the flag
   holds, the remote command flips it, and a missing window id still flips the flag), then
   `use super::*;`, then the cut block in source order, then the `window_levels` helper with its
   doc comment.
3. `src/ui/tests/mod.rs`: register `mod always_on_top_tests;` between `mod add_to_list_tests;`
   and `mod auto_preset_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the six Pinned-by bullets that name a moved test from
   `src/ui/tests/window_tests.rs` to `src/ui/tests/always_on_top_tests.rs` — the bullets for
   `window_opened_pins_a_playlist_window_only_while_always_on_top_holds` (adjacent-windows
   section), `visualization_window_opened_pins_it_only_while_always_on_top_holds` (visualization
   section), `toggle_always_on_top_flips_the_flag_and_sets_the_window_level`,
   `one_toggle_sets_the_level_of_every_open_window`, and
   `one_toggle_skips_a_playlist_window_waiting_for_its_close_confirmation` (Always On Top section),
   and `remote_always_on_top_command_flips_the_flag_and_sets_the_window_level` (remote-command
   section). The staying `window_id_resolved_applies_a_saved_always_on_top_level` and
   `window_level_selects_always_on_top` pins keep `window_tests.rs`, and prose is untouched.

**Acceptance criteria.**

- `src/ui/tests/always_on_top_tests.rs` defines exactly the seven tests above with their
  `#[test]` attributes, inputs, and assertions unchanged, plus the `window_levels` helper;
  `src/ui/tests/window_tests.rs` defines none of the seven and no longer defines `window_levels`;
  the parent's diff removes nothing else beyond the moved block and helper.
- Test discovery lists each moved test once under `ui::tests::always_on_top_tests` with its
  original leaf name; `make test-one TEST=always_on_top` runs them and passes; the window tests
  that stay (`window_id_resolved_applies_a_saved_always_on_top_level`,
  `window_level_selects_always_on_top`, the close-request tests, and the shade/resize tests) still
  run.
- Behavior is unchanged: `Message::ToggleAlwaysOnTop` flips the flag and sets the main window's
  level each way; with the playlist and visualization windows open one toggle sets all three
  levels and flips back; a playlist window awaiting its close confirmation is skipped; opening a
  playlist or visualization window pins it only while `always_on_top` holds and only for that
  open window's id; `Command::AlwaysOnTop` flips the flag each way; and `ToggleAlwaysOnTop` with
  no resolved window id flips the flag while scheduling no work.
- Every Pinned-by bullet naming a moved test cites `src/ui/tests/always_on_top_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `window_tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/ui/tests/` for the seven test names and `always_on_top_tests`: no such module or plan exists.
The finished `window_tests.rs` splits moved the playlist window, shade, deferred-quit, window
title, docking, and resize tests; the docking split's record says `window_levels` was outside its
block and unused by it, and no split names these seven tests. The pending changes move save-sync
reply tests out of `save_list_tests.rs` and split `browse_context_tests.rs`; neither touches
`window_tests.rs`. Out of scope: production code, the panel-toggle tests
(`toggle_about_*`, `toggle_file_info_*`, `toggle_options_*`), the close-request tests, the
shade/resize tests, `make_current_track_known`, and any assertion or wording change.

**Size.** Seven adjacent tests plus one local helper (about 175 lines) moved verbatim, one module
doc and registration, and six documentation retargets — no production code, no test logic, and no
helper visibility change.

## Done
