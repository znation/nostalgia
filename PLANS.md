# Plans

## Planned

### Remote control: toggle Stop after current and Manual playlist advance (planned 2026-12-11 by the plan role)

**Why:** The OPTIONS menu already exposes `Stop after current: On/Off` (also
Ctrl+V) and `Manual playlist advance: On/Off`, and both have handlers behind
them, but a second invocation can only toggle Repeat, Shuffle, and
always-on-top. Scripts that drive playback need the same remote parity for the
two end-of-song behaviors, and each command should deliver the same message or
handler the local control uses so the remote and local paths cannot drift.

**Approach:**

- `src/ipc.rs`: add `Command::StopAfterCurrent` and `Command::ManualAdvance`
  beside `Command::Repeat` and `Command::Shuffle` (in the toggle group, not at
  the enum's end, away from the planned balance additions). `line()` returns
  `stop-after-current` and `manual-advance`; `message()` returns
  `Message::ToggleStopAfterCurrent` and `Message::ToggleManualAdvance`. Add both
  `"stop-after-current"` and `"manual-advance"` parse arms beside `"repeat"`
  and `"shuffle"`; they take no argument, so the parser's existing trailing
  argument check already refuses one.
- `src/ui/message.rs`: add `ToggleManualAdvance` beside `ToggleRepeat` and
  `ToggleShuffle`, with a doc comment saying it flips only the shared
  manual-advance flag (persisted like Repeat and Shuffle) and schedules no
  work. `src/ui/mod.rs`: route `Message::ToggleManualAdvance` to the existing
  `handlers::playback::toggle_manual_advance`, the function the OPTIONS row's
  `OptionsChoice::ManualAdvance` already calls, so both routes stay one path.
- `src/cli.rs`: recognize `--stop-after-current` and `--manual-advance` as
  `CliAction::Remote` in `parse`; add both to `HELP_TEXT`'s remote-control
  block. Extend `remote_flags_parse_to_their_commands`,
  `help_text_names_every_flag_and_variable`, and
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (one new
  flag with a trailing word, expecting `CliAction::ExtraArgument`).
- `src/repo_hygiene.rs`: add both flags to the README flag list checked by
  `the_readme_documents_the_cli_flags`.
- `README.md`: add both flags to the remote-control sentence in `## Usage`.
- `docs/usage.md`: add both to the `## Remote control` command list, saying
  `stop-after-current` toggles the one-shot Stop after current flag exactly
  like Ctrl+V and its OPTIONS row (and is not saved), while `manual-advance`
  toggles the OPTIONS row's Manual playlist advance flag and is saved like
  Repeat and Shuffle.
- `docs/invariants.md`: in `## Command line`, extend the no-argument toggle
  sentence with both commands, their wire lines, their messages, and the
  shared handler for manual advance; add the new tests to the `Pinned by.`
  list.
- Tests: in `src/ipc.rs`, add both commands to
  `every_command_parses_back_from_its_wire_line`, assert their messages in
  `each_command_maps_to_its_player_message`, refuse `stop-after-current on`
  and `manual-advance now` in `an_unknown_or_malformed_line_is_refused`, and
  accept `ok stop-after-current` and `ok manual-advance` in
  `an_accepted_reply_is_not_a_refusal`. In `src/ui/tests/transport_tests.rs`,
  add `remote_stop_after_current_command_flips_the_flag` (drive the command's
  message twice through `update` on a fresh `test_player`, seeing the flag go
  on then off with playback untouched) and
  `remote_manual_advance_command_flips_the_shared_flag` (the same
  `assert_toggles_shared_state` shape as the remote Repeat and Shuffle tests,
  reading `AppState::manual_advance`).

**Files touched:** `src/ipc.rs`, `src/cli.rs`, `src/ui/message.rs`,
`src/ui/mod.rs`, `src/repo_hygiene.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`, `src/ui/tests/transport_tests.rs`.

**Acceptance:**

- `nostalgia --stop-after-current` flips the one-shot flag: one invocation arms
  it (the next natural song end stops playback instead of advancing) and a
  second disarms it, changing no transport state and adding nothing to the
  saved settings.
- `nostalgia --manual-advance` flips the shared flag like the OPTIONS row:
  with it on a natural song end stops, a second invocation restores the normal
  advance, and the new value is saved so the next launch restores it.
- The socket accepts `stop-after-current` and `manual-advance` as whole command
  lines and answers `ok stop-after-current` / `ok manual-advance`; each parses
  back from its `line()`, and a word after either is refused with the existing
  extra-argument error.
- `--help` lists both flags, `README.md` names both, and `docs/usage.md` plus
  `docs/invariants.md` describe the same behavior.
- `make check` passes.

## Done
