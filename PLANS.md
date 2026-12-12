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

### Set or clear a song's note from the command line with `--set-note <text>` and `--clear-note` (planned 2026-12-12 by the plan role)

**Goal.** Per-song notes are the one File info field the player lets a user write, and only the
panel's `Edit note` box can write one: no remote command sets or clears a note today, so a script
driving a running player cannot add an annotation the next launch restores. Add
`nostalgia --set-note <text>` (wire name `set-note <text>`) and `nostalgia --clear-note` (wire name
`clear-note`). Both act on the song the File info panel would name — the showing song list's
selected row (`Songs`, `All Songs`, `Recently Played`), otherwise the current track — exactly as
`file_info_track_id` resolves it. `set-note` stores the trimmed text as that song's note,
replacing an existing one; `clear-note` removes it. Neither opens, closes, or edits the File info
or Edit note panels, moves the selection or view, changes playback, or writes anything but the
note row. With no target both are no-ops; `clear-note` is also a no-op when the target has no
note. A no-op still answers `ok`, like the other remote commands that find nothing to change.

**Approach.** Reuse the panel's note write rather than reimplementing trim/replace/delete.

- `src/ui/handlers/file_info.rs`: add `pub(in crate::ui) fn set_note_remote(player: &mut
  WinampPlayer, text: &str) -> Task<Message>` and `pub(in crate::ui) fn clear_note_remote(player:
  &mut WinampPlayer) -> Task<Message>` beside `save_note`. Each resolves
  `player.file_info_track_id()` and returns `Task::none()` when it is `None`; `set_note_remote`
  calls `save_note(player, id, text.to_string())`, and `clear_note_remote` calls
  `save_note(player, id, String::new())`, so the trim, replacement, deletion, and state-write rules
  are the panel's, and the shared persist point after the message writes the file. Neither touches `file_info_visible`, `note_edit_open`, `note_edit_text`,
  `note_edit_note`, `current_view`, any list selection, or playback. Update `save_note`'s doc to
  name the remote callers.
- `src/ui/message.rs`: add `SetNoteRemote(String)` and `ClearNoteRemote` beside `SaveNote`,
  documented as the remote by-target note write and delete that never open either note panel.
- `src/ui/mod.rs`: dispatch `Message::SetNoteRemote(text)` and `Message::ClearNoteRemote` to the two
  handlers beside the `Message::SaveNote` arm; neither goes in the settings-persist skip list, so
  the shared save point writes the changed note.
- `src/ipc/protocol/mod.rs`: add `Command::SetNote(String)` and `Command::ClearNote` near
  `Command::FileInfo`, documented like the other by-value saved commands. `src/ipc/protocol/line.rs`
  renders `set-note {text}` and `clear-note`. `src/ipc/protocol/parse.rs` handles `set-note`
  through `remainder_argument(trimmed, "set-note", "note", Command::SetNote)` before the
  one-word split, so spaces and punctuation survive, and adds `"clear-note" =>
  Command::ClearNote` to the one-word match. `src/ipc/protocol/dispatch.rs` maps them to
  `Message::SetNoteRemote(text.clone())` and `Message::ClearNoteRemote`.
- `src/cli/mod.rs`: add `SetNoteArgument(Option<String>)`. `src/cli/parse.rs` adds `"--set-note" =>
  set_note_action(&first, args)` and `"--clear-note" => CliAction::Remote(Command::ClearNote)`, with
  `set_note_action` delegating to `free_text_action(flag, args, CliAction::SetNoteArgument,
  Command::SetNote)`; add `--set-note` to `trimmed_remote_argument`'s list of free-text flags.
  `src/cli/errors.rs` adds `set_note_argument_text` delegating to
  `free_text_argument_text("--set-note", "note", value)`; `src/main.rs` prints that text and exits
  2 for the new arm. `src/cli/help.rs` adds `--set-note <text>, --clear-note` beside `--file-info`.
