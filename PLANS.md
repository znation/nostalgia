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

### Split the browse context menu's row list out of `src/ui/handlers/browse/context.rs` into a focused `context/rows.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/handlers/browse/context.rs` (509 lines, no `docs/` full-path pin) mixes two
subjects: the rows a browse level offers in its right-click menu — `context_rows_for`, its two
label helpers, and the `SavedListActions`/`RowMoveActions` capability structs with
`row_move_actions` — and the panel's own open/close/action/queue handlers. Move the row-list half
verbatim into a new child `src/ui/handlers/browse/context/rows.rs`, leaving the handlers in the
parent. No behavior, test body, surface text, or docs change.

**Ground truth verified this run.** The row-list half is one contiguous block with no intervening
handler: it starts at the doc comment `/// The direct play row's label on a group level:` and runs
through the closing brace of `context_rows_for`, immediately before `/// A browse row's right
press:`. In source order the block holds `play_group_label`, `add_group_label`,
`SavedListActions`, `RowMoveActions`, `row_move_actions_for`, `row_move_actions`, and
`context_rows_for`. Everything after it stays in the parent: `browse_row_context`,
`open_browse_context`, `close_browse_context`, `browse_context_action`, `queued_row`,
`play_next_matches_selection`, `queue_play_next`, and `play_next_selected`.

All 38 `src/` references to this module use the module path, never a file path —
`handlers::browse::context::<item>` in `src/ui/screen/overlay.rs`, `src/ui/screen/library.rs`, and
`src/ui/views/tests/browse_context.rs`, or `use crate::ui::handlers::browse::context::{...}` in
the test modules — so a parent re-export keeps every caller resolving. `docs/invariants.md` names
the symbols (`context_rows_for`, `row_move_actions`, `RowMoveActions`, `SavedListActions`) but not
the file path: `git grep -F 'src/ui/handlers/browse/context.rs' -- docs` returns no hit, so no pin
needs retargeting and the moved-source check has nothing to flag. The existing
`src/ui/handlers/browse/context/` directory does not exist; `src/ui/handlers/browse/selection.rs`
already has its own unrelated `rows` child.

**Approach.**

1. Create `src/ui/handlers/browse/context/rows.rs`: a `//!` doc naming the subject (the rows each
   browse level offers and the capability structs that gate its move rows), then
   `use crate::ui::browse::BrowseList;`,
   `use crate::ui::message::{BrowseContextAction, BrowseContextRow};`, and
   `use crate::ui::{CurrentView, WinampPlayer};`, then the seven items in their current order with
   their doc comments, signatures, bodies, and `pub(in crate::ui)` visibility unchanged.
   `context_rows_for` and its helpers call only each other, so no `super::` path is needed.
2. In `src/ui/handlers/browse/context.rs`, declare `mod rows;` and
   `pub(in crate::ui) use rows::*;`, cut the block, and narrow the imports to what the handlers
   still use: `iced::Task`, `crate::ui::message::BrowseContextAction`,
   `crate::ui::{Message, PlayNext, WinampPlayer}`, `super::{showing_list, showing_song_list}`, and
   `crate::ui::handlers::restore_window_before`. Drop `BrowseList`, `BrowseContextRow`, and
   `CurrentView`, which no remaining parent item names. Extend the parent `//!` doc with one
   sentence saying the level's row list lives in `rows`.
3. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/ui/handlers/browse/context/rows.rs` (new),
`src/ui/handlers/browse/context.rs`, `PLANS.md`.

**Acceptance criteria.**

- `src/ui/handlers/browse/context/rows.rs` defines exactly the seven items above with their doc
  comments, signatures, bodies, and visibility unchanged; `src/ui/handlers/browse/context.rs`
  defines none of them, and declares `mod rows;` with `pub(in crate::ui) use rows::*;`.
- Every caller still resolves through `handlers::browse::context::`: `make test-one
  TEST=browse_context` runs the context-menu test modules and passes, including
  `context_rows_for_lists_each_levels_actions` and
  `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`, and `make test-one
  TEST=play_next` passes.
- `make check` exits 0, including clippy and the rustdoc build.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, or other production code
  changes; `git grep -F 'src/ui/handlers/browse/context.rs' -- docs` still returns no hit.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `browse/context/rows`, `context_rows_for`, `SavedListActions`, and
`RowMoveActions`: the many finished `browse_context_*` entries move or extend *tests* and add menu
rows, and none moves this production module; no doc names a `context/rows` path. The pending
changes edit `src/ui/handlers/save_list/append.rs` and `src/ui/views/jump_file.rs`, so this split
is independent of them. Out of scope: the eight handler items that stay in `context.rs`.

**Size.** About 315 lines of code and doc comments move, plus one `//!` doc, one `mod`
re-export, one parent `//!` sentence, and the import changes for both files — no production logic
change.

## Done
