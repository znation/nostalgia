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

_None yet._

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

### Remote control: toggle the Save list and Save preset naming panels with `--save-list` and `--save-preset` (planned 2026-12-11 by the plan role)

**Goal.** The browse row's `Save list` button (also Ctrl+S and the row context menu) and the
equalizer pick list's `Save preset…` row open the two naming panels, but no remote command opens
either. Add `--save-list` and `--save-preset`, two no-argument commands that map to the existing
`Message::ToggleSaveList` and `Message::ToggleSavePreset`, so a script opens and closes each panel
exactly as its local control does. Neither flag saves anything by itself — a name still has to be
typed in the panel — changes a setting, or is persisted. Opening keeps each panel's existing
guard: Save list opens only while the shared Songs view shows a loaded, failed-free, non-empty
list and does nothing otherwise, while Save preset always opens; both close every other transient
panel, start with an empty name box, and restore a shaded window first.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::SaveList` and `Command::SavePreset` after
  `Command::PlayUrl` at the end of the enum, a stable position away from the panel commands the
  in-flight jump and pending menu entries extend; `line()` returns `"save-list"` and
  `"save-preset"`, and `message()` returns the existing `Message::ToggleSaveList` and
  `Message::ToggleSavePreset`. `src/ui/mod.rs` already routes those to
  `handlers::save_list::toggle_save_list` and `handlers::save_preset::toggle_save_preset`, the
  latter also the handler the pick list's `Save preset…` row reaches through
  `Message::EqPresetSelected(PresetChoice::Save)`. `parse_line` gets one-word `"save-list"` and
  `"save-preset"` arms after `"forward-10"`, and the existing trailing extra-argument check
  refuses an argument after either. Update the enum, `line`, `message`, and `parse_line` doc
  comments to name both commands (the last one's no-argument list).
- No new message, handler, setting, or persistence change: the two existing handlers are the whole
  behavior. `toggle_save_list` closes a panel already open before checking
  `can_save_showing_list`, and `toggle_save_preset` has no guard; neither handler saves on open.
- `src/cli.rs`: map `--save-list` and `--save-preset` to those commands in `parse`, beside
  `--library`; add the line `  --save-list, --save-preset` to `HELP_TEXT` after
  `  --equalizer, --library`.
- Tests: `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message` after `Command::PlayUrl`,
  adds `"save-list now"` and `"save-preset now"` to `an_unknown_or_malformed_line_is_refused`,
  and adds `"ok save-list\n"` and `"ok save-preset\n"` to `an_accepted_reply_is_not_a_refusal`.
  `src/cli.rs` adds both to `remote_flags_parse_to_their_commands` after `--library`, adds
  `["--save-list", "now"]` and `["--save-preset", "now"]` to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and both to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list after `--library`.
  `src/ui/tests/save_list_tests.rs` adds `remote_save_list_toggles_like_ctrl_s`: over
  `player_showing_songs()` dispatch `Command::SaveList.message()` and assert `save_list_open` turns
  true with an empty `save_list_name`; dispatch it again and assert it turns false; then over
  `test_player()` (no saveable list) dispatch it and assert the panel stays closed. Use `update`,
  not `assert_message_schedules_no_work`, because opening returns focus and select-all tasks and
  a shaded open adds the shade restore. `src/ui/tests/save_preset_panel_tests.rs` adds
  `remote_save_preset_opens_and_closes_the_naming_panel`: over `test_player`, set
  `player.jump_time_visible = true`, dispatch `Command::SavePreset.message()` and assert
  `save_preset_open` turns true and `jump_time_visible` turns false (pinning the shared
  `close_transient_panels` path through the remote message), dispatch it again and assert it turns
  false.
- `docs/usage.md` `## Remote control`: add both to the command list after `--library` and to the
  no-argument paragraph's list, and say `save-list` toggles the naming panel exactly like the
  browse row's `Save list` button and Ctrl+S — opening only while the shared Songs view shows a
  loaded, failed-free, non-empty list and doing nothing otherwise — while `save-preset` toggles
  the preset naming panel exactly like the pick list's `Save preset…` row and always opens; both
  close any other transient panel, restore a shaded window first, take no value, refuse one in the
  existing usage-error style, and change no setting.
- `docs/invariants.md` `## Command line`: after the `equalizer`/`library` panel sentence, record
  that `save-list` and `save-preset` take no argument, parse back from their wire lines, and map
  to `Message::ToggleSaveList` and `Message::ToggleSavePreset`, so a remote toggle runs the local
  handler (including Save list's Songs-view guard and both panels' transient-panel close and
  shade restore); add `remote_save_list_toggles_like_ctrl_s` and
  `remote_save_preset_opens_and_closes_the_naming_panel` to `Pinned by`. `README.md`'s Usage
  remote-flag list gets both flags after `--library`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/save_preset_panel_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With the shared Songs view showing a loaded, non-empty list, `nostalgia --save-list` exits 0 and
  opens the Save list naming panel with an empty name box, closing any other transient panel; a
  second `nostalgia --save-list` exits 0 and closes it. With no saveable Songs list showing, the
  command exits 0 and no panel opens. With the player shaded, either open restores the window
  first, exactly like Ctrl+S.
- `nostalgia --save-preset` exits 0 and opens the Save preset naming panel with an empty name box,
  closing any other transient panel, whether or not the equalizer section is shown; a second
  invocation closes it. With the player shaded, the open restores the window first, exactly like
  the pick list's `Save preset…` row. Neither command saves a list or preset, changes a setting,
  or is persisted.
- `--save-list` or `--save-preset` followed by another argument prints the usual two-line usage
  error and exits 2 without contacting the player; the wire lines `save-list now` and
  `save-preset now` are refused by the listener with the unexpected-argument error, while
  `save-list` and `save-preset` alone are accepted and echoed as `ok save-list` and
  `ok save-preset`.
- `docs/usage.md` lists both flags with their panels and controls, `--help` and `README.md` name
  both, and `make check` passes.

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
