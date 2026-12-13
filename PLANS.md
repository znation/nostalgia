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

### Move the Recently Played list-browsing tests out of `src/ui/tests/recently_played_tests.rs` into a focused `recently_played_browse_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/recently_played_tests.rs` (868 lines) mixes two subjects: acting on the
Recently Played list as a browse list (its load, reverse/sort, stepping, jumps, row open, and row
move) and recording/restoring the signed-out play history. Nine adjacent tests cover the first
subject. Move them verbatim into a new sibling `src/ui/tests/recently_played_browse_tests.rs`. No
production code and no test body changes; the record and restore tests, and the `titles` helper
both halves use, stay in `recently_played_tests.rs`.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// The
Recently Played button fetches the sample library's songs in reverse" above
`show_recently_played_lists_reversed_sample_songs_and_plays_the_first` and ends at the closing
brace of `move_selected_row_reorders_only_recently_played`, immediately before the comment
"// Signed out (the test player's service stores no session), a committed play". In source order
the nine tests are `show_recently_played_lists_reversed_sample_songs_and_plays_the_first` (a
`#[tokio::test] async fn`), `recently_played_load_failed_shows_its_report`,
`a_stale_recently_played_reply_is_ignored`, `recently_played_reverse_and_sort_reorder_only_that_list`,
`next_track_in_recently_played_steps_that_list`, `preview_end_in_recently_played_steps_that_list`,
`jump_to_file_submits_against_the_recently_played_list`,
`open_selected_in_recently_played_plays_the_selected_row`, and
`move_selected_row_reorders_only_recently_played`. The file's only import is `use super::*;` and its
only file-scope item besides the tests is `fn titles(player: &WinampPlayer) -> Vec<String>`, which
three of the moved tests call (six call sites) and the record/restore tests call too. Every other fixture
(`test_player`, `update`, `stepping_songs`, `assert_view`, `assert_track_selected`,
`assert_message_schedules_no_work`, `task_output`, `drive_task`) resolves through the parent
`src/ui/tests/mod.rs`, exactly as the other `src/ui/tests/*_tests.rs` modules do.

**Approach and files.**

1. Create `src/ui/tests/recently_played_browse_tests.rs`: a `//!` doc naming the subject (acting on
   the Recently Played browse list — its load and load-failure report, stale-reply guard,
   reverse/sort locality, stepping, jump-to-file, row open, and row move), then `use super::*;`,
   then `use super::recently_played_tests::titles;`, then the nine cut tests in source order with
   their comments, attributes, inputs, and assertions unchanged.
2. `src/ui/tests/recently_played_tests.rs`: change `fn titles` to `pub(super) fn titles` so the new
   sibling can reach it through the parent, then cut the block. Leave the record/restore tests and
   `titles`'s body in place.
3. `src/ui/tests/mod.rs`: register `mod recently_played_browse_tests;` immediately before
   `mod recently_played_tests;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: no change. `## Signed-out Recently Played`'s Pinned-by list names only
   record/restore tests that stay, and a grep of `docs/invariants.md` for each of the nine test
   names found none, so no pin cites this file for a moved test. `src/repo_hygiene.rs`'s
   `every_pinned_by_entry_names_a_test_its_file_defines` check is unaffected.

**Acceptance criteria.**

- `src/ui/tests/recently_played_browse_tests.rs` defines exactly the nine tests above with their
  comments, `#[test]`/`#[tokio::test]` attributes, bodies, inputs, and assertions unchanged, in
  source order; `src/ui/tests/recently_played_tests.rs` defines none of them and still defines
  record/restore tests such as
  `signed_out_recently_played_lists_this_runs_played_songs_newest_first` and
  `recently_played_resolved_keeps_a_play_committed_mid_restore_newest`, with `titles` still
  defined and now `pub(super)`.
- Test discovery lists each moved test once under `ui::tests::recently_played_browse_tests` with
  its original leaf name; `make test-one TEST=recently_played_browse_tests` runs them and passes,
  and `make test-one TEST=recently_played_tests` runs the tests that stay and passes.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md`, `titles`'s body,
  and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/` for the nine test names and for `recently_played_browse`: no
Planned or Done entry moves this block, no such module exists, and the earlier Recently Played
plans moved record/restore tests *into* `recently_played_tests.rs` without proposing a browse-module
split. The pending changes (the `browse_sample_search` removals and the `spectrum` addition) edit
`src/apple_music/tests/` and `src/audio/tests/`, not `src/ui/tests/`, so they are independent. Out
of scope: the record/restore half, `titles`'s body, and all production code.

**Size.** About 158 lines of tests moved verbatim, one `//!` doc, one `pub(super)` change, one
cross-module `use`, and one module declaration — no production code, no test logic, and no fixture
change.

