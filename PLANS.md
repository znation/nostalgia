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

Four sub-plans, split 2026-10-30 from the single pixel-font plan after the feature
role's **too large for one run** note (16 view modules plus 17 test modules landing
together was one run's worth of re-derived assertions too many). They cross-reference;
parts 2–4 each scope whole controls — a control's face, size and glyphs never land in
different parts, so nothing is left half-converted between merges.

_None yet._

### Set the visualization window's fullscreen mode from the command line with `--visualization-fullscreen` and `--visualization-windowed` (planned 2026-12-12 by the plan role)

**Goal.** The visualization window's fullscreen mode has only local gestures: a double-click on
its field enters fullscreen, a second double-click or Escape returns to the resized windowed size.
No remote command controls that mode, so a script driving a running player cannot enter or leave
it. Add `nostalgia --visualization-fullscreen` (wire name `visualization-fullscreen`) and
`nostalgia --visualization-windowed` (wire name `visualization-windowed`). Each acts on the open
visualization window only: with no visualization window open it is a no-op and leaves
`visualization_fullscreen` clear, so the next open still starts windowed; when the mode already
matches, it is a no-op. A no-op still answers `ok`, like the other remote commands that find
nothing to change. Neither opens, closes, moves, or resizes a window, and neither changes the main
window, the playlist window, playback, or any saved setting.

**Approach.** Give the remote pair an idempotent setter rather than routing through the local
toggle, which deliberately flips the flag even without an open window.

- `src/ui/handlers/window/visualization.rs`: add `pub(in crate::ui) fn
  set_visualization_fullscreen(player: &mut WinampPlayer, fullscreen: bool) -> Task<Message>`
  beside `toggle_visualization_fullscreen`. Return `Task::none()` when
  `player.visualization_window` is `None` (leaving `visualization_fullscreen` unchanged) and when
  the flag already equals `fullscreen`; otherwise store the flag and return
  `iced::window::set_mode(id, Mode::Fullscreen or Mode::Windowed)` for the stored id. Document it
  as the remote, idempotent form, note that it touches neither `visualization_window_position` nor
  `visualization_window_size`, and name it as a caller alongside the local fullscreen handlers.
  Leave `toggle_visualization_fullscreen` and `exit_visualization_fullscreen` unchanged.
- `src/ui/message.rs`: add `SetVisualizationFullscreen(bool)` beside
  `ToggleVisualizationFullscreen`, documented as the remote setter (no-op with no open window or
  when already in that mode) and distinct from the local toggle.
- `src/ui/mod.rs`: dispatch `Message::SetVisualizationFullscreen(fullscreen)` to the new handler
  beside the `Message::ToggleVisualizationFullscreen` arm.
- `src/ipc/protocol/mod.rs`: add `Command::VisualizationFullscreen` and
  `Command::VisualizationWindowed` near `Command::VisualizationWindow`, documented like the other
  no-argument window commands and stating the open-window-only, idempotent, flag-untouched-when-
  closed contract. `src/ipc/protocol/line.rs` renders `visualization-fullscreen` and
  `visualization-windowed`. `src/ipc/protocol/parse.rs` adds both names to the one-word match, so
  the existing extra-argument check refuses trailing text. `src/ipc/protocol/dispatch.rs` maps them
  to `Message::SetVisualizationFullscreen(true)` and `Message::SetVisualizationFullscreen(false)`.
- `src/cli/parse.rs` adds `"--visualization-fullscreen" =>
  CliAction::Remote(Command::VisualizationFullscreen)` and `"--visualization-windowed" =>
  CliAction::Remote(Command::VisualizationWindowed)` beside `--visualization-window`; no argument
  type is needed because both take none. `src/cli/help.rs` adds both to the window-controls line
  beside `--playlist-window, --visualization-window`.
- Tests. `src/ipc/tests.rs`: add both commands to
  `every_command_parses_back_from_its_wire_line`, their message mappings to
  `each_command_maps_to_its_player_message`, and `"ok visualization-fullscreen\n"` and
  `"ok visualization-windowed\n"` to `an_accepted_reply_is_not_a_refusal`; add
  `visualization_mode_commands_take_no_argument` asserting `visualization-fullscreen extra` and
  `visualization-windowed extra` are refused with `unexpected argument "extra" after
  "visualization-fullscreen"` / `... after "visualization-windowed"`. `src/cli/tests.rs`: add
  `--visualization-fullscreen` and `--visualization-windowed` to
  `remote_flags_parse_to_their_commands`, and their extra-argument cases to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
  `src/ui/tests/visualization_window_tests.rs`: add
  `remote_fullscreen_sets_and_clears_the_open_windows_mode` (open id stored; dispatch
  `SetVisualizationFullscreen(true)` stores the flag and schedules one `SetMode(id,
  Mode::Fullscreen)` action; dispatching true again schedules no work and leaves it true; dispatch
  false stores false and schedules `SetMode(id, Mode::Windowed)`; dispatching false again schedules
  no work) and `remote_fullscreen_without_an_open_window_changes_nothing` (no id: dispatching true
  schedules no work and leaves `visualization_fullscreen` clear, then `ToggleVisualizationWindow`
  opens a window that is still windowed). Reuse the file's `fullscreen_window_action` helper and
  `assert_message_schedules_no_work`/`assert_message_schedules_work` for the task assertions.
