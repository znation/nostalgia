# Plans

## Planned

_None yet._

### Keyboard: Ctrl+Shift+E opens and closes the Visualization window (planned 2026-12-11 by the plan role)

**Why:** The separate visualization window has a mouse route (the OPTIONS menu's
`Visualization window: Shown/Hidden` row and its own `✕`) but no keyboard route,
while every other window and panel has one: Ctrl+W rolls the main window up,
Alt+E toggles the playlist editor, Alt+G the equalizer, Ctrl+P Preferences,
Ctrl+L the Play URL panel, and Alt+O the menu. Ctrl+Shift+E is unbound today
(plain E toggles the equalizer, Alt+E the playlist window, and Ctrl+E and
Shift+E map nothing), so it can join the configurable key table and be moved
by a `key-<action>` row like Ctrl+L and Ctrl+P.

**Approach:**

- `src/settings/keymap.rs`: add one `ActionDef` to `ACTIONS`, named
  `visualization-window`, with the single default `controlled_shifted(character('e'))`.
  It sits with the other key-table entries, so a saved `key-visualization-window=`
  row is parsed, reported, and re-emitted like every other override with no new
  parser code.
- `src/ui/shortcuts.rs`: map the action name in `action_message` to the existing
  `Message::ToggleVisualizationWindow`; extend the module doc's list of classic
  bindings. No new arm is needed in `shortcut`, because `bound_action` checks
  the `ACTIONS` defaults before `classic_message_for`.
- `src/ui/handlers/window.rs`: no behavior change. `toggle_visualization_window`
  already opens the window at its remembered windowed position and closes the
  stored id, and `Message::ToggleVisualizationWindow` is the same message the
  OPTIONS row dispatches, so the chord cannot drift from the menu row.
- Tests: in `src/ui/shortcuts/tests.rs`, a `message_for` case that Ctrl+Shift+E
  (with `E` either case) publishes `Message::ToggleVisualizationWindow`, and an
  exact-chord case proving Ctrl+E, Shift+E, Ctrl+Alt+E, Ctrl+Logo+E, and plain E
  do not, while plain E still publishes `Message::ToggleEqualizerPanel` and
  Alt+E still publishes `Message::TogglePlaylistWindow`; extend the saved-override
  test to move `visualization-window` to another chord, prove the old default is
  suppressed, and unbind it with an empty value. In
  `src/ui/tests/shortcuts_tests.rs`, an end-to-end case with `test_player`: the
  chord opens the visualization window (a stored id and a visible window), and
  the same chord again closes it (the id clears).
- `docs/usage.md`: name Ctrl+Shift+E in the keyboard bindings paragraph, mention
  it in the visualization-window paragraph, and add `visualization-window` to
  the configurable action list.
- `docs/invariants.md`: extend `## Visualization window` with the keyboard
  route as a second publisher of `Message::ToggleVisualizationWindow`, extend
  `## Configurable keymap`'s action list with `visualization-window`, and pin
  the new tests by name.

**Files touched:** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`,
`src/ui/shortcuts/tests.rs`, `src/ui/tests/shortcuts_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- On a launch with no key overrides and the visualization window closed,
  Ctrl+Shift+E opens a 480×270 window at its remembered windowed position, and
  pressing the chord again closes it and clears the stored id; this is the same
  open/close path the OPTIONS row runs, including clearing the fullscreen flag.
- Ctrl+E, Shift+E, Ctrl+Alt+E, and Ctrl+Logo+E do not toggle the visualization
  window; plain E still toggles the equalizer panel and Alt+E still toggles the
  playlist editor window.
- A saved `key-visualization-window=ctrl+shift+u` row moves the binding: the new
  chord toggles the window and Ctrl+Shift+E no longer does; an empty value leaves
  both chords without the toggle, and the settings line survives a save and
  reload in canonical form.
- `docs/usage.md` names the chord and the action, and `docs/invariants.md`'s
  visualization-window and configurable-keymap sections name the same route and
  the tests that pin it.
- `make check` passes.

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
