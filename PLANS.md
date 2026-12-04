# Plans

## Planned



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
