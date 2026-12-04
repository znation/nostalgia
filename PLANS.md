# Plans

## Planned

### Move the File info overlay rendering tests from views/tests/chrome.rs into a focused `file_info.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/views/tests/chrome.rs` is the biggest test module in the
views tree (1136 lines) and mixes two unrelated subjects: the window chrome
(title bar, title band, transport-adjacent buttons, app-bar drag region) and
the File info overlay's rendering. The 17 `file_info_overlay_*` tests belong in
their own module, mirroring how the sibling views already have their own test
modules (`now_playing.rs`, `shade.rs`, `transport.rs`, `browse.rs`,
`lcd_display.rs`, `nav_buttons.rs`, …) and how `src/ui/views/file_info.rs`
sits alongside `title_bar.rs` and `transport.rs` in the production tree.

**Scope check.** The 17 `file_info_overlay_*` tests in `chrome.rs` are its only
File info tests, and the four module-private helpers they use —
`file_info_element`, `sample_known_track`, `file_info_texts`,
`assert_no_file_info_line` — are called only from inside those tests (their
last call sites are the two `*content_rating*` tests), so the helpers must move
with them or `cargo check`'s dead-code lint fires. This plan moves nothing from
`src/ui/tests/screen_tests.rs`; the `file_info_tests.rs` entry that already
reached `## Done` moved the screen-level File info wiring tests there, so the
two modules stay distinct.

**Approach.**

1. Create `src/ui/views/tests/file_info.rs` starting with `use super::*;`
   (every name the moved code needs — `KnownTrack`, `PlaybackFormat`,
   `Message`, `Element`, `layout_capture`, `iced` — arrives through the
   parent's existing glob imports in `src/ui/views/tests/mod.rs`, so the new
   file needs no other `use` line). `chrome.rs` mentions `KnownTrack` and
   `PlaybackFormat` only inside the moved helpers and the two
   `PlaybackFormat` literals in
   `file_info_overlay_draws_the_loaded_previews_format`, so after the move it
   references neither; both types stay imported by the parent module, which
   `now_playing.rs`, `browse.rs`, `lcd_display.rs` and `mod.rs`'s own
   `known_tracks` fixture still use, so no `use` line in `mod.rs` changes.
2. Move, verbatim and unchanged, the two runs of `chrome.rs`:
   (a) the four helpers (`file_info_element`, `sample_known_track`,
   `file_info_texts`, `assert_no_file_info_line`) followed by every
   `file_info_overlay_*` test up to and including
   `file_info_overlay_closes_from_close_and_backdrop_but_ignores_its_chrome`,
   and (b) the later pair `file_info_overlay_draws_the_tracks_content_rating`
   and `file_info_overlay_omits_the_content_rating_line_when_the_source_supplied_none`.
   Their neighbours stay in `chrome.rs`: before the pair sits
   `options_panel_publishes_one_toggle_options_per_press`, and after it sits
   `title_band_label_draws_the_silkscreen_face`, at the end of the file.
   `file_info_element` keeps its `super::super::view_file_info_overlay(...)`
   call unchanged: the new module is the same depth below `src/ui/views.rs` as
   `chrome.rs`.
3. Register the module in `src/ui/views/tests/mod.rs` with `mod file_info;`
   between `mod equalizer;` and `mod jump_file;`, matching the existing
   alphabetical order (`browse`, `chrome`, `equalizer`, `jump_file`,
   `lcd_display`, …).
4. Retag `docs/invariants.md`: the 17 `- \`file_info_overlay_*\` … (in
   \`src/ui/views/tests/chrome.rs\`)` Pinned-by lines under `## File info panel`
   all name `chrome.rs` and each names one moved test exactly once, so change
   each to `(in \`src/ui/views/tests/file_info.rs\`)`. Verify at merge time
   rather than trusting that count: grep each moved test name in the file and
   read back to its nearest preceding `## ` header. The neighbouring bullets
   naming `src/ui/tests/window_tests.rs` (`toggle_file_info_*`,
   `file_info_and_about_close_each_other`), `src/ui/tests/file_info_tests.rs`
   (`file_info_overlay_names_the_selected_rows_song`) and
   `src/ui/tests/readouts_tests.rs` (`known_tracks_record_*`) name tests that
   do not move and must keep their paths.

