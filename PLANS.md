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

## Done
