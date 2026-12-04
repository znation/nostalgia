# Plans

## Planned

### Move the File info overlay rendering tests from views/tests/chrome.rs into a focused `file_info.rs` sibling module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/views/tests/chrome.rs` is the biggest test module in the
views tree (1136 lines) and mixes two unrelated subjects: the window chrome
(title bar, title band, transport-adjacent buttons, app-bar drag region) and
the File info overlay's rendering. The 17 `file_info_overlay_*` tests belong in
their own module, mirroring how the sibling views already have their own test
modules (`now_playing.rs`, `shade.rs`, `transport.rs`, `browse.rs`,
`lcd_display.rs`, `nav_buttons.rs`, …) and how `src/ui/views/file_info.rs`
sits alongside `title_bar.rs` and `transport.rs` in the production tree.

**Scope check.** The 17 `file_info_overlay_*` tests in `chrome.rs` are its only
File info tests, and the four module-private helpers they use —
`file_info_element`, `sample_known_track`, `file_info_texts`,
`assert_no_file_info_line` — are called only from inside those tests (their
last call sites are the two `*content_rating*` tests), so the helpers must move
with them or `cargo check`'s dead-code lint fires. This plan moves nothing from
`src/ui/tests/screen_tests.rs`; the `file_info_tests.rs` entry that already
reached `## Done` moved the screen-level File info wiring tests there, so the
two modules stay distinct.

**Approach.**

1. Create `src/ui/views/tests/file_info.rs` starting with `use super::*;`
   (every name the moved code needs — `KnownTrack`, `PlaybackFormat`,
   `Message`, `Element`, `layout_capture`, `iced` — arrives through the
   parent's existing glob imports in `src/ui/views/tests/mod.rs`, so the new
   file needs no other `use` line). `chrome.rs` mentions `KnownTrack` and
   `PlaybackFormat` only inside the moved helpers and the two
   `PlaybackFormat` literals in
   `file_info_overlay_draws_the_loaded_previews_format`, so after the move it
   references neither; both types stay imported by the parent module, which
   `now_playing.rs`, `browse.rs`, `lcd_display.rs` and `mod.rs`'s own
   `known_tracks` fixture still use, so no `use` line in `mod.rs` changes.
2. Move, verbatim and unchanged, the two runs of `chrome.rs`:
   (a) the four helpers (`file_info_element`, `sample_known_track`,
   `file_info_texts`, `assert_no_file_info_line`) followed by every
   `file_info_overlay_*` test up to and including
   `file_info_overlay_closes_from_close_and_backdrop_but_ignores_its_chrome`,
   and (b) the later pair `file_info_overlay_draws_the_tracks_content_rating`
   and `file_info_overlay_omits_the_content_rating_line_when_the_source_supplied_none`.
   Their neighbours stay in `chrome.rs`: before the pair sits
   `options_panel_publishes_one_toggle_options_per_press`, and after it sits
   `title_band_label_draws_the_silkscreen_face`, at the end of the file.
   `file_info_element` keeps its `super::super::view_file_info_overlay(...)`
   call unchanged: the new module is the same depth below `src/ui/views.rs` as
   `chrome.rs`.
3. Register the module in `src/ui/views/tests/mod.rs` with `mod file_info;`
   between `mod equalizer;` and `mod jump_file;`, matching the existing
   alphabetical order (`browse`, `chrome`, `equalizer`, `jump_file`,
   `lcd_display`, …).
4. Retag `docs/invariants.md`: the 17 `- \`file_info_overlay_*\` … (in
   \`src/ui/views/tests/chrome.rs\`)` Pinned-by lines under `## File info panel`
   all name `chrome.rs` and each names one moved test exactly once, so change
   each to `(in \`src/ui/views/tests/file_info.rs\`)`. Verify at merge time
   rather than trusting that count: grep each moved test name in the file and
   read back to its nearest preceding `## ` header. The neighbouring bullets
   naming `src/ui/tests/window_tests.rs` (`toggle_file_info_*`,
   `file_info_and_about_close_each_other`), `src/ui/tests/file_info_tests.rs`
   (`file_info_overlay_names_the_selected_rows_song`) and
   `src/ui/tests/readouts_tests.rs` (`known_tracks_record_*`) name tests that
   do not move and must keep their paths.

**Files touched.** `src/ui/views/tests/file_info.rs` (new),
`src/ui/views/tests/chrome.rs`, `src/ui/views/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- The 17 `file_info_overlay_*` tests run and pass from the
  `ui::views::tests::file_info::` path, and grepping each name across `src/`
  finds its `fn` in exactly one file, `src/ui/views/tests/file_info.rs`; the
  same for the four helpers.
- Opening the File info overlay on a known track still shows the same lines in
  the same order — every moved test asserts its own text (for example
  `Format: 256 KBPS  44 KHZ STEREO` after `Length: 3:30` and before `Close`),
  and no assertion text changes.
- `chrome.rs` drops about 307 lines, from 1136 to about 829, with no other line
  in it changed:
  `title_bar_centers_its_name_between_its_edge_controls`, the drag-region and
  app-bar tests, `options_panel_publishes_one_toggle_options_per_press` and
  `title_band_label_draws_the_silkscreen_face` all still live there and pass.
- The build reports no dead code and no unused imports in either module.
- `make test-one TEST=file_info_overlay` reaches every moved test: each moved
  test runs from `ui::views::tests::file_info::`, and the only other test the
  filter matches is the unchanged `file_info_overlay_names_the_selected_rows_song`
  in `src/ui/tests/file_info_tests.rs`. No test disappears from `make check`.
- In `docs/invariants.md`, grepping each of the 17 moved bullets finds it
  naming `src/ui/views/tests/file_info.rs`; every other line in the file is
  unchanged. `make check` passes with the same number of tests as before.

## Done