**Files touched.** `src/ui/views/tests/file_info.rs` (new),
`src/ui/views/tests/chrome.rs`, `src/ui/views/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- The 17 `file_info_overlay_*` tests run and pass from the
  `ui::views::tests::file_info::` path, and grepping each name across `src/`
  finds its `fn` in exactly one file, `src/ui/views/tests/file_info.rs`; the
  same for the four helpers.
- Opening the File info overlay on a known track still shows the same lines in
  the same order — every moved test asserts its own text (for example
  `Format: 256 KBPS  44 KHZ STEREO` after `Length: 3:30` and before `Close`),
  and no assertion text changes.
- `chrome.rs` drops about 307 lines, from 1136 to about 829, with no other line
  in it changed:
  `title_bar_centers_its_name_between_its_edge_controls`, the drag-region and
  app-bar tests, `options_panel_publishes_one_toggle_options_per_press` and
  `title_band_label_draws_the_silkscreen_face` all still live there and pass.
- The build reports no dead code and no unused imports in either module.
- `make test-one TEST=file_info_overlay` reaches every moved test: each moved
  test runs from `ui::views::tests::file_info::`, and the only other test the
  filter matches is the unchanged `file_info_overlay_names_the_selected_rows_song`
  in `src/ui/tests/file_info_tests.rs`. No test disappears from `make check`.
- In `docs/invariants.md`, grepping each of the 17 moved bullets finds it
  naming `src/ui/views/tests/file_info.rs`; every other line in the file is
  unchanged. `make check` passes with the same number of tests as before.

### Move the Shuffle stepping and play-history tests from stepping_tests.rs into a focused `shuffle_tests.rs` module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/tests/stepping_tests.rs` (877 lines after the landed
preview-end extraction) still mixes three subjects: plain Next/Previous
stepping, the Previous restart, and the Shuffle/play-history behavior — the
last is what `docs/invariants.md` keeps in two separate sections, `## Play
history` and `## Shuffle rounds`. Move that group into its own
`src/ui/tests/shuffle_tests.rs`, mirroring how `preview_end_tests.rs`,
`randomize_tests.rs` and `move_selection_tests.rs` already sit beside it.

**Scope check.** Verified on current main: the 12 tests listed below are the
file's whole Shuffle-stepping / `TrackPlayed`-recording group, and they form
three contiguous runs of the file. `stepping_tests.rs` defines no helper
functions of its own — every helper these tests call (`player_stepping_from`,
`record_a_play`, `assert_track_selected`, `assert_no_task`, `drive_task`,
`task_output`, `update`) is `pub(super)` in `src/ui/tests/support.rs` or comes
through `src/ui/tests/mod.rs`'s globs (`stepping_songs` from
`src/test_support/fixtures.rs`), so the new file needs only `use super::*;`
and nothing is left behind to trip the dead-code lint. No
`shuffle_tests.rs` exists in `src/ui/tests/` or anywhere in `docs/`.

**Approach.**

