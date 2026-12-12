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

### Move the save-merge and merge-base tests out of `src/settings/file_store/tests.rs` into a focused `save_merge.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/file_store/tests.rs` (1,385 lines) already delegates path resolution, read
refusals, and report text to child modules, but still mixes the settings file's privacy, sweep,
temp-write, and round-trip tests with the behavior that decides what a save does when another
store has changed the file: merging field by field, racing saves, refusing a file it cannot read,
unknown and damaged lines, the visualization-window-size field, reverting a value after a save,
and advancing the merge base through a failed directory sync. Give that last subject its own
child module so the save-merge guarantees read in one place. No production code and no test-body
changes.

**Ground truth verified this run.** The nine tests form one contiguous block. It starts at the
comment "// Two players can run at once against one settings file. …" immediately above
`a_save_keeps_a_setting_another_store_changed_since_this_store_loaded`, and ends at the closing
brace of `the_merge_base_advances_when_a_published_write_fails_its_directory_sync`, immediately
before the comment above `file_store_saves_and_loads_a_bare_file_name_in_the_current_directory`.
The tests, in source order, are
`a_save_keeps_a_setting_another_store_changed_since_this_store_loaded`,
`a_save_racing_another_save_keeps_both_values` (carries `#[cfg(unix)]`),
`a_save_refuses_to_overwrite_a_file_it_cannot_read_for_the_merge`,
`settings_merge_read_report_names_the_file_cause_and_loss`,
`a_save_keeps_a_known_setting_when_the_file_has_an_unknown_key`,
`a_save_with_a_damaged_known_line_does_not_merge_the_files_other_values`,
`a_save_keeps_a_visualization_window_size_another_store_changed_since_this_store_loaded`,
`a_value_changed_back_to_its_loaded_value_after_a_save_is_saved`, and
`the_merge_base_advances_when_a_published_write_fails_its_directory_sync`. The block defines no
helper function and has no module-level or body-local `use`; the `#[cfg(unix)]` attribute travels
with the racing test. Every name it uses — `FileStore`, `Settings`, `scratch_dir`,
`settings_merge_read_report`, `Path`/`PathBuf`, and `std::fs` — is in scope in the parent `tests`
module, and the sibling `src/settings/file_store/tests/read_guards.rs` shows that a child module
reaches such names through `use super::*;`.

**Approach and files.**

1. `src/settings/file_store/tests.rs`: cut the block verbatim, comments and `#[test]` attributes
   included. In its place, the file goes from the closing brace of
   `file_store_save_then_load_returns_the_same_settings` straight to the comment above
   `file_store_saves_and_loads_a_bare_file_name_in_the_current_directory`. Register
   `mod save_merge;` immediately after the existing `mod report_text;` at the top.
2. New `src/settings/file_store/tests/save_merge.rs`: a `//!` doc naming the save-merge subject
   (merging with another store's file, a racing save, an unreadable file, unknown and damaged
   lines, the visualization-window-size field, reverting after a save, and the merge base through
   a failed directory sync), then `use super::*;`, then the block in source order.
3. `docs/invariants.md`: retarget the nine Pinned-by bullets that name a moved test from
   `src/settings/file_store/tests.rs` to `src/settings/file_store/tests/save_merge.rs`: the
   `a_save_racing_another_save_keeps_both_values` bullet;
   `a_save_keeps_a_setting_another_store_changed_since_this_store_loaded` (pinned twice);
   `a_save_keeps_a_known_setting_when_the_file_has_an_unknown_key`;
   `a_save_with_a_damaged_known_line_does_not_merge_the_files_other_values`;
   `a_save_refuses_to_overwrite_a_file_it_cannot_read_for_the_merge`;
   `settings_merge_read_report_names_the_file_cause_and_loss`;
   `a_value_changed_back_to_its_loaded_value_after_a_save_is_saved`; and
   `the_merge_base_advances_when_a_published_write_fails_its_directory_sync`. In the same
   section's merge paragraph, retarget the `src/settings/file_store/tests.rs` path that follows a
   parenthetical naming a moved test to the new module. The parenthetical citations of the
   staying `a_save_with_nothing_to_merge_renders_the_snapshot_once`,
   `a_save_that_merges_another_store_renders_the_merged_snapshot`,
   `a_save_whose_file_still_holds_this_stores_write_skips_the_merge`, and
   `a_save_after_another_store_rewrote_the_file_merges_again` keep `tests.rs`, and
   `a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded` is cited without
   a path; guarantee wording is unchanged. The visualization-window-size merge test carries no
   pin.

