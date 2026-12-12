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

### Move the Save/Rename/Delete preset overlay rendering tests out of `views/tests/chrome.rs` into a focused `views/tests/save_preset.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/chrome.rs` (1,550 lines, 42 tests) has become the leftover bundle
for surfaces whose view modules already have a same-named test sibling (`options.rs`,
`file_info.rs`, `shade.rs`, `transport.rs`, …). One cohesive subject still sits inside it: the
view rendering of the three preset naming overlays — the Save preset panel, the Rename preset
panel, and the Delete preset panel. Give those eight tests a focused `save_preset.rs` sibling
(named after their production module, `src/ui/views/save_preset.rs`) and keep shrinking
`chrome.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]` above
`save_preset_overlay_draws_its_heading_note_and_buttons`, immediately after the closing brace of
`preferences_key_row_draws_its_labels_and_buttons_publish_their_messages`, and ends at the
closing brace of `delete_preset_overlay_buttons_and_backdrop_publish_their_messages`,
immediately before the `// The Jump to time overlay draws…` comment above
`jump_time_overlay_draws_a_refused_seek_note`. It holds eight tests in source order:
`save_preset_overlay_draws_its_heading_note_and_buttons`,
`save_preset_overlay_without_a_note_draws_no_note`,
`save_preset_overlay_buttons_and_backdrop_publish_their_messages`,
`rename_preset_overlay_draws_its_heading_note_and_buttons`,
`rename_preset_overlay_uses_the_new_name_placeholder_and_prefills_the_name`,
`rename_preset_overlay_buttons_and_backdrop_publish_their_messages`,
`delete_preset_overlay_draws_its_heading_prefilled_name_and_buttons`, and
`delete_preset_overlay_buttons_and_backdrop_publish_their_messages` (about 265 lines with their
comments). The three element helpers `save_preset_element`, `rename_preset_element`, and
`delete_preset_element` are defined above the block and each draws its overlay over
`fill_base()`; they must stay behind because
`panel_headings_draw_in_tape_gold_not_the_chrome_text_color` (which stays in `chrome.rs`) samples
the `SAVE PRESET`, `RENAME PRESET`, and `DELETE PRESET` headings through them. The moved tests
use no other helper private to `chrome.rs`: `Element`, `Message`, `layout_capture`, `fill_base`,
`Operation`, `Id`, and `Rectangle` arrive through `mod.rs`'s `use super::*;` glob, the tests'
own local `use iced::advanced::widget::operation::TextInput;` lines move with them, and their
`super::super::view_*_preset_overlay` / `super::super::SAVE_PRESET_INPUT_ID` paths resolve to the
same `views` items from a sibling module at the same nesting depth. `grep` finds no
`views/tests/save_preset.rs`, no pending change naming this split, and no Done entry carrying
the preset-overlay rendering tests; the pending splits move `preferences_tests.rs`,
`save_list_tests.rs`, and `window_tests.rs` tests and touch none of these files.

**Approach and files.**

1. `src/ui/views/tests/chrome.rs`: cut the one contiguous block from the `#[test]` above
   `save_preset_overlay_draws_its_heading_note_and_buttons` through the closing brace of
   `delete_preset_overlay_buttons_and_backdrop_publish_their_messages`, keeping every comment
   and local `use` inside it. Change `fn save_preset_element`, `fn rename_preset_element`, and
   `fn delete_preset_element` to `pub(super) fn` with their bodies and surrounding helpers
   unchanged, and leave `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`, every
   remaining test, and every other helper in place.
2. Create `src/ui/views/tests/save_preset.rs`: a `//!` doc naming the subject (the Save, Rename,
   and Delete preset overlays: their headings, stored notes, boxes and prefilled names, button
   rows, and the messages their buttons and backdrops publish), then `use super::*;`, then
   `use super::chrome::{delete_preset_element, rename_preset_element, save_preset_element};`,
   then the cut block verbatim.
3. `src/ui/views/tests/mod.rs`: register `mod save_preset;` between `mod playlist;` and
   `mod seek_wheel;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: in `## Save preset panel`, retarget the seven Pinned-by bullets that
   name moved tests from `src/ui/views/tests/chrome.rs` to
   `src/ui/views/tests/save_preset.rs` — the two Save preset drawing/button tests, the three
   Rename preset tests, and the two Delete preset tests. The eighth moved test,
   `save_preset_overlay_without_a_note_draws_no_note`, has no pin and needs none. No other
   Pinned-by line or guarantee wording changes; `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`
   keeps its `chrome.rs` pin in the sections that name it.

