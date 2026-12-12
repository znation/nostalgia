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

### Move the selected saved list to the top or bottom from its context menu and the command line (planned 2026-12-12 by the plan role)

**Goal.** A saved list's `Playlists` row can be moved one place with `Move list up` and `Move list
down` and the matching remote flags, but moving the tenth list to the top means nine presses. Add
`Move list to top` and `Move list to bottom` to that row's context menu, directly after `Move list
down` and before `Delete list`, and remote `--move-list-to-top` / `--move-list-to-bottom` commands
that do the same. A chosen row moves the selected saved list to the requested edge of stored order,
shifts the lists it passes one place the other way, keeps the moved list's row selected at its new
position, and persists the new `user_playlist=` order — without fetching, contacting Apple Music,
changing the view, selection elsewhere, or playback.

**Approach.**

- `src/ui/handlers/browse/context.rs`: give `SavedListActions` two more flags, `can_move_to_top` and
`can_move_to_bottom`, documented like `RowMoveActions`: true only while the Playlists rows are in
stored order and the selected saved list is more than one place from that edge (`index > 1` and
`index + 2 < len`), because the one-place row already reaches an adjacent edge. In
`context_rows_for`'s Playlists branch, after `Move list down`, push `Move list to top` and then
`Move list to bottom` behind those flags, before `Delete list`. Add
`BrowseContextAction::MoveListToTop` and `MoveListToBottom` beside `MoveListDown`, with the same
saved-row-only documentation as `MoveListUp`, and map them in `browse_context_action`.
- `src/ui/screen/overlay.rs`: where `SavedListActions` is built from `selected_saved_list` and
`BrowseList::in_library_order`, fill the two new flags from the selected index and
`player.saved_playlists.len()` with the same edge rule.
- `src/ui/message/context.rs`: add `MoveListToTop` and `MoveListToBottom`, documented as publishing
the matching messages and drawn only on a saved-list sentinel row while the move would change
stored order.
- `src/ui/message.rs`: add `MoveSelectedSavedListToTop` and `MoveSelectedSavedListToBottom` beside
the up/down messages. Document that each moves the selected saved list to the first/last stored
position, shifting the lists between, rebuilds the sentinel rows, and keeps the moved row selected;
a no-op unless the Playlists view shows a selected saved-list sentinel, the rows are in stored
order, and the list is not already at that edge; no fetch, Apple Music request, playback, or view
change, and the shared persist sweep stores the new list order.
- `src/ui/mod.rs`: dispatch both messages to the existing move handler.
- `src/ui/handlers/save_list/manage.rs`: replace `move_selected_saved_list`'s `down: bool` with a
`pub(in crate::ui) enum SavedListMove { Up, Down, Top, Bottom }` whose destination is `index - 1`,
`index + 1`, `0`, or `len - 1`; after the existing selected-sentinel and `in_library_order` gates,
return no task when no destination exists or it equals the current index, otherwise rotate the
`player.saved_playlists` slice spanning the current and destination positions one step toward the
destination (`rotate_left` for a downward move, `rotate_right` for an upward move, which keeps the
one-place moves' swap), rebuild the sentinel rows through `refresh_saved_playlist_rows`, and
re-select the moved row at `library_rows + destination`. Remote ids and pending resolutions are
keyed by name and stay with their entries.
- CLI: `src/cli/parse.rs` adds `--move-list-to-top` and `--move-list-to-bottom` beside
`--move-list-down`; `src/cli/tests.rs` adds both to its parse table; `src/cli/help.rs` adds both to
the move-list line.
- IPC: `src/ipc/protocol/mod.rs` adds `Command::MoveListToTop` and `MoveListToBottom` with doc
comments, `line.rs` renders `move-list-to-top` / `move-list-to-bottom`, `parse.rs` parses both, and
`dispatch.rs` maps each to its message. `src/ipc/tests.rs` adds both to the command enumeration,
the message-mapping table, and the no-argument refusal table.
- Tests. `src/ui/tests/save_list_tests.rs`: add
`move_selected_saved_list_to_edges_shifts_and_reselects` with stored order
`["Alpha", "Beta", "Gamma", "Delta"]`: move `Gamma` to the top and assert the order becomes
`["Gamma", "Alpha", "Beta", "Delta"]`, the row selected is `Gamma` at the
first saved row, the library row and other saved lists' ids/remote ids are unchanged, and no task
is scheduled; then move `Beta` to the bottom and assert order
`["Gamma", "Alpha", "Delta", "Beta"]` with `Beta` selected at the last saved row. Extend the
remote-move test (or add one beside it) to send
`Command::MoveListToTop.message()` and `Command::MoveListToBottom.message()` and assert the same
outcomes, plus the no-op cases: off Playlists, a library playlist row, no selection, rows not in
stored order, a lone saved list, and a list already at the requested edge.
`src/ui/tests/browse_context_tests.rs`: extend the `SavedListActions` literals with the new flags and
`context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist` with four-flag cases:
`Alpha` (index 0 of four) draws neither up nor top, `Beta` draws up, down, and bottom but no top,
`Gamma` draws up, down, and top but no bottom, and `Delta` draws up and top but no down or bottom;
a lone saved list draws none of the four; update the saved-row sentinel check that passes
`Some(SavedListActions { .. })`.
- Docs. `README.md`: add both flags to the move-list line. `docs/usage.md`: the Playlists context
paragraph and the action summary name both rows, their position after `Move list down`, their
stored-order-only gate, that a to-edge row is absent when the one-place row reaches that edge, and
that choosing one moves the list to the edge, shifts the others, keeps it selected, and persists;
the remote paragraph describes `move-list-to-top`/`move-list-to-bottom`, their no-argument rule, and
their edge/gate no-ops; both remote flag lists gain them. `docs/invariants.md`: `## Browse row
context menu` records the two rows, their edge rule, actions, messages, and behavior and names the
new tests; `## Saved playlists` extends the `move_selected_saved_list` bullet to cover the edge
moves and the `SavedListMove` destinations; `## Command line` documents both commands; the
**Pinned by** lists in both sections gain the new test names.

