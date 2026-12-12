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

### Move the saved-list settings tests out of `src/settings/tests.rs` into a focused `saved_lists.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,494 lines) still mixes the whole settings round-trip suite —
every seeded field, the equalizer curves, the bookmark and note lines, the window state — with the
saved-list file format. Four adjacent tests cover that format: the repeated `user_playlist=` lines
and their round-trip, the `user_playlist_remote=` ids that follow them, the id cap that trims a
corrupted line, and a player-sized list surviving whole. Move them verbatim into a sibling module
so the saved-list parse and write contract reads in one place. No production code and no test-body
changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment line
"// The saved song lists are a repeated `user_playlist=` line: every" — the second paragraph of the
comment above `user_playlist_lines_round_trip_and_skip_the_malformed_ones`; the paragraph before it
(the saved `eq_custom_preset=` curves) describes tests that stay. It ends at the closing brace of
`a_player_sized_user_playlist_survives_the_parse`, immediately before the comment "// The signed-out
Recently Played list is one `recently_played=` line of". The four tests in source order are
`user_playlist_lines_round_trip_and_skip_the_malformed_ones`,
`user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones`,
`a_bloated_user_playlist_line_keeps_only_the_leading_ids`, and
`a_player_sized_user_playlist_survives_the_parse` (about 131 lines with their comments). They use
only `Settings` and `text::SAVED_PLAYLIST_ID_LIMIT`, which the parent reaches through its own
`use super::*;` and the child reaches through `use super::*;`.

**Approach and files.**

1. `src/settings/tests.rs`: cut that contiguous block, comments, `#[test]` attributes, and bodies
   verbatim. The file then goes from the saved-curves comment straight to the blank line before the
   Recently Played comment.
2. New `src/settings/tests/saved_lists.rs`: a `//!` doc naming the coverage (the `user_playlist=`
   lines, the `user_playlist_remote=` ids, the id cap, and a player-sized list), then
   `use super::*;`, then the moved block verbatim in source order — the same shape as the sibling
   `line_breaks.rs` and `parse_reports.rs`.
3. `src/settings/tests.rs`: register `mod saved_lists;` among the declarations at the top, after
   `mod parse_reports;` and before `mod window_state;`.
4. `docs/invariants.md`: retarget the four pins for these test names, under the settings file-format
   section, from `src/settings/tests.rs` to `src/settings/tests/saved_lists.rs`. The test names are
   unchanged, so the pinned guarantees and the doc comment in `src/settings/text/mod.rs` that names
   two of them need no edit.
5. `docs/usage.md` and the screenshots: unchanged — nothing visible to the player changes.

**Acceptance criteria.**

- `src/settings/tests/saved_lists.rs` defines exactly those four tests with their comments, names,
  inputs, and assertions unchanged, and `src/settings/tests.rs` defines none of them; the diff
  removes nothing beyond the block and its separating blank line.
- `src/settings/tests.rs` declares `mod saved_lists;` after `mod parse_reports;`.
- Test discovery lists the four under `settings::tests::saved_lists::` with their original leaf
  names, and they pass.
- `docs/invariants.md` carries each of the four bullets with the path `src/settings/tests/saved_lists.rs`
  and no bullet still points one of them at `src/settings/tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are unchanged.

**Dedupe and scope.** `src/settings/tests/saved_lists.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `docs/`, and `src/settings/` for the four test names and `saved_lists`: the only
hits are the tests themselves, their `docs/invariants.md` pins, and the `src/settings/text/mod.rs`
doc comment; no plan moves them. The just-merged `line_breaks.rs` split moved the line-break writer
tests, a different block, and no pending plan edits `src/settings/tests.rs`. Out of scope:
production code, the test bodies, the three Recently Played tests that follow the block, the
bookmark and note line tests, and the equalizer-curve tests whose comment paragraph stays.

**Size.** About 131 lines moved verbatim, one module doc and declaration, and four documentation
path retargets — no production code, no test logic, and no fixture or helper change.

## Done
