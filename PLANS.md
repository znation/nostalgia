# Plans

## Planned

_None yet._

### Remote control: open and close the playlist and visualization windows (planned 2026-12-11 by the plan role)

**Why:** The OPTIONS menu and the `PL` button open and close the separate
playlist editor and visualization windows, and Ctrl+Shift+E adds a keyboard
route for the visualization window, but a running player driven from the
command line can only drive playback, shade, volume, and seek. A second
invocation cannot show or hide either window, even though both toggles already
exist as `Message::TogglePlaylistWindow` and
`Message::ToggleVisualizationWindow`, so a remote command would run exactly the
same path as the local control. Scripts and desktop shortcuts need that parity;
the socket's `Command` already says it mirrors the transport and window
controls.

**Approach:**

- `src/ipc.rs`: add `Command::PlaylistWindow` and `Command::VisualizationWindow`
  beside `Shade`/`Unshade`. Their `line()` forms are `playlist-window` and
  `visualization-window`; `message()` returns `Message::TogglePlaylistWindow`
  and `Message::ToggleVisualizationWindow`. Add the two arms to `parse_line`
  (no argument; an argument after them is refused by the existing
  extra-argument check), and say in the enum docs that they toggle.
- `src/cli.rs`: recognize `--playlist-window` and `--visualization-window` as
  `CliAction::Remote` with those commands, add them to `HELP_TEXT` under the
  remote-control flags, and extend `remote_flags_parse_to_their_commands` and
  `help_text_names_every_flag_and_variable`.
- `src/main.rs`: no new branch; `CliAction::Remote` already sends any command.
- Tests: extend `every_command_parses_back_from_its_wire_line` and
  `each_command_maps_to_its_player_message` in `src/ipc.rs`; add
  `remote_window_commands_toggle_the_separate_windows` in
  `src/ui/tests/window_tests.rs` that sends each command's message through
  `update` and sees the playlist window become visible with a stored id then
  hidden, and the visualization window likewise while clearing its fullscreen
  flag.
- `src/repo_hygiene.rs`: add both flags to the README flag list checked by
  `the_readme_documents_the_cli_flags`.
- `README.md`: add both flags to the remote-control sentence in `## Usage`.
- `docs/usage.md`: add both to the `## Remote control` command list and say they
  toggle their window exactly like the `PL` button/`Playlist window` row and the
  `Visualization window` row — opening at the remembered position or closing the
  open window — and that they take no argument.
- `docs/invariants.md`: extend `## Command line`'s remote-control guarantee with
  the two commands and their round-trip and parse rules, add the new tests to
  its `Pinned by.` list, and add one sentence to `## Playlist window` and
  `## Visualization window` naming the remote command as another publisher of
  the same message.

**Files touched:** `src/ipc.rs`, `src/cli.rs`, `src/ui/tests/window_tests.rs`,
`src/repo_hygiene.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- Against a running player with both windows closed, `nostalgia
  --playlist-window` opens the playlist editor at its remembered position and
  exits 0; a second invocation closes it and clears its stored id. `nostalgia
  --visualization-window` does the same for the visualization window, and
  closing it clears the fullscreen flag.
- These commands take no value: `nostalgia --playlist-window now` and
  `nostalgia --visualization-window now` report the extra argument and exit 2
  without contacting the player, and `--help` lists both flags.
- The socket accepts `playlist-window` and `visualization-window` as whole
  command lines and answers `ok playlist-window` / `ok visualization-window`;
  the command-to-line round trip and the message mapping are covered.
- `README.md` names both flags, and `docs/usage.md` and `docs/invariants.md`
  describe the same toggle behavior and tests.
- `make check` passes.

## Done
