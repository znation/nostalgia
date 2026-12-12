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

### Remote control: reorder the saved lists with `--move-list-up` and `--move-list-down` (planned 2026-12-11 by the plan role)

**Goal.** The Playlists context menu's `Move list up` and `Move list down` rows reorder the
selected saved list, but no remote command reaches them. Add two no-argument commands that map
to the existing `Message::MoveSelectedSavedListUp` and `Message::MoveSelectedSavedListDown`, so
a remote press behaves exactly like those menu rows: swap the selected saved list with its
stored neighbour, keep it selected at its new row, and persist the new `user_playlist=` order.
No new message, handler, or setting is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::MoveListUp` and `Command::MoveListDown` at the end of the
  `Command` enum (after `View(ViewName)` today), each documented as the remote twin of the
  Playlists menu's move rows. `line()` returns `"move-list-up"` and `"move-list-down"`;
  `message()` returns `Message::MoveSelectedSavedListUp` and `Message::MoveSelectedSavedListDown`.
  `parse_line` gets one-word arms beside the `move-row-*` arms, so the existing trailing
  extra-argument check refuses `move-list-up now` and its sibling. Extend the enum, `line`,
  `message`, and `parse_line` doc comments to name both commands.
- `src/cli.rs`: map `--move-list-up` and `--move-list-down` to those commands in `parse`'s flag
  match beside the `--move-row-*` flags, and add them to `HELP_TEXT`'s remote block beside the
  move-row flags.
- Tests. `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line` and to
  `each_command_maps_to_its_player_message`, adds `"move-list-up now"` and
  `"move-list-down now"` to `an_unknown_or_malformed_line_is_refused`, and adds
  `"ok move-list-up\n"` and `"ok move-list-down\n"` to `an_accepted_reply_is_not_a_refusal`.
  `src/cli.rs` adds both to `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/save_list_tests.rs` adds
  `remote_move_list_commands_reorder_the_selected_saved_list`: with three saved lists loaded
  and the middle sentinel row selected (the setup of
  `move_selected_saved_list_swaps_neighbours_and_keeps_the_moved_row_selected`), dispatch
  `crate::ipc::Command::MoveListDown.message()`, assert no task, the stored names and sentinel
  rows in the swapped order with the moved row still selected, then dispatch
  `Command::MoveListUp.message()` and assert the original order and selection return; and
  `remote_move_list_commands_are_noops_without_a_saved_neighbour`: a library playlist row, an
  edge saved row, a lone saved list, and a sorted Playlists list each leave the stored lists
  and rows unchanged, matching the local no-op test.
- `docs/usage.md` `## Remote control`: add both flags to the command list and, beside the
  row-move description, record that `move-list-up`/`move-list-down` swap the selected saved list
  with its stored neighbour exactly like the Playlists context menu's rows: one-shot and local,
  keeping the moved list selected and persisting the new order, and a no-op off the Playlists
  view, on a library playlist row, at the edge the move would pass, with a lone saved list, or
  when the Playlists rows are not in stored order. Add both to the no-argument,
  extra-argument-refused rule.
- `docs/invariants.md` `## Command line`: after the `open-selected`/`open-browse-context`
  paragraph, record that `move-list-up` and `move-list-down` take no argument, parse back from
  their wire lines, and map to `Message::MoveSelectedSavedListUp` and
  `Message::MoveSelectedSavedListDown` — the Playlists move rows' own messages — so each runs
  `handlers::save_list::move_selected_saved_list` with the same selected-sentinel and
  stored-order guards, and an argument after either is refused. `## Browse row context menu`:
  name the remote route beside `Move list up`/`Move list down`. Add the two new UI test names to
  `## Saved playlists`'s `**Pinned by.**` list.
- `README.md`'s Usage remote-flag list gets both flags.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/save_list_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With `Playlists` showing in stored order and the middle saved list's sentinel row selected,
  `nostalgia --move-list-down` exits 0 and swaps that list with its later neighbour in the
  stored `user_playlist=` order, keeping it selected on its new row, exactly as the context
  menu's `Move list down` does; a following `nostalgia --move-list-up` restores the original
  order and selection. A library playlist row, the first or last saved list at its edge, a lone
  saved list, and a sorted (not stored-order) Playlists list each exit 0 and change neither the
  stored order nor the rows.
- Both commands change no view, search state, other list, current track, playback, or Apple
  Music remote id, and schedule no fetch or request; the reordered stored list persists through
  the next settings save, as the local move rows' does.
- `--move-list-up` or `--move-list-down` followed by another argument prints the usual two-line
  usage error and exits 2 without contacting the player; the listener refuses the wire lines
  `move-list-up now` and `move-list-down now` with the unexpected-argument error, while the bare
  lines are accepted and echoed.
- `docs/usage.md` lists both flags and their behavior, `--help` and `README.md` name both,
  `docs/invariants.md` records the mapping, and `make check` passes.

## Done