- Tests. `src/ipc/tests.rs`: add `Command::SetNote("Great take".to_string())` and
  `Command::ClearNote` to `every_command_parses_back_from_its_wire_line`, their mappings to
  `Message::SetNoteRemote`/`Message::ClearNoteRemote` to
  `each_command_maps_to_its_player_message`, `"ok set-note Great take\n"` and `"ok clear-note\n"`
  to `an_accepted_reply_is_not_a_refusal`, and a focused
  `a_set_note_line_without_a_note_is_refused` mirroring the `save-list-as` malformed table: bare,
  blank, and control-character-bearing lines refused with `set-note needs a note` /
  `set-note takes a note with no control characters`, internal spaces and punctuation surviving a
  trim, and `clear-note extra` refused as an unexpected argument. `src/cli/tests.rs`: add
  `--clear-note` to `remote_flags_parse_to_their_commands`, add
  `set_note_takes_one_non_blank_note` (padded text trimmed, missing/blank/control values becoming
  `SetNoteArgument`, an extra argument reported as extra), add
  `set_note_argument_text_names_the_rule_and_the_typed_value`, and add the two flags' extra-argument
  cases to `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
  `src/ui/tests/file_info_tests.rs`: add
  `set_note_remote_saves_the_selected_rows_note_without_opening_the_panel` (select a row in a
  showing song list while a different track is current, dispatch `SetNoteRemote("  Great take  ")`,
  assert the selected song's map entry is `Great take`, the current track keeps its own note, both
  note-panel flags are unchanged, and the last settings snapshot contains
  `note-<selected-id>=Great take`); `set_note_remote_falls_back_to_the_current_track` (no selected
  row, assert the current track's note changes and the snapshot carries its row);
  `clear_note_remote_removes_only_the_targets_note_and_is_idempotent` (two noted songs, clear the
  target twice, assert only that entry is gone and the other remains); and
  `note_remote_commands_are_noops_without_a_target` (no selected row and no current track: no map
  change, no new snapshot, no panel or playback change).
- Docs. `README.md`'s remote flag run and `docs/usage.md`'s remote-control list add `--set-note
  <text>` and `--clear-note` beside `--file-info`; `docs/usage.md`'s File info/`Edit note` paragraph
  and its remote-control paragraphs name the two commands, their selected-row-else-current-track
  target, the trim/replace/delete result, the no-op cases, and that neither panel opens.
  `docs/invariants.md`'s `## File info panel` note bullet adds the remote route
  (`file_info_track_id` + `save_note`, no panel fields) and adds the new tests to that section's
  **Pinned by** list, and `## Command line` names both commands and their message mappings.

**Files touched.** `src/ui/handlers/file_info.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{mod,parse,errors,help}.rs`,
`src/main.rs`, `src/ipc/tests.rs`, `src/cli/tests.rs`, `src/ui/tests/file_info_tests.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**
- With a song row selected in `Songs`, `All Songs`, or `Recently Played` while a different track is
  current, `nostalgia --set-note "  Great take  "` returns 0 and the selected song's note is
  `Great take`: the next settings file write carries `note-<selected-id>=Great take`, and opening
  File info for that row draws the `Notes: Great take` line; the current track's own note is
  unchanged.
- With no selected row but a current track, the command writes that track's note and leaves every
  other note alone; with neither a selection nor a current track it changes no note and adds no
  settings write, while still reporting success.
- `nostalgia --clear-note` removes exactly the target's saved note, leaves every other note and
  every other setting untouched, and is a no-op (still success) when the target has no note or no
  target exists; a second clear changes nothing.
- `set-note` never opens, closes, or edits the File info or Edit note panel, never moves the row
  selection or browse view, never starts, stops, or reroutes playback, and never changes the
  current track; `clear-note` has the same rules.
- A note set through the command survives a settings round-trip: `Settings::from_text` of the
  written file restores the same `note-<id>` value.
- The wire lines are `set-note <text>` with the trimmed whole remainder as the text, and
  `clear-note` with no argument; bare, blank, or control-character-bearing `set-note` lines are
  refused with `set-note needs a note` / `set-note takes a note with no control characters`.
  `nostalgia --set-note` with no value, a whitespace-only value, or a control-character-bearing
  value prints the shared free-text refusal naming `--set-note` and exits 2; `nostalgia --set-note
  "Great take" extra` and `nostalgia --clear-note extra` report the argument after the flag and
  exit 2.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name both flags; `docs/usage.md` states the
  target and the no-op cases; `docs/invariants.md` records the route in `## File info panel` and
  `## Command line`; `make check` passes, including the parser/help/README vocabulary
  cross-checks.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `set-note`, `clear-note`, `SetNoteRemote`, `ClearNoteRemote`,
