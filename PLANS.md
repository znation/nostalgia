# Plans

## Planned

_None yet._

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
