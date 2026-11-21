# Plans

## Planned

### Move the autoscroll persistence tests from settings_tests.rs into toggle_persist_tests.rs (planned 2026-11-21 by the plan role)

**Needs review 2026-11-21 by feature: plan defect — the deliverable is already on main in commit `6fe774be`: both named tests are defined in `src/ui/tests/toggle_persist_tests.rs`, absent from `settings_tests.rs`, and their invariant pins name the new file.**

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds the two
autoscroll persistence tests in the middle of window-position and launch-clamp
tests. The focused `src/ui/tests/toggle_persist_tests.rs` module (196 lines)
already owns exactly this topic — one toggle/save pair and one restore pair per
persisted UI choice (`toggle_time_display_reaches_the_saved_snapshot` /
`saved_time_display_mode_is_restored_on_boot`, the same shape for the
visualizer, the panels, always-on-top, and shade) — so the autoscroll pair
belongs beside them. This follows the pending window-position move into
`window_tests.rs` (which shrinks the same file from the other end) and the
merged toggle extraction that created the receiving module.

**Approach and files.** Move these two complete tests, with their bodies and
messages unchanged, from `src/ui/tests/settings_tests.rs` into the existing
`src/ui/tests/toggle_persist_tests.rs`:

- `saved_autoscroll_choice_is_restored_on_boot`
- `toggle_autoscroll_reaches_the_saved_snapshot`

The pair is contiguous in `settings_tests.rs` (between
`saved_window_position_is_restored_on_boot` and
`launch_position_clamps_the_saved_point_or_uses_the_default`) and every other
`settings_tests.rs` test stays. Do not register a new module in
`src/ui/tests/mod.rs` — `toggle_persist_tests` is already listed. No helper
moves: the pair calls only `test_player`, `update`, `Message::ToggleAutoscroll`,
`MemorySettingsStore`, and `Settings`, all already used by the receiving
module's existing tests through its `use super::*;` preamble. Keep
`settings_tests.rs`'s preamble unchanged.

In `docs/invariants.md` `## Settings persistence`, retag the autoscroll
sentence's two test paths —
`saved_autoscroll_choice_is_restored_on_boot` and
`toggle_autoscroll_reaches_the_saved_snapshot` — from
`(src/ui/tests/settings_tests.rs)` to `(src/ui/tests/toggle_persist_tests.rs)`,
leaving `autoscroll_round_trips_and_ignores_malformed_values`
(`src/settings/tests.rs`) untouched. This plan and the pending window-position
plan retag different named tests in the same section; each implementation
greps the named tests' real home at merge time and retags only its own, so the
changes merge in either order.

**Dedupe and scope.** Greps of PLANS.md, PLANS-DONE.md, and the pending plans
found the toggle extraction that created `toggle_persist_tests.rs` and the
`toggle_autoscroll` handler plan it already shipped, but no move of this pair.
The two tests currently live only in `settings_tests.rs`. This is one
test-only move of roughly 30 lines across three files; production behavior,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/toggle_persist_tests.rs` defines the two moved tests with
  their original bodies, and `src/ui/tests/settings_tests.rs` no longer
  defines them; its remaining tests are unchanged.
- Test discovery lists each moved test once under
  `ui::tests::toggle_persist_tests` with its original leaf name, and
  `make test-one TEST=autoscroll_choice_is_restored` and
  `make test-one TEST=toggle_autoscroll_reaches` each run the moved test
  from the new home.
- The autoscroll pinning sentence in `## Settings persistence` resolves both
  named tests to `src/ui/tests/toggle_persist_tests.rs`, and no Pinned-by line
  naming a test that still lives in `settings_tests.rs` is retagged.
- `make check` passes, and no production code or test assertion changes.

### Move the shade-mode root-view tests from screen_tests.rs into a focused shade_tests.rs module (planned 2026-11-21 by the plan role)

**Goal.** `src/ui/tests/screen_tests.rs` (1036 lines) still holds eight tests
of one topic — shade mode's root-view behavior, from the scroll-target and
panel-drawing guarantees through the 14 px strip geometry to the compact
seek/volume row — interleaved with the general normal-mode root-view layout
tests. They pin one concern — what the root view builds, lays out, and draws
while `WinampPlayer::shaded` holds — so give them a focused module and keep
shrinking `screen_tests.rs`, the same way the landed row-pitch extraction
did. Independent of the pending File info root-view move (a different test,
`root_view_draws_the_file_info_panel_for_a_known_current_track`) and of the
in-flight `settings_tests.rs` moves.

