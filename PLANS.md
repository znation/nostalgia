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

### Append the selected saved list's songs to a named saved list from the command line with `--add-list-to-list <name>` (planned 2026-12-12 by the plan role)

**Goal.** A saved list's `Playlists` row offers `Add list to list`, which opens
the `ADD TO LIST` panel carrying that list's stored ids, and the other append
routes (album, artist, and the planned group route) also have a direct remote
flag. Add `--add-list-to-list <name>`, with the wire command
`add-list-to-list <name>`, that appends every stored song id of the **selected**
saved list (the source) in stored order to the saved list whose stored name
matches `<name>` ignoring ASCII case (the target), without opening the `ADD TO
LIST` panel, switching view, changing the selection or showing rows, or
starting playback. No fetch is involved: both lists' ids are already in memory.

**Approach.** This is the remote twin of the landed `Add list to list` row,
using the row's source resolver and the append core its panel submit uses.

- `src/ui/handlers/save_list/append.rs`: add
  `pub(in crate::ui) fn add_list_to_list(player: &mut WinampPlayer, name: &str)
  -> Task<Message>` beside `add_all_to_list`. Resolve the selected Playlists row
  through `selected_saved_list`, clone that saved list's `song_ids` in stored
  order, and return `Task::none()` when the helper yields nothing or the source
  stores no ids. Resolve the target through `saved_playlist_index(player, name)`
  and push the cloned ids through the private `append_songs_at` core
  `add_to_list_submitted` uses, so a duplicate adds a copy, the target's
  Playlists sentinel count follows once, and a signed-in mirrored target gets
  one bulk Apple Music append. Cloning the source before the append makes a
  target named the same as the source append its own ids after its existing
  ones, like the panel route. No panel, fetch, view switch, or session check
  beyond the append's own mirroring. The `mod.rs` re-export
  `pub(in crate::ui) use self::append::*;` already exposes it.
- `src/ui/message.rs`: add `AddListToListRemote(String)` beside
  `AddAllToListRemote`, documented as the direct selected-list append above —
  never opening the panel, no fetch, no view/selection/playback change, and a
  no-op off `Playlists`, on a library playlist row, with no selected row, for a
  source list storing no ids, or for an unknown target name.
- `src/ui/mod.rs`: dispatch `Message::AddListToListRemote(name)` to
  `handlers::save_list::add_list_to_list(player, &name)`.
- `src/ipc/protocol/mod.rs`: add `Command::AddListToList(String)` after
  `AddArtistToList`, with the same doc style; `parse.rs`: a
  `remainder_argument(trimmed, "add-list-to-list", "saved list name",
  Command::AddListToList)` arm beside `add-artist-to-list` (the whole trimmed
  remainder is the target name, so spaces and punctuation survive); `line.rs`: a
  `format!("add-list-to-list {name}")` arm; `dispatch.rs`: map to
  `Message::AddListToListRemote(name.clone())`.
- CLI: `src/cli/mod.rs` gains `CliAction::AddListToListArgument(Option<String>)`
  beside `AddArtistToListArgument`; `src/cli/parse.rs` gains the
  `"--add-list-to-list" => return add_list_to_list_action(&first, args)` arm and
  an `add_list_to_list_action` helper built on `free_text_action` (the shape of
  `add_artist_to_list_action`); `src/cli/errors.rs` gains
  `add_list_to_list_argument_text` via `free_text_argument_text`;
  `src/cli/help.rs` lists `--add-list-to-list <name>` after
  `--add-artist-to-list <name>`; `src/main.rs` prints the new argument text and
  exits 2 on the argument-error branch; `README.md`'s Usage flag list gains the
  flag beside the other add commands.
- Tests. `src/cli/tests.rs`: add `add_list_to_list_takes_one_non_blank_name` and
  `add_list_to_list_argument_text_names_the_rule_and_the_typed_value` modeled on
  the `add_artist_to_list_*` pair, plus a `--add-list-to-list` row in
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
  `src/ipc/tests.rs`: add the command to
  `every_command_parses_back_from_its_wire_line` and
  `each_command_maps_to_its_player_message`, a wire-parse test like
  `an_add_artist_to_list_line_without_a_name_is_refused` (spaces survive, bare,
  blank, control-character, and unknown-suffix refusals), and an `ok`-echo entry
  in `an_accepted_reply_is_not_a_refusal`. `src/ui/tests/add_to_list_tests.rs`:
  reuse `add_list_to_list_player`, select its source sentinel row, and add
  `add_list_to_list_remote_appends_every_source_id_with_the_panel_closed` —
  assert the target keeps its earlier id and gains the source ids in stored
  order, the source and another saved list are unchanged, the target's sentinel
  count follows, the panel stays closed, and the view, selection, showing rows,
  shared `Songs` list, and playback are unchanged; add a duplicate/casing case,
  a self-target case, a signed-in case asserting one mirrored bulk append
  carrying every id, and no-op cases off `Playlists`, on a library row, with no
  selection, for an empty source, and for an unknown target.
