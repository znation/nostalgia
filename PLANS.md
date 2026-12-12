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

### Save the current equalizer curve as a named custom preset from the command line with `--save-preset-as <name>` (planned 2026-12-12 by the plan role)

**Goal.** The equalizer's `Save preset…` row opens a naming panel, and only pressing Enter or its
`Save` button there can save the live curve under a name. The remote control can apply a preset
(`--eq-preset <name>`), rename the applied custom (`--rename-preset <name>`), and delete a custom
by name (`--delete-preset <name>`), but it cannot save one: a script driving a running player can
change the curve yet has no route to store it under a name without a keyboard on the panel. Add
`nostalgia --save-preset-as <name>` (wire name `save-preset-as <name>`), which saves the equalizer's
current preamp and band gains as a custom preset exactly as the panel's `Save` does after its name
box is filled: an existing custom with that name (ASCII-case-insensitive) has only its curve
replaced in place, keeping the stored name and position, while a new name appends a row at the end.
It never opens or edits the Save preset panel, never applies the saved curve, and never changes the
live curve, ON/AUTO, the applied custom, `eq_preset`, the pick list, playback, or any other saved
preset.

**Approach.** The panel's submit already contains the save body; split it so the remote route shares
it rather than reimplementing the replace-or-append rule.

- `src/ui/handlers/save_preset.rs`: extract a private `store_custom_preset(player, name) -> bool`
  from `save_preset_submitted` after its name validation. It assumes a checked name, returns `false`
  for a built-in name (any ASCII case), reads the applied curve from
  `player.state.blocking_lock()` as `(eq_preamp, eq_bands)`, builds `CustomPreset::from_curve`, and
  either replaces the existing case-insensitive match's `preamp`/`bands` in place or pushes the new
  preset; it returns `true` when a save happened. `save_preset_submitted` keeps its own
  `naming::checked_name_or_note` and `BUILT_IN_NAME_NOTE` handling and calls the helper. Add
  `pub(in crate::ui) fn save_preset_by_name(player: &mut WinampPlayer, name: &str) -> Task<Message>`:
  it trims and validates through `naming::checked_name`, returns `Task::none()` for blank,
  colon-bearing, or line-break names, and otherwise calls the helper; like
  `delete_preset_by_name` and `rename_applied_preset`, it never reads or writes
  `save_preset_open`, `save_preset_name`, `save_preset_note`, `delete_preset_open`, or
  `rename_preset_target`, schedules no backend call, and lets the shared persist sweep store the
  changed `custom_eq_presets`.
- `src/ui/message.rs`: add `SavePresetAsRemote(String)` beside `ToggleSavePreset`, documented as the
  remote by-name save: it saves the live curve without the panel, replaces a matching custom in
  place, is a no-op for a built-in or an unusable name, and touches no panel field or equalizer
  state beyond the saved list.
- `src/ui/mod.rs`: dispatch `Message::SavePresetAsRemote(name)` to
  `handlers::save_preset::save_preset_by_name(player, &name)` beside the existing preset arms.
- `src/ipc/protocol/mod.rs`: add `Command::SavePresetAs(String)` after `SavePreset`, documented like
  `SaveListAs` as the by-name save without opening its panel. `src/ipc/protocol/line.rs` renders
  `save-preset-as {name}`. `src/ipc/protocol/parse.rs` handles it before the whitespace split through
  `remainder_argument(trimmed, "save-preset-as", "preset name", Command::SavePresetAs)` beside
  `save-list-as`, so a name's spaces and punctuation survive. `src/ipc/protocol/dispatch.rs` maps it
  to `Message::SavePresetAsRemote(name.clone())`.
- `src/cli/parse.rs`: add `--save-preset-as` to the remote flags and a `save_preset_as_action`
  shaped like `delete_preset_action` (`trimmed_remote_argument`, then `extra_or`, then
  `Command::SavePresetAs`). `src/cli/mod.rs` adds
  `CliAction::SavePresetAsArgument(Option<String>)`; `src/cli/errors.rs` adds
  `save_preset_as_argument_text` delegating to the shared
  `free_text_argument_text("--save-preset-as", "preset name", value)`; `src/main.rs` prints that
  text and exits 2 for the new arm. `src/cli/help.rs` adds `--save-preset-as <name>` beside
  `--save-preset`.
