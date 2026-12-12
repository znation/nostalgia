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

### Move the browse list's row-cache and layout-reuse tests out of `views/tests/browse.rs` into a focused `views/tests/browse_list.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/browse.rs` (1,248 lines) mixes the row-label mappings, the shared
`scrollable_list`'s cache and layout reuse, the browse buttons, and the row styles and
placeholders. Seven tests in two contiguous blocks pin the second subject: an unchanged refresh
reuses each built row, the built list, and the resolved layout, while a selection, epoch,
playing-row, queued-row, or list switch rebuilds only what the marker change requires. Give
those tests a focused `browse_list.rs` sibling and keep shrinking `browse.rs`. No production code
and no test-body changes.

**Ground truth verified this run.** Block A starts at the comment "// An overlong title must stay
inside its own column instead of drawing" above `scrollable_list_clips_an_overlong_title_to_its_column`
and ends at the closing brace of `scrollable_list_marks_the_queued_row`; it holds five tests in
source order: `scrollable_list_clips_an_overlong_title_to_its_column`,
`scrollable_list_reuses_unchanged_rows_and_rebuilds_only_changed_keys`,
`scrollable_list_reuses_its_built_list_until_a_marker_moves`,
`view_songs_skips_collecting_rows_on_an_unchanged_refresh`, and
`scrollable_list_marks_the_queued_row`. `album_count_label_singular_plural_and_none` sits
immediately after the block and stays in `browse.rs`. Block B starts at the `#[test]` above
`switching_lists_at_the_same_epoch_rebuilds_cached_rows` and ends at the closing brace of
`an_unchanged_row_reuses_its_resolved_layout`, immediately before the comment above
`artist_row_puts_its_album_count_at_the_right_edge`; it holds those two tests. Together the
blocks are about 397 lines with their comments. The file's only import is `use super::*;`, and
every name the moved tests use (`Cow`, `Tree`, `Rectangle`, `layout_capture`, `CurrentView`,
`Message`, `scrollable_list`, `view_songs`, `view_albums`, `view_all_albums`, `row_build_count`,
`list_build_count`, `row_source_build_count`, `layout_computation_count`, `sample_album`, and
`crate::test_support::numbered_songs`) arrives through `mod.rs`'s glob; no helper private to
`browse.rs` is used by the two blocks (the `items`/`list` closures are defined inside the tests
and move with them). `docs/invariants.md` has seven Pinned-by lines naming six of the seven
tests: two in `## Play next queue` (`scrollable_list_marks_the_queued_row` and
`scrollable_list_reuses_unchanged_rows_and_rebuilds_only_changed_keys`), one in
`## Browse playing-row visibility` (`scrollable_list_clips_an_overlong_title_to_its_column`), and
four in `## Browse row caching` (`scrollable_list_reuses_its_built_list_until_a_marker_moves`,
the same reuses-unchanged test again, `an_unchanged_row_reuses_its_resolved_layout`, and
`switching_lists_at_the_same_epoch_rebuilds_cached_rows`);
`view_songs_skips_collecting_rows_on_an_unchanged_refresh` has no pin. `grep` finds no
`views/tests/browse_list.rs`, and no planned or pending entry moves these tests. The pending
browse-navigation change splits handler tests in `src/ui/tests/browse_tests.rs` and does not
touch this file.

**Approach and files.**

