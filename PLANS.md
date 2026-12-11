# Plans

## Planned

_None yet._

### Browse context menu: open File info for a song row (planned 2026-12-11 by the plan role)

**Why:** The browse row's right-click menu is Nostalgia's version of Winamp's playlist context
menu, but it offers no `File info` row: a mouse user must select the row, then reach for Alt+3.
Winamp's playlist right-click opens the file-info dialog for the pressed song. Add the same row to
the context menu on the levels whose rows are songs, reusing the existing File info panel so the
menu gains no state and no fetch of its own.

**Approach:**

- `src/ui/message/context.rs`: add `BrowseContextAction::FileInfo` beside the existing actions.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, add a `File info` row after `Open`
  when the showing level's rows are songs — `CurrentView::Songs`, `CurrentView::AllSongs`, and
  `CurrentView::RecentlyPlayed`, the three levels `WinampPlayer::file_info_track` resolves a
  selected song from. A small predicate (for example `fn rows_are_songs(view: &CurrentView) -> bool`)
  keeps the three-way match in one place. Every other level keeps its current rows unchanged.
- `browse_context_action`: map `BrowseContextAction::FileInfo` to `Message::ToggleFileInfo`, after
  the existing menu-closing step, so the row runs exactly the Alt+3 toggle (which also closes any
  other transient panel and restores a shaded window itself). No new handler or player field.
- `docs/usage.md`'s context-menu paragraph: list `File info` among the rows and say it appears on
  the song lists (`Songs`, `All Songs`, Recently Played) and opens File info for the right-clicked
  row's song, while the album, artist, playlist, genre, year, and composer lists omit it.
- `docs/invariants.md` `## Browse row context menu`: record the row's song-level restriction and
  its `ToggleFileInfo` dispatch, and add the new tests to the `Pinned by.` list.

**Files touched:** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- Right-clicking a row on the `Songs`, `All Songs`, or `Recently Played` list draws a `File info`
  row; choosing it closes the menu and opens the File info panel for the row that was
  right-clicked, showing that song's title/artist/album and not the currently playing track, with
  playback unchanged.
- The `Artists`, `Albums`, `All Albums`, `Recently Added`, `Playlists`, `Genres`, `Years`, and
  `Composers` menus draw no `File info` row, and their existing rows are unchanged.
- The new row keeps the menu's existing rules: Escape, `Close`, or the backdrop closes without
  opening File info, and every other row still closes the menu and runs its existing action.
- `docs/usage.md` names the row and its song-list levels, `docs/invariants.md` records the
  guarantee with the new tests in `Pinned by.`, and `make check` passes.

### Remote control: choose the visualizer mode with `--visualizer <spectrum|scope|off>` (planned 2026-12-11 by the plan role)

**Why:** The remote control reaches playback, the two separate windows, Repeat/Shuffle/always-on-top,
volume, balance, and seek, but not the LCD's drawing. Today the spectrum → oscilloscope → hidden mode
moves only by clicking the visualizer row (which cycles) or by hiding and restoring whatever drawing is
current with `V`; a script or remote user cannot select a known mode. Expose the existing three-state
mode through the same CLI path, using the exact words the settings file already stores, so the remote
command, the saved `visualizer_mode=` line, and `VisualizerMode::key`/`from_key` cannot drift.

**Approach:**

- `src/ipc.rs`: add `Command::Visualizer(VisualizerMode)` (importing `crate::settings::VisualizerMode`),
  with `line()` returning `visualizer <mode.key()>`; `message()` mapping to the new
  `Message::SetVisualizerMode(mode)`; and a `parse_line` arm that reads the next word through
  `VisualizerMode::from_key` and refuses a missing or unknown word with a one-line reason naming the three
  accepted words. The existing extra-argument check and `MAX_COMMAND_BYTES` cap apply unchanged.
- `src/ui/message.rs`: add `SetVisualizerMode(VisualizerMode)` beside `CycleVisualizerMode`.
- `src/ui/handlers/playback.rs`: add `set_visualizer_mode(player, mode)` that sets
  `visualizer_visible = mode.visible()` and `visualizer_scope = mode == VisualizerMode::Scope` (the same
  pair `visualizer_mode()` reads); make `cycle_visualizer` derive the next mode and call that helper, so
  the click and the remote command share one setter and the hidden mode still keeps the stored spectrum
  and its poll.
- `src/ui/mod.rs`: dispatch `Message::SetVisualizerMode(mode)` to the handler beside the cycle arm.
- `src/cli.rs`: add `CliAction::VisualizerArgument(Option<String>)`, a `visualizer_action` helper that
  turns `--visualizer <word>` into `CliAction::Remote(Command::Visualizer(mode))` and reports a missing,
  unknown, or extra argument exactly like `--balance`/`--seek` do, a `visualizer_argument_text` line naming
  `--visualizer` and the accepted words, the `HELP_TEXT` row, and the parse arm.
- `src/main.rs`: handle `CliAction::VisualizerArgument` by printing that text and exiting with status 2.
- `src/repo_hygiene.rs`: add `--visualizer` to the test's list of README-documented flags.
- Tests: in `src/ipc.rs`, cover the wire line and parse round trip for all three words, an unknown word, a
  missing word, an extra argument, and the `Message::SetVisualizerMode` mapping; in `src/cli.rs`, cover all
  three words, the missing/unknown/extra forms, the error text, and the help-text needle; in
  `src/ui/tests/panels_tests.rs`, add a test that each mode sets both display flags, schedules no work, and
  that selecting Off keeps the stored spectrum; in `src/ui/tests/toggle_persist_tests.rs`, add a test that
  `SetVisualizerMode` for each word reaches the saved snapshot's `visualizer_mode` (including Off) and a
  saved scope restores as the oscilloscope.
- Docs: add `--visualizer <spectrum|scope|off>` to the README `## Usage` command list and to
  `docs/usage.md` `## Remote control`, saying it selects the LCD's drawing like clicking the visualizer row
  through its modes, that `off` hides the row without clearing the stored spectrum, and that the choice is
  the same saved `visualizer_mode=` value; extend `docs/invariants.md` `## Command line` with the new
  argument's no-extra-argument and exact-word guarantee, and add the new persistence test to the
  `## Settings persistence` `Pinned by.` list.

**Files touched:** `src/ipc.rs`, `src/ui/message.rs`, `src/ui/handlers/playback.rs`, `src/ui/mod.rs`,
`src/cli.rs`, `src/main.rs`, `src/repo_hygiene.rs`, `src/ui/tests/panels_tests.rs`,
`src/ui/tests/toggle_persist_tests.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With a player running, `nostalgia --visualizer scope` makes the LCD draw the oscilloscope immediately,
  `--visualizer spectrum` returns to the analyzer bars, and `--visualizer off` hides the row without
  clearing the stored spectrum or stopping the poll; each exits 0.
- Each accepted command leaves the next launch on that same drawing: the saved settings carry
  `visualizer_mode=spectrum|scope|off`, matching what clicking the visualizer row to that mode would save.
- `nostalgia --visualizer`, `--visualizer loud`, and `--visualizer scope extra` print the existing
  usage-error shape (naming `--visualizer` and the accepted words on the first line) and exit with status 2
  before any socket is resolved; with no player running, a valid command prints the usual one-line
  no-player report and exits 1.
- `nostalgia --help` and the README list the flag, and `docs/usage.md` describes the three words plus the
  saved setting they share; `docs/invariants.md` records the command guarantee and the new test.

## Done
