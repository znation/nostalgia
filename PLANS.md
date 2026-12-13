# Plans

Planned features, written by the plan loop and implemented by the feature loop.
Each plan: goal, approach, files touched, acceptance criteria. Move finished plans to Done.

> **Steward drift note (2026-10-06; condensed 2026-10-23 by the steward role).** This note
> tracked the initial prompt's two commitments — a "very close if not pixel-perfect" classic
> Winamp UI and Apple Music as the library — while the build caught up. Both are now reflected
> in the shipped app and the usage reference: the Winamp chrome (base-skin palette,
> bevel layer, custom title bar, title bands, Now Playing LCD, browse selection and row
> styling, compact and mini transport strips) and the Apple Music library (REST browse and
> search behind the `AppleMusicService` seam with the sample library as fallback, and preview
> playback through the audio seam). The per-landing detail this note once carried is retired
> here; `PLANS-DONE.md` holds the individual entries, and no current brief-vs-build drift is
> known. Standing lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

### Move the browse row-label mapping tests out of `src/ui/views/tests/browse.rs` into a focused `browse_row_text.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/browse.rs` (849 lines) still mixes the browse row-label
mappings with the Back/Retry predicates, the row-style and placeholder tests, and the
button/search-row construction tests. One contiguous leading block of seventeen tests pins
the row mappings for `src/ui/views/browse/rows/text.rs`: the title, secondary label, and
current-track flag `artist_row`, `album_row`, `playlist_row`, and `song_row` return, plus the
`album_count_label` and `playlist_count_label` wording. Move the block verbatim into a new
sibling `src/ui/views/tests/browse_row_text.rs`, beside `browse.rs`, `browse_context.rs`,
`browse_footers.rs`, and `browse_list.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment
beginning "Each row maps one library entry to the (title, secondary label," immediately after
the file's `use super::*;`, and ends at the closing brace of
`song_row_marks_the_current_track`, immediately before the comment beginning "The Back button
is a browse-navigation control". In source order the seventeen tests are
`artist_row_uses_name_and_album_count`, `artist_row_prefers_the_lists_cached_album_count`,
`album_count_label_singular_plural_and_none`,
`artist_row_puts_its_album_count_at_the_right_edge`, `album_row_uses_title_and_duration`,
`album_row_shows_the_release_year_before_the_running_time`,
`album_row_prefers_the_lists_cached_title_and_running_time`,
`album_row_shows_the_title_alone_when_the_artist_is_empty`,
`album_row_shows_a_placeholder_when_the_duration_is_unknown`,
`playlist_row_uses_name_and_its_song_count`,
`playlist_count_label_singular_plural_and_none`, `song_row_uses_title_and_length`,
`song_row_prefers_the_lists_cached_title`,
`song_row_uses_the_title_alone_when_the_artist_is_empty`,
`song_row_prefers_the_lists_cached_length_label`,
`song_row_shows_an_unknown_duration_as_blank_time`, and `song_row_marks_the_current_track`.

`browse.rs` defines no file-local helper — every function in it is a `#[test]` — and the
moved tests call no helper outside the parent's imports. Every name they use (`sample_artist`,
`artist_row`, `album_count_label`, `sample_album`, `album_row`, `sample_playlist`,
`playlist_row`, `playlist_count_label`, `sample_song`, `song_row`, `scrollable_list`,
`CurrentView`, and `layout_capture`) is imported in `src/ui/views/tests/mod.rs` and reaches a
sibling through `use super::*;`, exactly as `browse_list.rs` does.

`docs/invariants.md` pins eleven of the seventeen to `src/ui/views/tests/browse.rs`: the six
row-mapping bullets under the artist album-count section (`artist_row_uses_name_and_album_count`,
`artist_row_prefers_the_lists_cached_album_count`,
`album_count_label_singular_plural_and_none`,
`artist_row_puts_its_album_count_at_the_right_edge`,
`playlist_count_label_singular_plural_and_none`, and
`playlist_row_uses_name_and_its_song_count`) and the five album-row bullets under the album
duration section (`album_row_uses_title_and_duration`,
`album_row_prefers_the_lists_cached_title_and_running_time`,
`album_row_shows_the_release_year_before_the_running_time`,
`album_row_shows_the_title_alone_when_the_artist_is_empty`, and
`album_row_shows_a_placeholder_when_the_duration_is_unknown`). The six `song_row_*` tests have
no bullet (grepped `song_row` in `docs/invariants.md`: no Pinned-by line names one). No
guarantee prose names a moved test.

**Approach and files.**

1. Create `src/ui/views/tests/browse_row_text.rs`: a `//!` doc naming the subject (the browse
   row title, secondary label, and current-track flag mappings and the album and playlist count
   labels), then `use super::*;`, then the cut block in source order with its leading comment,
   `#[test]` attributes, inputs, and assertions unchanged.
