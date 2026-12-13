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

### Move the visualizer field-scaling tests out of `src/ui/views/tests/visualizer.rs` into a focused `visualizer_field_scaling.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/visualizer.rs` (838 lines) holds the LCD row's drawing tests
and the field-scaled geometry helpers' tests together. Four adjacent tests cover the second
subject: the parameterized `bar_heights_for`, `bar_segments_for`, `scope_marker_top_for`, and
`visualizer_peak_marker_bottom_for` that the 258 px visualization field uses in place of the
24 px LCD row's wrappers. Move them verbatim into a new sibling
`src/ui/views/tests/visualizer_field_scaling.rs`. No production code and no test body changes;
the LCD row drawing tests, the wrapper tests, and the file's comments stay where they are.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// The
same height rule scales to any field: the visualization window's 258 px" above
`bar_heights_for_scales_levels_to_any_field_height` and ends at the closing brace of
`visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field`, immediately before the
comment "// The LCD row is cached by its levels and mode". In source order the four tests are
`bar_heights_for_scales_levels_to_any_field_height`,
`bar_segments_for_divides_any_field_height_into_twelve_ramp_steps`,
`scope_marker_top_for_maps_samples_inside_any_field`, and
`visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field`. The file has one import,
`use super::*;`, and no file-local helper is defined between the block's braces or called by
these four tests. Every name they use — `ANALYZER_BINS`, `VISUALIZATION_FIELD_HEIGHT`, `theme`,
`bar_heights_for`, `bar_segments_for`, `scope_marker_top`, `scope_marker_top_for`,
`visualizer_bar_segments`, `visualizer_peak_marker_bottom`, and
`visualizer_peak_marker_bottom_for` — is imported in the parent `src/ui/views/tests/mod.rs` and
reaches the sibling through `use super::*;`, exactly as `visualizer.rs` does.

**Approach and files.**

1. Create `src/ui/views/tests/visualizer_field_scaling.rs`: a `//!` doc naming the subject
   (the parameterized bar-height, ramp-segment, scope-marker, and peak-marker geometry that
   scales the visualizer to any field height), then `use super::*;`, then the four cut tests in
   source order with their comments, `#[test]` attributes, inputs, and assertions unchanged.
2. `src/ui/views/tests/visualizer.rs`: cut the block, leaving the LCD row tests and the wrapper
   tests in place. No other change to the file.
3. `src/ui/views/tests/mod.rs`: register `mod visualizer_field_scaling;` immediately after
   `mod visualizer;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget the four `Pinned by` bullets for these tests (under
   `## Visualization window`) from `src/ui/views/tests/visualizer.rs` to
   `src/ui/views/tests/visualizer_field_scaling.rs`. No guarantee wording changes, and nothing
   visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do
   not apply.

**Acceptance criteria.**

- `src/ui/views/tests/visualizer_field_scaling.rs` defines exactly the four tests above with
  their comments, `#[test]` attributes, inputs, and assertions unchanged, in source order;
  `src/ui/views/tests/visualizer.rs` defines none of them and still defines the LCD-geometry
  wrapper tests `visualizer_bar_heights_scale_and_clamp_the_reported_bands`,
  `visualizer_bar_heights_floors_a_negative_band_at_zero`,
  `visualizer_bar_heights_maps_a_nan_band_to_empty`,
  `visualizer_bar_segments_ramp_from_dark_green_to_orange`,
  `scope_marker_top_maps_samples_around_the_midline`, and the LCD row drawing tests, with its
  `use super::*;` unchanged.
- Test discovery lists each moved test once under `ui::views::tests::visualizer_field_scaling`
  with its original leaf name; `make test-one TEST=visualizer_field_scaling` runs them and
  passes, and the tests that stay still run and pass under their own names (for example
  `make test-one TEST=now_playing_visualizer_row`).
- Every `Pinned by` bullet for a moved test cites
  `src/ui/views/tests/visualizer_field_scaling.rs`, and no remaining bullet cites
  `src/ui/views/tests/visualizer.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/` for `visualizer_field_scaling`, `field_scaling`, and the four
test names: no Planned, pending, or Done entry moves these tests, and no such module exists. The
pending changes (the `spectrum` and `window_tests` splits) edit `src/audio/tests/`,
`src/ui/tests/window_tests.rs`, and `src/ui/tests/mod.rs`, not `src/ui/views/tests/`, so they are
independent; they do not touch `src/ui/views/tests/mod.rs`. Out of scope: production code, the
LCD row drawing tests and wrapper tests that stay, and the shared `layout_capture` helpers.

**Size.** About 130 lines of tests and comments moved verbatim, one module doc, and one module
declaration plus four Pinned-by path retargets — no production code, no test logic, and no
fixture change.

## Done
