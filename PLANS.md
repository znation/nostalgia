# Plans

## Planned

_None yet._

### Remote control: toggle the Jump to time, Jump to file, and About panels with `--jump-time`, `--jump-file`, and `--about` (planned 2026-12-11 by the plan role)

**Goal.** Ctrl+J's Jump to time panel, J's Jump to File panel, and the title bar's `M` About panel
are the last transient panels with no remote command. Add `--jump-time`, `--jump-file`, and
`--about`, three no-argument commands that map to the existing `Message::ToggleJumpTime`,
`Message::ToggleJumpFile`, and `Message::ToggleAbout`, so a script opens and closes each exactly as
its key does. They change no setting and are not saved. Opening keeps each panel's existing guard
(Jump to time needs a loaded preview with a known length, Jump to File needs a showing song list,
About always opens), closes every other transient panel, and restores a shaded window first, just
like the key or button that already opens it.

**Approach.**

- `src/ipc.rs`: add `Command::JumpTime`, `Command::JumpFile`, and `Command::About` beside
  `Command::LibraryPanel`; `line()` returns `"jump-time"`, `"jump-file"`, and `"about"`, and
  `message()` returns the existing `Message::ToggleJumpTime`, `Message::ToggleJumpFile`, and
  `Message::ToggleAbout`. `src/ui/mod.rs` already routes each to
  `handlers::jump::toggle_jump_time`, `handlers::jump::toggle_jump_file`, and
  `handlers::window::toggle_about`. `parse_line` gets one-word `"jump-time"`, `"jump-file"`, and
  `"about"` arms taking no value, and the existing trailing extra-argument check refuses an
  argument after any of them. Update the enum, `line`, `message`, and `parse_line` doc comments to
  name the three commands.
- No new message, handler, settings, or persistence change: the existing handlers are the whole
  behavior.
- `src/cli.rs`: map `--jump-time`, `--jump-file`, and `--about` to those commands in `parse`,
  beside `--equalizer`/`--library`; add all three to `HELP_TEXT` beside that pair.
- Tests: `src/ipc.rs` adds all three to `every_command_parses_back_from_its_wire_line`, adds their
  message mappings to `each_command_maps_to_its_player_message`, adds `"jump-time now"`,
  `"jump-file now"`, and `"about now"` to `an_unknown_or_malformed_line_is_refused`, and adds
  `"ok jump-time\n"`, `"ok jump-file\n"`, and `"ok about\n"` to
  `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds all three to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--jump-time", "now"]`),
  and to `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds all three to
  `the_readme_documents_the_cli_flags`'s flag list. Add a new test module
  `src/ui/tests/remote_panels_tests.rs` (registered in `src/ui/tests/mod.rs`; the name is unused)
  with `remote_jump_and_about_commands_toggle_their_panels`: over `test_player`, load
  `Message::SongsLoaded(stepping_songs())`, set `player.current_view = CurrentView::Songs`, and set
  `player.playback_duration = Some(Duration::from_secs(30))`; then for each of
  `(Command::JumpTime, |p| p.jump_time_visible)`, `(Command::JumpFile, |p| p.jump_file_visible)`,
  and `(Command::About, |p| p.about_visible)`, dispatch the command's `message()` through `update`
  and assert the flag turns `true`, dispatch it again and assert it turns `false`. Do not use
  `assert_message_schedules_no_work`: opening Jump to time and Jump to File returns focus tasks
  (`iced::widget::operation::focus`), even though About and every close return `Task::none()`.
  Also assert that opening `Command::About` after `Command::JumpTime` leaves
  `jump_time_visible == false` and `about_visible == true`, pinning the shared
  `close_transient_panels` path through the remote messages.
- `docs/usage.md` `## Remote control`: add all three to the command list and the no-argument
  paragraph, and say they open and close the same panels as Ctrl+J, J, and the title bar's `M`
  button — Jump to time only while a preview with a known length is loaded, Jump to File only while
  a song list is showing, About always — closing any other transient panel and restoring a shaded
  window first, and changing no setting.
- `docs/invariants.md` `## Command line`: record that `jump-time`, `jump-file`, and `about` take no
  argument, parse back from their wire lines, and map to `Message::ToggleJumpTime`,
  `Message::ToggleJumpFile`, and `Message::ToggleAbout`, so a remote toggle runs the same handler
  as the local control (including its guard, its transient-panel close, and its shade restore);
  add `remote_jump_and_about_commands_toggle_their_panels` to `Pinned by`. `README.md`'s Usage
  remote-flag list gets all three flags.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/remote_panels_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a loaded list and a preview with a known length, `nostalgia --jump-time` exits 0 and toggles
  the Jump to time panel exactly like Ctrl+J; with a showing song list, `nostalgia --jump-file`
  exits 0 and toggles the Jump to File panel exactly like J; `nostalgia --about` exits 0 and toggles
  the About panel exactly like the title bar's `M` button. Each opens only under its existing guard,
  opening one closes the others, and a shaded window is restored first. With no known preview
  length (Jump to time) or no showing song list (Jump to File), the command exits 0 and changes
  nothing.
- `--jump-time`, `--jump-file`, or `--about` followed by another argument prints the usual two-line
  usage error and exits 2 without contacting the player; the wire lines `jump-time now`,
  `jump-file now`, and `about now` are refused by the listener with the unexpected-argument error,
  while `jump-time`, `jump-file`, and `about` alone are accepted and echoed as `ok jump-time`,
  `ok jump-file`, and `ok about`.
