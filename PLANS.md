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

### Remote control: step the browse selection with `--move-selection-up` and `--move-selection-down` (planned 2026-12-11 by the plan role)

**Goal.** Ctrl+Up and Ctrl+Down step the showing list's selection bar one row, the playlist
editor's selection keys, but no remote command reaches that step, so a script cannot move the
selection before opening it with the planned `--open-selected`. Add two no-argument commands that
map to the existing `Message::MoveBrowseSelectionUp` and `Message::MoveBrowseSelectionDown`, so a
remote press behaves exactly like the chord and the rebindable `move-browse-selection-up` and
`move-browse-selection-down` actions. Each step is one-shot and local to the showing list: the rows
stay where they are, no epoch is bumped, the current view, search state, other lists, playback,
and settings are left alone, and the newly selected row is scrolled into view only when it was
outside the viewport. No selection, the target edge, a loading or failed list, and a repeat at an
edge are no-ops. No new message, handler, or setting is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::MoveSelectionUp` and `Command::MoveSelectionDown` at the end
  of the `Command` enum, after its current last variant (`RandomizeBrowse` today; pending plans
  also append variants, so add at the end as it stands when implemented), each documented as the
  remote twin of its chord and rebindable action. `line()` returns `"move-selection-up"` and
  `"move-selection-down"`; `message()` returns the two existing `Message::MoveBrowseSelection*`
  values. `parse_line` gets one-word arms for those names so the existing trailing extra-argument
  check refuses `move-selection-up now` and its sibling. Extend the enum, `line`, `message`, and
  `parse_line` doc comments to name both.
- `src/cli.rs`: map `--move-selection-up` and `--move-selection-down` to those commands in
  `parse`'s flag match beside the list-edit flags, and add them to `HELP_TEXT`'s remote block.
- Tests: `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message`, adds `"move-selection-up
  now"` and its sibling to `an_unknown_or_malformed_line_is_refused`, and adds `"ok
  move-selection-up\n"` and its sibling to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds
  both to `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/move_selection_tests.rs` adds
  `remote_selection_steps_run_the_same_handler`: load three artists, select the first, dispatch
  `crate::ipc::Command::MoveSelectionDown.message()`, and assert the selection moves to the second
  row while the rows keep their order and the epoch is unchanged; dispatch `MoveSelectionUp` and
  assert it returns; assert the view, search, other lists, and current track are unchanged, and
  that a press with no selection and one at each edge change nothing.
- `docs/usage.md` `## Remote control`: add both flags to the command list and describe them beside
  the local Ctrl+Up/Ctrl+Down behavior: each steps the showing list's selection bar one row, keeps
  the rows and epoch as they were, reveals the landed row only as far as needed, and leaves the
  view, search, other lists, playback, and settings unchanged; without a selection, at the edge it
  would pass, or on a loading or failed list it does nothing. Both take no argument and refuse
  one; add them to the no-argument list.
- `docs/invariants.md` `## Command line`: after the `reverse-browse`/`randomize-browse` paragraph,
  record that the two `move-selection-*` commands take no argument, parse back from their wire
  lines, and map to `Message::MoveBrowseSelectionUp`/`MoveBrowseSelectionDown`, so each runs the
  same one-shot handler as its chord and rebindable action; add the new UI test name to that
  section's `Pinned by`. `## Browse selection`'s `**Enforced by.**` names the remote routes beside
  the Ctrl+Up/Ctrl+Down mapping.
- `README.md`'s Usage remote-flag list gets both flags.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/move_selection_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With the Artists view showing `a`, `b`, `c` in that order and `a` selected, `nostalgia
  --move-selection-down` exits 0 and the selection bar moves to `b` while the list still shows
  `a`, `b`, `c` and the list's epoch is unchanged; `nostalgia --move-selection-up` moves it back
  to `a`. Each press leaves the current view, search query, other lists, current track, and
  playback unchanged.
- Stepping the selection to a row outside the visible rows scrolls the list just far enough to
  show it, and stepping to a row already visible does not scroll, exactly like Ctrl+Up/Ctrl+Down.
- With no selected row, with the selection already at the edge the step would pass, or on a
  loading or failed list, the matching command exits 0 and changes no selection, row, or epoch. A
  step in a saved list's songs stays one-shot exactly like the chord: no saved-list id or setting
  changes.
- `--move-selection-up` or `--move-selection-down` followed by another argument prints the usual
  two-line usage error and exits 2 without contacting the player; the listener refuses the wire
  lines `move-selection-up now` and `move-selection-down now` with the unexpected-argument error,
  while the bare lines are accepted and echoed.
- `docs/usage.md` lists both flags and their behavior, `--help` and `README.md` name both,
  `docs/invariants.md` records the mapping, and `make check` passes.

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
