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

### Split the LCD visualizer's spectrum and oscilloscope drawing out of `src/ui/views/now_playing/visualizer.rs` into `visualizer/spectrum.rs` and `visualizer/scope.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/now_playing/visualizer.rs` (488 lines) holds two independent drawing
subjects — the spectrum's bars, peak hold, and ramp segments, and the oscilloscope's waveform
columns — plus the row assembly and cache that switch between them. Keep the parent for the
row's shared geometry constants, `visible_spectrum` (show/hide the stored bars), and the cached
row (`now_playing_visualizer_row`, `VisualizerRowKey`, `lcd_visualizer_row`), and move each
mode's math and painting into its own child module. No drawing behavior, constant, signature,
doc comment, or test changes; the only edits beyond the move are two `pub(super)` keywords so
the parent row builder can still call each child's private column builder.

**Ground truth verified this run.** The file defines exactly these functions, grouped here by
destination (their file order is interleaved). Parent (keeps): `visible_spectrum`,
`now_playing_visualizer_row`, `lcd_visualizer_row`, the `VisualizerRowKey` struct, and the five
`LCD_VISUALIZER_*` constants. Spectrum child (`visualizer/spectrum.rs`): `next_spectrum_peaks`,
`next_spectrum_bars`, `fall_toward`, `fall_levels`, `visualizer_peak_marker_bottom_for`,
`visualizer_peak_marker_bottom`, `bar_heights_for`, `visualizer_bar_heights`, `bar_segments_for`,
`visualizer_bar_segments`, `peak_marker_color`, `bar_column_from_parts`, `bar_column_for`, and
`visualizer_bar_column`. Scope child (`visualizer/scope.rs`): `scope_marker_top_for`,
`scope_marker_top`, `scope_column_from_top`, `scope_column_for`, and `scope_column`. Note the
interleave: `peak_marker_color` sits between `scope_marker_top` and `scope_column_from_top` in
the source but belongs to the spectrum child, so move items by symbol, not by one contiguous
range. `visualizer_bar_column` and `scope_column` are private today and are called only by the
parent's `lcd_visualizer_row`; every other moved item keeps its current visibility.

**Callers that must keep resolving unchanged.** `src/ui/views/now_playing.rs` imports
`next_spectrum_bars`, `next_spectrum_peaks`, and `visible_spectrum` from this module;
`src/ui/views/visualization.rs` imports `bar_column_for`, `bar_heights_for`, and
`scope_column_for`; `src/ui/handlers/playback/preview.rs` reaches the level functions through
`views::next_spectrum_*`; `src/ui/views/tests/mod.rs` imports thirteen names from
`super::now_playing::visualizer`. Parent re-exports keep every path intact.

**Approach.**