**Files touched.** `src/ui/handlers/browse/context.rs`, `src/ui/screen/overlay.rs`,
`src/ui/message/context.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/handlers/save_list/manage.rs`, `src/cli/{parse,tests,help}.rs`,
`src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/ipc/tests.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/browse_context_tests.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the Playlists view showing stored order `[Alpha, Beta, Gamma, Delta]`, the saved rows' menus
offer the edge rows exactly as follows: `Alpha` neither up nor top; `Beta` up, down, and bottom but
no top; `Gamma` up, down, and top but no bottom; `Delta` up and top but neither down nor bottom. A
lone saved list draws none of the four, a library playlist row and every other level draw none, and
rows not in stored order draw none.
- Choosing `Move list to top` on `Gamma` closes the menu, makes stored order
`[Gamma, Alpha, Beta, Delta]`, and leaves `Gamma`'s saved row selected at the first saved position;
choosing `Move list to bottom` on `Beta` afterwards makes stored order
`[Gamma, Alpha, Delta, Beta]` and leaves `Beta` selected at the last saved position. In both cases
the library row, every other list's stored ids, every recorded remote id, the showing view, and
playback are unchanged, every other saved list keeps its relative order, and the action schedules no
task, fetch, panel, or Apple Music request.
- `--move-list-to-top` and `--move-list-to-bottom` send the wire lines `move-list-to-top` and
`move-list-to-bottom` and produce exactly the menu rows' moves, one-shot and local. Each takes no
argument, and a following argument is refused with the standard extra-argument error.
- Each command is a no-op without a selected saved-list sentinel on the Playlists view, on a library
playlist row, while the Playlists rows are sorted, reversed, shuffled, or row-moved, with a lone
saved list, and when the selected list is already at the requested edge; the remote `to-top` still
moves a list at index 1 to index 0, and `to-bottom` a list at `len - 2` to `len - 1`, because those
moves change the order even though the menu hides the row.
- After an edge move the shared persist sweep writes the new `user_playlist=` order with the moved
list first/last, and a mirrored list keeps its recorded remote id with no Apple Music request.
- `README.md`, `docs/usage.md`, and `docs/invariants.md` name both rows, both flags, their gates,
and their behavior, and `make check` passes. The rows use the existing context-menu row styling;
no new chrome or layout is introduced.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `Move list to top`, `Move list to bottom`, `MoveListToTop`,
`MoveListToBottom`, `move-list-to-top`, and `move-list-to-bottom`: no match, so no row, message,
command, or finished plan covers a saved list's edge move. The waiting `Add list to list` entry
adds a copy row and the waiting `--add-current-to-list` entry adds an append route; neither changes
saved-list order. Out of scope: drag reordering, any change to the existing one-place moves or
`Delete list`, and any visual chrome change.

**Size.** Two context actions, two menu rows behind existing saved-list flags, two messages and
their dispatch, one small destination enum replacing the move handler's boolean, two CLI flags and
two wire commands, focused menu/move/IPC/CLI tests, and four documentation updates — the same shape
as the already-landed `--select-row` plan and small enough for one run.

### Close whichever transient panel is showing from the command line with `--dismiss` (planned 2026-12-12 by the plan role)

**Goal.** A plain or Shift-held Escape press closes whichever transient panel is showing, and
`Message::EscapePressed` plus `handlers::window::escape_pressed` route that press to
`WinampPlayer::close_transient_panels`. The remote control can open a panel or the browse context
menu (`--options`, `--sort-menu`, `--file-info`, `--preferences`, `--jump-time`, `--jump-file`,
`--about`, `--bookmarks`, `--save-list`, `--save-preset`, `--play-url`, `--open-browse-context`),
but no command closes one generically: some panels only close by re-sending their own toggle, and
the browse context menu opened by `--open-browse-context` has no closing command at all. Add
`nostalgia --dismiss` (wire name `dismiss`), which closes whichever transient panel is showing
exactly as a plain or Shift-held Escape press does, and is a no-op when none is open. It never
opens a panel, exits the player, or touches the docked equalizer/library sections or the separate
playlist and visualization windows.

**Approach.** Add a no-argument `Command::Dismiss` variant beside the other panel commands and
route it through the existing Escape path rather than a second closer, so the key and the remote
command cannot drift. No new `Message`, handler, or player state is needed.

**Files touched.**

- `src/ipc/protocol/mod.rs`: `Command::Dismiss`, documented as closing the showing transient
  panel exactly like Escape and as a no-op with none open.
- `src/ipc/protocol/line.rs`: `Self::Dismiss => "dismiss".to_string()` in `Command::line`.
- `src/ipc/protocol/parse.rs`: a `"dismiss" => Command::Dismiss,` arm in `parse_line`; the
  function's trailing extra-token check then refuses a following argument in the standard form.
- `src/ipc/protocol/dispatch.rs`: `Self::Dismiss => Message::EscapePressed` in
  `Command::message`, with a comment naming the shared closer.
- `src/cli/parse.rs`: `"--dismiss" => CliAction::Remote(Command::Dismiss)` in `parse`'s match.
- `src/cli/help.rs`: `--dismiss` in `HELP_TEXT`'s remote list.
- `README.md`: `--dismiss` in the remote-command list in the Usage summary.
- `docs/usage.md`: `--dismiss` in the `## Remote control` invocation list, plus a clause in that
  section's per-command prose saying it closes whichever transient panel is showing (including the
  browse context menu) exactly like Escape, does nothing with none open, and leaves playback,
  browse state, the docked sections, and the separate windows alone.
