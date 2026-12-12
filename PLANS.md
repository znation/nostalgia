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

### Move the saved-list opening and play tests out of `save_list_tests.rs` into `saved_list_open_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/save_list_tests.rs` (4,262 lines) still mixes several saved-list subjects,
and nine of its tests pin one: opening a saved list from its Playlists sentinel row, playing it
from that row, and the remote `open-list` / `play-list` commands. The earlier opening split moved
the resolution and in-flight tests to `src/ui/tests/saved_list_open_tests.rs` but listed remote
open/play as out of scope. Move these nine verbatim so opening and playing a saved list read in
one module. No production code and no test-body changes.

**Approach and files.**

- `src/ui/tests/save_list_tests.rs`: cut the one contiguous block that starts at the comment
  `// Pressing a saved list's sentinel row opens its songs under` above
  `a_sentinel_row_press_opens_the_saved_lists_songs` and ends at the closing brace of
  `remote_play_list_of_an_empty_saved_list_starts_nothing`, immediately before the comment above
  `saved_playlist_rows_show_and_keep_their_song_counts`. It holds exactly these nine tests in
  source order: `a_sentinel_row_press_opens_the_saved_lists_songs`,
  `a_sentinel_play_row_plays_the_saved_lists_first_song`,
  `playing_an_empty_saved_list_shows_no_rows_and_starts_nothing`,
  `a_saved_list_play_reply_after_back_starts_nothing`,
  `remote_open_list_opens_the_named_saved_list`,
  `remote_open_list_matches_ignoring_case_and_is_a_noop_unknown`,
  `remote_play_list_plays_the_named_saved_list`,
  `remote_play_list_is_a_noop_for_an_unknown_name`, and
  `remote_play_list_of_an_empty_saved_list_starts_nothing`.
- `src/ui/tests/saved_list_open_tests.rs`: append the block after
  `a_sorted_playlists_view_still_opens_the_named_saved_list` and widen the `//!` doc to name the
  sentinel-row press and the remote `open-list` / `play-list` paths. The block uses only names
  already in scope through `use super::*;` — `player_showing_playlists`, `test_player`,
  `task_output`, `assert_view`, `assert_no_task`, `assert_ids`, `sample_playlist`,
  `SAVED_PLAYLIST_ROW_ID`, and `futures::executor::block_on` — so no helper moves.
- `docs/invariants.md`: retarget every `**Pinned by.**` line that names a moved test from
  `(in `src/ui/tests/save_list_tests.rs`)` to `(in `src/ui/tests/saved_list_open_tests.rs`)`.
  Eight of the nine are pinned: the five remote tests appear in both `## Saved playlists` and
  `## Command line`, and `a_sentinel_play_row_plays_the_saved_lists_first_song`,
  `playing_an_empty_saved_list_shows_no_rows_and_starts_nothing`, and
  `a_saved_list_play_reply_after_back_starts_nothing` in `## Saved playlists`;
  `a_sentinel_row_press_opens_the_saved_lists_songs` has no pin. Leave
  `a_hung_saved_list_resolution_reports_a_failed_songs_list` and
  `the_saved_list_resolution_shares_the_browse_fetch_bound` where they are, with their pins
  unchanged.
- `src/ui/tests/mod.rs` needs no edit: `mod saved_list_open_tests;` is already registered.

**Files touched.** `src/ui/tests/save_list_tests.rs`, `src/ui/tests/saved_list_open_tests.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/save_list_tests.rs` defines none of the nine listed tests, and
  `src/ui/tests/saved_list_open_tests.rs` defines all nine with their comments, `#[test]`
  attributes, inputs, and assertions unchanged; the diff removes nothing else from
  `save_list_tests.rs`.
- Test discovery lists the nine tests under `ui::tests::saved_list_open_tests`, and
  `make test-one TEST=remote_play_list` runs and passes the three remote play tests; the suite
  stays green.
- Behavior is unchanged: pressing the `Morning Drive` sentinel row shows its ids in saved order
  under `SongsOrigin::UserPlaylist` and Back returns to Playlists; `Play list` starts the first
  song; an empty saved list shows no rows and starts nothing; a play reply arriving after Back
  starts nothing; `--open-list` matches a name ignoring ASCII case and an unknown name changes
  nothing.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ui/tests/saved_list_open_tests.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`src/ui/tests/`, and `docs/invariants.md` for `saved_list_open`, the nine test names, and