### Move the visualizer field-scaling tests out of `src/ui/views/tests/visualizer.rs` into a focused `visualizer_field_scaling.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/visualizer.rs` (838 lines) holds the LCD row's drawing tests
and the field-scaled geometry helpers' tests together. Four adjacent tests cover the second
subject: the parameterized `bar_heights_for`, `bar_segments_for`, `scope_marker_top_for`, and
`visualizer_peak_marker_bottom_for` that the 258 px visualization field uses in place of the
24 px LCD row's wrappers. Move them verbatim into a new sibling
`src/ui/views/tests/visualizer_field_scaling.rs`. No production code and no test body changes;
the LCD row drawing tests, the wrapper tests, and the file's comments stay where they are.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// The
same height rule scales to any field: the visualization window's 258 px" above
`bar_heights_for_scales_levels_to_any_field_height` and ends at the closing brace of
`visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field`, immediately before the
comment "// The LCD row is cached by its levels and mode". In source order the four tests are
`bar_heights_for_scales_levels_to_any_field_height`,
`bar_segments_for_divides_any_field_height_into_twelve_ramp_steps`,
`scope_marker_top_for_maps_samples_inside_any_field`, and
`visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field`. The file has one import,
`use super::*;`, and no file-local helper is defined between the block's braces or called by
these four tests. Every name they use — `ANALYZER_BINS`, `VISUALIZATION_FIELD_HEIGHT`, `theme`,
`bar_heights_for`, `bar_segments_for`, `scope_marker_top`, `scope_marker_top_for`,
`visualizer_bar_segments`, `visualizer_peak_marker_bottom`, and
`visualizer_peak_marker_bottom_for` — is imported in the parent `src/ui/views/tests/mod.rs` and
reaches the sibling through `use super::*;`, exactly as `visualizer.rs` does.

**Approach and files.**

1. Create `src/ui/views/tests/visualizer_field_scaling.rs`: a `//!` doc naming the subject
   (the parameterized bar-height, ramp-segment, scope-marker, and peak-marker geometry that
   scales the visualizer to any field height), then `use super::*;`, then the four cut tests in
   source order with their comments, `#[test]` attributes, inputs, and assertions unchanged.
2. `src/ui/views/tests/visualizer.rs`: cut the block, leaving the LCD row tests and the wrapper
   tests in place. No other change to the file.
3. `src/ui/views/tests/mod.rs`: register `mod visualizer_field_scaling;` immediately after
   `mod visualizer;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget the four `Pinned by` bullets for these tests (under
   `## Visualization window`) from `src/ui/views/tests/visualizer.rs` to
   `src/ui/views/tests/visualizer_field_scaling.rs`. No guarantee wording changes, and nothing
   visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do
   not apply.

**Acceptance criteria.**

- `src/ui/views/tests/visualizer_field_scaling.rs` defines exactly the four tests above with
  their comments, `#[test]` attributes, inputs, and assertions unchanged, in source order;
  `src/ui/views/tests/visualizer.rs` defines none of them and still defines the LCD-geometry
  wrapper tests `visualizer_bar_heights_scale_and_clamp_the_reported_bands`,
  `visualizer_bar_heights_floors_a_negative_band_at_zero`,
  `visualizer_bar_heights_maps_a_nan_band_to_empty`,
  `visualizer_bar_segments_ramp_from_dark_green_to_orange`,
  `scope_marker_top_maps_samples_around_the_midline`, and the LCD row drawing tests, with its
  `use super::*;` unchanged.
- Test discovery lists each moved test once under `ui::views::tests::visualizer_field_scaling`
  with its original leaf name; `make test-one TEST=visualizer_field_scaling` runs them and
  passes, and the tests that stay still run and pass under their own names (for example
  `make test-one TEST=now_playing_visualizer_row`).
- Every `Pinned by` bullet for a moved test cites
  `src/ui/views/tests/visualizer_field_scaling.rs`, and no remaining bullet cites
  `src/ui/views/tests/visualizer.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/` for `visualizer_field_scaling`, `field_scaling`, and the four
test names: no Planned, pending, or Done entry moves these tests, and no such module exists. The
pending changes (the `spectrum` and `window_tests` splits) edit `src/audio/tests/`,
`src/ui/tests/window_tests.rs`, and `src/ui/tests/mod.rs`, not `src/ui/views/tests/`, so they are
independent; they do not touch `src/ui/views/tests/mod.rs`. Out of scope: production code, the
LCD row drawing tests and wrapper tests that stay, and the shared `layout_capture` helpers.

**Size.** About 130 lines of tests and comments moved verbatim, one module doc, and one module
declaration plus four Pinned-by path retargets — no production code, no test logic, and no
fixture change.

