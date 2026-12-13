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

### Move the last-played-URL tests out of `src/ui/tests/play_url_tests.rs` into a focused `play_url_last_played_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/play_url_tests.rs` (786 lines) covers the OPTIONS `Play URL...` row and the
panel's submit path. One subject sits at its tail: the last-played URL a successful submit records
and a reopened panel seeds its box with — seeded on open, recorded on success, and left alone by a
refusal, a stale session, or a superseded play. Move that contiguous block verbatim into a new
sibling `src/ui/tests/play_url_last_played_tests.rs`, leaving the panel, submit, settle, readout,
and remote-URL tests behind. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous at the file's tail: it starts at the
comment `// Opening the panel seeds the box with the last URL a successful play` above
`opening_the_play_url_panel_seeds_the_last_played_url`, immediately after the closing brace of
`a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`, and runs through the
closing brace of `a_url_superseded_by_a_newer_play_records_nothing`, the file's last item. In source
order it holds five tests: `opening_the_play_url_panel_seeds_the_last_played_url`,
`a_successful_submit_records_the_last_played_url`,
`a_failed_submit_keeps_the_previous_last_played_url`,
`a_stale_success_does_not_record_the_last_played_url`, and
`a_url_superseded_by_a_newer_play_records_nothing`. The block holds no `use`, `const`, `static`,
`macro_rules!`, or helper of its own; it keeps the comments and `#[test]` attributes above each
test. Four of the five call the file's local helper `player_with_play_url_open` (only
`opening_the_play_url_panel_seeds_the_last_played_url` uses `test_player` instead), and that helper
stays in `play_url_tests.rs` because the remaining tests use it too. Every other name the block
uses — `test_player`, `update`, `Message`, `task_output`, `futures`, and `RequestGeneration` —
arrives through `use super::*;` from `src/ui/tests/mod.rs`; `Ordering` is a file-scope import in
`play_url_tests.rs`, used by `a_stale_success_does_not_record_the_last_played_url`.
`docs/invariants.md` names the five in the Play URL section's Pinned-by list and names
`a_url_superseded_by_a_newer_play_records_nothing` again in that section's guarantee prose; no
other section cites them (grepped).

**Approach and files.**

1. `src/ui/tests/play_url_tests.rs`: cut the block from the comment above
   `opening_the_play_url_panel_seeds_the_last_played_url` through EOF, plus the blank line before
   that comment. Change the local helper's signature from `fn player_with_play_url_open` to
   `pub(super) fn player_with_play_url_open` so the sibling module can import it; keep its body and
the file's `//!` doc unchanged.
2. Create `src/ui/tests/play_url_last_played_tests.rs`: a `//!` doc naming the subject (the
   last-played URL recorded by a successful submit and seeded into a reopened panel, including the
   refusal, stale-session, and superseded-play cases), then `use std::sync::atomic::Ordering;`,
   `use super::*;`, `use super::play_url_tests::player_with_play_url_open;`, then the five tests
   with their comments, attributes, and bodies unchanged.
3. `src/ui/tests/mod.rs`: add `mod play_url_last_played_tests;` immediately before
   `mod play_url_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the five Pinned-by bullets above the moved tests and the one
   prose parenthetical naming `a_url_superseded_by_a_newer_play_records_nothing` from
   `src/ui/tests/play_url_tests.rs` to `src/ui/tests/play_url_last_played_tests.rs`. No guarantee
   wording changes.

**Files touched.** `src/ui/tests/play_url_tests.rs`, `src/ui/tests/play_url_last_played_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/play_url_last_played_tests.rs` defines exactly the five named tests in source order,
  with their comments, `#[test]` attributes, inputs, and assertions unchanged.
- `src/ui/tests/play_url_tests.rs` defines none of the five; its diff removes nothing beyond the
  moved block and changes only the helper's visibility; it still defines
  `player_with_play_url_open`, the OPTIONS-row and panel tests, the submit and readout tests, the
  settle/session tests, the remote-URL tests, and
  `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`.
- `src/ui/tests/mod.rs` declares `mod play_url_last_played_tests;` immediately before
  `mod play_url_tests;` and adds nothing else.
- `docs/invariants.md`'s diff changes exactly those six test-path references and no other text.
- `make check` exits 0; test discovery lists each moved test once under
  `ui::tests::play_url_last_played_tests` with its original leaf name; `make test-one
  TEST=play_url_last_played_tests` runs the five and passes; `make test-one TEST=play_url_tests`
  runs what remains and passes.
- Production code, `docs/usage.md`, the screenshots, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `play_url_last_played_tests`, `last_played_tests`, and each of the five
moved test names: no Planned entry and no Done entry moves these tests, and no such module exists.
The pending changes edit `src/settings/cache/` (the location split) and add a `file_store`
save-merge plan; neither edits `src/ui/tests/play_url_tests.rs` or `src/ui/tests/mod.rs`. Out of
scope: the panel-open tests, the submit and position-readout tests, the settle and session-epoch
tests, the remote-URL tests, `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`,
and `last_play_url`'s production path.

**Size.** About 125 lines of tests and comments moved verbatim, one module doc, two `use` lines, one
visibility change, one `mod` declaration, and six path edits in `docs/invariants.md` — no production
code, no test logic, and no fixture change.

## Done