**Files touched.** `src/ui/views/tests/chrome.rs`, `src/ui/views/tests/save_preset.rs` (new),
`src/ui/views/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/views/tests/chrome.rs` defines none of the eight named tests, and its diff removes
  nothing else; `panel_headings_draw_in_tape_gold_not_the_chrome_text_color` and every other
  remaining test keep their bodies, and the three `*_preset_element` helpers keep theirs with
  only their visibility widened.
- `src/ui/views/tests/save_preset.rs` defines exactly those eight tests with their comments,
  `#[test]` attributes, names, inputs, local `use` lines, and assertions unchanged.
- Behavior is unchanged: the Save preset overlay draws `SAVE PRESET`, the stored `EMPTY_NAME_NOTE`,
  and `Save`, `Delete`, and `Close` in that left-to-right order, publishing
  `SavePresetSubmitted`, `DeletePresetSubmitted`, and one `ToggleSavePreset` from `Close` and
  from the backdrop; a fresh Save panel with no stored note draws no note; the Rename preset
  overlay draws `RENAME PRESET`, the note, and only `Save` and `Close` (no `Delete`, no
  `Rename`), shows `New name` for an empty box and the stored name when prefilled, and publishes
  `RenamePresetSubmitted` and `ToggleSavePreset`; the Delete preset overlay draws `DELETE PRESET`,
  the note, and only `Delete` and `Close` (no `Save`), prefills the applied custom's stored name
  `Morning Drive`, and publishes `DeletePresetSubmitted` and `ToggleSavePreset`.
- Test discovery lists each moved test once under `ui::views::tests::save_preset` with its
  original leaf name, `make test-one TEST=save_preset` runs them from the new home, and every
  remaining `chrome` test still runs.
- The seven moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/views/tests/save_preset.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, `src/ui/tests/mod.rs`, other view test
  modules, and screenshots are unchanged.

**Dedupe and scope.** The landed OPTIONS (`views/tests/options.rs`) and File info
(`views/tests/file_info.rs`) extractions are the pattern this follows; neither covers these
overlays. This does not re-plan the pending Preferences skin-pack, saved-list song-move, or
playlist-window splits, and it leaves the About, Jump to time, Save list, Play URL, Add to list,
Preferences, and title-bar/panel-heading tests in `chrome.rs` for later cuts. Out of scope: all
production code, the handler-level preset tests under `src/ui/tests/`, and any assertion or
wording change.

**Size.** Eight adjacent tests plus their comments (about 265 lines) moved verbatim into a new
sibling module, one module registration, three helper visibility widenings plus one import, and
seven documentation retargets — no new production code and no test logic.

### Move the browse selection and open/back navigation tests out of `browse_tests.rs` into `browse_navigation_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_tests.rs` (1,245 lines) still mixes the browse hierarchy's
selection and navigation with playback, add-to-list, list-loading, and failure reporting. One
coherent subject sits at its top: how a browse row is selected and opened, how artist and album
selection flips the view and fetches the next level, and how Back steps up a level. Give that
subject its own module and keep shrinking `browse_tests.rs`. No production code and no
test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]` above
`artist_selected_flips_to_albums_view`, the file's first test after `use super::*;`, and runs
through the closing brace of `album_selected_fetches_the_albums_songs_into_the_player`,
immediately before the `#[test]` above `play_album_loads_the_albums_songs_and_plays_the_first`.
Eighteen tests in source order: `artist_selected_flips_to_albums_view`,
`album_selected_flips_to_songs_view`, `artist_selected_clears_the_previous_artists_albums`,
`album_selected_clears_the_previous_albums_songs`,
`selection_messages_with_a_stale_epoch_or_index_do_nothing`,
`a_single_row_press_selects_without_opening`, `a_second_press_on_the_selected_row_opens_it`,
`open_selected_opens_the_selected_song` (async), `remote_open_selected_opens_the_selected_song`,
`open_selected_opens_the_selected_row_on_every_browse_level`,
`open_selected_with_nothing_selected_is_a_noop`, `replacing_or_sorting_rows_clears_the_selection`,
`back_from_albums_returns_to_artists`, `back_from_songs_returns_to_albums`,
`back_from_artists_is_a_noop`, `remote_back_steps_up_like_the_back_button`,
`artist_selected_fetches_the_artists_albums_into_the_player` (async), and
`album_selected_fetches_the_albums_songs_into_the_player` (async). It calls nothing private to
`browse_tests.rs`: the file's only file-scope item is `use super::*;` (grep finds no other `use`,
`const`, `static`, or `macro_rules`), and every helper the block names — `test_player`,
`player_in_albums`, `assert_view`, `seed_browse_lists`, `assert_message_schedules_no_work`,
`drive_fetch_and_assert_loaded`, `update`, `Message`, `CurrentView`, `Album`, the `sample_*`
builders, `stepping_songs`, and `second_album_songs` — arrives through that glob. The file's two
local helpers, `failing_rest_player` and `assert_failure_names`, sit at the end and are unused by
the block. `grep` finds no `browse_navigation_tests` entry in `## Planned`, no pending change
naming this split, and no Done entry carrying it; the pending splits touch
`window_tests.rs`/`playlist_window_tests.rs` and `views/tests/chrome.rs`, and the in-flight
saved-list split touches `save_list_tests.rs`, so none edits this plan's files.

