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

### Move the superseded save-sync reply tests out of `src/ui/tests/save_list_tests.rs` into a focused `save_sync_replies_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/save_list_tests.rs` still mixes the Save list panel and its signed-in
create, the remote save-list command, the cached Playlists rows, the save replies bound to the
panel/session that issued them, and the 401/throttle reports. The freshness guards are one
subject: a save reply that arrives after its session, panel, or newer save was replaced must not
write its state, and the remote copy it created is handled without losing it. Give that group its
own child module so the contract reads in one place. No production code and no test-body changes.

**Ground truth verified this run.** The five tests form one contiguous block. It starts at the
comment beginning `// A saved-list Apple Music write is bound to the session it was issued under`
immediately above `a_saved_list_create_reply_mapped_after_a_session_replacement_is_ignored`, and
ends at the closing brace of `a_save_sync_from_before_a_rename_panel_opened_changes_no_note`,
immediately before the comment above `a_401_save_reports_the_auth_failure_and_keeps_the_local_save`
(`// A 401 (a developer token without the write scope) …`). The tests, in source order, are
`a_saved_list_create_reply_mapped_after_a_session_replacement_is_ignored`,
`a_save_sync_from_a_closed_and_reopened_panel_changes_no_note`,
`an_older_save_sync_does_not_replace_a_newer_saves_note`,
`a_superseded_save_sync_removes_the_duplicate_copy_it_created`, and
`a_save_sync_from_before_a_rename_panel_opened_changes_no_note`. The block is about 230 lines and
defines no helper function and no module-level or body-local `use`. Every name it uses —
`signed_in_player_showing_songs` (defined in `src/ui/tests/support.rs` and re-exported by
`src/ui/tests/mod.rs`), `StubTransport`, `task_output`, `update`, `Message`, `handlers`, `views`,
`CurrentView`, `sample_playlist`, `iced_runtime`, and the fully qualified
`crate::test_support`/`crate::settings`/`crate::apple_music` paths — is in scope in the parent
`tests` module; the sibling `src/ui/tests/saved_list_remote_copy_tests.rs` shows that a child
reaches such names through `use super::*;`.

**Approach and files.**

1. `src/ui/tests/save_list_tests.rs`: cut the block verbatim, comments and `#[test]` attributes
   included. In its place the file goes from the closing brace of
   `adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own` straight to the
   comment above `a_401_save_reports_the_auth_failure_and_keeps_the_local_save`.
2. New `src/ui/tests/save_sync_replies_tests.rs`: a `//!` doc naming the subject (a save reply
   outliving the session, panel, or newer save that issued it; the note it must not write and
   the duplicate remote copy it removes), then `use super::*;`, then the block in source order.
3. `src/ui/tests/mod.rs`: register `mod save_sync_replies_tests;` between
   `mod save_preset_validation_tests;` and `mod saved_list_bulk_append_tests;`, keeping the list
   alphabetical.
4. `docs/invariants.md`: retarget the five Pinned-by bullets that name a moved test from
   `src/ui/tests/save_list_tests.rs` to `src/ui/tests/save_sync_replies_tests.rs` — the
   `a_saved_list_create_reply_mapped_after_a_session_replacement_is_ignored` bullet (in the
   async-reply section) and, under `## Saved playlists`,
   `a_save_sync_from_a_closed_and_reopened_panel_changes_no_note`,
   `an_older_save_sync_does_not_replace_a_newer_saves_note`,
   `a_superseded_save_sync_removes_the_duplicate_copy_it_created`, and
   `a_save_sync_from_before_a_rename_panel_opened_changes_no_note`. No prose citation names this
   file: the `rename_list_selected` paragraph names `save_list_sync_epoch` and the behavior, not
   a test or path, so it stays. The pins of the tests that stay (`adopting_saved_settings_*`,
   `a_signed_in_save*`, the `a_401`/`a_throttled` reports, `the_sync_failure_report_*`, and
   `remote_save_list_toggles_like_ctrl_s`) keep `save_list_tests.rs`. `BUGS-FIXED.md` prose that
   mentions the moved tests is history and stays untouched.

**Acceptance criteria.**

- `src/ui/tests/save_sync_replies_tests.rs` defines exactly the five tests above with their
  comments, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/ui/tests/save_list_tests.rs` defines none of them; the diff removes nothing else from
  `save_list_tests.rs` beyond the moved block.
- Test discovery lists each moved test once under `ui::tests::save_sync_replies_tests` with its
  original leaf name; `make test-one TEST=save_sync_replies` runs them and passes; the save tests
  that stay in `save_list_tests.rs` (`a_signed_out_save_closes_the_panel_and_issues_no_post`,
  `a_signed_in_save_posts_once_and_reports_the_created_playlist`,
  `a_401_save_reports_the_auth_failure_and_keeps_the_local_save`,
  `a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save`, and
  `remote_save_list_toggles_like_ctrl_s`) still run.
- Behavior is unchanged: a create reply landing after a stored-session replacement maps to
  `Message::Ignored`, records no remote id, and schedules no cleanup; a reply from a closed and
  reopened panel writes no note while adopting the list's only remote copy; an older save's
  reply leaves the newer save's in-flight note and records both lists' created copies; a
  superseded reply for a list already mapped to another copy deletes exactly that duplicate and
  keeps the recorded copy; and a reply from before a rename panel opened writes no note.
- Every Pinned-by bullet naming a moved test cites `src/ui/tests/save_sync_replies_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `save_list_tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other save-list test modules, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/ui/tests/` for the five test names and `save_sync_replies`: no such module exists and no
plan moves these tests. The finished `saved_list_remote_copy_tests.rs`, `saved_list_move_tests.rs`,
`saved_list_remote_rename_tests.rs` splits moved other tests out of this file; the copy-replacement
split moved `a_save_sync_for_a_deleted_list_*` and the resave tests, not these freshness guards.
The pending plans split `src/ui/views/tests/chrome.rs`, `src/settings/file_store/tests.rs`, and
`src/ui/shortcuts/tests.rs`, none of which touches `save_list_tests.rs`. Out of scope:
production code, the staying save tests listed above, every other `save_list_tests.rs` test, the
`player_showing_flat_songs` helper, and any assertion or wording change.

**Size.** Five adjacent tests plus their comments (about 230 lines) moved verbatim, one module
registration, and five invariant retargets — no production code and no test logic.

## Done