**Approach and files.** Create `src/ui/tests/shade_tests.rs` opening with
`use super::*;` and move these eight tests verbatim, each with its leading
comment, from `src/ui/tests/screen_tests.rs` in five non-contiguous blocks:

- `shade_mode_builds_no_browse_scroll_target`, before
  `about_panel_names_the_active_library_source`;
- `view_constructs_when_the_window_is_shaded`, between
  `view_constructs_over_the_apps_full_input_space` and
  `root_view_draws_the_file_info_panel_for_a_known_current_track`;
- `title_bar_height_pins_the_shade_strip`, between
  `title_bar_constructs_for_both_about_states` and
  `root_view_keeps_the_dark_outline_outside_the_light_bevel`;
- `shade_target_size_is_the_title_bar_plus_the_strip`,
  `shaded_root_view_is_the_title_bar_plus_the_strip`,
  `shade_root_readout_previews_the_seek_drag`, and
  `shade_strip_draws_only_while_shaded` as one contiguous run, between
  `root_view_keeps_the_dark_outline_outside_the_light_bevel` and
  `normal_root_view_draws_the_library_strip_beneath_the_browse_list`;
- `shaded_root_view_draws_no_section_title_bands`, between
  `root_view_draws_the_equalizer_and_library_title_bands_in_order` and
  `root_view_offers_back_retry_and_flat_list_buttons_only_where_they_belong`.

Register `mod shade_tests;` alphabetically in `src/ui/tests/mod.rs`
(between `mod settings_tests;` and `mod shortcuts_tests;`). No helper moves:
the moved tests call only `test_player`,
`play_song_1_then_browse_to_album_2`, `seed_browse_lists`,
`construct_view_in_every_browse_view`, `known_track`, `root_scrollable_ids`,
`captured_root_view_text_bounds`, `captured_root_view_container`,
`captured_root_view_volume_slider`, `layout_capture`, `theme::winamp_theme`,
`update`, `Message`, and `views::{TITLE_BAR_HEIGHT, SHADED_HEIGHT,
MINI_SEEK_ID}`, all already reachable from any child of `src/ui/tests`
through `use super::*;`. Keep every other `screen_tests.rs` test in place.