2. `src/ui/views/tests/browse.rs`: cut the block, leaving `use super::*;`, the Back/Retry
   predicates, the row-style tests, the placeholder tests, the button/search-row tests, and
   every other test; change nothing else.
3. `src/ui/views/tests/mod.rs`: register `mod browse_row_text;` between `mod browse_list;` and
   `mod chrome;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget those eleven `Pinned by` bullets from
   `src/ui/views/tests/browse.rs` to `src/ui/views/tests/browse_row_text.rs`; change nothing
   else in the file.

**Acceptance criteria.**

- `src/ui/views/tests/browse_row_text.rs` defines exactly the seventeen tests above with their
  leading comments, `#[test]` attributes, inputs, and assertions unchanged, plus the `//!` doc
  and `use super::*;`; `src/ui/views/tests/browse.rs` defines none of the seventeen and still
  defines the Back/Retry predicate tests, the row-style tests, the placeholder tests, the
  button/search-row construction tests, `row_prefix_numbers_rows_and_puts_the_play_marker_first`,
  and the auth-placeholder tests.
- Test discovery lists each moved test once under `ui::views::tests::browse_row_text` with its
  original leaf name; `make test-one TEST=browse_row_text` runs them and passes, and a staying
  test still runs and passes under its own name (for example
  `make test-one TEST=browse_row_style_paints_only_the_selected_row_blue`).
- Every `Pinned by` bullet for a moved test cites
  `src/ui/views/tests/browse_row_text.rs`, and no remaining bullet cites
  `src/ui/views/tests/browse.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/views/tests/` for `browse_row_text`, `browse_rows`, and each
of the seventeen test names: no Planned or Done entry moves these tests and no such module
exists. The landed splits of `src/ui/views/tests/browse.rs` moved the browse footer tests and the
row-cache and layout-reuse tests; the row label mappings, and the style, placeholder, search-row,
and button groups, are what remained. The pending changes edit `src/settings/tests.rs`,
`src/ui/tests/sort_tests.rs`, and `src/cli/tests.rs`, and none touches
`src/ui/views/tests/browse.rs` or `src/ui/views/tests/mod.rs`. Out of scope: production code,
`docs/usage.md`, the staying style, placeholder, search, button, and predicate tests, and the
shared `layout_capture` helpers.

**Size.** About 220 lines of tests and comments moved verbatim, one module doc and declaration,
and eleven documentation retargets — no production code, no test logic, and no fixture change.

### Move the tolerant text-parse and per-field round-trip tests out of `src/settings/tests.rs` into a focused `tolerant_parsing.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,032 lines) still mixes whole-snapshot round trips, apply-to
clamps, printed-snapshot and render-reuse tests with the per-line text parser. One contiguous run
of twelve tests pins a single subject: how tolerant `Settings::from_text` is of what a file (or a
hand edit) carries — a leading BOM, malformed and unknown lines, NaN numbers, missing or unusable
values for `shade`, `manual_advance`, and `eq_auto` — and how each of those lines round-trips back
through `to_text`. Move the run verbatim into a new sibling
`src/settings/tests/tolerant_parsing.rs`, beside `parse_reports.rs` and `line_breaks.rs`. No
production code and no test-body changes.

**Ground truth verified this run.** The run is contiguous. It starts at the `#[test]` attribute
above `from_text_ignores_a_leading_utf8_bom`, immediately after the closing brace of
`to_text_round_trips_every_field`, and ends at the closing brace of
`from_text_reads_the_last_band_and_trims_around_the_equals_sign`, immediately before the `#[test]`
above `apply_to_clamps_out_of_range_values_through_the_state_setters` (320 lines). In source order
the twelve tests are `from_text_ignores_a_leading_utf8_bom`,
`shade_round_trips_and_ignores_malformed_values`,
`manual_advance_round_trips_and_ignores_malformed_values`,
`eq_auto_round_trips_and_ignores_malformed_values`, `from_text_ignores_nan_numbers`,
`from_text_ignores_malformed_and_unknown_lines`,
`a_later_eq_preset_line_clears_or_keeps_an_earlier_one`,
`recently_played_line_round_trips_and_skips_the_malformed_values`,
`a_bloated_recently_played_line_keeps_only_the_newest_ids`,
`a_full_recently_played_list_the_player_wrote_survives_the_parse`,
`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`, and
`from_text_reads_the_last_band_and_trims_around_the_equals_sign`. The run's only `fn` items are
those twelve tests: it defines no helper, fixture, constant, or macro. Its names — `Settings`,
`AppState`, `equalizer::PRESETS`, `equalizer::GAIN_MIN_DB`, `equalizer::GAIN_MAX_DB`,
`equalizer::BAND_COUNT`, and `text::RECENTLY_PLAYED_LIMIT` — all reach a child module through
`use super::*;`, exactly as `saved_lists.rs` and `line_breaks.rs` reach `Settings`, `text::`, and
`equalizer::`. `state_with_every_field_set` and the `saved_playlist` import stay in
`src/settings/tests.rs`; no moved test uses either (grepped).

