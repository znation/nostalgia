# Plans

## Planned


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