`save_list_tests`: the finished opening split moved the resolution and in-flight tests and named
"remote open/play" as out of scope; the delete, rename, order, and persist splits moved other
topics; the pending skin plan touches CLI/IPC, skin, preferences, and README/usage/invariants,
not these files. Out of scope: production code, the saved-list timeout tests, the row-count test
`saved_playlist_rows_show_and_keep_their_song_counts`, and the save, rename, delete, reorder, and
Apple Music mirroring tests.

**Size.** Nine tests (about 325 lines) moved verbatim, one module doc widened, and thirteen
documentation pins — no production code and no test logic.

### Set or clear the saved skin pack from the command line with `--set-skin <path>` and `--clear-skin` (planned 2026-12-12 by the plan role)

**Goal.** The Preferences panel's `Skin file:` row is the only way to change the
saved `skin=`: a readable `.wsz` is checked on a task, its path is saved, and
the pack's palette is installed at the next launch. A running player driven
from a script cannot switch packs. Add `set-skin` / `--set-skin <path>` and
`clear-skin` / `--clear-skin` beside the remote note and title-format commands.
A set reads and decodes the pack in the *command* process before it contacts
the player, so a missing, unreadable, or malformed pack is refused with status
2 instead of being saved and only failing at the next launch; an accepted set
stores the pack's canonical absolute path, so a relative path typed from
another directory still names the same file at launch. A clear drops the
saved path and returns to the base palette. Neither opens, closes, or edits
the Preferences panel, and the running window keeps the palette it already
has until the next launch (the row behaves the same way).

**Approach and files.**

- `src/ipc/protocol/mod.rs`: `Command::SetSkin(String)` and
  `Command::ClearSkin` beside `SetTitleFormat`/`ClearTitleFormat`, documented
  as changing only the saved `skin=` path and never installing a palette in
  the running window or touching the Preferences panel.
- `src/ipc/protocol/line.rs`: `format!("set-skin {path}")` and
  `"clear-skin"`.
- `src/ipc/protocol/parse.rs`: a
  `remainder_argument(trimmed, "set-skin", "skin pack path",
  Command::SetSkin)` call before the one-word grammar, and a
  `"clear-skin" => Command::ClearSkin` match arm; the CLI's inventory
  scanner reads both shapes.
- `src/ipc/protocol/dispatch.rs`: both map to `Message::SetSkinRemote(...)` /
  `Message::ClearSkinRemote`.
- `src/skin/mod.rs`: a crate-visible
  `canonical_pack_path(path: &Path) -> Result<PathBuf, SkinError>` that
  canonicalizes the path first (a canonicalize failure becomes a `SkinError`
  whose message names the typed path and is escaped by the existing
  `SkinError` rule) and then loads the resolved file with `load_file`, so the
  returned path is both absolute and a pack the launch can read.
- `src/ui/message.rs`: `SetSkinRemote(String)` and `ClearSkinRemote` beside
  `SetTitleFormatRemote`, documented as the panel's skin pick without the
  `preferences_open` gate.
- `src/ui/handlers/preferences.rs`: `set_skin_remote(player, path)` stores the
  path and bumps `preferences_skin_epoch`; `clear_skin_remote(player)` sets
  `skin_path = None` and bumps the same epoch. The bump means a Preferences
  skin check already in flight cannot later overwrite the remote pick or
  restore a path after a clear. Both leave `preferences_open`, the box text,
  and every note alone; the next open seeds the box from `skin_path` and
  clears the notes, as it already does.
- `src/ui/mod.rs`: route both messages to those handlers.
- `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/errors.rs`, `src/cli/help.rs`,
  and `src/main.rs`: a `SetSkinArgument(Option<String>)` action and a
  `set_skin_action` built on `free_text_action` with the noun `skin pack
  path`; a `set_skin_argument_text` for that parse rule; a
  `set_skin_pack_text(reason)` two-line error for a refused pack;
  `--clear-skin` is a plain `CliAction::Remote` with the shared
  extra-argument guard. In `main`'s `CliAction::Remote` arm, before the
  socket path is resolved, a `Command::SetSkin(path)` is replaced by
  `Command::SetSkin(canonical_pack_path(...))`; a load error prints
  `set_skin_pack_text` and exits 2 without connecting.
