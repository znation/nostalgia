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

### Split the main window's transient panels and options menu out of `src/ui/handlers/window/main_window.rs` into a focused `window/panels.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/handlers/window/main_window.rs` (393 lines, no `docs/` full-path pin) mixes two
subjects: the main window's own title-bar/window actions (the resolved window id and its boot
queries, drag, minimize, close, shade and unshade with their size measurement and target) and the
main window's panel toggles (the transient About, Options, and File info panels, the OPTIONS menu's
navigation and choice dispatch, the shared Escape close, and the equalizer/library section flags).
Move the panel half verbatim into a new sibling child `src/ui/handlers/window/panels.rs`, leaving
the window actions in `main_window.rs`. No behavior, surface text, test body, or docs change.

**Ground truth verified this run.** The panel half is one contiguous block: it starts at the doc
comment above `toggle_about` ("The title bar's `M` button: flip the transient About panel.") and
ends with `toggle_file_info`'s closing brace, immediately before the doc comment above
`with_window_id`. In source order it holds `toggle_about`, `toggle_options`,
`toggle_equalizer_panel`, `toggle_library_panel`, `options_selection_up`, `options_selection_down`,
`options_activate`, `options_choice`, `escape_pressed`, and `toggle_file_info`, every one
`pub(in crate::ui)`. The window half wraps it: `window_id_resolved`,
`main_window_position_resolved`, `window_dragged`, `minimize_window`, `close_window`,
`toggle_window_shade`, `set_window_shade`, `window_shade_measured` before it, then
`with_window_id` (private), `resize_to_shade` (private), and `shade_target_size` after it.

Neither half calls the other's private helpers: no window-half item names a panel item, and the
panel half never calls `with_window_id` or `resize_to_shade`. Its one window-level call is
`options_choice`'s `toggle_always_on_top`, which is defined in `window/mod.rs`, not in
`main_window.rs`. Both halves currently sit one module below `window`, so declaring `panels` as a
sibling (`window/panels.rs`) rather than nesting it under `main_window` keeps every moved path
verbatim: `super::super::restore_window_before`, `super::super::{playback, mixer, jump, save_list,
file_info}`, and `super::toggle_always_on_top` mean the same thing at `window::panels` as at
`window::main_window`.

Every caller reaches these items through `handlers::window::<name>` — `src/ui/mod.rs`'s message
dispatch, `src/ui/handlers/jump.rs` and `src/ui/handlers/file_info.rs` doc prose, and the
`window_tests`, `options_menu_tests`, and `panels_tests` modules — and `window/mod.rs` already
glob-re-exports `main_window`. A second glob re-export of `panels` therefore keeps every path
resolving. `docs/invariants.md` pins `handlers::window::{toggle_about, toggle_options,
options_choice, options_activate, escape_pressed, toggle_file_info, toggle_equalizer_panel,
toggle_library_panel}` at that module level, and `git grep -F
'src/ui/handlers/window/main_window.rs' -- docs` returns no hit, so no doc needs retargeting. The
`window/mod.rs` prose path `main_window::with_window_id` stays true because `with_window_id` stays
in `main_window.rs`.

**Approach.**

1. Create `src/ui/handlers/window/panels.rs` with a `//!` doc naming its subject (the main
   window's transient panels, the OPTIONS menu, the shared Escape close, and the equalizer and
   library section flags), then
   `use iced::Task;`,
   `use crate::ui::transport::{Direction, Edge};`,
   `use crate::ui::{Message, OptionsChoice, OptionsRow, WinampPlayer};`,
   `use super::super::restore_window_before;`, and `use super::toggle_always_on_top;`.
   Copy the ten items above into it in their current order with their doc comments, signatures,
   bodies, and `pub(in crate::ui)` visibility unchanged. Do not rewrite any `super::` or
   `super::super::` path inside them.
