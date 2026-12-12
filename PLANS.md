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

## Done
