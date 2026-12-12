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

### Append every song in the showing list to a saved list with an `Add all to list` context row (planned 2026-12-12 by the plan role)

**Goal.** The browse row context menu's `Add to list` appends one row's song, so adding an
album's songs — or any other showing list's — to an existing saved list means opening the
`ADD TO LIST` panel once per song. Add an `Add all to list` row beside it: on `Songs`, `All
Songs`, and `Recently Played`, choosing it opens the same panel carrying every showing song id
in showing order, and naming a saved list appends all of them to exactly that list — earlier
ids keep their order, the appended ids follow in showing order, a duplicate id adds a second
copy, and the list's Playlists row count follows once. A signed-in list with a recorded Apple
Music copy receives one append carrying every id, in order. The single-row `Add to list`, the
remote `--add-to-list` command, and every other saved-list operation keep their current
behavior.

**Approach.**

- `src/ui/player.rs`: replace `add_to_list_song: Option<String>` with
  `add_to_list_songs: Vec<String>` (empty means no target), documented as the panel's captured
  ids in showing order; clear it with the rest in `close_transient_panels`.
- `src/ui/handlers/save_list/append.rs`: keep `open_add_to_list` capturing the selected row as
  a one-element Vec. Add `pub(in crate::ui) fn open_add_all_to_list(player) -> Task<Message>`:
  from `saveable_songs(player)`, return `Task::none()` while the list is loading, failed, or
  empty; otherwise capture every `song.id` in row order, close every transient panel, open
  `add_to_list_open`, clear the name and note, and focus/select the box exactly like the
  single-row opener. `add_to_list_submitted` appends the whole Vec through a new
  `append_songs_at(player, index, song_ids)`, which extends
  `saved_playlists[index].song_ids` with the ids in order, calls
  `sync_saved_playlist_row_count` once, and schedules the remote half: for exactly one id keep
  the existing `append_song_at`/`append_into`/`SavedListAppendSynced` path unchanged; for more,
  add `append_songs_into`, which calls `AppleMusicService::add_playlist_tracks` once with the
  whole slice and maps the result onto the new reply. Keep `add_selected_to_list` on the one-id
  path.
- `src/ui/handlers/save_list/append.rs`: add `saved_list_bulk_append_synced` — a failure logs
  `bulk_append_failure_report` naming the saved list and appended count, then calls
  `resync_saved_list_copy` once through the same stale-reply guard; a success changes no state
  — and the pure `bulk_append_failure_report` beside `append_failure_report`.
- `src/ui/message.rs`: add `AddAllToListSelected` beside `AddToListSelected`, and
  `SavedListBulkAppendSynced { name: String, appended: usize, result:
  Result<(), AppleMusicError> }` beside `SavedListAppendSynced`, both documented with the
  behavior above.
- `src/ui/mod.rs`: dispatch `AddAllToListSelected` to
  `handlers::save_list::open_add_all_to_list` and the new reply to
  `saved_list_bulk_append_synced`.
- `src/ui/message/context.rs`: add `BrowseContextAction::AddAllToList`, documented as drawn only
  on the three song levels and only while a saved list exists.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, push `("Add all to list",
  BrowseContextAction::AddAllToList)` directly after `Add to list` under the same
  `rows_are_songs(view) && saved_lists_exist` gates; map it in `browse_context_action` to
  `Message::AddAllToListSelected`. Update the function's doc list.
- `src/ui/views/add_to_list.rs`: update the module and panel docs to say the captured payload is
  one or more song ids in showing order; the drawn panel does not change.
- Tests: `src/ui/tests/add_to_list_tests.rs` updates the `add_to_list_songs` references and adds
  cases that the row opens the panel carrying every showing id on each of the three song levels,
  that no selection is needed, that a loading, failed, or empty list opens nothing, that
  submitting appends every id in showing order while keeping earlier ids and refreshing the
  sentinel count and saved snapshot, and that a duplicate id appends a copy.
  `src/ui/tests/browse_context_tests.rs` extends the `context_rows_for` cases with the row's
  presence, position, and absence off the song levels or with no saved list.
  `src/ui/tests/save_list_tests.rs` adds a signed-in mirrored bulk append pinning the single
  `POST /v1/me/library/playlists/{id}/tracks` and the body's ids in order, plus the bulk failure
  report.