### Move the playlist and visualization window shade and resize tests out of `src/ui/tests/window_tests.rs` into a focused `playlist_visualization_shade_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/window_tests.rs` (863 lines) still mixes window-id resolution, saved
positions, the minimized-move guard, always-on-top levels, the About / Options / File info
panels, and the playlist and visualization windows' shade state and resize persistence. Ten
adjacent tests pin one subject: the playlist window's shade flag (toggle, idempotent set, no
open window, reopen) and what a resize report stores for the unshaded playlist and windowed
visualization windows. Move them verbatim into a new sibling
`src/ui/tests/playlist_visualization_shade_tests.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]` attribute
above `playlist_window_target_size_keeps_the_width_and_shades_to_14px`, immediately after the
closing brace of `toggle_window_shade_without_a_window_id_still_flips_the_flag`, and ends at the
closing brace of `closing_and_reopening_the_playlist_window_keeps_the_shade`, immediately before
the comment "A minimized window reports the position the window system parked it at" above
`a_minimized_window_move_is_not_saved`. In source order the ten tests are
`playlist_window_target_size_keeps_the_width_and_shades_to_14px`,
`window_resized_stores_the_unshaded_playlist_and_windowed_visualization_sizes`,
`a_late_strip_resize_after_unshade_keeps_the_unshaded_size`,
`a_strip_resize_rounded_up_by_fractional_scaling_keeps_the_unshaded_size`,
`playlist_window_resize_dragged_schedules_work_only_for_an_open_unshaded_id`,
`visualization_window_resize_dragged_schedules_work_only_for_an_open_windowed_id`,
`toggle_playlist_window_shade_flips_the_flag_and_resizes_only_when_open`,
`set_playlist_window_shade_is_idempotent`,
`set_playlist_window_shade_without_an_open_window_flips_only_the_flag`, and
`closing_and_reopening_the_playlist_window_keeps_the_shade`. The block defines no helper,
fixture, or constant of its own; the file's only top-level import is `use super::*;`, and every
name the block uses (`test_player`, `player_with_window_id`,
`assert_message_schedules_no_work`, `assert_message_schedules_work`, `update`, `Message`,
`MemorySettingsStore`, `iced`, `views`) resolves through it, exactly as the sibling
`window_shade_tests.rs` does. `docs/invariants.md` pins these ten tests with eleven bullets —
nine in the playlist-window section and two in the visualization-window section, with
`window_resized_stores_the_unshaded_playlist_and_windowed_visualization_sizes` named in both —
and the guarantee prose names production functions and state, not this file.

**Approach and files.**

1. Create `src/ui/tests/playlist_visualization_shade_tests.rs`: a `//!` doc naming the subject
   (the playlist window's shade flag and what a resize report stores for the unshaded playlist
   and windowed visualization windows, including the shade strip's late and fractional-scale
   reports), then `use super::*;`, then the ten cut tests in source order with their comments,
   attributes, inputs, and assertions unchanged.
2. `src/ui/tests/window_tests.rs`: cut the block. Leave
   `toggle_window_shade_without_a_window_id_still_flips_the_flag`,
   `a_minimized_window_move_is_not_saved`, and every window-id, position, always-on-top,
   title, and panel test in place.
3. `src/ui/tests/mod.rs`: register `mod playlist_visualization_shade_tests;` between
   `mod play_url_tests;` and `mod playlist_window_tests;`, keeping the list alphabetical.
4. `docs/invariants.md`: in the playlist-window and visualization-window sections, retarget the
   eleven Pinned-by bullets that cite `src/ui/tests/window_tests.rs` for these tests to
   `src/ui/tests/playlist_visualization_shade_tests.rs`. Pins for tests that stay keep their
   path, and no guarantee wording changes.

**Acceptance criteria.**

- `src/ui/tests/playlist_visualization_shade_tests.rs` defines exactly the ten tests above with
  their comments, `#[test]` attributes, inputs, and assertions unchanged;
  `src/ui/tests/window_tests.rs` defines none of them and still defines
  `a_minimized_window_move_is_not_saved`, `saved_playlist_window_state_is_adopted_at_boot`,
  `window_level_selects_always_on_top`, and the panel toggles, and its diff removes nothing
  beyond the moved block.
- Test discovery lists each moved test once under
  `ui::tests::playlist_visualization_shade_tests` with its original leaf name;
  `make test-one TEST=playlist_visualization_shade_tests` runs them and passes; the tests that
  stay still run and pass under `make test-one TEST=window_tests`.
- All eleven Pinned-by bullets naming a moved test cite
  `src/ui/tests/playlist_visualization_shade_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; no remaining pin cites
  `src/ui/tests/window_tests.rs` for a moved test.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for each of the ten test names and for
`playlist_visualization_shade_tests`: no Planned or Done entry moves these tests, and no such
module exists. The landed `window_shade_tests` split took the main window's seven shade-state
tests, and the landed `window_title_tests` and `launch_position_tests` splits took other subjects
from `window_tests.rs`. The pending `download_in_flight` branch and the `spectrum` and
`recently_played_browse` plans edit other test files (`src/audio/tests/`,
`src/ui/tests/recently_played_tests.rs`, and their `mod.rs` registrations); none edits
`src/ui/tests/window_tests.rs`. Out of scope: production code, and the window-id, position,
minimized-move, always-on-top, title, and panel tests that stay.

**Size.** About 240 lines of tests and comments moved verbatim, one module doc and declaration,
and eleven Pinned-by path retargets — no production code, no test logic, and no fixture change.

## Done
