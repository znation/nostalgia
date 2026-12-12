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

_None yet._

### Move the per-level context-row test out of `src/ui/tests/browse_context_tests.rs` into a focused `browse_context_level_rows_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_context_tests.rs` (925 lines) still mixes the right-press wiring,
the per-level menu contents, the Add-to-list rows, and the widget's right-press tests. The
per-level contents are one contiguous subject — the single test
`context_rows_for_lists_each_levels_actions`, whose two in-test closures seed a saved list's move
capabilities and read `handlers::browse::context::context_rows_for`'s row actions for each
`CurrentView` — so move that test verbatim into its own module. No test body changes; the module
is self-contained (it needs no fixture, helper, or constant from the parent).

**Approach.**
1. New `src/ui/tests/browse_context_level_rows_tests.rs`: a one-sentence `//!` doc saying it pins
   which rows each browse level's context menu offers and in what order; then
   `use super::super::message::BrowseContextAction;` and `use super::*;`, matching the header of
   `browse_context_move_row_tests.rs`; then the cut block. The block is cut from the `#[test]`
   immediately above `fn context_rows_for_lists_each_levels_actions` through that function's
   closing brace (its local `saved_list` and `actions` closures move with it), ending just before
   the `#[test]` above `fn an_add_to_list_row_closes_the_menu_and_opens_the_panel_for_the_right_clicked_song`.
2. `src/ui/tests/mod.rs`: declare `mod browse_context_level_rows_tests;` beside the other
   `browse_context_*` modules, alphabetically before `mod browse_context_move_row_tests;`.
3. `src/ui/tests/browse_context_tests.rs`: remove the cut block and drop "which actions each level
   offers" from the module doc's list of what the parent pins, leaving the right press, the menu
   opening, and the closed-menu row that stay behind.
4. `docs/invariants.md`: in the `## Browse row context menu` section's `Pinned by` list, retarget
   the `context_rows_for_lists_each_levels_actions` bullet to
   `(in src/ui/tests/browse_context_level_rows_tests.rs)`. That bullet is the test's only mention
   in the file; the other pins and all guarantee prose stay as they are.

**Files touched.** `src/ui/tests/browse_context_level_rows_tests.rs` (new),
`src/ui/tests/browse_context_tests.rs`, `src/ui/tests/mod.rs`, `docs/invariants.md`.

**Acceptance criteria.**
- `src/ui/tests/browse_context_level_rows_tests.rs` defines
  `context_rows_for_lists_each_levels_actions` and `make test-one TEST=browse_context_level_rows`
  runs it green.
- `src/ui/tests/browse_context_tests.rs` no longer defines that function, and its module doc no
  longer claims to cover which actions each level offers.
- In `docs/invariants.md`, `grep -n "context_rows_for_lists_each_levels_actions"` returns exactly
  one line and it names `src/ui/tests/browse_context_level_rows_tests.rs`.
- `make check` exits 0 with no production file changed.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/`, and `src/ui/tests/` for the
`context_rows_for_lists_each_levels_actions` test name and `level_rows`: no Planned entry and no
Done entry moves it; past splits of this file name it only as work they left behind. The two
pending changes touch other files — the plan change adds a `src/settings/tests/bookmarks.rs`
entry, and the feature change removes the REST error-report plan and edits
`src/apple_music/rest/tests/library.rs` and its `mod.rs` — so no pending change edits
`browse_context_tests.rs` or `src/ui/tests/mod.rs`. Out of scope: production code, the right-press,
Add-to-list, and widget right-press tests that remain in the parent, and all guarantee wording.

**Size.** 356 lines of tests moved verbatim, one module doc and declaration, two doc-comment
edits, and no production code.

### Move the Genres-list tests out of `src/ui/tests/flat_lists_tests.rs` into a focused `genres_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/flat_lists_tests.rs` still holds the whole-library flat lists, the
Playlists and Reload groups, and the Genres root-list group, while Years and Composers already
have focused modules (`years_tests.rs`, `composers_tests.rs`) that import its shared helpers. The
Genres group is one contiguous, self-contained block — two fixtures and eleven tests — so move it
verbatim into a new sibling `src/ui/tests/genres_tests.rs`. No production code and no test-body
changes; the shared helpers stay in `flat_lists_tests.rs`.

**Ground truth verified this run.** The block starts at the `/// Two zydeco songs …` doc comment
above `fn genre_songs` and ends at the closing brace of
`genres_view_footer_counts_genres_and_totals_their_songs`, immediately before the comment above
`remote_view_command_switches_to_each_root_view` — 182 lines. It declares
`fn genre_songs() -> Vec<Song>` and `fn player_with_genres() -> WinampPlayer`, then these eleven
tests in source order: `show_genres_fetches_and_switches_view`,
`genres_loaded_stores_rows_with_song_count_labels`, `show_genres_clears_an_active_search`,
`back_from_genres_returns_to_the_artists_list`,
`genre_selected_shows_that_genres_songs_and_back_returns_to_genres`,
`a_stale_genre_press_does_nothing`, `a_track_selected_in_a_genre_plays_it`,
`play_genre_plays_the_selected_genres_first_song_and_back_returns_to_genres`,
`remote_play_group_plays_the_selected_genres_first_song`,
`play_group_is_a_no_op_without_a_selected_genre_on_another_view_or_for_an_empty_group`, and
`genres_view_footer_counts_genres_and_totals_their_songs`. No other test in the file calls
`genre_songs` or `player_with_genres`. The names the block uses (`Song`, `WinampPlayer`,
`group_by_genre`, `stepping_songs`, `test_player`, `update`, `Message`, `CurrentView`,
`SongsOrigin`, `drive_task`) resolve through `use super::*;` as they do in `years_tests.rs`; the
helpers it calls (`assert_show_fetches_the_list_and_switches_view`,
`assert_loaded_stores_rows_with_song_count_labels`, `assert_navigation_clears_the_search`,
`assert_back_returns_to_artists`, `assert_group_opens_its_songs_and_back_unwinds`,
`assert_stale_group_press_does_nothing`,
`assert_play_group_plays_first_song_and_back_returns`,
`assert_play_group_without_a_selection_is_a_no_op`,
`assert_play_group_with_an_empty_group_starts_nothing`,
`assert_view_footer_counts_and_totals`, and `empty_group_row`) are `pub(super)` in
`flat_lists_tests.rs` and are imported by path, exactly as `years_tests.rs` and
`composers_tests.rs` already do.

