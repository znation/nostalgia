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

### Move the context menu's row-move tests out of `browse_context_tests.rs` into a focused `browse_context_move_row_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_context_tests.rs` (2,184 lines) still mixes the menu's right-press
wiring, the per-level action tables, every action row, and the saved-list sentinel rows. Two
adjacent tests pin one visible subject — the `Move row up`/`Move row down`/`Move row to top`/`Move
row to bottom` entries: when each is offered, and that choosing one behaves exactly like its Alt
chord. Give that subject a focused module and keep shrinking `browse_context_tests.rs`. No
production code and no test-body changes.

**Approach and files.**

1. `src/ui/tests/browse_context_tests.rs`: cut the one contiguous block from the `#[test]`
   attribute above `row_move_rows_follow_the_selection_and_edges` through the closing brace of
   `choosing_a_move_row_moves_the_selected_row_like_the_chord`. The block holds those two tests in
   source order with their inline comments. It sits between the closing brace of
   `context_rows_for_lists_each_levels_actions` and the `#[test]` above
   `an_add_to_list_row_closes_the_menu_and_opens_the_panel_for_the_right_clicked_song`. Leave
   every other test, helper, and comment in place. In the same file, change `fn right_press(` and
   `fn run_context_action(` to `pub(super) fn right_press(` and `pub(super) fn
   run_context_action(`: both stay defined here because the remaining tests still call them.
2. New `src/ui/tests/browse_context_move_row_tests.rs`: a one-line `//!` doc naming the subject
   (which move-row entries the context menu offers and that choosing one matches its chord), then
   `use super::browse_context_tests::{right_press, run_context_action};`, then `use super::*;`,
   then the cut block verbatim. Nothing else moves: the block otherwise calls only `update`,
   `test_player`, `numbered_songs`, `select`, `Task`, `Message`, `WinampPlayer`, `CurrentView`, and
   `BrowseContextAction`, which the parent module's `use super::*;` and its `use support::*;`
   already make reachable from every child of `src/ui/tests`.
3. `src/ui/tests/mod.rs`: register `mod browse_context_move_row_tests;` between
   `mod browse_context_remote_append_tests;` and
   `mod browse_context_tests;` (module declarations are alphabetical there).
4. `docs/invariants.md`: under `## Browse row context menu`, retarget the two Pinned-by lines
   naming `row_move_rows_follow_the_selection_and_edges` and
   `choosing_a_move_row_moves_the_selected_row_like_the_chord` from
   `src/ui/tests/browse_context_tests.rs` to
   `src/ui/tests/browse_context_move_row_tests.rs`. The guarantee prose names functions and
   message arms, not this file, so no prose changes.

**Files touched.** `src/ui/tests/browse_context_tests.rs`,
`src/ui/tests/browse_context_move_row_tests.rs`, `src/ui/tests/mod.rs`, `docs/invariants.md`, and
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/browse_context_tests.rs` defines neither `row_move_rows_follow_the_selection_and_edges`
  nor `choosing_a_move_row_moves_the_selected_row_like_the_chord`, and
  `src/ui/tests/browse_context_move_row_tests.rs` defines both with their comments, `#[test]`
  attributes, names, inputs, and assertions unchanged; the diff removes nothing else from
  `browse_context_tests.rs` beyond the moved block and the two visibility keywords.
- Test discovery lists each moved test once under `ui::tests::browse_context_move_row_tests` with
  its leaf name unchanged; `make test-one TEST=row_move_rows_follow_the_selection_and_edges` and
  `make test-one TEST=choosing_a_move_row_moves_the_selected_row_like_the_chord` each run the moved
  test from the new home, and the suite stays green.
