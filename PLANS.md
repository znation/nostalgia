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

### Select the numbered browse row from the command line with `--select-row <row>` (planned 2026-12-12 by the plan role)

**Goal.** Almost every row command the remote control offers acts on the showing browse list's
*selected* row — `open-selected`, `remove-selected`, `crop`, `play-album`, `play-artist`,
`play-next`, `add-album-to-list`, the `move-row-*` rows, `delete-list`, `rename-list` — but no
remote command selects a row. `move-selection-up`/`move-selection-down` only step relative to an
existing selection and are a no-op with nothing selected, `view` replaces the rows and clears the
selection, and `open-selected` requires a selection already. A script that opens a view therefore
cannot reach any of those commands. Add `nostalgia --select-row <row>`, which selects the showing
browse list's `<row>`th row, counting from 1 like the row numbers the lists draw, without opening
it: exactly what one press on that row does (the blue selection bar, revealed if it is off
screen), and nothing else. Selecting the row that is already selected leaves it selected and does
not open it, unlike a second click.

**Approach.**

- `src/ipc/protocol/mod.rs`: add `SelectRow(usize)` beside `MoveSelectionUp`/`MoveSelectionDown`,
  documented as the one-based row selected on whichever level is showing: it selects and reveals
  that row without opening, playing, fetching, or changing the view, and is a no-op with a row
  number past the list, an empty list, or a loading or failed list; one-shot, changing no setting.
- `src/ipc/protocol/line.rs`: render `Self::SelectRow(row) => format!("select-row {row}")` beside
  the `move-selection-*` arms.
- `src/ipc/protocol/parse.rs`: add a `"select-row"` arm beside `"move-selection-up"` that reads
  one argument, parses `usize`, and refuses a missing value (`select-row needs a row number from
  1 up`) or one that is not a whole number of 1 or more (`select-row row {value:?} is not a whole
  number from 1 up`, which also covers `0` and negatives); the shared trailing-token check after
  the match refuses an extra argument with the existing `unexpected argument … after …` message.
- `src/ipc/protocol/dispatch.rs`: map `Self::SelectRow(row) => Message::SelectRowRemote(row)`.
- `src/ui/message.rs`: add `SelectRowRemote(usize)` beside `MoveBrowseSelectionUp`/
  `MoveBrowseSelectionDown`, documented with the same no-open guarantee.
- `src/ui/mod.rs`: dispatch it to `handlers::browse::selection::select_row_remote`.
- `src/ui/handlers/browse.rs`: add `fn has_loaded_rows(&self) -> bool;` to the `ShowingList`
  trait and forward it to `BrowseList::has_loaded_rows` in the `impl<T> ShowingList for
  BrowseList<T>`, beside `select_row`.
- `src/ui/handlers/browse/selection.rs`: add `select_row_remote(player, row)`, the remote twin of
  `select_row`: take `row.checked_sub(1)` (a `None` is a no-op), take `showing_list(player)`,
  return `Task::none()` when `!has_loaded_rows()`, read its `epoch()`, call its `select_row(epoch,
  index)`, and schedule `scroll::reveal_browse_row(index)` only when that returns `Some(false)`
  (a selection that changed). It must ignore the `Some(true)` already-selected answer instead of
  calling `open_row`, so the remote command never opens a row; a `None` (out of range) is a no-op.
- `src/cli/parse.rs`: add `"--select-row" => return select_row_action(&first, args)` beside
  `--seek`, with `select_row_action` mirroring `seek_action`: parse the lossily rendered argument
  as `usize`, require `>= 1`, and otherwise return `CliAction::SelectRowArgument`, then `extra_or`
  the `Command::SelectRow(row)`.
- `src/cli/mod.rs` and `src/cli/errors.rs`: add `SelectRowArgument(Option<String>)` beside
  `SeekArgument` and `select_row_argument_text` printing, in the two-line `error_text` shape,
  `--select-row needs a row number from 1 up` for `None` and `--select-row takes a row number
  from 1 up, not {value:?}` for a typed value; `src/main.rs` prints it for the new variant.
- `src/cli/help.rs`: add `--select-row <row>` after `--move-selection-down` on the
  `--move-selection-up, --move-selection-down` line (or its own line), so the inventory and README
  guards see it.
