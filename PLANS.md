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

### Move the LCD indicator-strip tests from views/tests/now_playing.rs into the existing `lcd_display.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/views/tests/now_playing.rs` is the largest test module in the
views tree (1299 lines, 55 `#[test]` fns) and still mixes the Now Playing
*text* row (label, artist, number prefix, marquee window, transport glyph and
elapsed readout) with the LCD's left-edge `O A I D V` indicator strip — its
colors, its drawn letters, and what each press publishes. The strip belongs
with the sibling `src/ui/views/tests/lcd_display.rs`, which already holds the
LCD's status row, spectrum bar heights and ramp, `now_playing_visualizer_row`
rendering, seek bar, and pixel-face tests. Move the strip group there, as the
chrome → `file_info.rs` move did.

**Scope check.** Verified on current main: the group is one contiguous run of
`now_playing.rs` — its two module-private helpers `captured_indicator_texts`
and `captured_indicator`, then `indicator_label_color_lights_only_the_active_mode`,
`lcd_indicator_strip_lights_the_active_letters_and_dims_the_rest`,
`lcd_indicator_strip_draws_each_label_in_order_at_a_fixed_width`,
`lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert`,
`lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i`,
`visualizer_row_press_publishes_toggle_visualizer` (267 lines including the
leading `//`/`///` blocks; measured with python over the file). The run opens
right after `marquee_text_counts_characters_not_bytes` and ends right before
the comment block above `visible_spectrum_hides_the_stored_bars_while_the_visualizer_is_off`.
Both helpers are called only from inside the moved run (`grep -n` finds calls
at three sites, all in `lcd_indicator_strip_lights_the_active_letters_and_dims_the_rest`
and `lcd_indicator_strip_draws_each_label_in_order_at_a_fixed_width`), and
grepping `fn captured_indicator\|fn captured_indicator_texts` across `src/`
finds each defined in exactly one file, so nothing is left behind to trip the
dead-code lint. `now_playing.rs`'s other module-private helpers
(`known_tracks`, `captured_now_playing_texts`, `captured_sample_row`,
`assert_text_drawn`, `assert_text_not_drawn`, `region_has_color`,
`assert_slider_range_matches_clamp`) are used nowhere in the moved run, so they
stay. `src/ui/views/tests/mod.rs` already declares `mod lcd_display;`, so the
registration needs no edit, and every name the moved code uses arrives through
that mod.rs glob (`IndicatorModes`, `LCD_INDICATOR_LABELS`,
`indicator_label_color`, `lcd_indicator_message`, `lcd_indicator_strip`,
`now_playing_visualizer_row`, `Message`, `style`, `theme`,
`crate::ui::layout_capture`, `crate::audio::Spectrum`,
`crate::equalizer::BAND_COUNT`); everything else is written path-qualified
(`iced::Point`, `iced::Event`, `iced::Theme`), so the moved code needs only the
`use super::*;` both files already start with. No done or planned entry names
this move (grep of `PLANS-DONE.md` for `lcd_display` finds only feature plans
that added tests to it, never a move).

**Approach.**

1. Append the run verbatim — both helpers with their `///` blocks, the six tests
   with their leading `//` blocks — to the end of
   `src/ui/views/tests/lcd_display.rs`, and delete it from
   `src/ui/views/tests/now_playing.rs`. No assertion, threshold, or comment
   text changes.
2. Retag `docs/invariants.md`: nine `- \`…\` (in \`src/ui/views/tests/now_playing.rs\`)`
   pinned-by bullets name a moved test — three under the `## Now Playing label`
   list (`lcd_indicator_strip_draws_each_label_in_order_at_a_fixed_width`,
   `indicator_label_color_lights_only_the_active_mode`,
   `lcd_indicator_strip_lights_the_active_letters_and_dims_the_rest`), three under
   `## Options panel` (`lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert`,
   `indicator_label_color_lights_only_the_active_mode`,
   `lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i`),
   the same two names again under `## File info panel`, and one under
   `## Preview spectrum`
   (`lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i`).
   Change each path to `src/ui/views/tests/lcd_display.rs`. The `## Now Playing
   label` section also names `lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert`
   and `lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i`
   in prose with `` in `src/ui/views/tests/now_playing.rs` `` — retag that
   mention too. Verify by grepping each moved test name in `docs/invariants.md`
   and reading each hit's nearest preceding `## ` header rather than trusting
   this list; every other `now_playing.rs` pin (the label, artist, number,
   marquee, elapsed-readout, `format_playback_prefix`,
   `now_playing_content_draws_the_indicator_strip_beside_the_title`, and
   `now_playing_row_with_a_readout_replaces_the_title` bullets) names a test
   that stays and keeps its path.

**Files touched.** `src/ui/views/tests/lcd_display.rs`,
`src/ui/views/tests/now_playing.rs`, `docs/invariants.md`.

**Acceptance criteria.**

- The six tests pass from the `ui::views::tests::lcd_display::` path, and
  grepping each name plus the two helper names across `src/` finds its `fn` in
  exactly one file, `src/ui/views/tests/lcd_display.rs`; `now_playing.rs` drops
  267 lines (1299 → 1032) with no other line changed, and
  `lcd_display.rs` gains those 267.
- `make test-one TEST=lcd_indicator` lists exactly the four moved strip tests in
  `ui::views::tests::lcd_display::` plus
  `ui::views::now_playing::indicator::size_pins::indicator_text_sizes_stay_on_the_pixel_grid`
  (production-side, not moved), and nothing under `ui::views::tests::now_playing::`;
  `make test-one TEST=indicator_label_color` reaches the moved
  `indicator_label_color_lights_only_the_active_mode` in `lcd_display`.
- `make check` passes, including the repo-hygiene scan
  `every_pinned_by_entry_names_a_test_its_file_defines`, so every retagged pin
  resolves; no test disappears from the suite (1863 tests listed before the
  move, the same set after, renamed by module path only).
- Behavior is unchanged: `lcd_indicator_strip_lights_the_active_letters_and_dims_the_rest`
  still requires each lit letter's max green `>= 170` and `> dim + 80`, and
  `visualizer_row_press_publishes_toggle_visualizer` still publishes exactly
  `Message::ToggleVisualizer` for a center press with the bars drawn and with
  `None`.

## Done
