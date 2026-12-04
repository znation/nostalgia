# Plans

## Planned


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

### Move the browse list-footer tests out of `views/tests/browse.rs` into a focused `browse_footers.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/views/tests/browse.rs` is 1022 lines and mixes two unrelated
concerns: how each browse *row* is formatted, and what the *footer* beneath a
loaded list says. Split the footer half into a new sibling module
`src/ui/views/tests/browse_footers.rs` so each file reads in one sitting, and
so the footer invariants (`docs/invariants.md` ## Song-list footer, ## Album-list
footer, ## Artists footer) point at one small file.

**Approach.** Move these test functions, with the three helpers only they call,
from `src/ui/views/tests/browse.rs` into a new file whose only header line is
`use super::*;`, then declare the module in `src/ui/views/tests/mod.rs`:

- Song footer group: the block headed by the comment `// The footer beneath a
  loaded song list must report the exact count and total time of its
  selection` — `song_list_summary_puts_the_selected_length_before_the_total`,
  `song_list_summary_marks_an_unknown_selected_length`,
  `song_list_summary_ignores_a_selection_past_the_list`,
  `song_list_summary_counts_songs_and_sums_durations`,
  `song_list_summary_uses_the_singular_for_one_song`,
  `song_list_summary_marks_a_total_that_skips_unknown_durations`,
  `song_list_summary_keeps_counting_minutes_past_an_hour`,
  `song_list_summary_saturates_a_total_past_the_u64_ceiling`,
  `song_list_summary_truncates_a_sub_second_total` — plus the helper
  `summary_song` that sits just above that comment.
- Album footer group: `summary_album` (helper),
  `album_list_summary_counts_albums_and_sums_their_running_time`,
  `album_list_summary_puts_the_selected_running_time_before_the_total`,
  `album_list_summary_marks_an_unknown_selected_running_time`,
  `album_list_summary_ignores_a_selection_past_the_list`.
- Artist footer group: `artists_with_albums` (helper),
  `artist_list_summary_counts_artists_and_totals_their_albums`,
  `artist_list_summary_puts_the_selected_album_count_before_the_total`,
  `artist_list_summary_keeps_the_plain_form_for_a_selected_artist_without_albums`,
  `artist_list_summary_ignores_a_selection_past_the_list` (these four are the
  last items of the file).

Add `mod browse_footers;` to `src/ui/views/tests/mod.rs` (alongside
`mod browse;`). The moved code needs no other `use`: `mod.rs` already globs
`song_list_summary`, `album_list_summary` and `artist_list_summary` from
`super::browse::rows`, plus `crate::library::{Album, Artist, Song}` and
`crate::test_support::sample_*`, and a sibling test module in this tree already
compiles with only `use super::*;` (`src/ui/views/tests/transport.rs`).

**Leave in `browse.rs`:** every `*_row_*` test, `browse_placeholder_*`, the
`list_count_summary_uses_the_singular_and_plural` test (it pins
`browse::rows::text::list_count_summary`, the count-only footer, and stays with
the rows), and the file's leading comment block.

**Retag `docs/invariants.md`.** Its repo-hygiene test
(`src/repo_hygiene.rs::every_pinned_by_entry_names_a_test_its_file_defines`)
requires each `**Pinned by.**` bullet's `(in \`path\`)` to name a file that
defines that test. Change the path to
`src/ui/views/tests/browse_footers.rs` on exactly the 13 bullets that name a
moved test — 5 under ## Song-list footer, 4 under ## Album-list footer, 4 under
## Artists footer. Leave `list_count_summary_uses_the_singular_and_plural` (in
## Artists footer) and every `*_row_*` / `browse_placeholder*` bullet pointing
at `src/ui/views/tests/browse.rs` — the other 22 `views/tests/browse.rs` bullets
(live under ## Browse hierarchy, ## Search focus, ## Library search clearing,
## Browse selection, ## Browse playing-row visibility, ## Browse row labels,
## Browse row caching, ## Browse album running times) stay as they are, and all
35 occurrences are bullets, so there is no prose to fix.

**Files touched:** `src/ui/views/tests/browse.rs`,
`src/ui/views/tests/browse_footers.rs` (new), `src/ui/views/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- `src/ui/views/tests/browse_footers.rs` holds 17 `#[test]` functions and the
  helpers `summary_song`, `summary_album`, `artists_with_albums`, and is 195
  lines; `browse.rs` drops to 828 lines (194 deleted, no other line changed) and
  still holds 38 `#[test]` functions.
- `make test-one TEST=list_summary` lists the 17 moved tests under
  `ui::views::tests::browse_footers::` and none under
  `ui::views::tests::browse::`; the four
  `ui::song_groups::tests::list_summary_*` tests are untouched. `make
  test-one TEST=list_count_summary` still reaches
  `ui::views::tests::browse::list_count_summary_uses_the_singular_and_plural`.
- No test leaves the suite: the same test set is listed before and after, only
  re-pathed by module.
- `make check` passes, including the pinned-by scan, so each retagged bullet
  resolves against the new file.
- Footer behavior is unchanged: `song_list_summary_counts_songs_and_sums_durations`
  still expects `"2 songs - 4:15"` for a 210 s plus 45 s list, and
  `artist_list_summary_keeps_the_plain_form_for_a_selected_artist_without_albums`
  still expects `"3 artists - 5 albums"` for a selected artist holding two
  albums and `"2 artists"` (no total) when the selected artist holds none.

## Done