**Approach and files.**

1. `src/ui/tests/browse_tests.rs`: cut the one contiguous block from the `#[test]` above
   `artist_selected_flips_to_albums_view` through the closing brace of
   `album_selected_fetches_the_albums_songs_into_the_player`, keeping every comment, local
   `use`, and `#[tokio::test]` attribute inside it. Leave `use super::*;`, every later test, and
   both local helpers in place.
2. `src/ui/tests/browse_navigation_tests.rs` (new): start with `use super::*;` and the cut block
   verbatim, plus a short module header naming the subject: row selection, opening a row, the
   selector fetching the next level, and Back navigation.
3. `src/ui/tests/mod.rs`: add `mod browse_navigation_tests;` between
   `mod browse_known_tracks_tests;` and `mod browse_tests;`, keeping the declarations
   alphabetical.
4. `docs/invariants.md`: retarget the ten Pinned-by lines that name the moved tests from
   `src/ui/tests/browse_tests.rs` to `src/ui/tests/browse_navigation_tests.rs` — in
   `## Browse hierarchy`: `back_from_albums_returns_to_artists`,
   `back_from_songs_returns_to_albums`, and `back_from_artists_is_a_noop`; in
   `## Browse selection`: `a_single_row_press_selects_without_opening`,
   `a_second_press_on_the_selected_row_opens_it`,
   `open_selected_with_nothing_selected_is_a_noop`, and
   `replacing_or_sorting_rows_clears_the_selection`; in `## Browse reply freshness`:
   `selection_messages_with_a_stale_epoch_or_index_do_nothing`; and in `## Command line`:
   `remote_back_steps_up_like_the_back_button` and
   `remote_open_selected_opens_the_selected_song`. No other Pinned-by line or guarantee wording
   changes (`open_selected_opens_the_selected_song`,
   `open_selected_opens_the_selected_row_on_every_browse_level`, and the four artist/album
   selection tests currently have no Pinned-by line).

**Files touched.** `src/ui/tests/browse_tests.rs`, `src/ui/tests/browse_navigation_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/browse_tests.rs` defines none of the eighteen named tests, and its diff removes
  nothing else; `use super::*;`, every remaining test, and both local helpers keep their bodies.
- `src/ui/tests/browse_navigation_tests.rs` adds exactly those eighteen tests with their
  comments, attributes, names, inputs, local `use` lines, and assertions unchanged.
- Behavior is unchanged: a first press selects without opening, a second press opens, a stale
  epoch or out-of-range index selects nothing, and a replaced or sorted list clears the
  selection; Open selected plays the row at every browse level and does nothing with no
  selection; an artist or album selection flips the view, clears the previous level's rows, and
  fetches the next level's rows into the player; Back steps Artists to itself, Albums to
  Artists, and Songs to Albums; and the remote `Back` and `OpenSelected` commands take the same
  paths.
- Test discovery lists each moved test once under `ui::tests::browse_navigation_tests` with its
  original leaf name, `make test-one TEST=browse_navigation` runs them from the new home, and
  every remaining `browse_tests` test still runs.
- The ten moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/tests/browse_navigation_tests.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, other test modules, and screenshots are
  unchanged.

**Size.** Eighteen adjacent tests plus comments (about 392 lines) moved verbatim, one
registration and module header, and ten documentation retargets — no production code and no test
logic. Out of scope: the play album/artist/list and add-to-list families, the list-loading and
failure-report tests, the seek-bar duration test, and all production code.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).
