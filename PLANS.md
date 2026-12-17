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

### Add a `--print-devices` flag that prints the host's output device names and exits (planned 2026-12-17 by the plan role)

**Goal.** Give the command line a way to learn the output-device names that
`--set-output-device <name>` accepts and that the Preferences device row lists,
without opening a window, contacting a running player, or loading the settings
file. Today the only CLI-visible path to a device name is the error text of a
failed `--set-output-device` (which lists the available names) or opening the
Preferences panel; a user choosing a device has no direct query.

**Approach.** A local-only print flag, mirroring the `--print-lists` family:

1. Reuse the host enumeration the audio worker already runs: `output_device_names`
   in `src/audio/player/device/enumerate.rs` — the bounded named-helper call under
   `DEVICE_QUERY_TIMEOUT`, the stalled-helper cap, and the skip-unreadable-descriptions
   rule the `## Output device` invariant pins. Expose it to the CLI arm by widening
   the re-export chain the way `set_device_failure_report` already is
   (`pub(crate) use` in `src/audio/player/device.rs` next to its `open` re-export,
   then `pub(crate) use player::device::output_device_names;` in `src/audio.rs`
   beside the existing `set_device_failure_report` re-export), so `src/main.rs`
   calls `audio::output_device_names()`. The enumeration's own behavior is unchanged.
2. Parse: `"--print-devices" => CliAction::PrintDevices` in `src/cli/parse.rs` —
   the plain arm, so the trailing `extra_or` guard refuses any trailing token as an
   extra argument like every other flag. Add the `CliAction::PrintDevices` variant
   and a pure renderer `output_device_names_text(names: &[String]) -> String` to
   `src/cli/mod.rs`, built on the module's existing `lines_text` helper: one name
   per line in enumeration order, control characters debug-escaped by the shared
   `report_text::escape_terminal_text` renderer — the treatment `--print-lists`
   and `--print-notes` give host- or file-provided text.
3. Inventory and help: add `--print-devices` to the `local_only` list in
   `src/cli/inventory.rs` (the flag has no wire command; the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check requires the
   listing), and a `--print-devices` line to `HELP_TEXT` in `src/cli/help.rs`.
4. Arm in `src/main.rs` beside the other print arms: no settings load, no window,
   no socket contact. `Ok(names)` prints the rendered text and exits 0 — an empty
   list prints nothing, the `--print-lists` empty case. `Err(error)` prints the
   error on stderr and exits 1, the environment-failure code the unresolved-socket
   path and the player-not-answering path already use: a wedged daemon, a host
   enumeration failure, or the stalled cap is an environment failure, not a
   typed-argument refusal, so it is not the status-2 `refuse` shape.
5. Docs: the README Usage print-flags sentence and `docs/usage.md` — both are
   scanned by `src/repo_hygiene/cli_docs.rs` (HELP_TEXT must list every accepted
   flag; README and usage.md must name every HELP_TEXT flag). Update
   `docs/invariants.md` `## Command line` to name the flag and its outcomes, and
   `## Output device` to note the new local caller of the enumeration.

**Files touched.** `src/audio/player/device/enumerate.rs` (visibility only if the
re-export chain needs it), `src/audio/player/device.rs`, `src/audio.rs`,
`src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/inventory.rs`, `src/cli/help.rs`,
`src/main.rs`, `src/cli/tests.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-devices` on a host that reports devices prints each device
  name, one per line, in the host's enumeration order, and exits 0 — the same
  names `--set-output-device` matches against and the Preferences device row shows.
- A host that reports zero devices prints nothing on stdout and exits 0.
- A host enumeration that fails (platform error, bound missed, stalled cap,
  refused helper) prints the enumeration error on stderr and exits 1, with empty
  stdout.
- `output_device_names_text` is pinned by unit tests: one name per line in order;
  an empty slice renders `""`; a name carrying a control character reaches the
  text debug-escaped by the shared renderer (mirroring
  `saved_notes_text_escapes_control_characters_in_the_id_and_note`).
- `run(&["--print-devices"])` parses to `CliAction::PrintDevices`, and
  `run(&["--print-devices", "extra"])` parses to `CliAction::ExtraArgument` naming
  the flag (src/cli/tests.rs, mirroring the `--print-lists` pair).
- `the_parser_and_wire_protocol_name_the_same_commands` passes with
  `--print-devices` listed local_only.
- HELP_TEXT lists `--print-devices`, and README.md and docs/usage.md name it —
  the `src/repo_hygiene/cli_docs.rs` scans pass.
- `docs/invariants.md` `## Command line` names the flag and its exit outcomes;
  `## Output device` names the local caller.
- `cargo build --locked` exits 0.

## Done
