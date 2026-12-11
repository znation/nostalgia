# Plans

## Planned

_None yet._

_None yet._

### Remote control: toggle the equalizer and library panels with `--equalizer` and `--library` (planned 2026-12-11 by the plan role)

**Goal.** The remote control reaches the transport, both separate windows, and many of the
OPTIONS menu's flags, but the menu's two main-window layout rows — `Equalizer: Shown/Hidden` and `Library:
Shown/Hidden` — still have no remote publisher, so a script cannot set up or restore a minimal
player. Add `--equalizer` and `--library`, each a no-argument toggle over the local socket that
runs the same handler as the local control and is saved like it. Neither command touches the
EQ's on/off state or the LCD's visualizer drawing (`--visualizer` keeps that job).

**Approach.**

- `src/ipc.rs`: add `Command::EqualizerPanel` and `Command::LibraryPanel` beside the other
toggle variants. `line()` returns `"equalizer"` and `"library"`; `message()` returns the
existing `Message::ToggleEqualizerPanel` and `Message::ToggleLibraryPanel`, so no new message
variant or handler is added; `parse_line` gets one-word arms for both (the existing trailing
`if let Some(extra) = parts.next()` then refuses an argument after either). Update the enum,
`line`, `message`, and `parse_line` doc comments to name the two commands.
- `src/cli.rs`: map `--equalizer` to `Command::EqualizerPanel` and `--library` to
`Command::LibraryPanel` in `parse`, beside the other no-argument remote flags (the post-flag
check already turns an extra argument into `CliAction::ExtraArgument`). Add both to
`HELP_TEXT`'s remote-control block, keeping the list's existing order next to the other
toggles.
- `src/ui/message.rs` and `src/ui/handlers/window/main_window.rs`: update the doc comments that
name the panel toggles' publishers. The equalizer toggle's publishers include the `EQ` button,
the `E` key, Alt+G, and the OPTIONS row; the library toggle's only publisher is the OPTIONS row,
so also correct `ToggleLibraryPanel`'s doc comment, which currently names a `PL` button that
publishes `TogglePlaylistWindow` instead. Both now also name the remote command. No behavior
change.
- Tests: `src/ipc.rs` adds both to `every_command_parses_back_from_its_wire_line` and
`each_command_maps_to_its_player_message`, and adds `"equalizer on"` / `"library on"` to
`an_unknown_or_malformed_line_is_refused`. `src/cli.rs` adds both to
`remote_flags_parse_to_their_commands`, to
`an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
`help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
`the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/panels_tests.rs`
adds `remote_panel_commands_toggle_the_sections`, dispatching
`Command::EqualizerPanel.message()` and `Command::LibraryPanel.message()` through `update`: each
flips its `eq_panel_visible` or `library_panel_visible` flag, and a shaded player ignores both,
like the local toggles.
- `docs/usage.md` `## Remote control`: add both to the command list and say they toggle the same
sections the OPTIONS rows do — the equalizer section like the `EQ` button, the `E` key, and
Alt+G, and the library section like no other control today — that the choice is saved like the
local toggle, that they do nothing while the window is rolled up, and that `--equalizer` is the
panel's shown/hidden state only: it never changes the equalizer's on/off state, curve, or
preset, and never the LCD's drawing.
- `docs/invariants.md` `## Command line`: record that both take no argument, parse back from
their wire lines, and map to the shared panel-toggle messages so a remote toggle runs the
local handler and persists through the existing snapshot; `## UI layout` lists the remote
commands among the panel toggles' publishers. `README.md`'s Usage remote-flag list gets both
flags.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`, `src/ui/message.rs`,
`src/ui/handlers/window/main_window.rs`, `src/ui/tests/panels_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a running player showing both sections, `nostalgia --equalizer` exits 0 after the
player accepts it, hides the `NOSTALGIA EQUALIZER` section, and the next settings save holds
`eq_panel_visible=false`; a second invocation restores the section and saves `true`. The
equalizer's on/off state, curve, preset, and playback are unchanged throughout.
- `nostalgia --library` likewise hides then restores the `NOSTALGIA LIBRARY` section and saves
`library_panel_visible=false` then `true`, changing no playback, browse, search, or selection
state.
- After either command's result is saved, relaunching reopens with that section shown or hidden.
- An extra argument after either flag prints the usual two-line usage error and exits 2 without
contacting the player; the wire lines `equalizer on` and `library on` are refused by the
listener with the unexpected-argument error.
- While the window is rolled up, either command changes no flag and schedules no work, like the
`E` key and the panel handlers today.
- `nostalgia --visualizer scope` still selects the LCD's oscilloscope, and `--equalizer` leaves
the LCD's drawing unchanged.
- `make check` passes.

