# Plans

## Planned

### Extract the natural-preview-end advance tests from stepping_tests.rs into a focused preview_end_tests.rs module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/tests/stepping_tests.rs` is the largest test module under
`src/ui/tests` (1213 lines) and mixes three topics: manual Next/Previous
stepping, shuffle round history, and what happens when a preview plays to its
natural end. Pull the natural-preview-end group into its own module so each
file covers one behavior, following the shape of the earlier
`row_pitch_tests.rs` / `file_info_tests.rs` / `shade_tests.rs` splits.

**Approach.** Create `src/ui/tests/preview_end_tests.rs` beginning with
`use super::*;` (as the other extracted modules do) and move these 14 tests,
by name, out of `src/ui/tests/stepping_tests.rs`:

- `preview_end_advances_to_the_next_song`,
  `preview_end_in_all_songs_steps_the_flat_list`,
  `a_finished_preview_scrolls_the_song_list_to_the_advanced_row`,
  `a_finished_preview_within_the_viewport_does_not_scroll`,
  `preview_end_wraps_to_the_first_song_with_repeat_on`,
  `preview_end_repeats_a_single_song_with_repeat_on`,
  `preview_end_at_the_last_song_stops_when_repeat_is_off`,
  `preview_end_with_shuffle_on_picks_the_other_song`,
  `preview_end_with_shuffle_on_plays_the_unplayed_song`,
  `preview_end_with_shuffle_on_a_single_song_stops`,
  `preview_end_with_shuffle_on_and_repeat_off_stops_after_the_round`,
  `preview_end_with_shuffle_and_repeat_on_starts_a_new_round`,
  `preview_end_while_paused_or_stopped_does_not_advance`,
  `preview_end_with_a_stale_epoch_or_pending_transition_is_dropped`.

Move the module-private helper `advance_on_preview_end` and its doc comment
with them: it is called only from moved tests, so leaving it behind trips the
dead-code check. Move every test verbatim — no assertion, fixture, or comment
changes.

The moved tests are not contiguous; they form two runs in the file.

- Run 1: from `advance_on_preview_end` (the helper, which sits between
  `next_track_in_all_songs_steps_the_flat_list` and
  `preview_end_advances_to_the_next_song`) through
  `preview_end_with_shuffle_and_repeat_on_starts_a_new_round`. Move that whole
  run; the test after it, `next_with_shuffle_after_a_completed_round_keeps_playing`,
  stays, and so does everything before the helper.
- Run 2: `preview_end_while_paused_or_stopped_does_not_advance` and
  `preview_end_with_a_stale_epoch_or_pending_transition_is_dropped` — that run
  (comment line and `#[test]` attribute included) moves; the preceding
  `next_with_shuffle_after_a_completed_round_keeps_playing` and the following
  `first_track_selects_the_first_song` stay.

Do NOT move the option-flag tests that also carry `preview_end` in their
names — `preview_end_with_stop_after_current_stops_and_clears_it`,
`preview_end_after_stop_after_current_fired_advances_again`,
`preview_end_with_manual_advance_stops_and_keeps_the_song`,
`preview_end_with_manual_advance_overrides_repeat`,
`preview_end_with_manual_advance_overrides_shuffle`,
`preview_end_after_disabling_manual_advance_advances_again` — nor
`stop_after_current_survives_a_dropped_finished_reply`. They pin
`stop_after_current` and the manual-advance toggle, stay in
`stepping_tests.rs`, and stay pinned to it in `docs/invariants.md`.

Add `mod preview_end_tests;` to `src/ui/tests/mod.rs` between
`mod position_tick_tests;` and `mod recently_added_tests;` (the alphabetical
order the neighbours follow). No other `mod.rs` change and no helper moves:
the fixtures these tests call — `player_stepping_from`,
`player_playing_stepping_song`, `player_playing_preview`, `record_a_play`,
`drive_playback_finished`, `assert_track_selected`, `assert_task_scrolls_nothing`,
`browse_scroll_effects_at`, `assert_task_reveals_browse_row` — are all defined
in `src/ui/tests/support.rs` as `pub(super)` and are all still used by tests
that stay, so their visibility is untouched.

Then retag each `docs/invariants.md` Pinned-by line that names a moved test,
changing `src/ui/tests/stepping_tests.rs` to `src/ui/tests/preview_end_tests.rs`
in that line only, and touching no guarantee wording. Each moved test is
pinned exactly once; the sections are the `## Preview end` section (nine of the
fourteen), `## Browse playing-row visibility` (the two scroll tests) and `##
Shuffle rounds` (the three shuffle-round tests). Confirm the split at merge
time rather than trusting this list: for each moved name, grep it in
`docs/invariants.md` and read back to its nearest preceding `## ` header. Lines
naming a test that stays — `next_with_shuffle_after_a_completed_round_keeps_playing`
in the shuffle section, the `stop_after_current_*` and manual-advance previews
in the preview-end section — must keep naming `stepping_tests.rs`.

**Files touched.** `src/ui/tests/preview_end_tests.rs` (new),
`src/ui/tests/stepping_tests.rs`, `src/ui/tests/mod.rs`, `docs/invariants.md`.

**Acceptance criteria.**

- The 14 named tests run and pass from the `ui::tests::preview_end_tests::`
  path; grepping each name across `src/` finds its `fn` in exactly one file,
  `preview_end_tests.rs`, and the same for `advance_on_preview_end`.
- The build reports no dead code and no unused imports in either module, and
  `stepping_tests.rs` loses both runs — 340 lines, from 1213 to about 870 —
  with no other line in it changed.
- `make test-one TEST=preview_end_with` runs the seven moved
  `preview_end_with_*` tests and nothing else; the two scroll tests and the two
  plain advance tests are reached by `make check`, and no test disappears from
  the run.
- In `docs/invariants.md`, grepping each moved name finds its Pinned-by line
  naming `src/ui/tests/preview_end_tests.rs`; grepping each of the seven names
  listed as NOT moved finds its Pinned-by line still naming
  `src/ui/tests/stepping_tests.rs`. Every other line in the file is unchanged.
- `make check` passes with the same number of tests as before the move, and no
  production code, support helper, or test assertion changes.

## Done