- Behavior is unchanged: on a five-row songs list with no selection, a loading list, or a failed
  list no move-row actions are offered; row 0 offers only down and to bottom, row 2 (of five)
  offers all four, and row 4 only up and to top; a saved-list sentinel draws none of the four
  rows; and choosing each of the four rows leaves the same row order, selection, and epoch as the
  matching `Message::MoveSelectedRow*` chord, with the view, search, other lists, current track,
  and transport settings unchanged.
- The two Pinned-by lines naming the moved tests under `## Browse row context menu` in
  `docs/invariants.md` resolve to `src/ui/tests/browse_context_move_row_tests.rs`, and no other
  Pinned-by line changes; the guarantee wording is unchanged.
- `make check` exits 0; production code, other test modules, `docs/usage.md`, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for both test names and `browse_context_move_row`: no
plan moves these tests, and no such module exists. The landed remote-append split scoped out only
"the add-album, add-group, and play-list blocks that remain"; its out-of-scope note is that
split's boundary, not a ban, and it does not name the move-row block. The pending plans (the
root-view border/footer move and the session-changed reply move) touch `screen_tests.rs` and
`loading_tests.rs`, not this file. Out of scope: production code, the right-press/tables/saved-list
sentinel/add/remove/sort/save-list/reload/delete/rename blocks that remain in
`browse_context_tests.rs`, and the `src/ui/views/tests/browse_context.rs` layout tests, which stay
where they are.

**Size.** Two adjacent tests plus their comments (about 185 lines) moved verbatim, two helper
visibility keywords, one explicit helper import, one module registration, one module doc, and two
documentation retargets — no production code and no test logic.

### Move the Apple Music copy-replacement and removal tests out of `save_list_tests.rs` into a focused `saved_list_remote_copy_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/save_list_tests.rs` (1,734 lines) mixes the `Save list` button and its
naming panel, the remote `save-list-as` command, the cached Playlists rows, the signed-in
create and sync replies, the panel and session freshness guards, the saved-list song moves, and
the Apple Music copy a save replaces or orphans. That last group pins one subject: what a save
with a stored remote id does to the remote playlist it replaces, and what a reply does when the
list it was saving was deleted before it landed — record the new copy's id, remove the old or
orphaned copy, and report a failed removal without rolling the save back. Give that group a
focused module so the contract reads in one place and `save_list_tests.rs` keeps shrinking. No
production code and no test-body changes.

**Approach and files.**

1. `src/ui/tests/save_list_tests.rs`: cut the one contiguous block from the comment beginning
   `// A create reply for a list deleted before it landed has no saved list to` through the
   closing brace of `the_old_copy_removal_report_names_the_list_and_the_old_id`. It holds five
   tests in source order: `a_save_sync_for_a_deleted_list_stores_no_remote_id_and_removes_the_copy`,
   `a_resave_replaces_the_remote_id_and_a_failed_resave_keeps_it`,
   `a_resave_creates_the_replacement_then_deletes_the_old_remote_copy`,
   `a_failed_old_copy_removal_keeps_the_new_copy_and_its_id`, and
   `the_old_copy_removal_report_names_the_list_and_the_old_id`, with their comments. It sits
   between the closing brace of `a_signed_in_save_list_as_posts_once_and_records_the_created_playlist`
   and the comment beginning `// Adopting a saved snapshot at boot restores the remote-id map`.
   Leave every other test and comment in place.
2. New `src/ui/tests/saved_list_remote_copy_tests.rs`: a one-line `//!` doc naming the subject
   (the Apple Music copy a saved-list save replaces or orphans: the new id it records, the old
   or orphaned copy it removes, and the removal failure it reports), then `use super::*;`, then
   the cut block verbatim. No helper moves and no extra imports: the block calls only
   `signed_in_player_showing_songs`, `StubTransport`, `task_output`, `update`, and `Message`,
   which the `src/ui/tests/mod.rs` globs already make reachable from every child, and it names
   `crate::test_support`, `crate::settings`, `crate::apple_music`, and
   `handlers::save_list::remote_copy_removal_report` by fully qualified path.