### Remote control: toggle the elapsed/remaining readout and the autoscroll song name (planned 2026-12-11 by the plan role)

**Goal.** The remote control reaches the transport, both separate windows, and most of the
OPTIONS menu's saved flags, but two display toggles still have no remote publisher: the
`Time: Remaining/Elapsed` readout mode and `Autoscroll song name: On/Off`. Add `--time-display`
and `--autoscroll`, each a no-argument toggle over the local socket that runs the same handler as
its local control and is saved like it. `--time-display` flips only the large readout's elapsed/
remaining mode; it never seeks, pauses, or changes the visualizer drawing.

**Approach.**

- `src/ipc.rs`: add `Command::TimeDisplay` and `Command::Autoscroll` beside the other toggle
  variants. `line()` returns `"time-display"` and `"autoscroll"`; `message()` returns the existing
  `Message::ToggleTimeDisplay` and `Message::ToggleAutoscroll`, so no new message variant or
  handler is added; `parse_line` gets one-word arms for both names (the existing trailing
  `if let Some(extra) = parts.next()` then refuses an argument after either). Update the enum,
  `line`, `message`, and `parse_line` doc comments to name the two commands.
- `src/cli.rs`: map `--time-display` to `Command::TimeDisplay` and `--autoscroll` to
  `Command::Autoscroll` in `parse`, beside the other no-argument remote flags (the post-flag check
  already turns an extra argument into `CliAction::ExtraArgument`). Add both to `HELP_TEXT`'s
  remote-control block.
- No change to `src/ui/message.rs`, `src/ui/handlers/playback.rs`, or `src/ui/player/persist.rs`:
  `toggle_time_display` and `toggle_autoscroll` already flip `WinampPlayer::time_display` and
  `WinampPlayer::marquee_autoscroll`, and the existing snapshot write and adopt paths already save
  and restore them as `time_display=remaining|elapsed` and `autoscroll=true|false`. Both handlers
  work while the window is shaded, so neither command gets the panel toggles' shade guard.
- Tests: `src/ipc.rs` adds both commands to `every_command_parses_back_from_its_wire_line` and
  `each_command_maps_to_its_player_message`, adds `"time-display remaining"` and
  `"autoscroll on"` to `an_unknown_or_malformed_line_is_refused`, and adds their `ok` lines to
  `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds both to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/panels_tests.rs` adds
  `remote_display_toggles_flip_the_readout_and_autoscroll`, dispatching
  `Command::TimeDisplay.message()` and `Command::Autoscroll.message()` through `update`: the first
  flips `time_display` (elapsed to remaining and back) and the second flips `marquee_autoscroll`,
  each scheduling no work and leaving playback, browse, and search state alone.
- `docs/usage.md` `## Remote control`: add both to the command list and say `--time-display`
  switches the large readout between elapsed and remaining time exactly like clicking it or
  pressing Ctrl+T, including the compact readouts in the library footer and shade strip, and is
  saved as `time_display=`; `--autoscroll` toggles the same song-name scrolling flag as the
  OPTIONS row, stops or resumes the marquee at its stopped offset, and is saved as `autoscroll=`.
  Both take no value and refuse one in the existing usage-error style, and both work while the
  window is rolled up.
- `docs/invariants.md` `## Command line`: record that both take no argument, parse back from
  their wire lines, and map to the shared `Message::ToggleTimeDisplay` and
  `Message::ToggleAutoscroll`, so a remote toggle runs the local handler and persists through the
  existing snapshot; add the new test names to `Pinned by`. `README.md`'s Usage remote-flag list
  gets both flags.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/panels_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a running player and a loaded preview, `nostalgia --time-display` exits 0 after the
  player accepts it and flips the large readout, and the compact footer and shade-strip readouts,
  from the elapsed form to the remaining form (the same time with a leading `-`); a second
  invocation flips them back. The next settings save holds `time_display=remaining`, then
  `time_display=elapsed`, and playback position, transport state, and the LCD's visualizer drawing
  are unchanged throughout.
- `nostalgia --autoscroll` exits 0, stops then resumes an over-long title's automatic scrolling,
  and the next settings save holds `autoscroll=false` then `autoscroll=true`; a hand drag in
  progress is untouched, and a relaunch after either command reopens in that mode.
