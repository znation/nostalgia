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

### Move the stream-bookmark settings tests out of `src/settings/tests.rs` into a focused `bookmarks.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,373 lines) now delegates keymap, line-break, parse-report,
saved-list, and window-state tests to child modules but still holds the snapshot round-trip beside
several subjects of its own. The stream bookmarks are one contiguous subject: the `bookmark=<url>`
row's saved-order round trip, the control-character row the parse refuses, and the merge rule that
keeps this process's bookmarks while taking another player's. Move its three tests verbatim into a
new sibling `src/settings/tests/bookmarks.rs` beside `line_breaks.rs`, `parse_reports.rs`,
`saved_lists.rs`, and `window_state.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the comment
`// Stream bookmarks are one …` immediately above `bookmarks_round_trip_in_saved_order` and ends at
the closing brace of `merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers`,
immediately before the `#[test]` above
`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones` — 87 lines. In source order the
three tests are `bookmarks_round_trip_in_saved_order`,
`a_bookmark_line_with_a_control_character_is_skipped_and_reported`, and
`merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers`, each with its own comment
block. The block declares no helper, `use`, constant, or type. It calls
`Settings::from_text_with_reports`, `Settings::from_text`, `Settings::default`, `to_text`,
`bookmarks`, `set_bookmarks`, `merged_with`, and `volume`; a child of `settings::tests` reaches
`Settings` through `use super::*;`, as `saved_lists.rs` already does. The `saved_playlist` import at
the top of the parent is not used by the block and stays.

**Approach and files.**

1. `src/settings/tests.rs`: cut the contiguous block from the stream-bookmarks comment above
   `bookmarks_round_trip_in_saved_order` through the closing brace of
   `merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers`, keeping every `#[test]`
   attribute and comment; leave the blank line before the `eq_custom_preset_lines_*` test so the
   file reads as it does today around the remaining tests.
2. Create `src/settings/tests/bookmarks.rs`: a `//!` doc naming the subject (the `bookmark=<url>`
   row's saved-order round trip, the refused control-character row, and the merge rule for a
   bookmark this or another player added), a blank line, `use super::*;`, a blank line, then the
   three tests and their comments verbatim in source order.
3. `src/settings/tests.rs`: insert `mod bookmarks;` immediately before `mod line_breaks;`, keeping
   the declarations alphabetical.
4. `docs/invariants.md`: retarget the three Pinned-by bullets under `## Settings persistence` that
   name these tests from `src/settings/tests.rs` to `src/settings/tests/bookmarks.rs`.
   `bookmarks_round_trip_in_saved_order`,
   `a_bookmark_line_with_a_control_character_is_skipped_and_reported`, and
   `merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers` each have exactly one
   such bullet. No guarantee wording changes, and no other Pinned-by line or prose sentence names
   a moved test.

**Acceptance criteria.**

- `src/settings/tests/bookmarks.rs` defines exactly those three tests with their `#[test]`
  attributes, comments, names, inputs, and assertions unchanged; `src/settings/tests.rs` defines
  none of the three, and its diff removes nothing beyond the block and its separating blank line.
- `src/settings/tests.rs` declares `mod bookmarks;` immediately before `mod line_breaks;`.
- Behavior is unchanged: `bookmark=https://one.example/live`, an empty `bookmark=` value, and
  `bookmark= https://two.example/stream ` parse to the two URLs in file order with one report for
  the empty second row, and the two written rows keep that order while a default snapshot writes
  none; a row carrying `\u{1b}` is skipped and reported without printing the escape while its
  neighbours still load; and `merged_with` keeps a bookmark this process added and takes another
  player's volume, then takes the other player's bookmark once this process left its own list
  alone.
- Test discovery lists each moved test once under `settings::tests::bookmarks` with its original
  leaf name; `make test-one TEST=settings::tests::bookmarks` runs and passes; the tests that stay,
  including `a_full_recently_played_list_the_player_wrote_survives_the_parse` and
  `eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`, still run.
- The three moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/settings/tests/bookmarks.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines`
  passes, and no other Pinned-by line or guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and `src/settings/`
for each of the three test names, `bookmarks.rs`, and `src/settings/tests.rs`: no Planned entry and
no Done entry moves this block. `PLANS-DONE.md` names `bookmarks_round_trip_in_saved_order` only in
the plan that introduced the bookmark list, not in a later split, and the only `bookmarks.rs`
paths in the archives are the UI handler, view, and test modules. No pending change edits
`src/settings/tests.rs` or the `## Settings persistence` section: the pending changes edit
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/mod.rs`, and
`src/apple_music/rest/tests/library.rs` and the Saved playlists, Command line, and REST
rate-limiting invariant sections. Out of scope: production code, the recently-played, note,
resume, and preset tests that stay, every other settings test, and all guarantee wording.

**Size.** 87 lines of tests moved verbatim, one module doc and declaration, and three
documentation retargets — no production code, no test logic, and no fixture change.

## Done
