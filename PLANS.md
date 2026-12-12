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

### Add the current track to a saved list from the command line with `--add-current-to-list <name>` (planned 2026-12-12 by the plan role)

**Goal.** The OPTIONS menu's `Add to list` row appends the current track — whatever is playing,
paused, or restored stopped — but only by opening the `ADD TO LIST` panel for the user to name a
list. The remote control can append the selected browse row (`--add-to-list`) and the whole showing
song list (`--add-all-to-list`), yet it cannot append the current track: a script with nothing
selected, or with the playing song's row not even in the showing list, has no route. Add
`nostalgia --add-current-to-list <name>` (wire name `add-current-to-list`), which appends the current
track's id to the saved list whose stored name matches ignoring ASCII case, exactly as the panel's
`Save` would after the OPTIONS row captured that id. It never opens the panel and changes no view,
selection, showing rows, or playback. A duplicate id adds another copy; the Playlists row count
follows; a signed-in mirrored target receives one Apple Music append carrying the id, while a
signed-out player or an unmirrored list sends no request and a failed request leaves the local
append in place. With no current track, a current `url:` stream, no saved list, or an unknown name,
nothing is appended and the reply is still `ok`.

**Approach.** The OPTIONS row already captures exactly the id this command needs, so this is a
small remote twin of `open_current_track_add_to_list` rather than a new lookup path.

- `src/ui/handlers/save_list/append.rs`: add `pub(in crate::ui) fn add_current_to_list(player: &
  mut WinampPlayer, name: &str) -> Task<Message>` beside `add_selected_to_list`. It reads
  `player.state.blocking_lock().current_track`, returns `Task::none()` when it is `None` or starts
  with `url:` (the same two refusals `open_current_track_add_to_list` makes), resolves the target
  with the existing `saved_playlist_index`, and appends through the existing private
  `append_song_at`, so the local append, row-count refresh, caller-name casing, persist sweep, and
  mirrored one-id request are the panel's. Leave `open_current_track_add_to_list`,
  `append_song_at`, and the panel submitters unchanged.
- `src/ui/message.rs`: add `AddCurrentToListRemote(String)` beside `AddAllToListRemote`,
  documented as the remote current-track append: it never opens the `ADD TO LIST` panel, works
  whatever view is showing, and is a no-op with no current track, a `url:` current track, or an
  unknown name.
- `src/ui/mod.rs`: dispatch `Message::AddCurrentToListRemote(name)` to
  `handlers::save_list::add_current_to_list(player, &name)`.
- `src/ipc/protocol/mod.rs`: add `Command::AddCurrentToList(String)` after `AddToList`.
  `src/ipc/protocol/line.rs` renders `add-current-to-list {name}`; `src/ipc/protocol/parse.rs`
  accepts it through `remainder_argument(trimmed, "add-current-to-list", "saved list name",
  Command::AddCurrentToList)` beside `add-to-list`; `src/ipc/protocol/dispatch.rs` maps it to
  `Message::AddCurrentToListRemote(name.clone())`.
- `src/cli/parse.rs`: map `--add-current-to-list` through a new `add_current_to_list_action`
  shaped like `add_to_list_action` (trimmed non-blank value with no control character, then
  `extra_or`) to `CliAction::Remote(Command::AddCurrentToList(name))`.
- `src/cli/mod.rs` adds `CliAction::AddCurrentToListArgument(Option<String>)` beside
  `AddToListArgument`; `src/cli/errors.rs` adds `add_current_to_list_argument_text` delegating to
  the shared `free_text_argument_text("--add-current-to-list", "saved list name", value)`;
  `src/main.rs` prints that text and exits 2 for the new arm. `src/cli/help.rs` adds
  `--add-current-to-list <name>` beside `--add-to-list <name>`.