- Docs. `README.md`'s remote flag run adds `--visualization-fullscreen, --visualization-windowed`
  beside `--visualization-window`. `docs/usage.md`'s remote-control list adds both, and its
  visualization-window paragraph says the pair enters and leaves fullscreen like the field's
  double-click and Escape, is idempotent, and does nothing while the window is closed (the next
  open is windowed). `docs/invariants.md`'s `## Visualization window` names the two commands, the
  new handler, and `Message::SetVisualizationFullscreen` in the fullscreen paragraph, lists the new
  handler and message under **Enforced by**, and adds the two new UI tests to **Pinned by**;
  `## Command line` names both commands, their message mapping, and the no-open-window no-op.

**Files touched.** `src/ui/handlers/window/visualization.rs`, `src/ui/message.rs`,
`src/ui/mod.rs`, `src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{parse,help}.rs`,
`src/ipc/tests.rs`, `src/cli/tests.rs`, `src/ui/tests/visualization_window_tests.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**
- With the visualization window open windowed, `nostalgia --visualization-fullscreen` returns 0
  and the window enters fullscreen: the field fills the screen and no resize grip is drawn.
  Running it again returns 0 and changes nothing; the window's remembered windowed size and
  position are unchanged.
- With that window fullscreen, `nostalgia --visualization-windowed` returns 0 and the window
  returns to its remembered windowed size, position, and grip. Running it again returns 0 and
  changes nothing.
- With the visualization window closed, both commands return 0 and change nothing: the window
  stays closed, no settings snapshot is written, and the next open starts windowed (the fullscreen
  flag is not set while no window is open).
- Neither command opens, closes, moves, or resizes the main or playlist window, changes playback,
  changes the current view or selection, or changes any saved setting other than leaving the
  existing fullscreen flag clear.
- The wire lines are exactly `visualization-fullscreen` and `visualization-windowed`; each parses
  back from its own line, and a trailing argument is refused with `unexpected argument "extra"
  after "visualization-fullscreen"` (and the `visualization-windowed` equivalent).
  `nostalgia --visualization-fullscreen extra` and `nostalgia --visualization-windowed extra`
  report the argument after the flag and exit 2 before the socket is resolved.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name both flags; `docs/usage.md` states the
  idempotent and closed-window rules; `docs/invariants.md` records the route and tests;
  `make check` passes, including the parser/help/README vocabulary cross-checks.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `visualization-fullscreen`, `visualization-windowed`,
`SetVisualizationFullscreen`: no wire or CLI route controls the mode, and no planned or finished
entry covers one. The existing paths are the field's `ToggleVisualizationFullscreen` double-click,
Escape's `ExitVisualizationFullscreen`, and the local close/open handlers that clear the flag; the
new setter is separate from all three. The queued `--set-note` entry touches notes, and the
pending `--playlist-window-shade`/`--playlist-window-unshade` plan touches the playlist window's
shade state — neither changes the visualization window's mode. Out of scope: opening or closing
the visualization window remotely, setting its position or size remotely, changing the local
double-click/Escape gestures, persisting the fullscreen flag across launches, and fullscreen for
the main or playlist window.

**Size.** Two protocol variants, one message, one idempotent handler beside the existing toggle,
two CLI flags, focused IPC/CLI/UI tests, and the doc updates — roughly a hundred and thirty
changed lines including tests.

### Move the saved-list reordering tests out of `save_list_tests.rs` into a focused `saved_list_order_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/save_list_tests.rs` (5,670 lines) is by far the repo's largest test file and
mixes several saved-list topics: the Save list panel and its naming, delete and rename, Playlists
row opening and playing, Apple Music mirroring, and the reordering of the saved lists. The seven
tests that cover one of those topics — reordering a saved list from the Playlists context menu's
`Move list up`/`Move list down`/`Move list to top`/`Move list to bottom` rows and their remote
`move-list-*` twins — sit in one contiguous block and pin one handler
(`handlers::save_list::move_selected_saved_list`). Move that block, unchanged, into its own
module so the reorder behavior can be read and changed without scrolling through the save-panel
and mirroring tests, continuing the test-module extractions the plan role has been writing.

**Approach and files.** Move these seven tests verbatim — bodies, assertions, comments, and
inputs unchanged — from `src/ui/tests/save_list_tests.rs` to a new
`src/ui/tests/saved_list_order_tests.rs`, in their current order. They are contiguous in the
source, after `delete_selected_saved_list_is_a_noop_off_the_playlists_view_or_without_a_saved_selection`
and before the `rename_list_selected_prefills_the_panel_with_the_rows_name` block:

- `move_selected_saved_list_swaps_neighbours_and_keeps_the_moved_row_selected`
- `move_selected_saved_list_to_edges_shifts_and_reselects`
- `remote_move_list_commands_reorder_the_selected_saved_list`
- `remote_move_list_to_edge_commands_shift_and_reselect`
- `remote_move_list_to_edge_commands_are_noops_off_playlists_at_edges_and_out_of_order`
- `remote_move_list_commands_are_noops_without_a_saved_neighbour`
- `move_selected_saved_list_is_a_noop_without_a_neighbour_or_in_stored_order`

The new module starts with a one-line `//!` doc naming its topic and `use super::*;`, like the
other extracted modules (for example `src/ui/tests/row_pitch_tests.rs`).

