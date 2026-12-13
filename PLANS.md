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

### Move the Now Playing label, artist, number, and time-string tests out of `src/ui/views/tests/now_playing.rs` into a focused `now_playing_text.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/now_playing.rs` (862 lines) still mixes four subjects: resolving a
known track into the bar's caption, artist, playlist-number prefix, total, and elapsed/remaining
strings; the spectrum visualizer state; the transport glyph, elapsed-color, and clickable-row
chrome; and the row's layout and `format_track_time`/`format_playback_prefix` formatting. One
subject is pure string resolution over the known-track index — exactly what
docs/invariants.md pins for `views::now_playing::text` (`now_playing_label`,
`now_playing_artist`, `now_playing_number`, `now_playing_time`, `now_playing_elapsed`,
`format_lcd_elapsed`, `format_lcd_remaining`). Move its 16 tests verbatim into a new sibling
`src/ui/views/tests/now_playing_text.rs`. No production code and no test logic changes.

**Ground truth verified this run.** The block is contiguous from the first `#[test]` after
`use super::*;` through the closing brace of
`now_playing_elapsed_remaining_counts_down_from_the_total`, holding 15 tests in
source order: `now_playing_label_shows_nothing_with_no_current_track`,
`now_playing_label_resolves_known_track_to_title`,
`now_playing_label_falls_back_to_id_when_track_not_in_tracks`,
`now_playing_label_falls_back_to_id_when_tracks_is_empty`,
`now_playing_artist_resolves_known_track_to_artist`,
`now_playing_artist_is_empty_when_track_not_in_tracks`,
`now_playing_artist_is_empty_with_no_current_track`, `now_playing_artist_borrows_the_artist`,
`now_playing_number_resolves_known_track_to_its_cached_prefix`,
`now_playing_time_resolves_known_track_to_cached_label`,
`now_playing_time_returns_the_plain_total_even_with_a_position`,
`now_playing_elapsed_reads_placeholder_zero_or_position`,
`format_lcd_elapsed_pads_minutes_and_seconds`, `format_lcd_remaining_prefixes_a_minus_and_pads`,
and `now_playing_elapsed_remaining_counts_down_from_the_total`. The sixteenth,
`now_playing_label_borrows_the_title_and_nothing_literal`, sits further down between
`format_track_time_distinguishes_no_duration_from_a_sub_second_track` and
`now_playing_row_with_a_readout_replaces_the_title`; it belongs to the same label subject, so its
comment and body move too. The block defines no helper, fixture, constant, macro, or `use`
statement: it calls `known_tracks` (defined in `src/ui/views/tests/mod.rs`, so a sibling reaches
it through `use super::*;`) and production functions, `Cow`, `Duration`, `TimeDisplay`, and
`TransportMode` only where used — all already in `mod.rs`'s scope. The parent keeps its
spectrum, glyph/color/clickable-row, row-layout, `format_playback_prefix`, and
`format_track_time` tests; the shared `known_tracks` and row-capture helpers stay in `mod.rs`;
nothing else moves. `docs/usage.md` and the screenshots do not apply: no behavior the player
shows changes.

**Approach and files.**

1. Create `src/ui/views/tests/now_playing_text.rs`: a `//!` doc naming the subject (resolving the
   Now Playing bar's label, artist, playlist-number, total, and elapsed/remaining strings from the
   known-track index), then `use super::*;`, then the contiguous 15 tests in source order and the
   one label-borrow test, with their `#[test]` attributes, comments, inputs, and assertions
   unchanged.
2. `src/ui/views/tests/now_playing.rs`: cut the contiguous run from the first `#[test]` after
   `use super::*;` through the closing brace of
   `now_playing_elapsed_remaining_counts_down_from_the_total`, and the comment through the closing
   brace of `now_playing_label_borrows_the_title_and_nothing_literal`, leaving `use super::*;`
   followed by one blank line and
   `format_track_time_shows_placeholders_when_the_source_supplied_no_duration`
   where the first cut was, and one blank line between
   `format_track_time_distinguishes_no_duration_from_a_sub_second_track`
   and `now_playing_row_with_a_readout_replaces_the_title` where the second was.
3. `src/ui/views/tests/mod.rs`: register `mod now_playing_text;` immediately after
   `mod now_playing;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: in the `Pinned by` list that names these subjects, retarget the 16 bullets
   naming the moved tests from `(in `src/ui/views/tests/now_playing.rs`)` to
   `(in `src/ui/views/tests/now_playing_text.rs`)`; leave every other bullet, including the three
   row-number bullets that name tests staying in `now_playing.rs`, unchanged.

**Acceptance criteria.**

- `src/ui/views/tests/now_playing_text.rs` defines exactly the 16 tests above, with their
  `#[test]` attributes, comments, inputs, and assertions unchanged;
  `src/ui/views/tests/now_playing.rs` defines none of them and still defines
  `visible_spectrum_hides_the_stored_bars_while_the_visualizer_is_off`,
  `transport_glyph_names_and_colors_each_mode`,
  `now_playing_row_draws_the_number_between_the_caption_and_the_artist`, and every other test it
  defines today apart from the 16 moved.
