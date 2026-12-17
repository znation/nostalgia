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

### Refuse a mistyped `--set-output-device` name with its nearest device name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped `--set-output-device` name rides the wire today, where
`set_output_device_remote` → `request_device_switch`
(`src/ui/handlers/preferences/devices.rs`) forwards it to the backend, `open_named_device_now`
(`src/audio/player/device/open.rs`) matches it against no enumerated device, and the failure
lands only in the Preferences row's note — the client has already exited 0 on the listener's
`ok set-output-device`, which `reply_for` (`src/ipc/unix.rs`) writes on forward, before the
switch settles. The near-miss family (`--delete-preset`, `--eq-preset`, `--open-list`,
`--play-list`, `--add-…-to-list`) refuses a name it can prove unknown before the socket is
resolved; `--set-output-device` is the one remaining value-vocabulary flag without that guard
(`--rename-list`/`--rename-preset` take *new* names, and `--set-skin` already validates
client-side in `main.rs`). Add the sibling: a name no enumerated output device carries exactly
is refused client-side, with the nearest device name suggested, exiting 2 before the socket is
resolved.

**Approach.**

1. `src/cli/errors.rs`: a new `pub fn output_device_unknown_name_text(value: &str, devices: &[String]) -> String`
   in the `unknown_name_text` shape: `error_text(&format!("--set-output-device takes an output
   device name, not {value:?}{}", suggestion_suffix(value, devices.iter().map(String::as_str))))`
   — the same `; did you mean "word"?` suffix the family's refusals build over
   `inventory::closest`, candidates in enumeration (host) order.
2. `src/cli/mod.rs`: a new `pub fn output_device_refusal(devices: &[String], name: &str) -> Option<String>`
   — `None` when `devices` is empty or any device equals `name` exactly, otherwise
   `Some(output_device_unknown_name_text(name, devices))`. The exact-equality match mirrors
   `open_named_device_now`'s own rule (`device_name != name` — case-sensitive, no folding):
   unlike the saved-list and preset family, whose servers match with `eq_ignore_ascii_case`,
   the device open is exact, so the client refuses exactly the names the player would refuse
   and never one it would apply. The name reaching the check is already trimmed by
   `free_text_action` (`src/cli/parse.rs`), matching the worker's comparison.
3. Visibility: `output_device_names` (`src/audio/player/device/enumerate.rs`) is
   `pub(in crate::audio)`. If the unmerged `--print-devices` entry has not landed the
   `pub(crate) use self::enumerate::output_device_names;` line in `src/audio/player/device.rs`
   and `pub(crate) use player::device::output_device_names;` in `src/audio.rs` (the
   `set_device_failure_report` re-export shape those two files already carry), this change adds
   those same two lines; if it has, reuse them — when both entries add the lines, keep one copy.
4. `src/main.rs`, the `CliAction::Remote` arm, after the `--add-…-to-list` guard and before the
   socket path resolves: `if let ipc::Command::SetOutputDevice(name) = &command && let Ok(devices) =
   audio::output_device_names() && let Some(text) = cli::output_device_refusal(&devices, name) {
   refuse(text); }` — `refuse` is the shared exit-2 helper. The enumeration is the same bounded
   one the Preferences device row uses (worker → `enumerate_device_names`: the
   `DEVICE_QUERY_TIMEOUT` bound, unreadable descriptions skipped, the stalled-helper cap). An
   `Err` reply or an empty list passes through: the command takes today's path and no new line
   is promised — the same load-at-error seam the settings family uses.
