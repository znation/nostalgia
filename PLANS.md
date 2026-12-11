# Plans

## Planned

_None yet._

### Remote control: set the balance with `--balance <0-100>` (planned 2026-12-11 by the plan role)

**Why:** The player's balance slider is a saved, visible control, and a second
invocation can already set the volume, but not the balance. `--volume` maps a
0–100 percentage onto `Message::VolumeChange`; the balance has no remote
counterpart even though `Message::BalanceChange` is already the slider's own
message and `AppState::set_balance` clamps the value. Scripts and desktop
shortcuts need the same parity the other mixer and transport controls have.

**Approach:**

- `src/ipc.rs`: add `Command::Balance(u8)` beside `Command::Volume`, with
  `line()` returning `balance <level>` and `message()` mapping the percentage
  to the slider's `[-1.0, 1.0]` range as `f32::from(level) / 50.0 - 1.0`
  (0 = hard left, 50 = center, 100 = hard right) and returning
  `Message::BalanceChange`. Add a `"balance"` arm to `parse_line` mirroring
  the volume arm's whole-number 0–100 checks and its missing/above-range/
  extra-argument refusals, and extend the parser's doc comment with the new
  argument.
- `src/cli.rs`: recognize `--balance` as `CliAction::Remote` when it carries a
  valid level; add a `BalanceArgument(Option<String>)` variant and a
  `balance_action` parser mirroring `volume_action`, plus `balance_argument_text`
  naming `--balance` and the 0–100 range; add `--balance <0-100>` to
  `HELP_TEXT` under the remote-control flags.
- `src/main.rs`: print `balance_argument_text` for `BalanceArgument` and exit 2,
  beside the existing volume and seek argument arms.
- Tests: in `src/ipc.rs`, add `Balance(0)`, `Balance(50)`, and `Balance(100)`
  to `every_command_parses_back_from_its_wire_line`, map those three to
  `-1.0`, `0.0`, and `1.0` in `each_command_maps_to_its_player_message`, and
  extend `an_out_of_range_or_malformed_volume_is_refused` (or a sibling
  balance case) with missing, 101, 255, -1, fractional, and extra-argument
  lines plus `ok balance 50` in `an_accepted_reply_is_not_a_refusal`. In
  `src/cli.rs`, extend the remote-flag parse test with `--balance 0`, `50`,
  and `100`, the malformed-argument cases, and `help_text_names_every_flag_and_variable`.
- `src/repo_hygiene.rs`: add `--balance` to the README flag list checked by
  `the_readme_documents_the_cli_flags`.
- `README.md`: add `--balance <0-100>` to the remote-control sentence in
  `## Usage`.
- `docs/usage.md`: add `--balance <0-100>` to the `## Remote control` command
  list, saying 0 is hard left, 50 is center, 100 is hard right, and the
  command sets the same balance the slider shows.
- `docs/invariants.md`: extend `## Command line`'s remote-control guarantee
  with the balance command's range and mapping, its round-trip and
  no-argument rule, and add the new tests to its `Pinned by.` list.

**Files touched:** `src/ipc.rs`, `src/cli.rs`, `src/main.rs`,
`src/repo_hygiene.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With the player running at a centered balance, `nostalgia --balance 100`
  exits 0 and the balance slider and playback move to hard right; a second
  invocation with `--balance 0` moves them to hard left, and `--balance 50`
  restores exact center. The change reaches the audio backend through the same
  `Message::BalanceChange` path as a slider drag and is saved like any other
  balance change.
- The socket accepts `balance 0`, `balance 50`, and `balance 100` as whole
  command lines and answers `ok balance 0` / `ok balance 50` / `ok balance
  100`; each command parses back from its `line()`. A missing level, `101`,
  `255`, `-1`, a fractional level, or a value followed by another argument is
  refused, and `nostalgia --balance now` reports the bad level and exits 2
  without contacting the player.
- `--help` lists `--balance <0-100>`, `README.md` names the flag, and
  `docs/usage.md` plus `docs/invariants.md` describe the same range and
  mapping.
- `make check` passes.

## Done