1. `src/ui/views/tests/browse.rs`: cut block A and block B verbatim, comments included, and leave
the file otherwise unchanged — the row-label tests, `album_count_label_singular_plural_and_none`,
the back/retry/construct/placeholder/style/search tests, and every comment outside the two
blocks stay. No local import is removed or added.
2. Create `src/ui/views/tests/browse_list.rs`: a `//!` doc naming the subject (the shared
scrollable browse list's row cache, built-list reuse, and resolved-layout reuse, and the marker
changes that invalidate each), then `use super::*;`, then block A followed by block B verbatim.
3. `src/ui/views/tests/mod.rs`: register `mod browse_list;` between `mod browse_footers;` and
`mod chrome;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the seven Pinned-by lines named above from
`src/ui/views/tests/browse.rs` to `src/ui/views/tests/browse_list.rs`; no guarantee wording and
no other Pinned-by line changes.

**Files touched.** `src/ui/views/tests/browse.rs`, `src/ui/views/tests/browse_list.rs` (new),
`src/ui/views/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/views/tests/browse.rs` defines none of the seven named tests and its diff removes
nothing else: every remaining test keeps its body and assertions, and every comment outside the
two blocks, including the one above `artist_row_puts_its_album_count_at_the_right_edge`, stays
in place.
- `src/ui/views/tests/browse_list.rs` defines exactly those seven tests with their comments,
`#[test]` attributes, names, inputs, and assertions unchanged.
- Behavior is unchanged: an unchanged view builds each row once, reuses every row and the built
list on a diff, and reuses the resolved layout; changing the selection or a row's playing or
queued flag rebuilds only the row it marks; a new epoch or a list switch at the same epoch
rebuilds the rows even when the text is identical; an unchanged refresh does not collect the
song rows again; a 400-`W` title stays clipped out of the label's gap; and a queued row's
right-aligned label reads `Next  3:30` (or `Next  --:--`) on that row's line only.
- Test discovery lists each moved test once under `ui::views::tests::browse_list` with its
original leaf name, `make test-one TEST=browse_list` runs them from the new home, and every
remaining `browse` test still runs.
- The seven moved Pinned-by lines in `docs/invariants.md` resolve to
`src/ui/views/tests/browse_list.rs`, the repo-hygiene check
`every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, other view test modules, and
screenshots are unchanged.

**Dedupe and scope.** This follows the landed view-test splits (`views/tests/browse_footers.rs`,
`views/tests/options.rs`, `views/tests/file_info.rs`), none of which covers these cache tests. It
does not re-plan the pending browse-navigation handler-test split, the saved-list song-move
split, or the preset-overlay split. It leaves the row-label tests (including
`album_count_label_singular_plural_and_none`), the browse buttons, the placeholders, and the row
styles in `browse.rs` for later cuts. Out of scope: all production code and any assertion or
wording change.

**Size.** Seven tests plus their comments (about 400 lines) moved verbatim into a new sibling
module, one module registration, and seven documentation retargets — no new production code and
no test logic.

### Move the context menu's Play and Add-to-list level rows out of `browse_context_tests.rs` into a focused `browse_context_play_add_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_context_tests.rs` still mixes the right press, the per-level menu
contents, the rows that act on a song, the saved-list Delete/Rename rows, and the rows that act
on a whole album, artist, group, or saved playlist. One cohesive subject sits in the middle of
it: pressing the menu's Play row (album, artist, group, saved list) or its Add-to-list row
(album, artist, group) closes the menu, runs the browse button's own message, and either loads
that level's songs or opens the append panel, with a no-op guard off its level or without a
selection. Give those nine tests a focused module and keep shrinking
`browse_context_tests.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]` above
`a_play_album_row_closes_the_menu_and_switches_to_songs`, immediately after the closing brace of
`context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`, and ends at the
closing brace of
`an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection`, immediately
before the `#[test]` above `a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu`.
It holds nine tests in source order: `a_play_album_row_closes_the_menu_and_switches_to_songs`,
`a_play_artist_row_closes_the_menu_and_switches_to_songs`,
`an_add_artist_to_list_row_closes_the_menu_and_switches_to_songs`,
`a_play_list_row_closes_the_menu_and_loads_the_playlists_songs`,
`a_play_group_row_closes_the_menu_and_switches_to_songs`,
`an_add_group_to_list_row_opens_the_panel_for_the_selected_groups_songs`,
`an_add_group_to_list_row_is_a_no_op_off_a_group_view_with_no_selection_or_with_no_songs`,
`an_add_album_to_list_row_fetches_the_album_and_opens_the_panel_for_its_songs`, and
`an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection` (about 364
lines). The three helpers the block calls — `songs_view`, `right_press`, and
`run_context_action` — are `pub(super)` in `browse_context_tests.rs` and are still called by the
right-press and saved-list tests that stay, so they remain where they are and arrive through an
import; `player_in_albums`, `sample_album`, `sample_artist`, `sample_playlist`,
`group_by_genre`, `stepping_songs`, `test_player`, `assert_view`, `assert_ids`,
`assert_no_task`, `task_output`, `CurrentView`, `SongsOrigin`, `futures`, and `iced_runtime`
arrive through `mod.rs`'s globs. The block's own `BrowseContextAction` comes from the
`use super::super::message::BrowseContextAction;` header that `browse_context_tests.rs` shares
with its sibling modules. `grep` finds no `browse_context_play_add_tests` module in `src/`,
`docs/`, `PLANS.md`, or `PLANS-DONE.md`, and no Planned entry or pending change names this
split; the pending changes edit `browse_tests.rs`, `views/tests/chrome.rs`, and
`views/tests/browse.rs`, none of which is `browse_context_tests.rs`.