- Tests: `src/cli/tests.rs` (a new `set_skin_takes_one_non_blank_path`, a
  `set_skin_argument_text_names_the_rule_and_the_typed_value`, and cases in
  `remote_flags_parse_to_their_commands` and
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`);
  `src/skin/tests.rs` (a new
  `canonical_pack_path_resolves_a_readable_pack_to_an_absolute_path` and
  `canonical_pack_path_names_a_path_it_cannot_read`, using the existing
  `temp_path` and `zip_of` helpers); `src/ipc/tests.rs` (a new
  `a_set_skin_line_without_a_path_is_refused`, both variants in
  `every_command_parses_back_from_its_wire_line`, and the dispatch cases in
  `each_command_maps_to_its_player_message`);
  `src/ui/tests/preferences_tests.rs` (a new
  `remote_skin_sets_and_clears_without_touching_the_panel`, modeled on
  `remote_title_format_sets_and_clears_without_touching_the_panel`, with the
  in-flight-check epoch arm).
- Documentation: add both flags to the remote flag list in `README.md` and
  `docs/usage.md`, the prose and failure rule there, and the command and test
  names to `docs/invariants.md`'s `## Command line` guarantee and
  `**Pinned by.**` list. In `## Skin packs`, say a remote set saves the
  canonical absolute path the command validated and that a refused pack
  changes nothing, and add the new tests to its `**Pinned by.**` list.

**Acceptance criteria.**

- With a player running and the Preferences panel closed,
  `nostalgia --set-skin ./packs/classic.wsz` naming a readable pack exits 0,
  sends `set-skin <absolute canonical path>`, and the next settings snapshot
  carries `skin=` with that absolute path; the panel stays closed with its
  box and notes untouched, and the running window keeps its current palette
  until the next launch (which installs the pack through the existing launch
  path).
- `nostalgia --set-skin` naming a missing file, a directory, or a file that
  is not a readable `.wsz` pack prints the shared two-line error naming
  `--set-skin`, the typed path, and the load reason, and exits 2 before the
  socket is resolved; the running player's saved path is unchanged and it
  receives no command.
- `nostalgia --clear-skin` exits 0 and the next snapshot carries no `skin=`
  line. With a Preferences skin check still in flight when a remote set or
  clear lands, the check's later reply changes neither the saved path nor a
  note.
- On the wire, `set-skin /packs/classic.wsz` parses to
  `Command::SetSkin("/packs/classic.wsz".to_string())` and round-trips
  through `line()`, and `clear-skin` parses to `Command::ClearSkin` and
  round-trips. A bare or blank `set-skin` is refused with `set-skin needs a
  skin pack path`; a path carrying a control character is refused with
  `set-skin takes a skin pack path with no control characters`; and
  `clear-skin extra` is refused as an unexpected argument. Dispatch reaches
  `Message::SetSkinRemote` and `Message::ClearSkinRemote`.
- A missing, whitespace-only, control-character-bearing, or extra
  `--set-skin` value prints the shared two-line usage error naming
  `--set-skin` and exits 2 before the socket is resolved; any value after
  `--clear-skin` does the same.
- `--help`, `README.md`, and `docs/usage.md` name both flags; `docs/usage.md`
  says a set reads and decodes the pack before it is sent, stores the pack's
  absolute path, applies at the next launch, and that a pack that cannot be
  read is refused with status 2 without changing the saved path, while a
  clear returns to the base palette at the next launch; `make check` exits 0
  with clippy's `-D warnings` clean.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for `set-skin`,
`clear-skin`, `SetSkin`, and `skin=`: the setting exists only as the saved
`skin=` line, the boot-time palette install, and the Preferences skin row,
with no flag, wire command, or message. The finished title-format entry
names the skin route as out of scope, and the pending plans are an
output-device remote command and a saved-list test-file move, neither of
which touches the skin loader, the CLI's remote arm, or the Preferences
skin handler. Out of scope: installing a pack's palette in the running
window without a relaunch, drawing a pack's bitmaps (no view does yet), the
keymap remote route, and any Preferences layout or panel behavior.

**Size.** Two wire commands, two messages, two small handlers plus one skin
helper, one CLI action and its two error texts, focused CLI/skin/IPC/UI
tests, and the doc lines — roughly 200 changed lines across a dozen files,
with no palette, settings-schema, or view change.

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