- Docs. `docs/usage.md`: add `--add-list-to-list <name>` to the Remote control
  flag list and a sentence beside the `add-artist-to-list` paragraph describing
  the selected-source/target-name rule, the direct append with no panel, and the
  no-ops; add the free-text argument rule to the usage-error block beside
  `--add-artist-to-list`. `docs/invariants.md` `## Saved playlists`: add an
  `add_list_to_list` bullet beside `add_all_to_list` naming
  `selected_saved_list`, `append_songs_at`, and the new tests; extend
  `## Command line` beside `add-artist-to-list` with the wire/CLI paragraph.

**Acceptance criteria.**

- With `Playlists` showing and the saved list `Source` (`["song-a", "song-b"]`)
  selected, a remote `add-list-to-list target` appends those ids last, in stored
  order, to the saved list `Target` (`["song-d"]`), which becomes
  `["song-d", "song-a", "song-b"]`; the match ignores ASCII case, the source
  and every other saved list are unchanged, and the target's Playlists row count
  follows. A target that already stores `song-a` gains another copy, and naming
  the source itself appends its ids after its existing ones.
- A signed-in target with a recorded Apple Music id schedules exactly one bulk
  append carrying every source id; a signed-out player or an unmirrored target
  schedules none.
- The command opens no panel: `add_to_list_open` stays false, and the showing
  view, selected row, showing rows, shared `Songs` list, and playback are
  unchanged by a successful append.
- Off `Playlists`, on a library playlist row, with no selected row, for a source
  list storing no ids, or with a name no saved list carries, the command changes
  no list and schedules nothing; no fetch or Apple Music query is made in any
  case.
- The wire line `add-list-to-list Target List` parses to
  `Command::AddListToList("Target List")` and dispatches
  `Message::AddListToListRemote("Target List")`; a bare, blank, or
  control-character-bearing argument is refused with
  `add-list-to-list needs a saved list name` / `add-list-to-list takes a saved
  list name with no control characters`.
- `nostalgia --add-list-to-list "  Target  "` sends the trimmed name and exits 0
  against a running player; a missing, whitespace-only,
  control-character-bearing, or extra argument prints the two-line
  `--add-list-to-list` error and exits 2 before contacting the player.
- `--help`, `README.md`, and `docs/usage.md` name
  `--add-list-to-list <name>`, and the `src/repo_hygiene.rs` guards that compare
  help flags to README and `docs/usage.md` flags pass.
- `make check` exits 0 with clippy's `-D warnings` clean.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for `add-list-to-list`,
`AddListToListRemote`, and `add_list_to_list`: the only matches are the landed
context-menu row's action, message, opener, and tests; its done entry explicitly
lists a remote `--add-list-to-list` flag as out of scope. No Planned or pending
entry adds it (the pending group plan adds `--add-group-to-list`, a different
route). Out of scope: using a library playlist as the source (read-only and
needs its fetch), a two-argument source-and-target form, and changing the
context-menu row or its panel flow.

**Size.** One in-memory handler beside `add_all_to_list`, one message and its
dispatch, one wire command across three small match tables, one CLI flag with
its error text, three test files' additions, and three documentation files —
no new dependency, no fetch, and no UI change.

### Set or clear the track-name format from the command line with `--set-title-format <format>` and `--clear-title-format` (planned 2026-12-12 by the plan role)

**Goal.** The Preferences panel's title-format box is the only way to change
the saved `title_format=` naming: Enter stores the trimmed text and an empty
box restores the built-in `<number><artist> - <title>` naming that the window
title, the Now Playing bar, and the marquee render through
`presentation::format_track_text`. Every other note/preset/list setting has a
remote route, but a script driving a running player cannot set the text those
surfaces show: `docs/invariants.md`'s Settings-persistence section calls the
format UI-owned state, and its Command-line section has no command for it. Add
`set-title-format`/`--set-title-format <format>` and
`clear-title-format`/`--clear-title-format` beside `set-note`/`clear-note`, so
the same setting can be written and reset without opening or editing the
Preferences panel.

**Approach and files.**

- `src/ipc/protocol/mod.rs`: add `Command::SetTitleFormat(String)` and
  `Command::ClearTitleFormat` beside `SetNote`/`ClearNote`, documented as
  changing only `WinampPlayer::title_format` and never opening, closing, or
  editing the Preferences panel.
- `src/ipc/protocol/line.rs`: `format!("set-title-format {text}")` and
  `"clear-title-format"` in `Command::line`.
- `src/ipc/protocol/parse.rs`: a `remainder_argument(trimmed,
  "set-title-format", "format", Command::SetTitleFormat)` call and a
  `"clear-title-format" => Command::ClearTitleFormat` match arm (the
  inventory scanner reads both shapes).