- `docs/usage.md` lists all three flags and their panels, `--help` and `README.md` name all three,
  and `make check` passes.

### Remote control: open the OPTIONS and Sort menus with `--options` and `--sort-menu` (planned 2026-12-11 by the plan role)

**Goal.** The remote control can toggle the separate windows, the docked sections, and the transient
panels, but the two menus those commands' labels come from still have no remote opener: the OPTIONS
menu (the LCD strip's `O`, the transport row's `≡` button, and a right-press on the player chrome)
and the browse button row's Sort panel. Add `--options` and `--sort-menu`, two no-argument commands
that map to the existing `Message::ToggleOptions` and `Message::ToggleSortMenu`, so a script opens
and closes each menu exactly as the local control does. Neither is saved: both are layout-only
transient overlays, not settings.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::OptionsMenu` and `Command::SortMenu` after
  `Command::LibraryPanel`, keeping the panel commands together; `line()` returns `"options"` and
  `"sort-menu"`, and `message()` returns the existing `Message::ToggleOptions` and
  `Message::ToggleSortMenu`, which `src/ui/mod.rs` already routes to
  `handlers::window::toggle_options` and `handlers::browse::ordering::toggle_sort_menu`.
  `parse_line` gets one-word `"options"` and `"sort-menu"` arms after `"library"`, and the existing
  trailing extra-argument check refuses an argument after either. Update the enum, `line`,
  `message`, and `parse_line` doc comments to name both commands (the last one's no-argument panel
  list).
- No new message, handler, setting, or persistence change. `toggle_options` opens with
  `options_selected = 0`, closes every other transient panel, and restores a shaded window first;
  closing only clears the flag. `toggle_sort_menu` opens the Sort panel over the current view,
  closes every other transient panel, and restores a shaded window first; closing only clears the
  flag. The commands inherit all of that by publishing those messages.
- `src/cli.rs`: map `--options` and `--sort-menu` to those commands in `parse`, beside `--library`;
  add the line `  --options, --sort-menu` to `HELP_TEXT` after `  --equalizer, --library`.
- Tests: `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line` after
  `Command::LibraryPanel` and their message mappings to `each_command_maps_to_its_player_message`;
  adds `"options now"` and `"sort-menu now"` to `an_unknown_or_malformed_line_is_refused`; adds
  `"ok options\n"` and `"ok sort-menu\n"` to `an_accepted_reply_is_not_a_refusal`.
  `src/cli.rs` adds both to `remote_flags_parse_to_their_commands` after `--library`, both to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--options", "on"]`
  and `["--sort-menu", "now"]`), and both to `help_text_names_every_flag_and_variable`.
  `src/repo_hygiene.rs` adds both to `the_readme_documents_the_cli_flags`'s flag list after
  `--library`.
- `src/ui/tests/remote_menus_tests.rs` (new; declare `mod remote_menus_tests;` in
  `src/ui/tests/mod.rs`, and `use crate::ipc::Command;` inside its test) adds
  `remote_menu_commands_toggle_options_and_sort`: on a fresh `test_player`, dispatch
  `Command::OptionsMenu.message()` and assert `options_visible` is true with `options_selected` 0,
  dispatch it again and assert it is false; then open Options and dispatch
  `Command::SortMenu.message()` and assert Options closed and `sort_menu_open` true, dispatch Sort
  again and assert it is false; finally on `player_with_window_id` with `shade_with_known_size`,
  dispatch `Command::SortMenu.message()` and assert the window is no longer shaded and the Sort
  panel is open. Use `update` and inspect the flags rather than
  `assert_message_schedules_no_work`, because a shaded opener returns a window task.
- `docs/usage.md` `## Remote control`: add both to the command list and say `options` toggles the
  OPTIONS menu exactly like the `O` letter, the `≡` button, and a right-press on the player chrome,
  and `sort-menu` toggles the Sort panel exactly like the browse button row's `Sort` button; both
  open with the other transient panel closed, restore a shaded window first, take no value, and
  close on a second command. Add both to the no-argument paragraph's list.
- `docs/invariants.md` `## Command line`: after the `equalizer`/`library` sentence, record that
  `options` and `sort-menu` take no argument, parse back from their wire lines, and map to
  `Message::ToggleOptions` and `Message::ToggleSortMenu`, so a remote toggle runs the local
  handler, closes the other transient panels, and restores a shaded window first; add
  `remote_menu_commands_toggle_options_and_sort` to `Pinned by`. `README.md`'s Usage remote-flag
  list gets both flags after `--library`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/mod.rs`, `src/ui/tests/remote_menus_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- `nostalgia --options` exits 0 and opens the OPTIONS menu over the current view with its first row
  selected, closing any other transient panel and restoring a shaded window first; running it again
  exits 0 and closes the menu. It changes no setting and does not start, stop, or select a track.
- `nostalgia --sort-menu` exits 0 and opens the Sort panel for the current view, closing any other
  transient panel and restoring a shaded window first; running it again exits 0 and closes the
  panel. It reorders no list and changes no setting.
- `--options` or `--sort-menu` followed by another argument prints the usual two-line usage error
  and exits 2 without contacting the player; the wire lines `options now` and `sort-menu now` are
  refused by the listener with the unexpected-argument error, while `options` and `sort-menu` alone
  are accepted and echoed as `ok options` and `ok sort-menu`.
- `docs/usage.md` lists both flags and their menus, `--help` and `README.md` name both, and
  `make check` passes.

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