Two standalone subject comments sit between `a_later_eq_preset_line_clears_or_keeps_an_earlier_one`
and `recently_played_line_round_trips_and_skips_the_malformed_values`: the `eq_custom_preset=`
comment describes the later custom-preset test, while the `recently_played=` comment sits directly
above its own test. Move the custom-curve comment to sit directly above
`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`, text unchanged, and leave the
recently-played comment where it is relative to its test; test source order stays as it is now.

`docs/invariants.md` pins nine of the twelve to `src/settings/tests.rs`: three in `## Signed-out
Recently Played` (`recently_played_line_round_trips_and_skips_the_malformed_values`,
`a_bloated_recently_played_line_keeps_only_the_newest_ids`,
`a_full_recently_played_list_the_player_wrote_survives_the_parse`), five in `## Settings
persistence` (`shade_round_trips_and_ignores_malformed_values`,
`from_text_ignores_malformed_and_unknown_lines`, `from_text_ignores_nan_numbers`,
`eq_auto_round_trips_and_ignores_malformed_values`,
`manual_advance_round_trips_and_ignores_malformed_values`), and one in `## Save preset panel`
(`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`).
`from_text_ignores_a_leading_utf8_bom`, `a_later_eq_preset_line_clears_or_keeps_an_earlier_one`,
and `from_text_reads_the_last_band_and_trims_around_the_equals_sign` have no pin (grepped). No
guarantee wording changes.

**Approach and files.**