- `src/ipc/protocol/dispatch.rs`: map them to
  `Message::SetTitleFormatRemote(text.clone())` and
  `Message::ClearTitleFormatRemote`.
- `src/ui/message.rs`: the two message variants beside
  `PreferencesTitleSubmitted`, commented like `SetNoteRemote`/`ClearNoteRemote`.
- `src/ui/handlers/preferences.rs`: `set_title_format_remote(player, text)`
  trims like the panel's submit and stores `Some(trimmed)` (or `None` for a
  blank text); a trimmed text carrying `\n` or `\r` changes nothing, matching
  the panel's refusal to save a line break. `clear_title_format_remote`
  stores `None`. Both return `Task::none()` and leave `preferences_open`,
  `preferences_title_text`, and `preferences_note` untouched.
- `src/ui/mod.rs`: route both messages to those handlers.
- `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/errors.rs`, `src/cli/help.rs`,
  and `src/main.rs`: a `SetTitleFormatArgument(Option<String>)` action, a
  `set_title_format_action` built on `free_text_action` (non-blank, trimmed, no
  control character), `set_title_format_argument_text`, the help line, and the
  status-2 error arm; `--clear-title-format` is a plain `CliAction::Remote`.
- Tests: `src/cli/tests.rs` (`set_title_format_takes_one_non_blank_format`,
  `set_title_format_argument_text_names_the_rule_and_the_typed_value`, plus the
  new cases in `remote_flags_parse_to_their_commands`); `src/ipc/tests.rs`
  (`a_set_title_format_line_without_a_format_is_refused`, both variants in
  `every_command_parses_back_from_its_wire_line`, and the dispatch cases in
  `each_command_maps_to_its_player_message`); `src/ui/tests/preferences_tests.rs`
  (`remote_title_format_sets_and_clears_without_touching_the_panel`).
- Documentation: add both flags to `README.md`'s remote flag list and to
  `docs/usage.md`'s Remote-control flag list, prose, command list, and
  argument-rules paragraph; add the commands and the new test names to
  `docs/invariants.md`'s `## Command line` guarantee and `**Pinned by.**` list.
  The existing README/help/usage vocabulary checks then cover the spellings.

**Acceptance criteria.**

- With a player running, `nostalgia --set-title-format "  %a - %t  "` exits 0
  and sends `set-title-format %a - %t`; the player's next window title reads
  `The Sample Band - Opening - nostalgia` and its Now Playing label reads
  `The Sample Band - Opening`, as the Preferences submit produces. The next
  settings snapshot carries `title_format()` `Some("%a - %t")`, and an open
  Preferences panel's flag, box text, and note are unchanged.
- `nostalgia --clear-title-format` on a player with a saved format restores
  the built-in naming (window title `1. The Sample Band - Opening - nostalgia`)
  and the next settings snapshot has `title_format()` `None`, so the file no
  longer carries a `title_format=` line. On a player with no format it exits 0
  and writes nothing.
- A missing, whitespace-only, or control-character-bearing `--set-title-format`
  value prints the shared two-line usage error naming `--set-title-format` and
  exits 2 before resolving the socket; an extra argument after the format, and
  any value after `--clear-title-format`, do the same.
- On the wire, `set-title-format %a - %t` parses to
  `Command::SetTitleFormat("%a - %t")` and round-trips through `line()`, and
  `clear-title-format` parses to `Command::ClearTitleFormat` and round-trips;
  a bare, blank, or control-bearing `set-title-format` line is refused with a
  one-line message, as is `clear-title-format extra`. Dispatch reaches
  `Message::SetTitleFormatRemote` and `Message::ClearTitleFormatRemote`.
- A direct `Message::SetTitleFormatRemote` carrying a line break leaves the
  saved format unchanged.
- `--help`, `README.md`, and `docs/usage.md` name both flags, and
  `docs/usage.md` says a set trims, keeps internal spaces, opens no panel,
  and that a clear restores the built-in naming; `make check` exits 0 with
  clippy's `-D warnings` clean.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for `title_format`,
`title-format`, `SetTitleFormat`, and `ClearTitleFormat`: the format exists as
the settings line, the Preferences box and submit, the preview helper, and the
presentation formatter, with no flag, wire command, or message. The finished
title-format entries added tokens (`%b`, `%y`, `%g`, `%c`, `%d`, `%r`) and the
live preview, not a remote route; the pending plans move one test and add the
group append flag, touching neither. Out of scope: the skin-path, output-device,
and keymap settings' remote routes, any token or formatting-semantics change,
and any change to the Preferences panel's own behavior or layout.

**Size.** Two wire commands, two messages, two small handlers, one CLI action
and its error text, and focused CLI/IPC/UI tests plus the doc lines — roughly
150 changed lines across a dozen files, every production edit one arm or one
short function beside the existing note commands.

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