- Tests. `src/ipc/tests.rs`: add `Command::SelectRow(1)` and `Command::SelectRow(12)` to
  `every_command_parses_back_from_its_wire_line`, `refusal("ok select-row 3\n",
  &Command::SelectRow(3))` to the accepted-echo list, and `Command::SelectRow(3).message()`
  matching `Message::SelectRowRemote(3)`; add a test refusing `select-row`, `select-row 0`,
  `select-row -1`, `select-row 1.5`, `select-row x`, and `select-row 2 extra`. `src/cli/tests.rs`:
  assert `run(&["--select-row", "1"])` and `run(&["--select-row", "3"])` are the remote command,
  the `SelectRowArgument` cases for missing, `0`, `-2`, `1.5`, and non-numeric values, the
  argument-text wording, and the extra-argument error. Add `src/ui/tests/select_row_tests.rs`
  (registered in `src/ui/tests/mod.rs`): `remote_select_row_selects_the_numbered_row_without_opening`
  (three loaded artists, nothing selected: the message leaves row 2 selected with
  `assert_message_schedules_no_work`, the view on `Artists`, and no songs stored or playing);
  `remote_select_row_does_not_open_the_already_selected_row` (select row 1 with a press, then send
  the remote message for row 1 twice: the row stays selected, the view stays `Artists`, and no
  task opens anything); `remote_select_row_beyond_the_rows_changes_nothing` (a row past the end, a
  loading list, a failed list, and an empty list: the selection and view are unchanged and no task
  is scheduled); and `remote_select_row_reveals_the_selected_row` (a row past the viewport bottom
  schedules the same reveal `assert_task_reveals_browse_row` checks for a selection step). Cover
  a song level in one of these (for example an `AllSongs` list with a row selected) so the shared
  `ShowingList` path is exercised on both a browse level and a song level.
- Docs. `docs/usage.md`: add `--select-row <row>` to the remote-control flag list beside
  `--move-selection-down`, add a sentence after the `move-selection-up`/`move-selection-down`
  prose naming the 1-based row, the selection-only effect, the reveal, the idempotent
  already-selected behavior, and every no-op, and add its missing/zero/non-numeric/extra-argument
  rule beside the `--seek` rule. `README.md`: add `--select-row <row>` beside
  `--move-selection-down` in the Usage flag list. `docs/invariants.md` `## Browse selection`:
  name the remote `select-row` command beside the `open-selected` route in the guarantee and
  `Enforced by` prose, and add the new test names to its `Pinned by` list.

**Files touched.** `src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{mod,parse,errors,help}.rs`,
`src/main.rs`, `src/ui/{message,mod}.rs`, `src/ui/handlers/browse.rs`,
`src/ui/handlers/browse/selection.rs`, `src/ipc/tests.rs`, `src/cli/tests.rs`,
`src/ui/tests/{mod.rs,select_row_tests.rs}`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `Artists` loaded, nothing selected, and the window showing, `nostalgia --select-row 3`
  exits 0 and the third artist row draws the blue selection bar (scrolling it into view when it is
  off screen); the view stays `Artists`, the rows and their order stay as they were, no album
  fetch starts, no song plays, and no setting or saved list changes.
- The same command on a song list (`Songs`, `All Songs`, or `Recently Played`) selects that song
  row without playing it or changing the Now Playing bar, and on the `Genres`, `Years`,
  `Composers`, `Playlists`, `Albums`, `All Albums`, and `Recently Added` levels selects that level's
  row without opening it.
- `--select-row 2` twice leaves row 2 selected and opens nothing the second time: the view, rows,
  and playback are unchanged, exactly one selection happened, and no task is scheduled by the
  repeat. A row number past the showing list's rows, an empty list, and a loading or failed list
  each change nothing and are accepted (the wire replies `ok select-row <row>`, the CLI exits 0).
- `select-row <row>` is the canonical wire line and parses back to `Command::SelectRow`; a
  missing value, `select-row 0`, a negative, a non-numeric, a fractional, or an extra token is
  refused with the `select-row` message and changes nothing. `--select-row` without a usable row,
  followed by an extra argument, or given a zero, negative, fractional, or non-numeric value exits
  with status 2 naming the flag and typed value without connecting to the player.
- `--help`, `README.md`, and `docs/usage.md` list `--select-row <row>`, the usage prose names the
  same effect and no-ops, and `make check` passes.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `select-row`, `SelectRowRemote`, `select_row_remote`, and
`SelectRowArgument`: none exists. `Message::SelectRow { epoch, index }` is the rendered-row press
whose second delivery opens the row, and `--move-selection-up`/`--move-selection-down` step the
selection relative to where it already is, so neither gives a script a way to pick a row by
number; `--open-selected` needs a selection already and `--view` clears it. No entry in
`## Planned`, and no finished plan, adds a numbered selection command: the queued group-level
add row and the landed remote `play-group` and `add-artist-to-list` commands all touch different
vocabulary. Out of scope: changing the row press, the
keyboard selection keys, or any command that acts on the selected row.

**Size.** One enum variant, one line/parse/dispatch arm each, one message and its dispatch, one
trait method and its impl arm, one handler, one CLI flag with its error text, focused IPC/CLI
assertions plus one four-test UI module, and three documentation updates — a few hundred changed
lines including tests, comparable to the landed `--play-album` remote command.

### Add the right-clicked saved list's songs to another saved list from its context menu (planned 2026-12-12 by the plan role)

**Goal.** A saved list's `Playlists` row can be played, renamed, moved, and deleted, but copying its
stored songs into another saved list means opening the list, then using `Add all to list` from the
resulting Songs view. Add `Add list to list` directly after `Play list` on a saved list's
`Playlists` row (never on a library playlist row): choosing it opens the `ADD TO LIST` panel
carrying that saved list's stored song ids in stored order, without opening the list, switching
view, changing the selection, or starting playback. The panel's existing `Save` then appends those
ids to the named saved list exactly as its other bulk append routes do, including the mirrored
Apple Music append.