- An extra argument after either flag prints the usual two-line usage error and exits 2 without
  contacting the player; the wire lines `time-display remaining` and `autoscroll on` are refused
  by the listener with the unexpected-argument error.
- Both commands work while the window is shaded, unlike the equalizer and library panel toggles,
  and neither changes playback, the showing browse list, a search, or a selection.
- `make check` passes.

## Done

### Share one song-grouping module between the Genres and Years lists (planned 2026-10-29 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/genres.rs` (`Genre`, `group_by_genre`) and `src/ui/years.rs` (`Year`,
`group_by_year`) are near-line-for-line copies: the same `{ name, songs }` row struct, the same
find-or-push grouping loop, the same trailing `Unknown` group and the same `song_count_label`.
Extract the shared part into one module, so a further grouped list (Composers, say) becomes a
key function instead of a third copy. This is a refactor: nothing the player shows changes.

**Approach.**
- New `src/ui/song_groups.rs` (declare `mod song_groups;` in `src/ui/mod.rs`), holding:
  - `pub(in crate::ui) struct SongGroup { pub(in crate::ui) name: String, pub(in crate::ui) songs: Vec<Song> }`
    with the derives `Genre` has today (`Debug, Clone, PartialEq`).
  - `pub(in crate::ui) fn group_songs<K: Ord>(songs: Vec<Song>, key: impl Fn(&Song) -> Option<(K, String)>) -> Vec<SongGroup>`:
    `key` returns `None` for a song with no value (it goes in the `Unknown` group) or
    `Some((sort_key, display_name))`. Songs with equal sort keys share a group named after the
    first display name seen; groups are ordered by sort key, songs keep input order inside a
    group, and an `Unknown` group (the `"Unknown"` constant moves here) is appended last only
    when non-empty. Same algorithm as today's two loops.
  - `songs_label` (moved from `genres.rs`) and `song_count_label(group: &SongGroup)`.
- `src/ui/genres.rs`: `pub(in crate::ui) type Genre = SongGroup;`, and `group_by_genre` becomes
  `group_songs(songs, |song| …)` returning `Some((trimmed.to_lowercase(), trimmed.to_string()))`
  for a non-blank trimmed genre, else `None`. Re-export `song_count_label` (`pub(in crate::ui) use`)
  or update its one caller in `src/ui/handlers/browse/fetch.rs` `genres_loaded` to import it from
  `song_groups`. Its existing tests stay and must pass unchanged.
- `src/ui/years.rs`: `pub(in crate::ui) type Year = SongGroup;`, and `group_by_year` becomes
  `group_songs(songs, |song| song.year.map(|year| (year, year.to_string())))`. Drop its
  `song_count_label` and its `use super::genres::songs_label`; point `years_loaded` in
  `fetch.rs` at `song_groups::song_count_label`. Its existing tests stay and must pass unchanged.
- Callers that name `Genre`/`Year` (`src/ui/player.rs`, `src/ui/message.rs`,
  `src/ui/views/browse.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/sort_tests.rs` struct literals)
  keep compiling through the aliases; no edit is needed there beyond what the compiler demands.
- No `docs/usage.md` change (nothing visible changes). No `docs/invariants.md` change: its
  browse sections name behaviors and test names, none of which move.

**Tests.** In `src/ui/song_groups.rs`'s own `#[cfg(test)]` module, with a key over `Song::id`
or `Song::genre` built from `crate::test_support::sample_song`:
- groups are ordered by sort key, not by display name or first appearance;
- two songs with equal keys but different display names share one group named after the first;
- `None`-keyed songs form a last `Unknown` group, and no `Unknown` group appears when every song
  has a key;
- `song_count_label` reads `1 song` / `2 songs`.
Move `genres.rs`'s `count_label_pluralizes` test here, or keep it there if
`song_count_label` stays re-exported from `genres`.

**Acceptance criteria.**
- `genres.rs` and `years.rs` each contain only their alias, their key function wrapper and their
  existing behavior tests; neither has its own grouping loop or `Unknown` constant.
- The pre-existing tests in `genres.rs`, `years.rs`, `src/ui/tests/flat_lists_tests.rs`,
  `src/ui/tests/years_tests.rs` and `src/ui/tests/sort_tests.rs` pass without edits to their
  assertions; the new `song_groups` tests pass; `make check` passes.
- Independent of "Reopen the library at the Years list across launches (part 2/2)": that plan
  touches settings, `library_view` and `restore_view`, not the grouping modules.