- `docs/invariants.md`: extend `## Transient panel dismissal` (the remote route reaches
  `close_transient_panels` through the same `Message::EscapePressed`, and is a no-op with no panel
  open) and `## Command line` (the `dismiss` command takes no argument, parses back from its wire
  line, and refuses an extra one), and add the new tests to both sections' **Pinned by** lists.

**Tests.**

- `src/ipc/tests.rs`: add `Command::Dismiss` to `every_command_parses_back_from_its_wire_line`,
  `each_command_maps_to_its_player_message` (`Message::EscapePressed`), and the accepted-reply
  list next to `open-browse-context`.
- `src/cli/tests.rs`: `run(&["--dismiss"])` parses to
  `CliAction::Remote(Command::Dismiss)`, and `run(&["--dismiss", "now"])` is the standard
  `CliAction::ExtraArgument` naming `--dismiss` and `now`.
- `src/ui/tests/panels_tests.rs`: a remote-dismiss test that opens Options through
  `crate::ipc::Command::OptionsMenu.message()`, closes it with
  `crate::ipc::Command::Dismiss.message()` while asserting no work is scheduled and playback,
  mixer, and browse state are unchanged, and confirms a second dismiss with nothing open is a
  no-op.
- `src/ui/tests/browse_context_tests.rs`: extend the existing close test so the menu re-opened
  through `crate::ipc::Command::OpenBrowseContext.message()` closes from
  `crate::ipc::Command::Dismiss.message()`, leaving the selection and view unchanged — the panel no
  toggle command can close.

**Acceptance criteria.**

- With any one of About, Options, File info, Jump to time, Preferences, Save preset, Save list,
  Add to list, Play URL, Bookmarks, Sort, Jump to File, or the browse context menu showing,
  `nostalgia --dismiss` closes it and the panel's own reopen command shows it again on the next
  run; with none showing it exits 0 and changes nothing.
- A dismiss closes the browse context menu opened by `--open-browse-context`, leaves the selected
  row selected, and changes no view, rows, search state, playback, transport, mixer, or saved
  setting; the docked equalizer and library sections and the separate playlist and visualization
  windows keep their open state.
- A dismiss schedules no task and persists nothing: the settings file is unchanged and a relaunch
  starts with the same preferences.
- `nostalgia --dismiss now` exits with status 2 and the standard unexpected-argument error naming
  both `--dismiss` and `now`, before any socket is resolved.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name `--dismiss`, and the parser/help/wire
  cross-checks pass; `docs/invariants.md`'s two sections describe the shared route and list the
  new tests. `make check` passes.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `--dismiss`, `Dismiss`, `Command::Dismiss`, and `dismiss`-named commands:
no remote command exists, and no planned or finished entry covers one. The waiting
`--add-current-to-list` and saved-list move plans add saved-list routes only. Out of scope: a
per-panel close command, any change to Escape's keymap, and any change to the docked sections or
separate windows; those are not transient panels and Escape does not close them either.

**Size.** One command variant across the protocol's four small tables, one CLI arm, one help line,
four documentation updates, and focused IPC/CLI/UI tests — smaller than the already-landed
`--select-row` plan and well within one run.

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