1. Create `src/ui/tests/shuffle_tests.rs` starting with `use super::*;`, then
   move verbatim, with their leading `//` comment blocks, three runs of
   `stepping_tests.rs`:
   - run 1: `next_with_shuffle_never_reselects_the_current_track`,
     `next_with_shuffle_plays_the_unplayed_song`,
     `previous_with_shuffle_retraces_recorded_plays`,
     `previous_with_shuffle_walks_back_before_the_jump_commits`,
     `previous_with_shuffle_falls_back_to_the_row_before_the_current_song`,
     `previous_with_shuffle_skips_history_entries_outside_the_visible_list`,
     `a_failed_history_jump_retries_the_target`,
     `previous_with_shuffle_resumes_from_the_last_recorded_play_after_a_new_track`
     (the run opens after `previous_track_follows_the_shared_repeat_flag_at_the_albums_start`
     and ends with the history-retry pair),
   - run 2: `track_played_ignores_a_failed_completion`,
     `track_played_records_a_play_paused_before_its_completion`,
     `track_played_ignores_a_superseded_completion` (the run ends just before
     `next_track_in_all_songs_steps_the_flat_list`, which stays),
   - run 3: `next_with_shuffle_after_a_completed_round_keeps_playing` (sits
     between `next_track_in_all_songs_steps_the_flat_list` and
     `first_track_selects_the_first_song`, both of which stay).
   The moved set is 267 lines of test body; `stepping_tests.rs` keeps
   `track_played_handoff_schedules_no_work_and_leaves_shared_state_untouched`
   (it pins the `update` arm's shape, not history), the plain stepping tests,
   the scroll/viewport tests, the six Previous-restart tests, the edge-jump
   tests, and the stop-after-current / manual-advance tests.
2. Register it in `src/ui/tests/mod.rs` with `mod shuffle_tests;` between
   `mod shortcuts_tests;` and `mod slider_wheel_routing_tests;`, matching the
   file's alphabetical order.
3. Retag `docs/invariants.md`: exactly seven `- \`…\` (in
   \`src/ui/tests/stepping_tests.rs\`)` bullets name a moved test — five under
   `## Play history` (`track_played_records_a_play_paused_before_its_completion`,
   `track_played_ignores_a_failed_completion`,
   `track_played_ignores_a_superseded_completion`,
   `a_failed_history_jump_retries_the_target`,
   `previous_with_shuffle_resumes_from_the_last_recorded_play_after_a_new_track`)
   and two under `## Shuffle rounds` (`next_with_shuffle_plays_the_unplayed_song`,
   `next_with_shuffle_after_a_completed_round_keeps_playing`). Change each to
   `(in \`src/ui/tests/shuffle_tests.rs\`)`. Verify by grepping each moved test
   name in `docs/invariants.md` and reading back to its nearest preceding
   `## ` header rather than trusting this list: the remaining
   `stepping_tests.rs` bullets under `## Previous restart`, `## Preview end`,
   `## List edge jumps` and `## Browse playing-row visibility` name tests that
   do not move and keep their path. The other five moved tests are not pinned
   in `docs/invariants.md`, and this plan adds no pins.

**Files touched.** `src/ui/tests/shuffle_tests.rs` (new),
`src/ui/tests/stepping_tests.rs`, `src/ui/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- The 12 moved tests run and pass from the `ui::tests::shuffle_tests::` path,
  and grepping each name across `src/` finds its `fn` in exactly one file,
  `src/ui/tests/shuffle_tests.rs`; the same 12 names are gone from
  `stepping_tests.rs`, which loses about 270 lines (from 877 to about 607)
  with no other line in it changed.
- No behavior changes: each moved test still asserts the same observable
  outcome it asserts today — for example `a_failed_history_jump_retries_the_target`
  still selects index 1 at epoch 0 twice in a row, and
  `track_played_ignores_a_failed_completion` still leaves Previous returning
  `song-2` rather than the failed `song-3`. No assertion text or expected
  index changes anywhere.
- `make test-one TEST=track_played` reaches the three moved recording tests in
  `shuffle_tests` plus the kept
  `track_played_handoff_schedules_no_work_and_leaves_shared_state_untouched`
  in `stepping_tests`; `make test-one TEST=with_shuffle` reaches the eight
  moved Shuffle tests plus the tests that keep their name and stay where they
  are — `previous_with_shuffle_restarts_after_the_threshold_instead_of_retracing`
  in `stepping_tests.rs` and the five `preview_end_with_shuffle_*` tests in
  `preview_end_tests.rs`. No test disappears from `make check`.
- The build reports no dead code and no unused imports in either module.
- In `docs/invariants.md`, grepping each of the seven retagged bullets finds it
  naming `src/ui/tests/shuffle_tests.rs`; every other line in the file is
  unchanged.

## Done
