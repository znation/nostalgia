# Plans

## Planned

### Move the LCD spectrum-visualizer tests out of `views/tests/lcd_display.rs` into a focused `visualizer.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/views/tests/lcd_display.rs` is 918 lines and 22 `#[test]`
functions — the largest test module left in the view tree once the marquee move
lands. Half of it is the ten-bar spectrum analyzer (bar heights, the green-→-
orange ramp, peak markers, fixed height, the row's click), which tests
`src/ui/views/now_playing/visualizer.rs`; the rest is LCD chrome (status row,
indicator letters, seek bar, the vendored pixel faces) that tests other files.
Move the analyzer half into a new sibling `src/ui/views/tests/visualizer.rs`,
named after the view file it covers, so each file reads in one sitting and the
analyzer guarantees in `docs/invariants.md` (`## Now Playing label`,
`## Preview spectrum`) name one small file. This is the sibling of the landed
LCD-indicator-strip move, which moved the other direction into `lcd_display.rs`.

**Approach.** Move two blocks — 11 `#[test]` functions and the two private
helpers only they call — out of `lcd_display.rs` into a new file whose only
header line is `use super::*;` (as `lcd_display.rs`, `browse_footers.rs`, and
`file_info.rs` do), then add `mod visualizer;` as the last line of the
alphabetical `mod` list in `src/ui/views/tests/mod.rs`, after `mod transport;`.
The marquee plan in flight adds `mod marquee;` elsewhere in the same list; the
two edits do not overlap.

1. The contiguous analyzer block: from the doc comment above
   `visualizer_bar_heights_scale_and_clamp_the_reported_bands` ("The
   visualizer's bar heights come straight from the reported bands") through the
   closing brace of `now_playing_visualizer_row_paints_its_ramp_from_green_to_orange`.
   It holds `visualizer_bar_heights_scale_and_clamp_the_reported_bands`,
   `visualizer_bar_heights_floors_a_negative_band_at_zero`,
   `visualizer_bar_heights_maps_a_nan_band_to_empty`,
   `visualizer_bar_segments_ramp_from_dark_green_to_orange`, the private helper
   `captured_content_with_spectrum`,
   `now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum`,
   `now_playing_visualizer_row_keeps_its_height_without_a_spectrum`,
   `now_playing_visualizer_row_keeps_its_height_with_peaks`,
   `now_playing_visualizer_row_draws_a_gray_peak_marker_above_a_fallen_bar`,
   `now_playing_visualizer_row_draws_one_fixed_width_bar_per_band`, the private
   helper `captured_visualizer_row`, and
   `now_playing_visualizer_row_paints_its_ramp_from_green_to_orange`. The test
   before it, `now_playing_status_row_lights_the_reported_channel_mode` (and its
   helper `captured_status_row`), and the one after it,
   `seek_bar_value_clamps_the_thumb_and_hides_without_a_length`, stay.
2. The file's last test with its two leading comment lines ("A left press
   anywhere on the visualizer strip publishes the same toggle as the indicator
   strip's V…"): `visualizer_row_press_publishes_toggle_visualizer`.

Move each block's leading comment/doc comment with it and change nothing else —
no assertion, threshold, or comment reworded. Both private helpers move with
their callers (`captured_content_with_spectrum` is called only by
`now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum`,
`captured_visualizer_row` only by
`now_playing_visualizer_row_draws_one_fixed_width_bar_per_band`), and the
helpers staying in `lcd_display.rs` (`captured_status_row`,
`captured_indicator_texts`, `captured_indicator`) are called only by staying
tests, so neither file gains an unused-function warning. The shared
`CapturedContainers` helper and the analyzer function imports stay where they
are, in `src/ui/views/tests/mod.rs`, reachable through `use super::*;`. Nothing
under `src/ui/views/now_playing/` changes.

Then retag `docs/invariants.md`: the file names
`src/ui/views/tests/lcd_display.rs` 29 times — 28 as a
`- \`…\` (in \`…\`)`` pinned-by bullet and once in prose. Exactly 14 of those
bullets name a moved test, the same 7 names in each of two sections — the
`## Now Playing label` list and the `## Preview spectrum` list:
`visualizer_bar_heights_scale_and_clamp_the_reported_bands`,
`visualizer_bar_heights_maps_a_nan_band_to_empty`,
`visualizer_bar_segments_ramp_from_dark_green_to_orange`,
`now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum`,
`now_playing_visualizer_row_keeps_its_height_without_a_spectrum`,
`now_playing_visualizer_row_draws_one_fixed_width_bar_per_band`,
`now_playing_visualizer_row_paints_its_ramp_from_green_to_orange` — so change
those 14 bullets' path to `src/ui/views/tests/visualizer.rs`. Leave the other 14
bullets (the channel-label, indicator-strip, and seek-bar pins) pointing at
`lcd_display.rs`. Leave the prose alone: the one paragraph that names that file
(`## Now Playing label`'s transport paragraph) names only staying tests
(`lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert`,
`lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i`),
and the `## Preview spectrum` prose that names
`visualizer_row_press_publishes_toggle_visualizer`,
`now_playing_visualizer_row_draws_a_gray_peak_marker_above_a_fallen_bar`, and
`now_playing_visualizer_row_keeps_its_height_with_peaks` gives them no path, so
nothing there goes stale.

**Files touched:** `src/ui/views/tests/lcd_display.rs`,
`src/ui/views/tests/visualizer.rs` (new), `src/ui/views/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- `src/ui/views/tests/visualizer.rs` is 489 lines holding 11 `#[test]` functions
  and 2 private helpers; `src/ui/views/tests/lcd_display.rs` drops to 430 lines
  and still holds 11 `#[test]` functions. A sorted-line diff of the pre-change
  `lcd_display.rs` against `lcd_display.rs` + `visualizer.rs` shows
  `use super::*;` as the only added line and nothing removed.
- No test leaves the suite: `cargo test --locked -- --list` lists the same test
  set before and after, with the 11 moved ones reading
  `ui::views::tests::visualizer::…` instead of `ui::views::tests::lcd_display::…`.
  `make test-one TEST=visualizer_bar_heights` reaches the 3 moved
  `visualizer_bar_heights_*` tests and none in `lcd_display`;
  `TEST=now_playing_visualizer_row` reaches exactly the 5 moved tests of that
  prefix; `TEST=visualizer_bar_segments`, `TEST=now_playing_content_keeps`, and
  `TEST=visualizer_row_press` each reach exactly their one moved test.
- `make check` passes, including the pinned-by scan: before retagging,
  `cargo test --locked -- repo_hygiene` fails with exactly 14
  `src/ui/views/tests/lcd_display.rs does not define …` lines (7 per section);
  after retagging the 14 bullets it is green.
- The analyzer contract is unchanged: `visualizer_bar_heights_scale_and_clamp_the_reported_bands`
  still maps a `0.5` band to half the strip height, and
  `now_playing_visualizer_row_paints_its_ramp_from_green_to_orange` still
  requires the top 2 px row of a full bar to be at least 100 redder than the row
  at 22 px.

**Verified as planned.** I performed the split in this worktree: the new file was
489 lines holding 11 `#[test]` functions and `lcd_display.rs` fell to 430 lines
holding 11, `cargo fmt --check` was clean, `cargo test --locked -- --list`
listed the same test set as before with the 11 under
`ui::views::tests::visualizer::`, the filters listed above matched the counts
above, and `make check` exited 0 (1878 tests passed) after retagging the 14
bullets — before retagging, `cargo test --locked -- repo_hygiene` failed with
exactly those 14 `does not define` lines. The code and `docs/invariants.md` were
then reverted, so this plan's only change is PLANS.md.

## Done