`Command::SetNote`, and `Command::ClearNote`: no wire or CLI route touches notes, and no planned or
finished entry covers one. The panel's `ToggleNoteEdit`/`NoteEditSubmitted`/`SaveNote` path is the
only writer, and this entry routes to its `save_note` core. The queued `--save-preset-as` and
`--play-list` entries touch presets and saved-list playback, and the saved-list move entry touches
stored order only — none writes notes. Out of scope: opening or prefilling the Edit note box,
resolving a target by name or id instead of File info's rule, editing notes for albums, artists,
or other non-song rows, note content with a line break (the wire refuses control characters), any
reading/listing command for notes, and any change to the File info panel's layout or to
`KnownTrack`.

**Size.** Two protocol variants, two messages, two thin handler wrappers over `save_note`, two CLI
flags sharing the free-text skeleton, focused IPC/CLI/UI tests, and the doc updates — roughly a
hundred and thirty changed lines including tests.

### Shade or unshade the playlist editor window from the command line with `--playlist-window-shade` and `--playlist-window-unshade` (planned 2026-12-12 by the plan role)

**Goal.** The main window has idempotent remote `shade` and `unshade` commands, and the separate
playlist editor window can be opened or closed remotely with `playlist-window`, but its own
rolled-up state has no remote route: only its own window chrome (the title bar's `□` button, a
double-click on its drag band, and the strip's `□` and double-click) flips it. A running player
driven from the command line therefore cannot roll the playlist
window up to its 14px strip or restore it. Add `nostalgia --playlist-window-shade` and
`nostalgia --playlist-window-unshade` (wire names `playlist-window-shade` and
`playlist-window-unshade`), which roll that window up or restore it and do nothing when it is
already in that mode, exactly as the main window's `--shade` and `--unshade` do. They share the
local toggle's handler, so they resize an open window to the strip or back, use
`playlist_window_target_size`, and persist `playlist_window_shaded=` through the existing settings
snapshot. They neither open nor close the window, and with no playlist window open they only set
the remembered shade state a later `--playlist-window` opens with.

**Approach.** Mirror the main window's idempotent remote pair rather than routing to the local
toggle. `handlers::window::toggle_playlist_window_shade` in
`src/ui/handlers/window/playlist.rs` already owns the flag flip, the open-id guard, and the
resize/min-size/resizable batch; add `set_playlist_window_shade(player, shaded: bool)` beside it
that returns `Task::none()` when `player.playlist_window_shaded` already equals `shaded` and
otherwise calls `toggle_playlist_window_shade`, the same shape as
`handlers::window::set_window_shade` in `src/ui/handlers/window/main_window.rs`. The local
`□`/double-click route keeps publishing the existing toggle message and is unchanged.

- `src/ipc/protocol/mod.rs`: `Command::PlaylistWindowShade` and
  `Command::PlaylistWindowUnshade` beside `Command::PlaylistWindow`, documented as the idempotent
  remote roll-up/restore of the playlist editor window.
- `src/ipc/protocol/line.rs`: the wire lines `playlist-window-shade` and
  `playlist-window-unshade` beside the `PlaylistWindow` arm.
- `src/ipc/protocol/parse.rs`: no-argument arms `"playlist-window-shade"` and
  `"playlist-window-unshade"` beside `"playlist-window"`, so an argument after either is refused
  by the existing extra-argument check.
- `src/ipc/protocol/dispatch.rs`: `PlaylistWindowShade => Message::SetPlaylistWindowShade(true)`
  and `PlaylistWindowUnshade => Message::SetPlaylistWindowShade(false)` beside the
  `PlaylistWindow` arm.
- `src/ui/message.rs`: `SetPlaylistWindowShade(bool)` beside `TogglePlaylistWindowShade`,
  documented as the remote `playlist-window-shade`/`playlist-window-unshade` request: roll up when
  true, restore when false, and do nothing when already in that mode, unlike the local toggle.
- `src/ui/mod.rs`: dispatch `Message::SetPlaylistWindowShade(shaded)` to
  `handlers::window::set_playlist_window_shade(player, shaded)`; no other player-state change.
- `src/cli/parse.rs`: `--playlist-window-shade => CliAction::Remote(Command::PlaylistWindowShade)`
  and `--playlist-window-unshade => CliAction::Remote(Command::PlaylistWindowUnshade)` beside
  `--playlist-window`.
- `src/cli/help.rs`: name both flags on the remote window line beside `--playlist-window`.

**Tests.**

- `src/ipc/tests.rs`: add both commands to `every_command_parses_back_from_its_wire_line` and their
  `Message::SetPlaylistWindowShade` mappings to `each_command_maps_to_its_player_message`.
- `src/cli/tests.rs`: add both flags to `remote_flags_parse_to_their_commands` and one of them to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
- `src/ui/tests/window_tests.rs`: `set_playlist_window_shade_is_idempotent` (with a playlist id
  stored and the window unshaded, `SetPlaylistWindowShade(false)` schedules no work; `true`
  schedules work and shades it; a second `true` schedules no work and leaves it shaded; `false`
  schedules work and restores it) and
  `set_playlist_window_shade_without_an_open_window_flips_only_the_flag` (no playlist id: `true`
  sets `playlist_window_shaded` and schedules no work; `false` clears it and schedules none).
- `src/ui/tests/toggle_persist_tests.rs`: `set_playlist_window_shade_saves_only_when_the_state_changes`
  (a shading `SetPlaylistWindowShade(true)` adds one snapshot with
  `playlist_window_shaded()` true; an immediate repeat adds none; `SetPlaylistWindowShade(false)`
  adds a second snapshot with it false).

**Acceptance criteria.**

- Against a running player whose playlist editor window is open unshaded at 700×500,
  `nostalgia --playlist-window-shade` exits 0 and the window becomes the 14px shade strip at that
  width, its title-bar row showing the current track's number, artist, label, and total time. A
  second `--playlist-window-shade` exits 0 and changes nothing (the window stays the strip); it
  must not restore the window the way a second local `□` press would.
- `nostalgia --playlist-window-unshade` on that strip exits 0 and restores the 700×500 window,
  resizable with the 550×320 minimum; a second `--playlist-window-unshade` exits 0 and changes
  nothing. Each real state change saves `playlist_window_shaded=` true or false through the
  existing snapshot, and a repeated same-direction command adds no save.
- With no playlist editor window open, either command exits 0, changes only the remembered shade
  state, and opens or closes no window; a later `nostalgia --playlist-window` opens the window as
  the strip after a shade and as the full window after an unshade.
- The commands leave the main window's shade, position, size, and visibility alone, as well as the
  playlist window's position and remembered size; they change no other setting, panel, browse
  list, or playback state.
- The local title-bar `□`, the drag-band double-click, and the shade strip's `□` and double-click
  still publish the toggle message and still flip the state both ways.
- The wire lines are exactly `playlist-window-shade` and `playlist-window-unshade` with no
  argument; a token after either is refused by the extra-argument check, and `nostalgia
  --playlist-window-shade extra` / `nostalgia --playlist-window-unshade extra` report `extra` as an
  unexpected argument after the flag and exit 2.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name both flags beside `--playlist-window`;
  `docs/usage.md` says they roll the playlist editor up or restore it, do nothing when it is
  already in that mode, and are saved like the local `□`; `docs/invariants.md` records the pair in
  `## Command line` and adds the remote publishers to the shade guarantee in `## Playlist window`,
  listing the new tests under `Pinned by.`; `make check` passes, including the parser/help/README
  vocabulary cross-checks.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `playlist-window-shade`, `playlist-window-unshade`,
`SetPlaylistWindowShade`, and `set_playlist_window_shade`: no command, message, handler, flag, or
plan uses them. `set_playlist_window_shaded` in `src/settings/fields.rs` is only the persistence
accessor for the same flag, not a command. The finished "Remote control: open and close the
playlist and visualization windows" plan added only the open/close toggle and did not cover shade.
The queued `--save-preset-as`, `--play-list`, and song-note entries touch no window route. Out of
scope: the visualization window's fullscreen remote twin, any new local key or mouse binding, and
any change to opening, closing, positioning, or resizing the playlist window.

**Size.** Two command variants across the protocol's four small tables, one message and its
dispatch to a new setter that delegates to the existing toggle, two CLI flags, focused IPC/CLI/UI
and persistence tests, and the doc updates — roughly a hundred and thirty changed lines including
tests, the same shape as the already-landed main-window `shade`/`unshade` remote plan.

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