- Test discovery lists each moved test once under `ui::views::tests::now_playing_text` with its
  original leaf name; `make test-one TEST=now_playing_text` runs them and passes; the staying
  tests still run and pass, e.g. `make test-one TEST=now_playing` and
  `make test-one TEST=now_playing_row_draws_the_number_between_the_caption_and_the_artist`.
- In `docs/invariants.md`, each of the 16 moved test names has exactly one `Pinned by` bullet, and
  that bullet's path reads `src/ui/views/tests/now_playing_text.rs`; the bullets naming
  `now_playing_row_draws_the_number_between_the_caption_and_the_artist`,
  `an_overlong_now_playing_line_windows_the_number_with_the_title`, and
  `now_playing_row_draws_no_number_when_none_is_known` still read
  `src/ui/views/tests/now_playing.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `now_playing_text` and each moved test name: no Planned or Done entry
moves these tests, and no such module exists. The landed splits took the marquee, indicator-strip,
and visualizer subjects out of this file and the LCD/visualizer parts of `lcd_display.rs`, leaving
these string-resolution tests in place. The pending `support/task` plan edits
`src/ui/tests/support.rs`; the color-table, flag-argument-text, tolerant-parsing, and browse-row-text
changes edit `src/skin/tests.rs`, `src/cli/tests.rs`, `src/settings/tests.rs`, and
`src/ui/views/tests/browse.rs`; none edits `src/ui/views/tests/now_playing.rs`. Out of scope:
production code, the spectrum/visualizer, glyph/color/click-eligibility, row layout, and
`format_track_time`/`format_playback_prefix` tests that stay.

**Size.** About 250 lines of tests and two comments moved verbatim, one module doc and declaration,
and 16 one-line path updates in `docs/invariants.md` — no production code, no test logic, and no
fixture change.

### Move the Play album / Play artist / Play list and Add artist to list tests out of `src/ui/tests/browse_tests.rs` into a focused `browse_play_add_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_tests.rs` (850 lines) still mixes several subjects: actions a browse
row starts (Play, Add), the `*Loaded` handlers, and fetch-failure reporting. One coherent subject
sits at its top: the actions a selected artist, album, or playlist starts — Play album, Play
artist, Play list (and Open, the no-play contrast), and Add artist to list — each fetching its
songs across the hierarchy, playing the first or opening the ADD panel, and dropping a reply that
arrives after leaving Songs. Move that contiguous block verbatim into a new sibling
`src/ui/tests/browse_play_add_tests.rs` and retarget its `docs/invariants.md` Pinned-by lines. No
production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]` above
`play_album_loads_the_albums_songs_and_plays_the_first`, the file's first test after
`use super::*;`, and runs through the closing brace of
`a_playlist_play_reply_after_leaving_songs_is_dropped`, immediately before the `#[test]` above
`artists_loaded_populates_list`. In source order it holds fifteen tests:
`play_album_loads_the_albums_songs_and_plays_the_first`,
`play_album_from_each_album_list_fetches_that_albums_songs`,
`play_album_with_no_songs_plays_nothing`,
`a_play_album_reply_after_leaving_songs_is_dropped`,
`play_artist_loads_every_album_song_in_order_and_plays_the_first`,
`play_artist_is_a_no_op_off_artists_or_with_no_selected_row`,
`play_artist_with_no_songs_plays_nothing`,
`an_artist_playback_reply_after_leaving_songs_is_dropped`,
`add_artist_to_list_loads_every_album_song_and_opens_the_panel_for_them`,
`add_artist_to_list_with_no_songs_opens_no_panel_and_plays_nothing`,
`an_artist_songs_to_add_reply_after_leaving_songs_is_dropped`,
`add_artist_to_list_is_a_no_op_off_artists_or_with_no_selected_row`,
`play_list_loads_the_library_playlists_songs_and_plays_the_first`,
`open_playlist_still_loads_without_playing`, and
`a_playlist_play_reply_after_leaving_songs_is_dropped`. None is `async`; the block holds no `use`,
`const`, `static`, or `macro_rules!` item of its own. The file's only file-scope item is
`use super::*;`, and every name the block uses — `test_player`, `assert_view`, `assert_ids`,
`assert_no_task`, `assert_message_schedules_no_work`, `task_output`, `update`, `Message`,
`CurrentView`, `SongsOrigin`, `sample_album`, `sample_artist`, `sample_playlist`,
`saved_playlist`, `stepping_songs`, `second_album_songs`, `futures`, and `iced_runtime` — arrives
through that glob from `src/ui/tests/mod.rs`. The file's two local helpers, `failing_rest_player`
and `assert_failure_names`, sit at the end and are unused by the block. `assert_message_schedules_no_work`
and `task_output` are re-exported by `support.rs`, so the pending `support/task.rs` split keeps them
reachable through the same glob. `grep` finds no `browse_play_add_tests` entry in `## Planned`, no
pending change naming this split, and no Done entry carrying it; the finished
`browse_navigation_tests` split explicitly left "the Play album / Play artist / Add artist groups"
in place (`PLANS-DONE.md`). The pending now-Playing text plan retargets only Now Playing
Pinned-by bullets, and no pending change edits `src/ui/tests/browse_tests.rs` or
`src/ui/tests/mod.rs`.

