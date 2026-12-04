# Plans

## Planned

### Move the song-attribute mapping tests out of `rest/tests/library.rs` into a focused `song_attributes.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` is 1225 lines and holds two
unrelated halves: how each *browse query* is sent and paged, and how one song
resource's JSON *attributes* map onto the `Song` model. Move the second half
into a new sibling module `src/apple_music/rest/tests/song_attributes.rs` so
each file reads in one sitting, and so the File-info-panel invariants
(`docs/invariants.md` ## File info panel) that name these mapping tests point at
one small file.

**Approach.** Move this one contiguous block from `library.rs` — everything from
the four-line comment that opens by saying a track the API returns without
`attributes.durationInMillis` must map to the model's `0` "no duration supplied"
sentinel, up to and including the closing brace of
`songs_from_album_keeps_a_padded_preview_url_verbatim` — into a new file
whose only header line is `use super::*;`, then declare it in
`src/apple_music/rest/tests/mod.rs` (which already lists `mod library;`,
`mod paging;`, `mod recently_added;`, `mod recently_played;`, `mod transport;`).
The moved block is 25 `#[test]` functions plus the two private helpers only they
call, `song_from_attributes` and `preview_url_from`:

- duration: `songs_from_album_maps_a_missing_duration_to_zero`,
  `songs_from_album_maps_an_unusable_duration_to_zero`
- strings: `songs_from_album_maps_a_missing_or_blank_artist_to_empty`,
  `songs_from_album_maps_the_album_name`, `songs_from_album_maps_the_composer`,
  `songs_from_album_maps_the_content_rating`,
  `songs_from_album_maps_a_missing_blank_or_unknown_content_rating_to_none`,
  `songs_from_album_maps_a_missing_or_blank_composer_to_empty`,
  `songs_from_album_maps_a_missing_or_blank_album_name_to_empty`
- year: `release_date_maps_to_the_song_year`,
  `release_date_absent_or_malformed_maps_to_no_year`
- genre: `songs_from_album_maps_the_genre`,
  `songs_from_album_maps_a_missing_or_blank_genre_to_empty`
- numbering: `songs_from_album_maps_the_track_number`,
  `songs_from_album_maps_a_missing_or_zero_track_number_to_none`,
  `songs_from_album_maps_a_negative_track_number_to_none`,
  `songs_from_album_maps_an_oversized_track_number_to_none`,
  `songs_from_album_maps_the_disc_number`,
  `songs_from_album_maps_a_missing_zero_negative_or_oversized_disc_number_to_none`
- preview URL: `songs_from_album_maps_the_first_preview_url`,
  `songs_from_album_maps_no_preview_when_previews_is_absent`,
  `songs_from_album_maps_no_preview_when_previews_is_empty`,
  `songs_from_album_maps_no_preview_when_every_url_is_blank`,
  `songs_from_album_skips_a_blank_preview_url_for_the_next`,
  `songs_from_album_keeps_a_padded_preview_url_verbatim`

The moved code needs no other `use`: `mod.rs` already globs the parent module
(`use super::*;`, so `Song` and the mapping code are in scope). All 20 call
sites of `song_from_attributes` and both of `preview_url_from` are inside the
moved block, so no helper is left behind to trip the dead-code check.

**Leave in `library.rs`:** `songs_from_album_map_library_json_and_set_the_album_id`
(it pins the whole-response path, including the album id, and asserts the
request URL), the `favorite_artists_*` / `albums_by_artist_*` group, and every
paging, error-report, recently-added/played and transport test.

**Retag `docs/invariants.md`.** Its repo-hygiene test
(`src/repo_hygiene.rs::every_pinned_by_entry_names_a_test_its_file_defines`)
requires each `**Pinned by.**` bullet's `(in \`path\`)` to name a file that
defines that test. Change the path to
`src/apple_music/rest/tests/song_attributes.rs` on exactly the 16 bullets that
name a moved test — all 16 live under ## File info panel. The other 3 bullets
that cite `src/apple_music/rest/tests/library.rs` (under ## Browse album running
times: `get_all_albums_maps_the_release_year`,
`get_album_durations_groups_and_sums_library_songs`,
`get_album_durations_counts_an_unusable_duration_as_zero`) stay as they are, and
no prose in either section names a moved test.

**Files touched:** `src/apple_music/rest/tests/library.rs`,
`src/apple_music/rest/tests/song_attributes.rs` (new),
`src/apple_music/rest/tests/mod.rs`, `docs/invariants.md`.

**Acceptance criteria.**

- `src/apple_music/rest/tests/song_attributes.rs` holds 25 `#[test]` functions
  plus the helpers `song_from_attributes` and `preview_url_from` and is 354
  lines; `library.rs` drops to 872 lines and still holds 51 `#[test]` functions.
  `git diff --stat` for `library.rs` shows only deletions (353 lines) plus the
  blank-line collapse at the seam, and `mod.rs` gains one line.
- No test leaves the suite: `cargo test --locked -- --list` still reports 1873
  tests, and the 25 moved ones now appear under
  `apple_music::rest::tests::song_attributes::` instead of
  `…::tests::library::`. `make test-one TEST=songs_from_album_maps` reaches all
  21 of them in the new module and none in `library`; `make test-one
  TEST=release_date` reaches the 2 moved year tests; `make test-one
  TEST=songs_from_album_map_library_json` still reaches
  `apple_music::rest::tests::library::songs_from_album_map_library_json_and_set_the_album_id`.
  The `apple_music::tests::browse_rest::*` and `browse_sample::*` tests that
  share the `get_songs_from_album` prefix are untouched.
- Both files stay `rustfmt`-clean (the project's format check passes).
- `make check` passes, including the pinned-by scan: before retagging, `cargo
  test --locked -- repo_hygiene` fails with exactly 16
  `src/apple_music/rest/tests/library.rs does not define …` lines; after, it is
  green.
- No mapping behavior changes: `songs_from_album_maps_a_missing_duration_to_zero`
  still expects a `Song` with `duration: 0` for `{"name":"Opening"}`, and
  `songs_from_album_keeps_a_padded_preview_url_verbatim` still expects
  `Some("  https://example.test/padded.m4a\t".to_string())`.

## Done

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

**Verified as landed.** `browse_footers.rs` is 195 lines with 17 `#[test]`
functions and the three helpers; `browse.rs` is 828 lines with 38 `#[test]`
functions. A sorted-line diff of the pre-change `browse.rs` against
`browse.rs` + `browse_footers.rs` showed `use super::*;` as the only added
line and nothing removed. 13 `docs/invariants.md` bullets retagged; the other
22 still name `browse.rs`. `make check` green, with the 17 listed under
`ui::views::tests::browse_footers::` and
`ui::views::tests::browse::list_count_summary_uses_the_singular_and_plural`
still in `browse`.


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
exactly the 7 under
## Now Playing label that name a moved test —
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