3. `src/ui/tests/mod.rs`: register `mod saved_list_remote_copy_tests;` between
   `mod saved_list_persist_tests;` and `mod saved_list_remote_rename_tests;`, keeping the module
   list alphabetical.
4. `docs/invariants.md`: under `## Saved playlists`, retarget the five Pinned-by lines that name
   a moved test from `(in `src/ui/tests/save_list_tests.rs`)` to
   `(in `src/ui/tests/saved_list_remote_copy_tests.rs`)`:
   `a_save_sync_for_a_deleted_list_stores_no_remote_id_and_removes_the_copy`,
   `a_resave_replaces_the_remote_id_and_a_failed_resave_keeps_it`,
   `a_resave_creates_the_replacement_then_deletes_the_old_remote_copy`,
   `a_failed_old_copy_removal_keeps_the_new_copy_and_its_id`, and
   `the_old_copy_removal_report_names_the_list_and_the_old_id`. The `adopting_saved_settings_*`
   pins and every other `save_list_tests.rs` pin name tests that stay. The guarantee prose names
   functions and message arms, not this file, so no prose changes.

**Files touched.** `src/ui/tests/save_list_tests.rs`,
`src/ui/tests/saved_list_remote_copy_tests.rs`, `src/ui/tests/mod.rs`, `docs/invariants.md`, and
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/save_list_tests.rs` defines none of the five named tests, and
  `src/ui/tests/saved_list_remote_copy_tests.rs` defines all five with their comments,
  `#[test]` attributes, names, inputs, and assertions unchanged; the diff removes nothing else
  from `save_list_tests.rs` beyond the moved block.
- Test discovery lists each moved test once under `ui::tests::saved_list_remote_copy_tests` with
  its leaf name unchanged; `make test-one TEST=a_save_sync_for_a_deleted_list`,
  `make test-one TEST=a_resave_replaces_the_remote_id`,
  `make test-one TEST=a_resave_creates_the_replacement`,
  `make test-one TEST=a_failed_old_copy_removal`, and
  `make test-one TEST=the_old_copy_removal_report` each run the moved test from the new home,
  and the suite stays green.
- Behavior is unchanged: a create reply for a list deleted before it landed stores no remote id
  and issues exactly one DELETE of the created copy; a resave with a successful create replaces
  the stored remote id while a failed create keeps the prior id and the local save; a resave
  creates the replacement first, then deletes the old copy, records the new id before cleanup,
  keeps the panel on `Saved to Apple Music`, and persists the new id's line; a failed old-copy
  removal keeps the new copy and its recorded id, leaves the save unrolled and the panel note
  unrewritten; and the removal report reads
  `removing the replaced Apple Music copy "p.1" of saved playlist "Mix" failed: HTTP 500: the server is having a bad day`.
- Every Pinned-by line in `docs/invariants.md` naming one of the moved tests cites
  `src/ui/tests/saved_list_remote_copy_tests.rs`; every pin naming a test that stays still cites
  `src/ui/tests/save_list_tests.rs`, and the guarantee wording of `## Saved playlists` is
  unchanged.
- `make check` exits 0; production code, support helpers, assertions, `docs/usage.md`, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for the five test names and
`saved_list_remote_copy`: no plan moves these tests, and no such module exists. The landed
remote-rename split took the mirrored-rename tests into
`src/ui/tests/saved_list_remote_rename_tests.rs`, not these five. The pending plans (the
root-view border/footer move from `screen_tests.rs`, the session-changed reply move from
`loading_tests.rs`, and the browse-context row-move split) touch other files. Out of scope: the
`Save list` button, panel, `save-list-as`, cached-Playlists-row, freshness-guard, and song-move
tests that stay in `save_list_tests.rs`, and production code.

**Size.** Five tests plus their comments (about 250 lines) moved verbatim, one module
registration, one module doc, and five documentation retargets — no production code and no test
logic.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).