**Approach and files.**

1. `src/ui/tests/browse_tests.rs`: cut the one contiguous block from the `#[test]` above
   `play_album_loads_the_albums_songs_and_plays_the_first` through the closing brace of
   `a_playlist_play_reply_after_leaving_songs_is_dropped`, keeping every comment inside it. Leave
   `use super::*;`, the `*Loaded`, failure, and duration tests, and both local helpers in place.
2. `src/ui/tests/browse_play_add_tests.rs` (new): a short `//!` doc naming the subject (the actions
   a browse selection starts: Play album, Play artist, Play list, Open, and Add artist to list,
   including the stale-reply and no-op arms), then `use super::*;` and the cut block verbatim.
3. `src/ui/tests/mod.rs`: add `mod browse_play_add_tests;` between
   `mod browse_navigation_tests;` and `mod browse_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the twelve Pinned-by lines naming moved tests from
   `src/ui/tests/browse_tests.rs` to `src/ui/tests/browse_play_add_tests.rs` — the one in
   `## Browse hierarchy` (`play_artist_loads_every_album_song_in_order_and_plays_the_first`) and
   the eleven in `## Browse row context menu` (`play_artist_loads_every_album_song_in_order_and_plays_the_first`,
   `play_artist_is_a_no_op_off_artists_or_with_no_selected_row`, `play_artist_with_no_songs_plays_nothing`,
   `an_artist_playback_reply_after_leaving_songs_is_dropped`,
   `play_list_loads_the_library_playlists_songs_and_plays_the_first`,
   `play_album_loads_the_albums_songs_and_plays_the_first`,
   `play_album_from_each_album_list_fetches_that_albums_songs`, `play_album_with_no_songs_plays_nothing`,
   `a_play_album_reply_after_leaving_songs_is_dropped`, `open_playlist_still_loads_without_playing`,
   and `a_playlist_play_reply_after_leaving_songs_is_dropped`). No guarantee wording changes, and
   the three other `browse_tests.rs` bullets (`artists_loaded_populates_list`,
   `albums_loaded_populates_list`, `stop_and_track_selection_clear_the_playback_duration`) stay.

**Files touched.** `src/ui/tests/browse_tests.rs`, `src/ui/tests/browse_play_add_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/browse_tests.rs` defines none of the fifteen named tests, and its diff removes
  nothing beyond the one moved block; it still defines `artists_loaded_populates_list`,
  `albums_loaded_populates_list`, `songs_loaded_populates_list`,
  `albums_load_failed_stores_the_error_until_the_next_load`,
  `each_browse_failure_stores_its_report_in_its_own_list`,
  `browse_list_clear_clears_the_buffer_loading_and_error`,
  `songs_loaded_replaces_the_previous_albums_songs`,
  `stop_and_track_selection_clear_the_playback_duration`, `failing_rest_player`, and
  `assert_failure_names`.
- `src/ui/tests/browse_play_add_tests.rs` defines exactly the fifteen named tests with their
  comments and bodies unchanged; `src/ui/tests/mod.rs` declares it between
  `mod browse_navigation_tests;` and `mod browse_tests;`.
- `docs/invariants.md`'s diff changes exactly the twelve Pinned-by paths above and no other text.
- `make check` exits 0; test discovery lists each moved test once under
  `ui::tests::browse_play_add_tests`; `make test-one TEST=browse_play_add` runs the fifteen and
  passes; `make test-one TEST=browse_tests` runs what remains and passes.
- Production code, `docs/usage.md`, screenshots, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `browse_play_add_tests` and every moved test name: no Planned or pending
entry splits these groups, and the only Done entry naming them is the navigation split that left
them behind. Out of scope: the `*Loaded` handlers, fetch-failure reporting, the duration-clear
test, the two local helpers, and the Add album/Play on the flat levels covered elsewhere.

**Size.** About 490 lines of tests and comments moved verbatim, one module doc, one `use` line, one
`mod` declaration, and twelve path edits in `docs/invariants.md` — no production code, no test
logic, and no fixture change.

## Done