- `src/ui/tests/support.rs`: move the `player_showing_playlists(names: &[&str])` helper here from
  `save_list_tests.rs`, unchanged except for `pub(super)` visibility, beside the other shared
  player fixtures (`player_in_albums` and friends). The moved reorder tests need it, and the
  delete, rename, delete-list, Playlists-row, and remote open/play tests that stay in
  `save_list_tests.rs` keep using it through the existing `mod support; use support::*;` in
  `src/ui/tests/mod.rs`.
- `src/ui/tests/mod.rs`: register `mod saved_list_order_tests;` in the alphabetical list, after
  `mod save_preset_validation_tests;` and before `mod screen_tests;`.
- `docs/invariants.md`: the `**Pinned by.**` lists that name these tests carry the old path, so
  retarget exactly those entries from `(in `src/ui/tests/save_list_tests.rs`)` to
  `(in `src/ui/tests/saved_list_order_tests.rs`)`: the five under `## Browse row context menu`
  and the seven under `## Saved playlists` (the two lists overlap on five test names). No other
  invariant prose changes, because no guarantee changes.

**Acceptance criteria.**

- `cargo test --locked -- --list` names each of the seven moved tests exactly once, under
  `ui::tests::saved_list_order_tests`, and `grep -n` finds none of those seven function names in
  `src/ui/tests/save_list_tests.rs`.
- The moved test bodies are unchanged: the diff removes them from `save_list_tests.rs` and adds
  them to `saved_list_order_tests.rs` with identical lines, so the assertions still fail on the
  same wrong neighbor, edge, selection, or no-op; no test is renamed, rewritten, or added.
- `player_showing_playlists` has exactly one definition, in `support.rs`, and both
  `save_list_tests.rs` and `saved_list_order_tests.rs` compile against it; its body and the
  `sample_playlist()` fixture row it seeds are unchanged.
- Every `**Pinned by.**` entry naming one of the seven tests names
  `src/ui/tests/saved_list_order_tests.rs`, so the repo-hygiene test that checks each pin's file
  contains that test passes; no pin is left pointing at `save_list_tests.rs` for a moved test.
- `make check` passes after the move; no production source file, `docs/usage.md`, `README.md`, or
  settings behavior changes.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `saved_list_order_tests`, `player_showing_playlists`, and the seven test
names: no module, helper, or plan uses them, and no Planned entry, pending change, or finished
plan covers a `save_list_tests.rs` split (finished entries only add to that file). The waiting
`--set-note`, `--playlist-window-shade`, and `--visualization-fullscreen` plans touch no test
module. Out of scope: any behavior change, any new or edited test, splitting the mirroring tests
or the remaining `save_list_tests.rs` topics (another plan can take one of those next), the
`a_moved_saved_list_persists_its_new_order` persistence test in `settings_tests.rs`, and renames or
reordering of tests beyond the move.

**Size.** Roughly 460 moved lines, a one-line helper move, one module registration, and seven
doc-pin path edits — a mechanical extraction with no new logic, sized for one implementation run.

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
