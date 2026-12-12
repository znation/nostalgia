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

### Remote control: scroll the browse list with `--scroll-top`, `--scroll-bottom`, `--scroll-page-up`, and `--scroll-page-down` (planned 2026-12-11 by the plan role)

**Goal.** Home/End and Page Up/Page Down scroll the showing browse list, and the `Top` button shares
the Home route, but no remote command reaches any of those scrolls. Add four no-argument commands
that map to the existing `Message::ScrollBrowseToTop`, `Message::ScrollBrowseToBottom`,
`Message::ScrollBrowsePageUp`, and `Message::ScrollBrowsePageDown`, so a remote press runs the same
handler and touches only the list's scroll offset: snap to the first or last row, or scroll one
`views::BROWSE_PAGE_HEIGHT` page in the matching direction relative to the current offset. Rows,
row order, selection, current view, search state, playback, and saved settings all stay as they
are; a shaded window or a hidden library section builds no browse list, so the command moves
nothing. No new message, handler, or setting is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::ScrollTop`, `Command::ScrollBottom`,
`Command::ScrollPageUp`, and `Command::ScrollPageDown` at the end of the `Command` enum after
`MoveRowToBottom`, each documented as the remote twin of its local control. `line()` returns
`"scroll-top"`, `"scroll-bottom"`, `"scroll-page-up"`, and `"scroll-page-down"`; `message()`
returns the matching `Message::ScrollBrowse*`; `parse_line` gets one-word arms for those names, so
the existing trailing extra-argument check refuses `scroll-top now` and its three siblings. Extend
the enum, `line`, `message`, and `parse_line` doc comments to name all four commands.
- `src/cli.rs`: map `--scroll-top`, `--scroll-bottom`, `--scroll-page-up`, and
`--scroll-page-down` in `parse`'s flag match beside the other browse flags, and add them to
`HELP_TEXT`'s remote block. The names match the keymap actions `scroll-top`, `scroll-bottom`,
`scroll-page-up`, and `scroll-page-down` in `src/ui/shortcuts.rs`.
- Tests. `src/ipc/tests.rs` adds all four to `every_command_parses_back_from_its_wire_line` and to
`each_command_maps_to_its_player_message`, adds `"scroll-top now"` and its three siblings to
`an_unknown_or_malformed_line_is_refused`, and adds `"ok scroll-top\n"` and its three siblings to
`an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds all four to
`remote_flags_parse_to_their_commands`, to
`an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
`help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds them to
`the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/scroll_tests.rs` adds
`remote_scroll_commands_schedule_the_showing_lists_scrolls`: dispatch
`crate::ipc::Command::ScrollTop.message()`, `ScrollBottom`, `ScrollPageUp`, and `ScrollPageDown`
through the shared `update`, and assert each schedules the same task the local message does, using
the existing `assert_task_snaps_browse_list_to_top`, `assert_task_snaps_browse_list_to_end`, and
`assert_task_scrolls_browse_list_by` helpers with `BROWSE_PAGE_HEIGHT` and `-BROWSE_PAGE_HEIGHT`;
assert the view, rows, selection, and `state.current_track`/`is_playing` are unchanged, as the
local scroll tests do.
- `docs/usage.md` `## Remote control`: add all four flags to the command list and describe them
beside `open-selected` and `back` — each scrolls the showing browse list exactly like Home, End,
the `Top` button, and Page Up/Page Down, changing no rows, selection, view, search state, or
playback, and moving nothing while shaded or while the library section is hidden. Add them to the
no-argument, extra-argument-refused rule.
- `docs/invariants.md`: in `## Command line`, after the browse-navigation and move-row paragraphs,
record that the four commands take no argument, parse back from their wire lines, and map to
`Message::ScrollBrowseToTop`, `_Bottom`, `_PageUp`, and `_PageDown` — the messages the keys and the
`Top` button publish — so each runs `handlers::browse::scroll` and an argument after any is
refused. In `## Browse keyboard scrolling`, name the remote route beside the keys and add the new
UI test name to `**Pinned by.**`.
- `README.md`'s Usage remote-flag list gets the four flags.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/scroll_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a browse list showing, `nostalgia --scroll-top` exits 0 and the showing list snaps to its
first row; `--scroll-bottom` snaps it to its last row; `--scroll-page-up` and
`--scroll-page-down` scroll it one page in the matching direction, and iced clamps a page at
either end. Each leaves the rows and their order, the selection, the current view, the search
state, the other lists, playback, and saved settings unchanged.
- While the window is shaded or the library section is hidden, a remote scroll moves nothing and
changes nothing, exactly as the local keys do in that state.
- Any of the four flags followed by another argument prints the usual two-line usage error and
exits 2 without contacting the player; the listener refuses the wire lines `scroll-top now`,
`scroll-bottom now`, `scroll-page-up now`, and `scroll-page-down now` with the
unexpected-argument error, while the bare lines are accepted and echoed `ok <name>`.
- `docs/usage.md` lists all four flags and their behavior, `--help` and `README.md` name them,
`docs/invariants.md` records the mapping, and `make check` passes.

### Remote control: step the volume and balance with `--volume-up`, `--volume-down`, `--balance-left`, and `--balance-right` (planned 2026-12-11 by the plan role)