**Approach and files.**

1. `src/ui/tests/browse_context_tests.rs`: cut the one contiguous block from the `#[test]` above
   `a_play_album_row_closes_the_menu_and_switches_to_songs` through the closing brace of
   `an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection`, keeping
   every comment inside it. Leave every other test, helper, and import in place; no visibility
   changes.
2. Create `src/ui/tests/browse_context_play_add_tests.rs`: a `//!` doc naming the subject (the
   browse context menu's Play and Add-to-list rows on album, artist, group, and saved-list
   levels, and their no-op guards), then `use super::super::message::BrowseContextAction;`, then
   `use super::browse_context_tests::{right_press, run_context_action, songs_view};`, then
   `use super::*;`, then the cut block verbatim.
3. `src/ui/tests/mod.rs`: register `mod browse_context_play_add_tests;` between
   `mod browse_context_open_tests;` and `mod browse_context_remote_append_tests;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: in `## Browse row context menu`, retarget the five Pinned-by bullets
   that name moved tests from `src/ui/tests/browse_context_tests.rs` to
   `src/ui/tests/browse_context_play_add_tests.rs` — `a_play_album_row_closes_the_menu_and_switches_to_songs`,
   `a_play_artist_row_closes_the_menu_and_switches_to_songs`,
   `a_play_list_row_closes_the_menu_and_loads_the_playlists_songs`,
   `an_add_album_to_list_row_fetches_the_album_and_opens_the_panel_for_its_songs`, and
   `an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection`. The other
   four moved tests (`an_add_artist_to_list_row_closes_the_menu_and_switches_to_songs`,
   `a_play_group_row_closes_the_menu_and_switches_to_songs`,
   `an_add_group_to_list_row_opens_the_panel_for_the_selected_groups_songs`, and
   `an_add_group_to_list_row_is_a_no_op_off_a_group_view_with_no_selection_or_with_no_songs`)
   are named in that section's prose without a file path and have no Pinned-by bullet, so no
   other line changes.

**Files touched.** `src/ui/tests/browse_context_tests.rs`,
`src/ui/tests/browse_context_play_add_tests.rs` (new), `src/ui/tests/mod.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/browse_context_tests.rs` defines none of the nine named tests, and its diff
  removes nothing else; every remaining test and helper keeps its body, and `songs_view`,
  `right_press`, and `run_context_action` stay `pub(super)` and unchanged.
- `src/ui/tests/browse_context_play_add_tests.rs` defines exactly those nine tests with their
  comments, `#[test]` attributes, names, inputs, and assertions unchanged.
- Behavior is unchanged: a Play album row on `Albums` and a Play artist row on `Artists` close
  the menu, switch to `Songs` with `SongsOrigin::Album` or `SongsOrigin::Artist`, and leave the
  songs list empty and loading; an Add artist to list row there does the same and opens no
  panel; a Play list row on `Playlists` switches to `Songs` with `SongsOrigin::Playlist` and,
  when its reply lands, shows `song-1, song-4`; a Play group row on `Genres` switches to `Songs`
  with `SongsOrigin::Genre` showing `song-1, song-3`; an Add group to list row stays on
  `Genres` with row 0 selected and opens the panel with `song-1, song-3`, an empty name, no
  note, the shared songs list and epoch unchanged, and playback unchanged, while off a group
  view, with no selection, or for a group with no songs it schedules nothing and opens no
  panel; an Add album to list row switches to `Songs`, fetches, and opens the panel on its reply
  with `song-1, song-2, song-3` and no playback, while off the album levels or with no selection
  it schedules nothing and leaves the panel closed and the view unchanged.
- Test discovery lists each moved test once under
  `ui::tests::browse_context_play_add_tests` with its original leaf name,
  `make test-one TEST=browse_context_play_add` runs them from the new home, and every remaining
  `browse_context` test still runs.
- The five moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/tests/browse_context_play_add_tests.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, other test modules, and screenshots
  are unchanged.

**Size.** Nine adjacent tests plus comments (about 364 lines) moved verbatim, one module doc and
registration, three helper imports, and five documentation retargets — no production code and no
test logic. Out of scope: the right-press tests, the two `context_rows_*` menu-content tests, the
Add-to-list-to-list and Add-all-to-list rows, the saved-list Delete/Rename rows,
`a_menu_row_on_a_closed_menu_still_runs_its_action`, the song-row Open/File info/Remove/Clear/
Sort/Save list/Reload rows already in `browse_context_row_action_tests.rs`, and all production
code.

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
