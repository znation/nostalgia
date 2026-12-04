# Plans

## Planned

### Move the marquee-line tests out of `views/tests/now_playing.rs` into a focused `marquee.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/views/tests/now_playing.rs` is 1031 lines and 49 `#[test]`
functions — the largest remaining test module in the view tree after the
LCD-indicator-strip tests moved to `lcd_display.rs`. Its marquee half (how the
Now Playing line is measured, windowed, and scrolled by hand) is three separate
blocks with unrelated neighbours between them. Move it into a new sibling
`src/ui/views/tests/marquee.rs` so each file reads in one sitting and the
marquee guarantees in `docs/invariants.md` (## Now Playing label) name one small
file. This is the sibling of the LCD-strip move already landed; the same file
still holds the label/artist/number/time tests, which stay untouched here.

**Approach.** Move these three blocks — 10 `#[test]` functions, no private
helpers — out of `now_playing.rs` into a new file whose only header line is
`use super::*;` (as `lcd_display.rs` and `browse_footers.rs` do), then declare
`mod marquee;` in `src/ui/views/tests/mod.rs` between `mod lcd_display;` and
`mod nav_buttons;` (the list is alphabetical):

1. The block that opens by saying the marquee window is a pure character
   window, from its comment through the closing brace of
   `marquee_text_counts_characters_not_bytes`: `marquee_text_keeps_a_line_that_fits`,
   `marquee_text_windows_from_the_offset`,
   `marquee_text_wraps_through_the_separator_to_the_start`,
   `marquee_text_counts_characters_not_bytes`. The next test,
   `visible_spectrum_hides_the_stored_bars_while_the_visualizer_is_off`, stays.
2. The block that opens by describing the bar's own measure of the line, from
   that comment through the closing brace of
   `overlong_now_playing_line_renders_a_new_window_as_the_offset_advances`:
   `display_len_counts_the_number_the_label_the_artist_and_the_separator`,
   `needs_marquee_only_for_a_line_too_long_for_the_lcd`,
   `overlong_now_playing_line_renders_a_new_window_as_the_offset_advances`.
   The following test, `format_playback_prefix_formats_khz_and_bitrate`, stays.
3. The three tests at the end of the file:
   `dragged_marquee_offset_follows_the_pointer_and_wraps`,
   `marquee_cycle_len_is_the_line_plus_its_gap`,
   `the_overlong_title_publishes_a_drag_press_and_a_fitting_one_does_not`.
   The test before them, `now_playing_row_with_a_readout_replaces_the_title`,
   stays.

Move the leading comment of each block with its test, and change nothing else —
no assertion, threshold, or comment reworded. Do not move
`an_overlong_now_playing_line_windows_the_number_with_the_title` (it pins the
number fragment in the row, and the helpers it needs,
`captured_now_playing_texts` and `known_tracks`, live in
`src/ui/views/tests/mod.rs` and stay reachable from either file). The three
`now_playing.rs`-private helpers the moved tests do **not** call —
`captured_sample_row`, `assert_text_drawn`, `assert_text_not_drawn` — stay in
`now_playing.rs`, where staying tests still call them, so no dead-code lint
appears either way. The functions under test stay put in
`src/ui/views/now_playing/text.rs`; nothing in `src/ui/` changes.

Then retag `docs/invariants.md`: the file names
`src/ui/views/tests/now_playing.rs` 31 times — 30 as a
`- \`…\` (in \`…\`)\`` pinned-by bullet and once in prose. Of the 30 bullets,
exactly the 7 under ## Now Playing label that name a moved test —
`marquee_text_keeps_a_line_that_fits`, `marquee_text_windows_from_the_offset`,
`marquee_text_wraps_through_the_separator_to_the_start`,
`marquee_text_counts_characters_not_bytes`,
`display_len_counts_the_number_the_label_the_artist_and_the_separator`,
`needs_marquee_only_for_a_line_too_long_for_the_lcd`,
`overlong_now_playing_line_renders_a_new_window_as_the_offset_advances` — get
their path changed to `src/ui/views/tests/marquee.rs`. Leave the other 23
bullets (the label, artist, number, time, playback-prefix, status-row,
visualizer, readout, and title-row pins) pointing at `now_playing.rs`.
Leave the file's one prose mention — the ## Now Playing transport paragraph
that names `transport_glyph_names_and_colors_each_mode` and the elapsed-readout
tests as being in `src/ui/views/tests/now_playing.rs` — alone: every test it
names stays. The ## Now Playing paragraph that lists
`dragged_marquee_offset_follows_the_pointer_and_wraps`,
`marquee_cycle_len_is_the_line_plus_its_gap`, and
`the_overlong_title_publishes_a_drag_press_and_a_fitting_one_does_not` names no
file for those three (it tags only `src/ui/tests/title_drag_tests.rs` and
`src/ui/tests/subscriptions_tests.rs`), so there is nothing to retag there.

**Files touched:** `src/ui/views/tests/now_playing.rs`,
`src/ui/views/tests/marquee.rs` (new), `src/ui/views/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- `src/ui/views/tests/marquee.rs` is 177 lines and holds 10 `#[test]` functions;
  `src/ui/views/tests/now_playing.rs` drops to 855 lines and still holds 39
  `#[test]` functions. A sorted-line diff of the pre-change `now_playing.rs`
  against `now_playing.rs` + `marquee.rs` shows `use super::*;` as the only
  added line and nothing removed.
- No test leaves the suite: `cargo test --locked -- --list` lists the same test
  set before and after, and the 10 moved ones now read
  `ui::views::tests::marquee::…` instead of `ui::views::tests::now_playing::…`.
  `make test-one TEST=marquee_text` reaches the 4 moved `marquee_text_*` tests
  in the new module and none in `now_playing`; `make test-one
  TEST=overlong_now_playing_line` reaches the moved
  `overlong_now_playing_line_renders_a_new_window_as_the_offset_advances` plus
  the staying `an_overlong_now_playing_line_windows_the_number_with_the_title`;
  `make test-one TEST=display_len` and `TEST=needs_marquee_only` and
  `TEST=dragged_marquee_offset` and `TEST=marquee_cycle_len` and
  `TEST=the_overlong_title` each reach exactly their one moved test.
- `make check` passes, including the pinned-by scan: before retagging,
  `cargo test --locked -- repo_hygiene` fails with exactly 7
  `src/ui/views/tests/now_playing.rs does not define …` lines; after, it is
  green.
- The marquee contract is unchanged: `marquee_text_wraps_through_the_separator_to_the_start`
  still expects `marquee_text("The Sample Band - Opening", 25, 10)` to be
  `"  ***  The"`, and `marquee_cycle_len_is_the_line_plus_its_gap` still expects
  `marquee_cycle_len("Title", "Band", "3. ")` to be `22`.

**Verified as planned.** I performed the split in this worktree: the new file
was 177 lines holding 10 `#[test]` functions and `now_playing.rs` fell to 855
lines holding 39, `cargo fmt` was clean, `cargo test --locked -- --list` listed
the same test set as before with the 10 under
`ui::views::tests::marquee::`, and `make check` exited 0 after retagging the 7
bullets — before retagging, `cargo test --locked -- repo_hygiene` failed with
exactly 7 `does not define` lines. The code was then reverted, so this plan's
only change is PLANS.md.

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