- Tests. `src/ipc/tests.rs` adds `Command::SavePresetAs("My Studio".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its `Message::SavePresetAsRemote` mapping to
  `each_command_maps_to_its_player_message`, `"ok save-preset-as My Studio\n"` to
  `an_accepted_reply_is_not_a_refusal`, and a focused
  `a_save_preset_as_line_without_a_name_is_refused` mirroring the `save-list-as` malformed table
  (bare/blank, control characters, trimmed punctuation surviving) with the `preset name` wording.
  `src/cli/tests.rs` adds `save_preset_as_takes_one_non_blank_name`,
  `save_preset_as_argument_text_names_the_rule_and_the_typed_value`, the flag to
  `remote_flags_parse_to_their_commands`, and its extra-argument case to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`. In
  `src/ui/tests/named_preset_tests.rs`, add
  `save_preset_as_remote_saves_the_live_curve_with_the_panel_closed` (apply a built-in curve, set
  the panel open with a typed name and a note, dispatch `SavePresetAsRemote("  Very Fuzzed ")`,
  assert one custom named `Very Fuzzed` with the applied preamp and bands, the panel and its fields
  unchanged, no applied custom, no new backend call, and the store's next snapshot carrying
  `eq_custom_preset=Very Fuzzed:`);
  `save_preset_as_remote_replaces_a_matching_custom_and_keeps_its_stored_name` (an earlier
  `My Studio` curve plus another custom; send `"my studio"` and assert only the first curve changes,
  its name stays `My Studio`, and both positions stay);
  `save_preset_as_remote_is_a_noop_for_a_builtin_or_an_unusable_name` (built-in `Rock` in any case,
  `Bad:Name`, whitespace-only, and a line break change nothing and keep the panel as it was); and
  `save_preset_as_remote_leaves_the_equalizer_and_other_presets_alone` (ON/AUTO, live curve,
  `eq_preset`, applied custom, other presets, and the saved list's unrelated entries unchanged).
- Docs. `README.md` and `docs/usage.md`'s remote flag runs add `--save-preset-as <name>` beside
  `--save-preset`; `docs/usage.md`'s equalizer paragraph names the remote by-name save beside
  `--rename-preset` and `--delete-preset`, and its remote-control/argument-rule paragraphs describe
  the wire line, the replace-or-append result, and the no-ops. `docs/invariants.md`
  `## Save preset panel` adds a `save_preset_by_name` bullet (shares `store_custom_preset` with
  `save_preset_submitted`, never panel fields, persist sweep) with its **Enforced by** / **Pinned
  by** entries, and `## Command line` names the command, its wire line, and its
  `Message::SavePresetAsRemote` mapping.

**Files touched.** `src/ui/handlers/save_preset.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{mod,errors,parse,help}.rs`,
`src/main.rs`, `src/ipc/tests.rs`, `src/cli/tests.rs`, `src/ui/tests/named_preset_tests.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a live curve of preamp `-1` and bands `[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]`, a fresh player, and a
  settings store attached, `nostalgia --save-preset-as "  Very Fuzzed  "` exits 0; the saved preset
  list gains `Very Fuzzed` with exactly that preamp and those bands, the Save preset panel stays
  closed, the live curve and pick-list selection stay as they were, and the next settings write
  carries the custom under `eq_custom_preset=` so a relaunch offers it.
- When a saved custom `My Studio` already holds a different curve, sending `my studio` leaves one
  row named `My Studio` at its stored position with the live curve, adds no duplicate, and leaves
  every other saved custom untouched.
- Sending a built-in's name (any ASCII case), `Bad:Name`, a whitespace-only name, or a name carrying
  a line break is accepted by the command (the CLI exits 0 for a non-blank value) but changes no
  saved preset, panel field, live curve, applied custom, or setting.
- The command schedules no equalizer forward: after it, the audio backend has received no new
  curve beyond what the prior local actions sent, and ON/AUTO, `eq_preset`, and the pick-list label
  are unchanged.
- The wire line is `save-preset-as <name>` with the trimmed whole remainder as the name; bare,
  blank, and control-character-bearing lines are refused with
  `save-preset-as needs a preset name` / `save-preset-as takes a preset name with no control
  characters`. `nostalgia --save-preset-as` with no value, a whitespace-only value, or a
  control-character-bearing value reports the free-text rule naming `--save-preset-as` and exits 2;
  `nostalgia --save-preset-as "My Studio" extra` reports `extra` as an unexpected argument after
  `--save-preset-as` and exits 2.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name `--save-preset-as <name>`;
  `docs/invariants.md` names the command's wire line and handler; `make check` passes, including the
  repo-hygiene tests tying the parser, help text, README, and usage reference together.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `save-preset-as`, `SavePresetAs`, `save_preset_by_name`, and
`save preset as`: no match. The local `Save preset…` panel already saves by name, but no remote
command reaches that save; the remote `eq-preset` applies, `rename-preset` renames the applied
custom, and `delete-preset` removes by name, so the save route is the one missing sibling. The
waiting `--add-current-to-list` and saved-list move-to-top/bottom entries are list commands and
touch neither presets nor the equalizer, so this plan runs alongside them. Out of scope: opening or
changing the Save preset panel, applying the saved curve, Apple Music (custom presets are local
only), and any change to the rename/delete preset routes or the pick list.

**Size.** One extracted helper, one remote handler, one message with its dispatch, one wire command
with its line/parse/dispatch arms, one CLI flag with its argument-error arm, focused preset/IPC/CLI
and persistence tests, and the doc updates — roughly a hundred and fifty changed lines including
tests, the same shape as the already-landed `--save-list-as` plan.

### Play a saved list by name from the command line with `--play-list <name>` (planned 2026-12-12 by the plan role)

**Goal.** The Playlists level's `Play list` row loads a library or saved list's songs and starts its
first song, and `--play-list` should give the remote control the same saved-list route by name.
`--open-list <name>` loads a saved list but starts nothing, and following it with `--play` does
not cover a script: while a track is already playing, `--play` restarts that current track instead
of the list, so a running player cannot be told to start a saved list without a third `--stop`.
The already-landed `--play-group` plan crossed that same gap for genre, year, and composer rows by
spelling the selected-row play remotely (`PLANS-DONE.md`: "that two-step route does not cover a
script"); this is its saved-list twin. Add `nostalgia --play-list <name>` (wire name `play-list
<name>`), which resolves the saved list whose stored name matches ignoring ASCII case, switches to
the Songs view with its ids in saved order under the stored name as origin, and starts the first
resolved song exactly as that list's `Play list` row does. An unknown name is a no-op, an empty
list shows an empty Songs view and starts nothing, and the command never edits a saved list, opens
no panel or context menu, and sends no Apple Music request.

**Approach.** The row's playback path already exists as `play_saved_list` in
`src/ui/handlers/save_list/open.rs` (currently reached from
`handlers::browse::selection::play_selected_playlist` through `playlist_selected`), so the command
routes to that helper and shares its resolution, timeout, origin, and reply guards rather than
reimplementing them. Add a `Message::PlaySavedList(String)` that
`src/ui/mod.rs` dispatches to `handlers::save_list::play_saved_list`, the same way the adjacent
`Message::OpenSavedList(name)` dispatches to `open_saved_list`; the helper is already
`pub(in crate::ui)`, so no handler-body change is needed. Update its doc comment to name the
remote route beside the row.

- `src/ipc/protocol/mod.rs`: `Command::PlayList(String)` directly after `OpenList`, documented as
  the by-name saved-list play without the Playlists row.
- `src/ipc/protocol/line.rs`: `Self::PlayList(name) => format!("play-list {name}")` beside the
  `OpenList` arm.
- `src/ipc/protocol/parse.rs`: `remainder_argument(trimmed, "play-list", "saved list name",
  Command::PlayList)` beside the `open-list` call, before the one-word grammar, so a name's spaces
  and punctuation survive and a bare/blank/control-bearing line is refused.
- `src/ipc/protocol/dispatch.rs`: `Self::PlayList(name) => Message::PlaySavedList(name.clone())`.
- `src/ui/message.rs`: `PlaySavedList(String)` beside `OpenSavedList`, documented as the remote
  by-name play: same clear-then-issue fetch, saved order, stored-name origin, timeout, and Back
  destination as the row, starting row 0 when the list resolves non-empty.
- `src/ui/mod.rs`: the dispatch arm above; no other player-state change.
- `src/cli/mod.rs`: `CliAction::PlayListArgument(Option<String>)` beside `OpenListArgument`.
- `src/cli/parse.rs`: `"--play-list" => return play_list_action(&first, args);` and a
  `play_list_action` calling the shared `free_text_action(flag, args,
  CliAction::PlayListArgument, Command::PlayList)`, with the same doc shape as
  `open_list_action`.
- `src/cli/errors.rs`: `play_list_argument_text` delegating to
  `free_text_argument_text("--play-list", "saved list name", value)` beside
  `open_list_argument_text`.
- `src/main.rs`: the arm printing `cli::play_list_argument_text(&value)` and exiting 2.
- `src/cli/help.rs`: `--play-list <name>` directly after `--open-list <name>`.

**Tests.**

- `src/ipc/tests.rs`: add `Command::PlayList("Morning Drive".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its `Message::PlaySavedList` mapping to
  `each_command_maps_to_its_player_message`, and `"ok play-list Morning Drive\n"` to
  `an_accepted_reply_is_not_a_refusal`. Add `a_play_list_line_without_a_name_is_refused` mirroring
  `an_open_list_line_without_a_name_is_refused` (bare/blank, control characters, trimmed spaces and
  punctuation surviving) with the `saved list name` wording.
- `src/cli/tests.rs`: `play_list_takes_one_non_blank_name`,
  `play_list_argument_text_names_the_rule_and_the_typed_value`, the flag in
  `remote_flags_parse_to_their_commands`, and its extra-argument case in
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
- `src/ui/tests/save_list_tests.rs`, beside the `remote_open_list_*` tests:
  `remote_play_list_plays_the_named_saved_list` (a saved list storing `song-2, song-1`, the player
  already committed on another track; dispatch `Command::PlayList("morning drive")`, assert the
  Songs view and `SongsOrigin::UserPlaylist("Morning Drive")`, drive the resolution reply and then
  the play completion, assert `song-2` is the current track and the songs are in saved order, and
  assert `Back` returns to Playlists);
  `remote_play_list_is_a_noop_for_an_unknown_name` (no task, view, songs, origin, search state,
  selection, or playback changed); and
  `remote_play_list_of_an_empty_saved_list_starts_nothing` (empty Songs view, playback unchanged).

**Acceptance criteria.**

- With a saved list `Commute` storing `song-2, song-1` and the player already playing a different
  track, `nostalgia --play-list "commute"` exits 0; the player switches to the Songs view showing
  those two songs in saved order, starts `song-2`, and commits it as the current track, replacing
  the previous one. `Back` returns to the Playlists view.
- With an unknown name, the command is accepted (the wire replies `ok play-list <name>`, the CLI
  exits 0) and changes no view, songs buffer, origin, search state, selection, or playback, and
  schedules no task.
- With an empty saved list, the Songs view shows no rows and playback is unchanged; a resolution
  that times out shows the failed Songs list naming the saved list and starts nothing; a playback
  reply that lands after `Back` or after another songs request superseded it stores no rows and
  starts no song.
- The command changes no saved list, panel field, or setting and sends no Apple Music request, so
  no `user_playlist=` line or remote playlist call follows it.
- The wire line is `play-list <name>` with the trimmed whole remainder as the name; bare, blank,
  and control-character-bearing lines are refused with `play-list needs a saved list name` /
  `play-list takes a saved list name with no control characters`. `nostalgia --play-list` with no
  value, a whitespace-only value, or a control-character-bearing value reports the shared
  free-text rule naming `--play-list` and exits 2; `nostalgia --play-list "My List" extra` reports
  `extra` as an unexpected argument after `--play-list` and exits 2.
- `nostalgia --help`, `README.md`, and `docs/usage.md` name `--play-list <name>` beside
  `--open-list <name>`; `docs/usage.md` says it starts the first song while `open-list` starts
  nothing; `docs/invariants.md` records the command in `## Command line` and its route to
  `play_saved_list` in the saved-playlists section; `make check` passes, including the parser/help
  vocabulary cross-checks.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `play-list`, `Command::PlayList`, `PlaySavedList`, and `play_saved_list`:
the local row and handler exist, but no wire or CLI command reaches them. The finished `Play list`
plan said `open-list` followed by `--play` already covered the command line, but the later finished
`--play-group` plan found that pair insufficient for a script while a track is already playing and
added the selected-row equivalent; this entry gives saved lists the same route. The queued
`--dismiss` and `--save-preset-as` entries touch no saved-list play path, and the saved-list
move-to-top/bottom entry changes only stored order. Out of scope: a library playlist by name (the
remote route covers saved lists only, matching `--open-list`), any change to the `Play list` row,
`Open`, the saved-list edit commands, or Apple Music.

**Size.** One command variant across the protocol's four small tables, one message and its
dispatch to the existing handler, one CLI flag with its argument-error arm, focused IPC/CLI/UI
tests, and the doc updates — roughly a hundred and twenty changed lines including tests, the same
shape as the already-landed `--play-group` plan.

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