**Approach and files.**

1. `src/ui/tests/flat_lists_tests.rs`: cut from the `/// Two zydeco songs …` doc comment through
   the closing brace of `genres_view_footer_counts_genres_and_totals_their_songs`, keeping every
   attribute, doc comment, and test body; leave one blank line between the staying test's closing
   brace and the `remote_view_command_switches_to_each_root_view` comment.
2. Create `src/ui/tests/genres_tests.rs`: mirror `years_tests.rs` — a
   `use super::flat_lists_tests::{…}` naming exactly the eleven helpers above, then
   `use super::*;`, then the two fixtures and eleven tests verbatim in source order.
3. `src/ui/tests/mod.rs`: insert `mod genres_tests;` between `mod flat_lists_tests;` and
   `mod jump_file_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: under `## Browse hierarchy`, retarget the five Pinned-by bullets that
   name moved tests — `back_from_genres_returns_to_the_artists_list`,
   `genre_selected_shows_that_genres_songs_and_back_returns_to_genres`,
   `a_stale_genre_press_does_nothing`, `a_track_selected_in_a_genre_plays_it`, and
   `genres_loaded_stores_rows_with_song_count_labels` — from `src/ui/tests/flat_lists_tests.rs`
   to `src/ui/tests/genres_tests.rs`. The other six moved tests have no Pinned-by bullet; the
   prose under `## Browse row context menu` names `play_genre_…` and `remote_play_group_…`
   without a file path, so it stays. No guarantee wording changes.

**Acceptance criteria.**

- `src/ui/tests/genres_tests.rs` defines `genre_songs`, `player_with_genres`, and all eleven
  moved tests with their `#[test]`/`#[tokio::test]` attributes, comments, names, inputs, and
  assertions unchanged; `src/ui/tests/flat_lists_tests.rs` defines none of them, and its diff
  removes nothing beyond the block and its separating blank line.
- `src/ui/tests/mod.rs` declares `mod genres_tests;` between `mod flat_lists_tests;` and
  `mod jump_file_tests;`.
- Behavior is unchanged: the sample fetch groups the library into `Alternative`, `Electronic`,
  and `Rock`; the two fixture songs group into `Zydeco` with label `2 songs - 5:05` and `Unknown`
  with `1 song - 2:05`; opening the first group shows `song-1` and `song-3`, and Back steps to
  Genres and then Artists; pressing row 1 of the opened group plays `song-3`; a stale epoch issues
  no fetch and leaves the three songs in place; the local and remote `Play genre` routes play the
  selected group's first song and Back returns to Genres; `Play group` is a no-op off the group
  view, with no selection, and on an empty group; and the Genres footer reads `2 genres - 7:10`.
- Test discovery lists each moved test once under `ui::tests::genres_tests` with its original leaf
  name; `make test-one TEST=genres_tests` runs and passes; the staying tests, including
  `remote_view_command_switches_to_each_root_view` and
  `track_selected_in_all_songs_plays_the_flat_lists_song`, still run.
- The five retargeted Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/tests/genres_tests.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines`
  passes, and no other Pinned-by line or guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, `docs/`,
and `src/ui/tests/` for each of the eleven test names, both fixture names, `genres_tests`, and
`flat_lists_tests`: no Planned entry and no Done entry moves this block; `PLANS-DONE.md` records
only the features that added these tests. `years_tests.rs` and `composers_tests.rs` are the
analogous modules for the other two group levels, and the landed add-to-list group split moved
`genres_player_with_selection` out of `add_to_list_tests.rs`, a different block. Pending changes
touch `src/apple_music/rest/tests/library.rs`, `src/settings/tests.rs`, and
`src/ui/tests/browse_context_tests.rs`; none edits `src/ui/tests/flat_lists_tests.rs` or the
`## Browse hierarchy` section. This plan adds one declaration to `src/ui/tests/mod.rs` at
`flat_lists_tests`; the pending per-level context-row plan adds one at
`browse_context_level_rows_tests`, a different line. Out of scope: the shared helpers in
`flat_lists_tests.rs`, the `remote_view_command_switches_to_each_root_view` and flat-list tests
that stay, production code, `docs/usage.md`, and all guarantee wording.

**Size.** 182 lines of fixtures and tests moved verbatim, one module declaration, one helper
import block, and five documentation retargets — no production code and no test logic.

## Done