**Approach.** A saved list's song ids are already in memory, so this is the in-memory twin of
`Add all to list`, not a fetch path.

- `src/ui/message/context.rs`: add `BrowseContextAction::AddListToList` beside `PlayList`,
documented as appending the selected saved list's stored songs to another saved list through the
`ADD TO LIST` panel, drawn only on a saved-list sentinel row, and publishing
`Message::AddListToListSelected`.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`'s `Playlists` branch, after pushing the
`Play list` row, push `Add list to list` with `BrowseContextAction::AddListToList` when
`saved_list.is_some()` (the caller passes `None` for a library playlist row, so the read-only
library integration never draws it), and map the action to `Message::AddListToListSelected` in
`browse_context_action`. Extend the function's doc comment's Playlists sentence.
- `src/ui/message.rs`: add `AddListToListSelected` beside `AddAllToListSelected`, documented as
opening the `ADD TO LIST` panel for the selected saved list's stored ids without changing the view,
selection, rows, or playback, and as a no-op off `Playlists`, on a library playlist row, with no
selected row, or for a saved list storing no ids.
- `src/ui/mod.rs`: dispatch `Message::AddListToListSelected` to
`handlers::save_list::open_add_list_to_list`.
- `src/ui/handlers/save_list/append.rs`: add `open_add_list_to_list(player)`: resolve the selected
row through `selected_saved_list` (the same helper `Rename list` and `Delete list` use), clone that
saved list's `song_ids` in stored order, return `Task::none()` when the helper yields nothing or the
list is empty, otherwise open through the existing private `open_add_to_list_for`. It schedules no
fetch and no Apple Music request, exactly like `open_add_all_to_list`.
- Tests. `src/ui/tests/browse_context_tests.rs`: in
`context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist`, expect
`AddListToList` directly after `PlayList` for every `Some(_)` saved-list action set and its absence
for `None` and for every other level; add
`an_add_list_to_list_row_opens_the_panel_for_the_saved_lists_stored_ids`: show `Playlists` with two
saved lists (source storing two ids), right-press the source sentinel row, choose the action through
`run_context_action` with `"AddListToListSelected"`, and assert the menu closes, the panel opens
with both ids in stored order and an empty name box and no note, and the showing view, selection,
rows, shared `Songs` list, and playback are unchanged. In `src/ui/tests/add_to_list_tests.rs`, add
`add_list_to_list_submitted_appends_every_source_id_to_the_named_target`: with source
`["song-a", "song-b"]` and target `["song-d"]`, submit the target name and assert the target
becomes `["song-d", "song-a", "song-b"]`, the source is unchanged, the target's `Playlists` row
count follows, and a signed-in mirrored target receives one bulk append carrying both ids; add
no-op cases off `Playlists`, on a library playlist row, with no selected row, and for an empty saved
list.
- Docs. `docs/usage.md`: the `Playlists` sentence and the context-menu paragraph name
`Add list to list` on a saved list's row, its position after `Play list`, its saved-row-only gate,
that it opens the append panel with the list's stored ids without opening the list, switching view,
changing selection, or playing, and that saving appends them to the named list.
`docs/invariants.md` `## Browse row context menu`: record the row, its label, saved-row-only gate,
message, in-memory source ids, no-fetch/no-play behavior, and name the new tests beside the existing
saved-list row tests.

**Files touched.** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/save_list/append.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/tests/add_to_list_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With `Playlists` showing and a saved list's row right-clicked, the menu lists `Add list to list`
directly after `Play list`; a library playlist row and every other browse level draw no such row.
- Choosing the row closes the menu and opens `ADD TO LIST` carrying that saved list's stored song
ids in stored order, with an empty, focused name box and no note; the showing view, selected row,
showing rows, shared `Songs` list, and playback are unchanged, and opening the row schedules no
fetch or Apple Music request.
- Saving a target name appends every captured id to that saved list in that order after its
existing ids (a duplicate id already in the target adds another copy), the target's `Playlists` row
count follows, the source saved list and its row are unchanged, and a signed-in mirrored target
receives one Apple Music bulk append carrying the same ids.
- The action is a no-op on a library playlist row, off `Playlists`, with no selected row, or for a
saved list storing no ids: it opens no panel and changes no list, view, selection, or playback.
- `docs/usage.md` and `docs/invariants.md` name the row, its gate, and its behavior, and `make
check` passes.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `Add list to list`, `AddListToList`, `add_list_to_list`, and
`add-list-to-list`: no match, so no existing row, message, or finished plan covers this. The pending
`--select-row` plan adds a remote selection command, and the waiting group-level add row covers
`Genres`/`Years`/`Composers`, not a saved list's row. Out of scope: a remote
`--add-list-to-list` flag, copying a library playlist's songs (that needs its fetch), and any change
to the existing `Open`, `Play list`, `Rename list`, `Move list up`/`Move list down`, or
`Delete list` rows.

**Size.** One action variant, one menu row drawn from the existing saved-list selection, one message
with its dispatch, one in-memory panel opener beside `open_add_all_to_list`, focused context-menu and
append tests, and two documentation updates — a small change that reuses the panel's existing
submit and mirroring.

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
