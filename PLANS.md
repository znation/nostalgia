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

## Done