**Acceptance criteria.**

- `src/settings/file_store/tests/save_merge.rs` defines exactly the nine tests above with their
  comments, `#[cfg(unix)]`, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/settings/file_store/tests.rs` defines none of them; the diff removes nothing else from
  `tests.rs` beyond the block.
- Test discovery lists each moved test once under `settings::file_store::tests::save_merge` with
  its original leaf name; `make test-one TEST=save_merge` runs them and passes; the merge tests
  that stay in `tests.rs` (`a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded`,
  `a_save_with_nothing_to_merge_renders_the_snapshot_once`,
  `a_save_whose_file_still_holds_this_stores_write_skips_the_merge`,
  `a_save_after_another_store_rewrote_the_file_merges_again`, and
  `a_save_that_merges_another_store_renders_the_merged_snapshot`) still run.
- Behavior is unchanged: two stores that changed different fields keep both values after either
  saves; a save whose existing file cannot be read is refused and leaves the file byte for byte;
  a recognized but unappliable line skips the merge and keeps this process's snapshot; and after
  a save publishes a change through a failed directory sync, reverting the field to the loaded
  value leaves the reverted value on disk.
- Every Pinned-by bullet naming a moved test cites `src/settings/file_store/tests/save_merge.rs`,
  so the repo-hygiene check `every_pinned_by_entry_names_a_test_its_file_defines` passes; the
  prose citations of the moved tests cite the new module and the prose for the staying tests is
  untouched.
- `make check` exits 0; production code, `docs/usage.md`, the other `file_store` test modules, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/settings/file_store/` for the nine test names and `save_merge`: no `save_merge` module exists
and no plan moves these tests. The finished `read_guards.rs`, `path_resolution.rs`, and
`report_text.rs` splits moved other tests out of this file; the finished Play URL plan that added
`a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded` did not move the
merge tests. The pending plans split `chrome.rs` (Preferences overlays) and `src/settings/tests.rs`
(window state), neither of which touches `src/settings/file_store/tests.rs`. Out of scope:
production code, the staying merge tests listed above, every other `file_store/tests.rs` test, the
`varied_settings` helper, and any assertion or wording change.

**Size.** Nine adjacent tests plus their comments (about 360 lines) moved verbatim, one module
registration and the invariant retargets — no production code and no test logic.

### Move the panel-opening shortcut tests out of `src/ui/shortcuts/tests.rs` into a focused `panel_shortcuts_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/shortcuts/tests.rs` (1,285 lines) still mixes the default binding table with
several subjects. The panel-opening shortcuts are one contiguous block of ten tests: Ctrl+J for
Jump to time, Ctrl+P for Preferences, Ctrl+Shift+E for the visualization window, Ctrl+L for Play
URL, L for the library panel, Ctrl+S for Save list, Ctrl+D for Bookmarks, and the saved-chord
overrides for save-list, the library panel, and bookmarks. Move them verbatim into
`src/ui/shortcuts/tests/panel_shortcuts_tests.rs`, beside the existing `saved_keymap_tests.rs`, so
the panel-opening bindings and their overrides read in one place. No production code and no
test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]`
immediately above `message_for_maps_ctrl_j_to_jump_time` (after the closing brace of
`ctrl_shift_1_needs_exactly_control_and_shift`) and ends at the closing brace of
`a_saved_bookmarks_chord_replaces_ctrl_d`, immediately before the `#[test]` above
`message_for_jump_file_maps_up_and_down_and_falls_back`. It holds ten tests in source order:
`message_for_maps_ctrl_j_to_jump_time`, `a_saved_save_list_chord_replaces_ctrl_s`,
`message_for_maps_ctrl_p_to_preferences`,
`message_for_maps_ctrl_shift_e_to_the_visualization_window`,
`message_for_maps_ctrl_l_to_play_url`, `message_for_maps_l_to_the_library_panel`,
`a_saved_library_panel_chord_replaces_l`, `message_for_maps_ctrl_s_to_save_list`,
`message_for_maps_ctrl_d_to_the_bookmarks_panel`, and
`a_saved_bookmarks_chord_replaces_ctrl_d` (about 267 lines). The block has no local `use` and no
helper function of its own (its only `fn` items are the ten tests). The names it uses — `Keymap`,
`message_for`, `message_for_with`, `key_pressed`, `digit_pressed`, the `assert_maps!` and
`assert_unbound!` macros, `Key`, `Modifiers`, `Message`, and `key` — all stay in `tests.rs` and
reach a child module through `use super::*;`.