2. In `src/ui/handlers/window/main_window.rs`, cut that block. Narrow the imports to what the
   window half still uses — `iced::Task`, `crate::ui::views`, `crate::ui::{Message, WinampPlayer}`,
   and `super::window_level` — dropping `Direction`, `Edge`, `OptionsChoice`, `OptionsRow`,
   `restore_window_before`, and `toggle_always_on_top`. Rewrite the module `//!` doc to name only
   the window actions (resolved id, drag, minimize, close, shade, and their size queries and
   targets).
3. In `src/ui/handlers/window/mod.rs`, add `mod panels;` after `mod main_window;` and
   `pub(in crate::ui) use self::panels::*;` after the `main_window` re-export, and update its
   `//!` sentence so `main_window` is described as the title bar's window actions and `panels` as
   the panel toggles and OPTIONS menu.
4. Leave every test, `docs/usage.md`, `docs/invariants.md`, and screenshot unchanged; update
   `PLANS.md` to move this entry to Done when the change is built.

**Files touched.** `src/ui/handlers/window/panels.rs` (new),
`src/ui/handlers/window/main_window.rs` (edited), `src/ui/handlers/window/mod.rs` (edited),
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/handlers/window/panels.rs` defines exactly the ten panel items named above with their
  doc comments, signatures, bodies, and `pub(in crate::ui)` visibility unchanged;
  `src/ui/handlers/window/main_window.rs` defines none of them and still defines the eleven window
  items, with `with_window_id` and `resize_to_shade` private as today. No `main_window/` directory
  is created.
- `src/ui/handlers/window/mod.rs` declares `mod panels;` and
  `pub(in crate::ui) use self::panels::*;`, so every `handlers::window::{toggle_about,
  toggle_options, options_choice, options_activate, options_selection_up, options_selection_down,
  escape_pressed, toggle_file_info, toggle_equalizer_panel, toggle_library_panel}` call site
  resolves without an edit.
- Behavior is unchanged: the About, Options, and File info panels still open and close and still
  exclude one another, Escape still closes every transient panel, the OPTIONS menu still navigates
  and dispatches each row, and the equalizer and library toggles still leave a shaded window's
  flags alone. These are the existing tests' outcomes, with no test body changed.
- `make check` exits 0. `make test-one` with
  `TEST=toggle_about_shows_and_hides_the_panel_without_touching_playback`,
  `TEST=toggle_options_opens_and_closes_and_excludes_each_other_panel`,
  `TEST=options_choice_applies_each_toggle_and_closes_the_panel`,
  `TEST=options_activate_on_play_url_opens_the_panel_and_closes_the_menu`,
  `TEST=toggle_file_info_shows_and_hides_the_panel_without_touching_playback`, and
  `TEST=remote_panel_commands_toggle_file_info_and_preferences` each run their test and pass.
- `docs/invariants.md` and `docs/usage.md` are unchanged: the invariants pins name module-level
  `handlers::window::<item>` paths that the re-export preserves, and no doc names the source file
  path. No screenshot or other production code changes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `window/panels`, `panels.rs` under `handlers/window`, `options_choice`, `toggle_about`,
and `escape_pressed`: the finished options-menu and panel entries add rows, handlers, and tests,
and none moves these production handlers out of `main_window.rs`; no `window/panels` path exists.
The pending plans split `src/ui/handlers/browse/context.rs` and
`src/ui/views/now_playing/visualizer.rs`, and the in-flight change edits
`src/ui/handlers/browse/context.rs`, so this split is independent of both. Out of scope: the
`window/mod.rs` move/snap/title code, the playlist and visualization window children, any handler
behavior, and moving tests.

**Size.** About 198 lines of code and doc comments move unchanged into `panels.rs`; `main_window.rs`
keeps roughly 186 lines of window actions, visibility, and the shade size helpers. The only new
lines are the child `//!` doc and imports, one `mod` declaration, one re-export, two doc-sentence
edits, and the parent's narrowed imports. No production logic, test body, or docs claim changes.

## Done