1. Keep `src/ui/views/now_playing/visualizer.rs` as the parent. Keep its five constants, its
   `visible_spectrum`, and its row assembly/cache code. Rewrite only its `//!` doc to name the
   two child modules, add `mod scope;` and `mod spectrum;`, import `scope::scope_column` and
   `spectrum::visualizer_bar_column` for `lcd_visualizer_row`, and add these re-exports at the
   moved items' existing visibilities: `pub use self::scope::{scope_marker_top,
   scope_marker_top_for};`; `pub use self::spectrum::{bar_heights_for, bar_segments_for,
   next_spectrum_bars, next_spectrum_peaks, visualizer_bar_heights, visualizer_bar_segments,
   visualizer_peak_marker_bottom, visualizer_peak_marker_bottom_for};`;
   `pub(in crate::ui::views) use self::scope::scope_column_for;`; and
   `pub(in crate::ui::views) use self::spectrum::{bar_column_for, peak_marker_color};`.
2. Create `src/ui/views/now_playing/visualizer/spectrum.rs` with a `//!` doc naming its subject
   (the spectrum's level hold-and-fall, bar/peak geometry, ramp segments, and bar columns), the
   imports it needs (`iced::{Color, Length, widget::{Column, Container, Space, container}}`,
   `crate::audio::{ANALYZER_BINS, Spectrum}`, `crate::clamp::clamp_with_nan_fallback`,
   `crate::equalizer::BAND_COUNT`, `crate::ui::{Message, theme}`, and `super::{LCD_VISUALIZER_HEIGHT,
   LCD_VISUALIZER_PEAK_FALL, LCD_VISUALIZER_BAR_FALL, LCD_VISUALIZER_PEAK_HEIGHT}`), then the
   fourteen items verbatim in their original relative order. Change only `visualizer_bar_column`
   from private to `pub(super)` so the parent can call it; keep `fall_toward`, `fall_levels`, and
   `bar_column_from_parts` private to the child.
3. Create `src/ui/views/now_playing/visualizer/scope.rs` with a `//!` doc naming its subject (the
   oscilloscope's sample-to-row mapping and waveform columns), the imports it needs
   (`iced::{Length, widget::{Column, Container, Space, container}}`,
   `crate::clamp::clamp_with_nan_fallback`, `crate::ui::{Message, theme}`, and
   `super::{LCD_VISUALIZER_HEIGHT, LCD_VISUALIZER_BAR_WIDTH}`), then the five items verbatim.
   Change only `scope_column` from private to `pub(super)`; keep `scope_column_from_top` private.
4. Leave every caller, test body, and docs file unchanged; update `PLANS.md` to move this entry to
   Done when the change is built.

**Files touched.** `src/ui/views/now_playing/visualizer.rs` (edited),
`src/ui/views/now_playing/visualizer/spectrum.rs` (new),
`src/ui/views/now_playing/visualizer/scope.rs` (new), `PLANS.md`.

**Acceptance criteria.**

- `src/ui/views/now_playing/visualizer.rs` still exists, keeps the five constants,
  `visible_spectrum`, `now_playing_visualizer_row`, `VisualizerRowKey`, and
  `lcd_visualizer_row`, and declares and re-exports the two children at the visibilities listed
  above. `visualizer/spectrum.rs` and `visualizer/scope.rs` define exactly the fourteen and five
  items named above; no `visualizer/mod.rs` is created. Every moved item keeps its doc comment,
  signature, body, and visibility except the two private column builders, which become
  `pub(super)`; no other new lines exist beyond the `//!` docs, module declarations,
  re-exports, and imports.
- Drawing is unchanged: in `Spectrum` mode the same `ANALYZER_BINS` one-pixel columns draw the
  same ramp segments and gray peak markers, in `Scope` mode the same columns place the waveform
  marker on the same rows, and in `Off` mode every column stays an empty fixed-width slot. These
  are the existing tests' outcomes, with no test body changed.
- `src/ui/views/now_playing.rs`, `src/ui/views/visualization.rs`,
  `src/ui/handlers/playback/preview.rs`, and `src/ui/views/tests/mod.rs` resolve without edits.
- `docs/invariants.md` needs no change: its LCD visualizer caching invariant and test pins name
  `views::now_playing::visualizer::now_playing_visualizer_row`, `lcd_visualizer_row`,
  `VisualizerRowKey`, and tests in `src/ui/views/tests/visualizer.rs`, all of which stay put.
- `make check` exits 0. `make test-one` with
  `TEST=now_playing_visualizer_row_draws_one_pixel_wide_column_per_bin`,
  `TEST=now_playing_visualizer_row_scope_draws_the_waveform_columns`,
  `TEST=now_playing_visualizer_row_paints_its_ramp_from_green_to_orange`,
  `TEST=now_playing_visualizer_row_off_draws_nothing`,
  `TEST=now_playing_visualizer_row_reuses_its_layout_until_the_spectrum_changes`,
  `TEST=scope_marker_top_maps_samples_around_the_midline`,
  `TEST=bar_heights_for_scales_levels_to_any_field_height`,
  `TEST=scope_marker_top_for_maps_samples_inside_any_field`, and
  `TEST=visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field` each run their test
  and pass.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `now_playing/visualizer`, `visualizer/spectrum`, `visualizer/scope`, and `spectrum.rs`
near `visualizer`: no Planned, pending, or finished entry splits this source file (the finished
`visualizer_field_scaling.rs` entry moves tests out of `src/ui/views/tests/visualizer.rs`, and
`src/audio/tests/spectrum.rs` is unrelated). The pending `append.rs` and browse `context.rs`
splits touch other files. `git grep` finds no full-path mention of
`src/ui/views/now_playing/visualizer.rs` outside the backlog archives, so the split retargets no
docs pin. Out of scope: changing any drawing rule or constant, moving tests, and editing
`docs/usage.md` (no visible behavior changes).

**Size.** About 275 lines move unchanged into `visualizer/spectrum.rs` and about 100 into
`visualizer/scope.rs`; the parent keeps roughly 110 lines of constants, visibility, row
assembly, and cache key. The only new lines are the two child `//!` docs, the two `mod`
declarations, the re-exports, and each child's imports. No production logic, test body, or docs
claim changes.

## Done