- Docs: `docs/usage.md`'s `ADD TO LIST` paragraph adds what `Add all to list` does (every showing
  id, showing order, one panel, one Apple Music append); `docs/invariants.md` `## Browse row
  context menu` names the row and `## Saved playlists` records the bulk capture, local append,
  single-request remote append, failure resync, and the new tests.

**Acceptance criteria.**

- With `Songs` showing three songs and a saved list `Mix` holding `old`, choosing `Add all to
  list`, typing `mix`, and submitting leaves `Mix` holding `old`, `song-0`, `song-1`, `song-2` in
  that order, closes the panel, and makes the next settings snapshot store the four ids; doing it
  with an id already in the list adds a second copy. The same row works from `All Songs` and
  `Recently Played`, with no row selected, and adds their rows in showing order.
- `Add all to list` is drawn after `Add to list` only on `Songs`, `All Songs`, and `Recently
  Played` while at least one saved list exists; it is absent on every other level and with no
  saved list. Choosing it on a loading, failed, or empty list opens no panel and changes no list.
- Signed in with `Mix` mirrored to playlist `p.7`, submitting a three-id bulk append sends exactly
  one `POST /v1/me/library/playlists/p.7/tracks` whose body lists the three appended ids in order;
  a failed request logs one line naming `Mix` and the count and then resyncs that list's copy once;
  a signed-out player or an unmirrored list sends nothing.
- A single-row `Add to list`, including the remote `--add-to-list` command, still captures one id,
  appends it last, and settles through `SavedListAppendSynced` with its current report.
- `docs/usage.md` and `docs/invariants.md` describe the row and the bulk append; `make check`
  passes.

**Size.** One player field replacement, one message pair, one context row and its match arm, one
opener, a bulk append core and reply handler, test updates, and docs — a few hundred changed
lines including tests.

### Clear every saved stream bookmark from the command line with `--clear-bookmarks` (planned 2026-12-12 by the plan role)

**Goal.** The BOOKMARKS panel's `Clear all` button empties the settings-backed stream bookmark
list, but no remote command reaches that bulk action: `--bookmarks` toggles the panel and
`--delete-bookmark <url>` removes one URL. Add no-argument `--clear-bookmarks` (wire name
`clear-bookmarks`) that empties `WinampPlayer::bookmarks` without opening the panel and without
requiring it to be open — unlike the panel button. The panel's open or closed flag, the Play URL
panel and its box, the remembered last-played URL, playback, volume, selection, view, window, and
every other setting stay untouched. An already-empty list is a no-op that still exits 0; the next
settings write carries no `bookmark=` rows, and a cleared URL can be saved again. No new setting,
key binding, panel state, or persisted field is added.

**Approach.**

- `src/ui/handlers/bookmarks.rs`: extract the `player.bookmarks.clear()` step into a private
  `clear_saved_bookmarks(player)` helper; `clear_bookmarks` keeps its `bookmarks_open` guard and
  calls it. Add `pub(in crate::ui) fn clear_bookmarks_remote(player: &mut WinampPlayer) ->
  Task<Message>` that calls the same helper and returns `Task::none()`, never reading or writing
  `bookmarks_open`. Leave `remove_bookmark` and `delete_bookmark` unchanged.
- `src/ui/message.rs`: add `ClearBookmarksRemote` beside `ClearBookmarks`, documented as the
  remote clear that works with the panel open or closed and leaves every panel field alone.
- `src/ui/mod.rs`: dispatch `Message::ClearBookmarksRemote` to
  `handlers::bookmarks::clear_bookmarks_remote(player)`.
