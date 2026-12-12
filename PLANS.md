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

### Move the Preferences overlay tests out of `src/ui/views/tests/chrome.rs` into a focused `views/tests/preferences.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/chrome.rs` (1,284 lines, 34 tests) is the leftover bundle for view
surfaces whose production modules already have same-named test siblings (`options.rs`,
`save_preset.rs`, `file_info.rs`, `shade.rs`, …). Its Preferences overlay tests are one cohesive
subject: the panel's heading, settings labels, and Close; its key row; the omitted Preview line;
the device, skin, sign-out, sign-in-again, and retained-launch-token rows; and the refused-note
and backdrop behavior. Give those ten tests a focused `preferences.rs` sibling (named after
`src/ui/views/preferences.rs`) and keep shrinking `chrome.rs`. No production code and no
test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `// The
title-token hint…` comment above `the_title_token_hint_names_the_composer_disc_and_rating_tokens`,
immediately after the closing brace of
`play_url_overlay_buttons_and_backdrop_publish_their_messages`, and ends at the closing brace of
`preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop`, immediately before
the `// The Jump to time overlay draws…` comment above
`jump_time_overlay_draws_a_refused_seek_note`. It holds ten tests in source order:
`the_title_token_hint_names_the_composer_disc_and_rating_tokens`,
`preferences_overlay_draws_its_heading_label_and_close`,
`preferences_key_row_draws_its_labels_and_buttons_publish_their_messages`,
`preferences_overlay_omits_the_preview_line_without_preview_text`,
`preferences_overlay_draws_device_names_and_publishes_a_pick`,
`preferences_overlay_draws_the_skin_row_and_its_note`,
`preferences_overlay_draws_sign_out_only_when_signed_in`,
`preferences_overlay_draws_sign_in_again_only_after_signing_out`,
`preferences_overlay_draws_sign_in_for_a_retained_launch_token`, and
`preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop` (about 512 lines
with their comments). There is no local `use` inside the block.

The helper `preferences_element` must stay in `chrome.rs` because
`panel_headings_draw_in_tape_gold_not_the_chrome_text_color` (which stays) samples the
`PREFERENCES` heading through it; widen it to `pub(super) fn` with its body unchanged, and have
the new module import it with `use super::chrome::preferences_element;`. Every other name the
moved tests use — `Element`, `Message`, `layout_capture`, `fill_base` — arrives through
`mod.rs`'s `use super::*;` glob, and their `super::super::view_preferences_overlay`,
`super::super::PreferencesState`, and `super::super::preferences::PREFERENCES_*` paths resolve
to the same `views` items from a sibling module at the same nesting depth.

**Approach and files.**

1. `src/ui/views/tests/chrome.rs`: cut the one contiguous block from the `// The title-token
   hint…` comment above `the_title_token_hint_names_the_composer_disc_and_rating_tokens` through
   the closing brace of `preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop`,
   keeping every comment and `#[test]` attribute. Change `fn preferences_element` to
   `pub(super) fn`, leaving its body and the helpers around it unchanged, and leave
   `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`, every other test, and every
   other helper in place.
2. Create `src/ui/views/tests/preferences.rs`: a `//!` doc naming the subject (the Preferences
   overlay: its heading, settings labels, key row, Preview line, device/skin/account rows,
   stored notes, buttons, and backdrop), then `use super::*;`, then
   `use super::chrome::preferences_element;`, then the cut block verbatim.
3. `src/ui/views/tests/mod.rs`: register `mod preferences;` between `mod now_playing;` and
   `mod options;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the eight Pinned-by bullets that name a moved test and cite
   `src/ui/views/tests/chrome.rs` to cite `src/ui/views/tests/preferences.rs` instead: the
   `the_title_token_hint_names_the_composer_disc_and_rating_tokens` line; the
   `preferences_overlay_draws_its_heading_label_and_close` line; the
   `preferences_key_row_draws_its_labels_and_buttons_publish_their_messages` line; the
   `preferences_overlay_draws_device_names_and_publishes_a_pick` line; the
   `preferences_overlay_draws_sign_out_only_when_signed_in` line; the
   `preferences_overlay_draws_sign_in_again_only_after_signing_out` line; the
   `preferences_overlay_draws_sign_in_for_a_retained_launch_token` line; and the
   `preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop` line. The
   `preferences_overlay_omits_the_preview_line_without_preview_text` and
   `preferences_overlay_draws_the_skin_row_and_its_note` tests carry no pin. Guarantee wording
   and every other invariant section stay unchanged.

**Acceptance criteria.**

- `src/ui/views/tests/chrome.rs` defines none of the ten named tests, and its diff removes
  nothing else; `panel_headings_draw_in_tape_gold_not_the_chrome_text_color` and every other
  remaining test keep their bodies, and `preferences_element` keeps its body with only its
  visibility widened.
- `src/ui/views/tests/preferences.rs` defines exactly those ten tests with their comments,
  `#[test]` attributes, names, inputs, and assertions unchanged.
- Behavior is unchanged: the Preferences overlay draws `PREFERENCES`, `Fade out (seconds):`,
  `Title format:`, the title-token hint naming `%c composer`, `%d disc`, and `%r rating`, the
  preview line, `Output device:`, and `Close`; the key row, device row, skin row, sign-out,
  sign-in-again, and retained-launch-token rows publish their documented messages and appear
  under the documented signed-in/signed-out conditions; a blank preview draws no `Preview:`
  line; and `Close` and the backdrop each publish one `TogglePreferences`.
- Test discovery lists each moved test once under `ui::views::tests::preferences` with its
  original leaf name, `make test-one TEST=preferences` runs them from the new home, and every
  remaining `chrome` test still runs.
- The eight moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/views/tests/preferences.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, `src/ui/tests/mod.rs`, other view test
  modules, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `src/ui/views/tests/chrome.rs`, and
`docs/invariants.md`: the landed Save/Rename/Delete preset extraction from this same file
explicitly left the Preferences tests in `chrome.rs` for later cuts, and no Planned entry,
no pending plan, and no Done entry covers this cut. The pending changes touch
`src/settings/cache/tests.rs` and `src/apple_music/rest/tests/library.rs`, not this file. Out of
scope: production code, the About, Jump to time, Save list, Play URL, Add to list,
title-bar, and panel-heading tests that stay, the handler-level Preferences tests under
`src/ui/tests/`, and any assertion or wording change.

**Size.** Ten adjacent tests plus their comments (about 512 lines) moved verbatim into a new
sibling module, one module registration, one visibility widening, and eight documentation
retargets — no new production code and no test logic.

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

## Done