5. Tests beside the family's decision-function tests in `src/cli/tests/flag_argument_text.rs`
   (where `add_to_list_refusal` and `open_list_refusal` are pinned): the text builder for a near
   miss and for a non-near miss; the decision for an exact match (pass), a case-differing name
   (refuse — the player's open would refuse it), an empty list (pass), and a mismatch (refuse).
6. Docs: README.md's near-miss sentence gains `--set-output-device`; docs/usage.md's exit-2
   sentence (the one naming `--view`, `--sort`/`--sort-desc`, and `--visualizer`) and the two
   `--set-output-device` paragraphs (the remote-command section and the CLI-flag section) name
   the client-side refusal; docs/invariants.md's `## Command line` `set-output-device` paragraph
   gains the client-side guarantee, a `**Pinned by.**` bullet naming the new tests, and a
   history sentence — the treatment this family's behavior changes received.

No new flag: `--set-output-device` already exists, so `src/cli/inventory.rs`, `HELP_TEXT`, and
the parser↔wire cross-check are untouched. The server side is untouched: the panel's note
behavior and the remote handler's pass-through stay pinned as they are.

**Acceptance criteria.**

1. Given a host that enumerates at least one output device, `nostalgia --set-output-device
   <near-miss>` prints on stderr `nostalgia: --set-output-device takes an output device name,
   not "X"; did you mean "Y"?` followed by the `Try 'nostalgia --help' for more information.`
   line, exits 2, and contacts no socket — it fails the same way with no player running.
2. A name equal to an enumerated device's description is sent to the player exactly as today:
   exit 0 when a player answers, the unchanged no-player report and exit 1 when none does. The
   check never refuses a name the running player would open.
3. A case-differing name ("macbook speakers" against an enumerated "MacBook Speakers") is
   refused like any other mismatch — the player's own open matches exactly — with the nearest
   name suggested.
4. When the enumeration fails (`Err`) or returns no names, the command takes today's path
   unchanged: sent as-is, and no new stderr line appears from this check.
5. A name that is neither exact nor a near miss is refused with the same two-line shape and no
   `did you mean` suffix, matching the family's non-near-miss behavior.
6. The existing refusals are unchanged: a missing, blank, or control-character-bearing value
   still prints the free-text argument refusal and exits 2, at parse time before any enumeration
   runs.
7. README.md, docs/usage.md, and docs/invariants.md `## Command line` name the new refusal, and
   the invariants `Pinned by` list names tests that exist.
8. `make check` passes.

**Dedupe and scope.** Independent of the waiting entries in behavior: `--reset-keys` (in
flight) and `--print-devices` (waiting) add a command and a print flag; this guards an existing
one. The only shared surface is the two re-export lines (handled in step 3) and additive doc
lines in different sentences. Out of scope: making the remote device switch report its
completion (the listener's `ok` contract is sent-on-forward for every action command — a
completion-bound reply is a protocol change), the remote variant of `--print-devices` (the query
mechanism is hardcoded to `--now-playing`), suggestions for `--rename-list`/`--rename-preset`
(their values are new names), and any change to the player-side note behavior.

**Size.** Roughly 120–180 lines including tests: one text helper, one decision function, a
pre-send guard, two re-export lines if absent, pure-function tests, and three documentation
edits. The match rule, candidate order, wording, suffix format, exit code, and every
pass-through case are fixed above; no design question is left open for the implementer.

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

### Add `--print-title-format` and `--print-skin` flags that print the saved scalar settings and exit (planned 2026-12-17 by the plan role)

**Goal.** Close the last uncovered corner of the print-flag family: the two
saved string settings that have setter commands but no CLI readback. `--set-title-format`
and `--set-skin` (with their `--clear-` counterparts) write the file's `title_format=`
and `skin=` lines, but the only way to read them back today is opening the Preferences
panel or parsing `settings.ini` by hand. These two local-only flags print the saved value
— or nothing — without a window, socket contact, or settings write.

**Approach.** Two local-only print flags, mirroring the `--print-lists` family:

1. A shared pure renderer in `src/cli/mod.rs` beside `lines_text`:
   `saved_setting_value_text(value: Option<&str>) -> String` — `""` for `None` (the
   `--print-lists` empty case), otherwise the value run through the module's existing
   `crate::report_text::escape_terminal_text` renderer followed by one newline. The
   escape matters for `--print-skin`: the settings loader takes a `skin=` line's text
   verbatim (`non_empty` in `src/settings/text/mod.rs` — no control-character check, so
   a hand-edited line can carry one), while `title_format=` refuses control characters
   at load (`carries_control` → `reports.unusable`); the shared renderer covers both.
2. Parse: `"--print-title-format" => CliAction::PrintTitleFormat` and
   `"--print-skin" => CliAction::PrintSkin` in `src/cli/parse.rs` — the plain valueless
   arms, so the trailing `extra_or` guard refuses any trailing token as an extra
   argument like every other flag. Add the two `CliAction` variants in `src/cli/mod.rs`.
3. Inventory and help: add both flags to the `local_only` list in
   `src/cli/inventory.rs` (neither has a wire command; the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check requires the
   listing), and one line each to `HELP_TEXT` in `src/cli/help.rs` beside the
   `--print-keys`/`--print-eq` lines.
4. Arms in `src/main.rs` beside the other print arms, each the read-only
   `settings::file_store::FileStore::load_from_environment()` load the `PrintLists` arm
   uses — no window, sign-in, socket contact, or settings write. `Some(text)` prints
   `saved_setting_value_text`, exit 0; `None` (no settings file, no such line, or an
   empty value) prints nothing and exits 0 — the family's empty case, not the
   `--print-list` exit-2 refusal shape, which exists only for a named item that matches
   no saved entry. A malformed or unreadable file carries only the loader's own stderr
   reports, as in the `PrintLists` arm comment.
5. Docs: the README Usage print-flags sentence and `docs/usage.md`'s print-flag prose —
   both are scanned by `src/repo_hygiene/cli_docs.rs` (HELP_TEXT must list every
   accepted flag; README and usage.md must name every HELP_TEXT flag). Update
   `docs/invariants.md` `## Command line` to name both flags and their outcomes.

Note for the implementer: `src/cli/parse.rs`, `src/cli/help.rs`,
`src/cli/inventory.rs`, `src/main.rs`, `README.md`, `docs/usage.md`, and
`docs/invariants.md` are also edited by the in-flight `--print-devices` and
`--set-output-device` entries — anchor edits on the symbol anchors above and rebase
rather than assuming a clean tree.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/inventory.rs`,
`src/cli/help.rs`, `src/main.rs`, `src/cli/tests.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-title-format` with a saved `title_format=Rock` prints `Rock` on one
  line and exits 0 — the same string the Preferences title-format box shows and
  `--set-title-format` stores.
- `nostalgia --print-skin` with a saved `skin=/path/pack.wsz` prints that path on one
  line and exits 0.
- With no settings file, or no `title_format=`/`skin=` line, or an empty value for
  either, the corresponding flag prints nothing on stdout and exits 0.
- A saved `skin=` path carrying a control character (reachable only by hand-editing the
  file — the loader accepts skin text verbatim) prints debug-escaped by the shared
  renderer, mirroring `saved_notes_text_escapes_control_characters_in_the_id_and_note`.
- `saved_setting_value_text` is pinned by unit tests: `None` renders `""`; `Some("x")`
  renders `"x\n"`; a control character reaches the text debug-escaped.
- `run(&["--print-title-format"])` parses to `CliAction::PrintTitleFormat` and
  `run(&["--print-title-format", "extra"])` parses to `CliAction::ExtraArgument` naming
  the flag; the same pair for `--print-skin` (src/cli/tests.rs, mirroring the
  `--print-lists` pair).
- `the_parser_and_wire_protocol_name_the_same_commands` passes with both flags listed
  local_only.
- HELP_TEXT lists both flags, and README.md and docs/usage.md name both — the
  `src/repo_hygiene/cli_docs.rs` scans pass.
- `docs/invariants.md` `## Command line` names both flags and their exit outcomes.
- Neither arm opens a window, contacts a socket, or writes the settings file — the same
  read-only load as `--print-lists`.
- `cargo build --locked` exits 0.

## Done
