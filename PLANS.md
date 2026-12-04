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

## Done