**Goal.** The volume and balance sliders move by one step from the arrow keys, Shift+Left/Right,
and the wheel, and the rebindable `volume-up`, `volume-down`, `balance-left`, and `balance-right`
actions, but remote control only sets an absolute level with `--volume <0-100>` and `--balance
<0-100>`, so a script cannot nudge a level the way a key does. Add four no-argument commands that
map to the existing `Message::VolumeUp`, `Message::VolumeDown`, `Message::BalanceLeft`, and
`Message::BalanceRight`, so a remote press behaves exactly like its key, chord, or rebindable
action: one slider step toward the named end, clamped, with the same LCD readout flash and the
same saved setting. No new message, handler, or setting is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::VolumeUp`, `Command::VolumeDown`, `Command::BalanceLeft`,
  and `Command::BalanceRight` at the end of the `Command` enum, after its current last variant
  (the row-move commands today; pending plans also append variants, so append at the end as it
  stands when implemented), each documented as the remote twin of its key, chord, and rebindable
  action and as one slider step toward its end. `line()` returns `"volume-up"`, `"volume-down"`,
  `"balance-left"`, and `"balance-right"`; `message()` returns the four existing messages;
  `parse_line` gets one-word arms for those names so the existing trailing extra-argument check
  refuses `volume-up now` and its siblings. Extend the enum, `line`, `message`, and `parse_line`
  doc comments to name the four beside the absolute `volume`/`balance` forms.
- `src/cli.rs`: map `--volume-up`, `--volume-down`, `--balance-left`, and `--balance-right` to
  those commands in `parse`'s flag match beside `--volume`/`--balance`, and add them to
  `HELP_TEXT`'s remote block on the `--volume`/`--balance` lines.
- Tests: `src/ipc/tests.rs` adds all four to `every_command_parses_back_from_its_wire_line` and
  their message mappings to `each_command_maps_to_its_player_message`, adds `"volume-up now"`,
  `"volume-down now"`, `"balance-left now"`, and `"balance-right now"` to
  `an_unknown_or_malformed_line_is_refused`, and adds `"ok volume-up\n"` and the other three to
  `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds all four to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds all four to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/volume_input_tests.rs` adds
  `remote_volume_steps_flash_and_clamp_like_the_arrows`, and
  `src/ui/tests/balance_input_tests.rs` adds
  `remote_balance_steps_flash_and_clamp_like_the_shift_chords`; each dispatches its two
  `crate::ipc::Command::*` messages through `update` from a `test_player()`, as the existing
  local tests there do, and asserts the state step, the clamp, the four-tick readout, and that
  the other mixer value and the current track stay put. The existing backend-forward tests already
  cover the shared handlers, so no new forwarding test is needed: the command delivers the same
  message the key does.
- `docs/usage.md` `## Remote control`: add all four flags to the command list beside `--volume
  <0-100>` and `--balance <0-100>`, describe them beside `volume`/`balance` (one
  `views::VOLUME_STEP`/`views::BALANCE_STEP` toward the named end through the same clamped setter
  and backend forward as the arrow keys, Shift+Left/Right, and the rebindable actions, flashing
  the same `Volume: N%`/`Balance: N% Left|Right` readout for the same four ticks, and clamping at
  the ends), and add them to the no-argument list.
- `docs/invariants.md` `## Command line`: after the `move-row-*` paragraph, record that the four
  commands take no argument, parse back from their wire lines, and map to
  `Message::VolumeUp`/`VolumeDown`/`BalanceLeft`/`BalanceRight`, so each remote press runs the same
  `handlers::mixer::{volume_up, volume_down, balance_left, balance_right}` path as the arrow keys,
  Shift+Left/Right, and the rebindable actions, with the same `VOLUME_STEP`/`BALANCE_STEP`,
  clamp, readout flash, and saved value; add the two new UI test names to that section's `Pinned
  by`.
- `README.md`'s Usage remote-flag list gets the four flags.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/volume_input_tests.rs`,
`src/ui/tests/balance_input_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With the volume at 50 and the balance centered, `nostalgia --volume-up` exits 0, the volume is
  51 (one `views::VOLUME_STEP` above), the LCD title's place shows the same `Volume: 51%` readout
  the Up arrow shows for four marquee ticks before the title returns, and `nostalgia --volume-down`
  returns it to 50; the balance is unchanged throughout.
- Repeating `--volume-up` reaches 100 and stays there, showing `Volume: 100%`; repeating
  `--volume-down` reaches 0 and stays there, showing `Volume: 0%`.
- With the balance centered, `nostalgia --balance-right` exits 0, moves the balance one
  `views::BALANCE_STEP` right and shows `Balance: 1% Right` for four ticks; `--balance-left`
  returns it to center and shows `Balance: Center`; two presses of `--balance-left` from center
  leave it one step left, showing `Balance: 1% Left`; repeated presses clamp at `1.0` and `-1.0`
  showing `Balance: 100% Right` and `Balance: 100% Left`. The volume is unchanged.
- Each command works with no preview loaded and with one loaded: the stored level changes and
  flashes exactly as the key does, and the current track, transport, panels, search state,
  other mixer value, and the saved settings' other lines are left alone; the changed volume or
  balance is saved through the same settings snapshot the key nudges write, with no new key.
- `--volume-up`, `--volume-down`, `--balance-left`, or `--balance-right` followed by another
  argument prints the usual two-line usage error and exits 2 without contacting the player; the
  listener refuses `volume-up now` and its three siblings with the unexpected-argument error,
  while the bare lines are accepted and echoed.
- `docs/usage.md` lists all four flags and their behavior, `--help` and `README.md` name all
  four, `docs/invariants.md` records the mapping and pins the new UI tests, and `make check`
  passes.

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
