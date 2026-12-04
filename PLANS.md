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

## Done