- Tests. `src/ipc/tests.rs` adds `Command::AddCurrentToList("Morning Drive".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its `Message::AddCurrentToListRemote` mapping to
  `each_command_maps_to_its_player_message`, `"ok add-current-to-list\n"` to
  `an_accepted_reply_is_not_a_refusal`, and a focused
  `an_add_current_to_list_line_without_a_name_is_refused` mirroring the add-to-list malformed table
  (bare/blank, control characters, trimmed punctuation, unknown command). `src/cli/tests.rs`
  adds `add_current_to_list_takes_one_non_blank_name`,
  `add_current_to_list_argument_text_names_the_rule_and_the_typed_value`, the flag to
  `remote_flags_parse_to_their_commands`, and its extra-argument case to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`. In
  `src/ui/tests/add_to_list_tests.rs`, set the player's `current_track` from the test's
  `AppState` and add
  `add_current_to_list_remote_appends_the_current_id_with_the_panel_closed` (a current
  `song-1` differing from a selected `song-0`, an earlier target id, assert `song-1` follows it,
  the panel stays closed, and the view, selection, showing rows, and playback are unchanged);
  `add_current_to_list_remote_keeps_a_duplicate_and_the_targets_casing`;
  `add_current_to_list_remote_is_a_noop_without_a_current_track_a_url_track_or_an_unknown_name`
  (also no saved lists); and
  `add_current_to_list_remote_schedules_one_remote_append_and_none_signed_out` (signed-in mirrored
  list sends one request carrying the current id; signed out or unmirrored sends none).
- Docs. `README.md` and `docs/usage.md`'s remote flag runs add `--add-current-to-list <name>`
  beside `--add-to-list <name>`; `docs/usage.md`'s remote-control paragraph gains the current-track
  append and its no-ops beside `--add-to-list`, and the OPTIONS `Add to list` paragraph names the
  remote route that appends the same track without the panel; `docs/invariants.md`
  `## Saved playlists` adds an `add_current_to_list` bullet (same `append_song_at` core, **Enforced
  by** / **Pinned by** entries) and `## Command line` names the command, its wire line, and its
  `Message::AddCurrentToListRemote` mapping.

**Files touched.** `src/ui/handlers/save_list/append.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{mod,errors,parse,help}.rs`,
`src/main.rs`, `src/ipc/tests.rs`, `src/cli/tests.rs`, `src/ui/tests/add_to_list_tests.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With current track `song-1`, a showing `Songs` list whose selected row is `song-0`, and saved list
  `Commute` holding `song-a`, `nostalgia --add-current-to-list "Commute"` exits 0; `Commute` holds
  `song-a` followed by `song-1`, the `ADD TO LIST` panel stays closed, and the view, selected row,
  showing rows, playback, and every other saved list are unchanged. After the next settings write
  and a relaunch, the `user_playlist=Commute:…` line carries both ids.
- When the target already holds the current id, the command appends another copy at the end, and
  the stored target's own name casing is what the reply and remote request use.
- Against a signed-in mirrored `Commute`, the command sends one Apple Music append carrying the
  current id; signed out or unmirrored it sends no request, and a failed remote append leaves the
  local list appended and is reported on stderr rather than rolled back.
- With no current track, with a `url:` current track, with no saved list, or with an unknown list
  name, the command is accepted (the wire replies `ok add-current-to-list`, the CLI exits 0) and
  changes no saved list, panel, view, selection, showing rows, or playback.
- `nostalgia --add-current-to-list` with no value, a whitespace-only value, or a
  control-character-bearing value reports the free-text rule naming `--add-current-to-list` and
  exits 2; `nostalgia --add-current-to-list Commute extra` reports `extra` as an unexpected
  argument after `--add-current-to-list` and exits 2.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name `--add-current-to-list <name>`;
  `docs/invariants.md` names the command's wire line and handler; `make check` passes, including
  the repo-hygiene tests tying the parser, help text, README, and usage reference together.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `add-current-to-list`, `AddCurrentToList`, and `add_current_to_list`: no
match. The finished OPTIONS `Add to list` plan added the local panel opener
(`open_current_track_add_to_list`) and did not add a command; the remote `--add-to-list` appends the
showing song level's *selected* row, not the current track, and `--add-all-to-list` appends the
showing list, so neither covers a script whose current track has no selected row. The OPTIONS menu's
other rows already have a remote route (the toggles, the panel toggles, the track and seek jumps,
`--play-url`, `--bookmarks`, `--preferences`, `--file-info`, and `--about`; the `Close` row is
`--options`'s second press), and its `Add to list` row is the only one without one. The pending
`--select-row` plan and the waiting `Add list to list` entry touch other commands and rows. Out of
scope: opening the panel from the command line, appending a `url:` stream, and any change to the
OPTIONS row or the panel flow.

**Size.** One command variant with its line, parse, and message arms, one CLI flag with its
argument-error arm, one handler that reuses `append_song_at`, four focused UI tests, the protocol
and CLI test additions, and the doc updates — roughly a hundred and fifty changed lines including
tests.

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