1. Create `src/settings/tests/tolerant_parsing.rs`: a `//!` doc naming the subject (tolerant
   parsing of a file's text lines and their round trips), then `use super::*;`, then the twelve cut
   tests in source order with their `#[test]` attributes, comments, inputs, and assertions
   unchanged, the custom-curve comment repositioned above its test as described.
2. `src/settings/tests.rs`: cut the run, leaving `to_text_round_trips_every_field`,
   `apply_to_clamps_out_of_range_values_through_the_state_setters`, `state_with_every_field_set`,
   the `saved_playlist` import, and every other test and helper in place; remove nothing else.
3. `src/settings/tests.rs`: register `mod tolerant_parsing;` between `mod saved_lists;` and
   `mod window_state;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget the nine Pinned-by bullets that cite `src/settings/tests.rs` for
   these tests to cite `src/settings/tests/tolerant_parsing.rs`. No guarantee wording changes, and
   nothing visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/`
   comparison do not apply.

**Acceptance criteria.**

- `src/settings/tests/tolerant_parsing.rs` defines exactly the twelve tests above with their
  `#[test]` attributes, comments, inputs, and assertions unchanged, in source order;
  `src/settings/tests.rs` defines none of them, still defines the tests and helpers named above,
  and its diff removes nothing beyond the moved run.
- Test discovery lists each moved test once under `settings::tests::tolerant_parsing` with its
  original leaf name; `make test-one TEST=tolerant_parsing` runs them and passes, and a test that
  stays still runs and passes under `make test-one TEST=to_text_round_trips_every_field`.
- Every `Pinned by` bullet for a moved test cites
  `src/settings/tests/tolerant_parsing.rs`, and no remaining bullet cites
  `src/settings/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md` wording, the other
  test modules, test logic, fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/settings/` for each of the twelve test names and for
`tolerant_parsing`: no Planned or pending entry moves these tests, and no such module exists. The
landed settings splits took other groups — `display_and_window_fields`,
`resume_and_notes`, `bookmarks`, `saved_lists`, `line_breaks`, `window_state`, and
`parse_reports` — and each of the twelve still lives in `src/settings/tests.rs`. The pending
`jump_file_and_alt_panels`, `bmp_validation`, `sort_back_restore`, and flag-argument-text changes
edit `src/ui/shortcuts/tests.rs`, `src/skin/tests.rs`, `src/ui/tests/sort_tests.rs`, and
`src/cli/tests.rs`; none edits `src/settings/tests.rs`. Out of scope: production code, the tests
that stay, and every other `src/settings/tests.rs` subject.

**Size.** About 320 lines of tests and comments moved verbatim (one comment repositioned), one
module doc and declaration, and nine path retargets in `docs/invariants.md` — no production code,
no test logic, and no fixture change.

### Move the `pledit.txt` and `viscolor.txt` color-table parsing tests out of `src/skin/tests.rs` into a focused `color_tables.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/skin/tests.rs` mixes pack loading, bounded loads, path canonicalization, pack
limits, and the color-table parsers. One contiguous run of six tests pins a single subject: how
`PlaylistColors::parse` scopes the `pledit.txt` `[Text]` section and reads its keys and color
grammar, and how `parse_viscolor` keeps each well-formed `viscolor.txt` row. Move the run verbatim
into a new `src/skin/tests/color_tables.rs`, beside `bmp_validation.rs`. No production code and no
test logic changes.

**Ground truth verified this run.** The run is contiguous. It starts at the subject comment
`The color tables are only reached through a pack load in the tests above, so` / `these call the
parsers directly to pin section scoping and the color grammar.` immediately after the closing
brace of `a_pack_with_only_main_bmp_has_empty_optional_tables`, and ends at the closing brace of
`viscolor_keeps_each_color_line_and_skips_the_rest`, immediately before the `#[test]` above
`reads_a_pack_from_the_path_it_is_given`. In source order the six tests are
`playlist_colors_stop_at_a_section_other_than_text`,
`playlist_colors_read_a_later_text_section_after_another`,
`playlist_colors_match_the_text_header_and_keys_without_case`,
`playlist_colors_leave_a_malformed_color_none`,
`playlist_colors_refuse_a_non_ascii_hex_color_without_panicking`, and
`viscolor_keeps_each_color_line_and_skips_the_rest`. The run's only `fn` items are those six
tests: it defines no helper, fixture, constant, or macro, and it takes no fixture from
`bmp_8`/`zip_of`. `PlaylistColors` (re-exported from `src/skin/colors.rs`) reaches the new child
module through `use super::*;`, exactly as `bmp_validation.rs` reaches `Skin`. The one path that
changes depth is the viscolor test's `super::colors::parse_viscolor` call: inside `tests` its
first `super` is the `skin` module, but inside `tests::color_tables` it must become
`super::super::colors::parse_viscolor` (or the equivalent `crate::skin::colors` path) to address
the private `colors` module. That path is the only test-source change.

No `docs/invariants.md` `Pinned by` bullet and no guarantee prose names any of the six (grepped
`docs/invariants.md`). The tests change nothing visible to the player, so `docs/usage.md` and the
screenshot comparison do not apply.

**Approach and files.**

1. Create `src/skin/tests/color_tables.rs`: a `//!` doc naming the subject (parsing the
   `pledit.txt` and `viscolor.txt` color tables), then `use super::*;`, then the subject comment
   and the six tests in source order with their `#[test]` attributes, inputs, and assertions
   unchanged apart from the viscolor path above.
2. `src/skin/tests.rs`: cut the subject comment and the run, leaving one blank line between
   `a_pack_with_only_main_bmp_has_empty_optional_tables` and
   `reads_a_pack_from_the_path_it_is_given`; keep every other test, helper, constant, and import
   otherwise untouched.
3. `src/skin/tests.rs`: register `mod color_tables;` immediately after `mod bmp_validation;`,
   keeping the one-per-line declarations.

**Acceptance criteria.**

- `src/skin/tests/color_tables.rs` defines exactly the six tests above, in source order, with
  their `#[test]` attributes, comments, inputs, and assertions unchanged apart from the viscolor
  path; `src/skin/tests.rs` defines none of them and still defines
  `a_pack_with_only_main_bmp_has_empty_optional_tables`,
  `reads_a_pack_from_the_path_it_is_given`, and every other test, helper, and constant it defines
  today.
- Test discovery lists each moved test once under `skin::tests::color_tables` with its original
  leaf name, and `make test-one TEST=color_tables` runs them and passes.
- Staying tests still run and pass, e.g.
  `make test-one TEST=loads_a_pack_with_bmp_images_and_color_tables` and
  `make test-one TEST=bmp_validation`.
- `make check` exits 0; production code, `docs/invariants.md`, `docs/usage.md`, the other test
  modules, test logic, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `color_tables` and each of the six test names: no Planned or Done entry
moves these tests, and no such module exists. The landed `bmp_validation` split took the BMP
header, pixel-store, and palette validation tests and left these six in place. The Planned
flag-argument-text and tolerant-parsing entries edit `src/cli/tests.rs` and
`src/settings/tests.rs`, and the pending browse-row-text and sorted-parent changes edit
`src/ui/views/tests/browse.rs` and `src/ui/tests/`; none edits `src/skin/`. Out of scope:
production code, the pack-load, bounded-load, path, and pack-limit tests that stay, and every
other `src/skin/tests.rs` subject.

**Size.** About 70 lines of tests and one subject comment moved verbatim, one `super`-path
retarget, one module doc and declaration — no production code, no test logic, and no fixture
change.

## Done