- `src/ipc/protocol/mod.rs`: add `Command::ClearBookmarks` after `DeleteBookmark`.
  `src/ipc/protocol/line.rs` renders `clear-bookmarks`; `src/ipc/protocol/parse.rs` accepts the
  bare word beside `bookmarks`; `src/ipc/protocol/dispatch.rs` maps it to
  `Message::ClearBookmarksRemote`.
- `src/cli/parse.rs`: map `--clear-bookmarks` directly to
  `CliAction::Remote(Command::ClearBookmarks)` beside `--bookmarks`, so no `CliAction` variant or
  `src/main.rs` arm is needed. `src/cli/help.rs` adds `--clear-bookmarks` to the remote block
  beside `--bookmarks`.
- Tests. `src/ipc/tests.rs` adds `Command::ClearBookmarks` to
  `every_command_parses_back_from_its_wire_line` and its mapping assertion to
  `each_command_maps_to_its_player_message` (asserting `Message::ClearBookmarksRemote`), adds
  `"clear-bookmarks now"` to `an_unknown_or_malformed_line_is_refused`, and adds
  `"ok clear-bookmarks\n"` to `an_accepted_reply_is_not_a_refusal`. `src/cli/tests.rs` adds
  `run(&["--clear-bookmarks"]) == CliAction::Remote(Command::ClearBookmarks)` to
  `remote_flags_parse_to_their_commands` and `["--clear-bookmarks", "extra"]` to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`; the existing parser/help and
  README inventory tests cover the new spellings. `src/ui/tests/bookmarks_tests.rs` adds
  `remote_clear_empties_the_list_with_the_panel_closed` (three saved URLs, panel closed, dispatch
  `Message::ClearBookmarksRemote`, then assert the list is empty and the panel stays closed and
  that the next `Message::ToggleTimeDisplay` save has no bookmarks),
  `remote_clear_keeps_an_open_panel_open_and_leaves_play_url_alone` (open the BOOKMARKS and Play
  URL panels with a typed box and a remembered last URL, dispatch the remote clear, and assert
  every panel flag, the box, and the last URL are unchanged while only the list emptied), and
  `remote_clear_on_an_empty_list_changes_nothing`.
- Docs. `README.md` and `docs/usage.md`'s remote flag runs add `--clear-bookmarks`;
  `docs/usage.md`'s BOOKMARKS panel paragraph and remote-control prose say it empties the whole
  saved list without opening or needing the panel and leaves the panel, Play URL, and playback
  untouched; `docs/invariants.md` `## Stream bookmarks` adds a `clear_bookmarks_remote` bullet
  (Enforced by and Pinned by entries) and `## Command line` names the command and its
  `Message::ClearBookmarksRemote` mapping.

**Files touched.** `src/ui/handlers/bookmarks.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{parse,help}.rs`, `src/ipc/tests.rs`,
`src/cli/tests.rs`, `src/ui/tests/bookmarks_tests.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With a running player holding three saved bookmarks and the BOOKMARKS panel closed,
  `nostalgia --clear-bookmarks` exits 0; the saved list is empty, the panel stays closed, and
  after the next settings write and a relaunch the settings file has no `bookmark=` row for any of
  the cleared URLs.
- The same command with the BOOKMARKS panel open leaves it open reading `No bookmarks`, with the
  Play URL panel and box and the remembered last-played URL unchanged; playback, volume,
  selection, view, window, and every other saved setting are unchanged.
- On an already-empty list, `--clear-bookmarks` exits 0 and changes nothing.
  `nostalgia --clear-bookmarks extra` reports `extra` as an unexpected argument after
  `--clear-bookmarks` and exits 2.
- `nostalgia --help` lists `--clear-bookmarks`; `README.md` and `docs/usage.md` name it; `make
  check` passes.

**Size.** One command variant with its line, parse, and message arms, one direct CLI flag arm and
help line, one handler that clears the list, three focused UI tests, and the doc updates — a few
dozen changed lines.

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