In `docs/invariants.md`, retag the eleven Pinned-by lines naming moved tests
from `src/ui/tests/screen_tests.rs` to `src/ui/tests/shade_tests.rs`:
`shade_mode_builds_no_browse_scroll_target` (## Browse keyboard scrolling),
`shaded_root_view_draws_no_section_title_bands` (## UI layout), the five
`## Window shade` entries (`shaded_root_view_is_the_title_bar_plus_the_strip`,
`shade_strip_draws_only_while_shaded`,
`shade_root_readout_previews_the_seek_drag`,
`shade_target_size_is_the_title_bar_plus_the_strip`,
`title_bar_height_pins_the_shade_strip`), and
`view_constructs_when_the_window_is_shaded` in the ## About panel, ## File info panel, and ## Jump to time panel sections, plus
`shade_strip_draws_only_while_shaded` in ## Library footer. Grep each named
test's `fn` to confirm its real home at merge time rather than trusting line
positions: the pending File info move retags a different line in the same ## File info panel run, and every Pinned-by line carries an explicit `(path)`,
so the two changes merge in either order. No kept neighbour's path changes —
`view_constructs_over_the_apps_full_input_space`,
`about_panel_names_the_active_library_source`,
`root_view_keeps_the_dark_outline_outside_the_light_bevel`,
`root_view_footer_shows_elapsed_over_total`,
`normal_root_view_draws_the_library_strip_beneath_the_browse_list`, and
`root_view_draws_the_equalizer_and_library_title_bands_in_order` all stay in
`screen_tests.rs`.

**Dedupe and scope.** `src/ui/tests/shade_tests.rs` does not exist, and the
eight named tests currently live only in `screen_tests.rs`; the sibling
`src/ui/views/tests/shade.rs` owns the strip's own chrome tests at the view
level and defines none of these root-view names. Searches of PLANS.md,
PLANS-DONE.md, and the pending plans found the row-pitch, transport-glyph,
File info, autoscroll, and window-position moves, but no shade root-view
move. This is one test-only move of roughly 265 lines across three files;
production code, fixtures, assertions, helper signatures, `docs/usage.md`,
and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/shade_tests.rs` defines all eight named tests with their
  original comments, inputs, and assertions, and `src/ui/tests/screen_tests.rs`
  no longer defines any of them; its remaining tests keep their bodies.
- Test discovery lists each moved test once under `ui::tests::shade_tests`
  with its original leaf name, and `make test-one TEST=shade` runs all eight
  from the new home (alongside the pre-existing `views/tests/shade.rs` and
  shortcuts tests whose leaf names also contain `shade`, unchanged).
- The behavior each test pins is unchanged: a shaded tree builds no
  `BROWSE_LIST_ID` scrollable and draws neither the About, File info, nor
  Jump to time panel; `views::SHADED_HEIGHT` stays 14.0 with
  `TITLE_BAR_HEIGHT` at 12.0; `shade_target_size(800.0)` stays
  `Size::new(800.0, 14.0)`; the shaded root lays out to `SHADED_HEIGHT` with
  the strip's seek slider before the volume slider and a drag preview of
  `00:12/3:30` replacing `00:45/3:30`; and shade mode draws exactly one `◀◀`
  while normal mode draws two and no section title bands.
- Every Pinned-by line naming a moved test resolves to
  `src/ui/tests/shade_tests.rs`, and no line naming a test that stays in
  `screen_tests.rs` changes; the guarantee wording of each section is
  unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move the File info root-view wiring test from screen_tests.rs into file_info_tests.rs (planned 2026-11-21 by the plan role)

**Goal.** `src/ui/tests/screen_tests.rs` (1036 lines) still holds the File
info panel's root-view wiring test,
`root_view_draws_the_file_info_panel_for_a_known_current_track`, between the
transport title-bar tests and the shade layout tests. The focused
`src/ui/tests/file_info_tests.rs` module (311 lines) already owns the File
info panel — its two panel-rendering tests and its overlay and resolution
tests were moved there by the landed File info extraction — so this wiring
test, which pins that the root `view` branch actually draws the panel and
drops it for an unresolved track, completes that topic in one home. This is
independent of the in-flight autoscroll move in `settings_tests.rs` and of
the pending row-pitch retire, which touch different files.

**Approach and files.** Move this one test, with its five leading comment
lines ("The File info panel is wired through the root `view` …"), verbatim
from `src/ui/tests/screen_tests.rs` — where it sits between
`root_view_draws_the_file_info_panel_for_a_known_current_track`'s neighbors
`title_bar_constructs_for_both_about_states` and the moved block that ended
before it — into `src/ui/tests/file_info_tests.rs`, inserted immediately
after `file_info_panel_draws_each_metadata_line_only_when_the_track_has_it`
and before `file_info_overlay_names_the_selected_rows_song`, so the three
root-view panel-rendering tests sit together. Every other `screen_tests.rs`
test stays. Do not register a new module in `src/ui/tests/mod.rs` —
`file_info_tests` is already listed. No helper moves: the test calls only
`test_player`, `captured_root_view_text_bounds`, `player.known_tracks`,
`player.file_info_visible`, `views::KnownTrack`, and
`state.blocking_lock()`, all already used by the receiving module's existing
tests through its `use super::*;` preamble (`views` and the support helpers
are re-exported by `src/ui/tests/mod.rs`). Keep `screen_tests.rs`'s preamble
unchanged.

`docs/invariants.md` needs no change: grepping it for the moved test name
finds no Pinned-by entry, and no other pin names a test this move touches.

**Dedupe and scope.** `file_info_tests.rs` does not define
`root_view_draws_the_file_info_panel_for_a_known_current_track`, and the
test currently lives only in `screen_tests.rs`. Greps of PLANS.md,
PLANS-DONE.md, and the pending plans found the landed File info extraction,
which moved the two panel-rendering tests and left this one in place, but no
plan covers moving it. This is one test-only move of roughly 55 lines across
two files; production behavior, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/file_info_tests.rs` defines
  `root_view_draws_the_file_info_panel_for_a_known_current_track` with its
  original comment and body, inserted after
  `file_info_panel_draws_each_metadata_line_only_when_the_track_has_it`, and
  `src/ui/tests/screen_tests.rs` no longer defines it; every remaining test
  in that file keeps its body.
- Test discovery lists the moved test once under
  `ui::tests::file_info_tests` with its original leaf name, and
  `make test-one TEST=file_info_panel_for_a_known` runs it from the new
  home; the known-track case still asserts the texts contain `FILE INFO`,
  `Title: Opening`, `Artist: The Sample Band`, and `Length: 3:30`, and the
  unresolved `missing`-track case still asserts no text equals `FILE INFO`.
- `make check` passes, and no production code, support helper, invariant
  entry, or test assertion changes.

## Done