**Approach and files.**

1. `src/ui/shortcuts/tests.rs`: cut the one contiguous block from the `#[test]` above
   `message_for_maps_ctrl_j_to_jump_time` through the closing brace of
   `a_saved_bookmarks_chord_replaces_ctrl_d`, keeping every `#[test]` attribute and comment.
   Leave every other test, helper, and macro in place.
2. `src/ui/shortcuts/tests.rs`: insert `mod panel_shortcuts_tests;` immediately before the
   existing `mod saved_keymap_tests;` declaration, keeping the declarations alphabetical and
   after the `macro_rules!` definitions so the child module can call both assertion macros.
3. Create `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`: a `//!` doc naming the panel-opening
   shortcuts (Jump to time, Preferences, the visualization window, Play URL, the library panel,
   Save list, Bookmarks) and their saved-chord overrides, then `use super::*;`, then the moved
   block verbatim in source order.
4. `docs/invariants.md`: retarget the eleven Pinned-by bullets that name a moved test and cite
   `src/ui/shortcuts/tests.rs` to cite `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`: the
   `message_for_maps_ctrl_j_to_jump_time` line (pinned in two sections), the
   `a_saved_save_list_chord_replaces_ctrl_s` line, the `message_for_maps_ctrl_p_to_preferences`
   line, the `message_for_maps_ctrl_shift_e_to_the_visualization_window` line, the
   `message_for_maps_ctrl_l_to_play_url` line, the `message_for_maps_l_to_the_library_panel`
   line, the `a_saved_library_panel_chord_replaces_l` line, the
   `message_for_maps_ctrl_s_to_save_list` line, the
   `message_for_maps_ctrl_d_to_the_bookmarks_panel` line, and the
   `a_saved_bookmarks_chord_replaces_ctrl_d` line. The staying pins for
   `every_configurable_default_chord_publishes_its_action` and every other test keep
   `src/ui/shortcuts/tests.rs`; guarantee wording and section structure stay unchanged.

**Acceptance criteria.**

- `src/ui/shortcuts/tests.rs` defines none of the ten named tests, and its diff removes nothing
  else; `saved_keymap_tests.rs` and every remaining test keep their bodies unchanged.
- `src/ui/shortcuts/tests/panel_shortcuts_tests.rs` defines exactly those ten tests with their
  `#[test]` attributes, names, inputs, and assertions unchanged.
- Behavior is unchanged: on the default map Ctrl+J publishes `ToggleJumpTime`, Ctrl+P
  `TogglePreferences`, Ctrl+Shift+E the visualization-window toggle, Ctrl+L `PlayUrl`, plain `L`
  the library-panel toggle, Ctrl+S `ToggleSaveList`, and Ctrl+D the Bookmarks toggle; with a
  saved `save-list`, `library-panel`, or `bookmarks` chord set, the new chord publishes that
  action and the old default publishes nothing; an empty saved value unbinds the chord; and the
  other modifier combinations those tests cover stay unbound.
- Test discovery lists each moved test once under `ui::shortcuts::tests::panel_shortcuts_tests`
  with its original leaf name, `make test-one TEST=panel_shortcuts` runs them from the new home,
  and every remaining `shortcuts` test still runs.
- The eleven moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, `src/ui/shortcuts/tests/saved_keymap_tests.rs`,
  and other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/ui/shortcuts/` for the ten test names and for `panel_shortcuts_tests`: no Planned entry, no
pending plan, and no Done entry covers this cut. The landed saved-keymap split moved nine other
shortcut tests into `saved_keymap_tests.rs` and explicitly left the default-map tests, including
these, in `tests.rs`. The pending changes touch `src/ui/views/tests/chrome.rs` and
`src/settings/file_store/tests.rs`, not this file. Out of scope: production code, the
`saved_keymap_tests.rs` module, the staying default-map and Jump-to-File tests, and the helper
macros and functions, which all remain in `tests.rs`.

**Size.** Ten adjacent tests (about 267 lines) moved verbatim into a new sibling module, one
module registration, one module doc, and eleven documentation retargets — no new production code
and no test logic.

## Done
