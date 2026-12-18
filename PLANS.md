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

### Add `--print-repeat` and `--print-shuffle` flags that print the saved repeat and shuffle flags and exit (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the two persisted transport toggles that have
remote toggle setters but no query path: Repeat and Shuffle.
`--repeat`/`--shuffle` (`Command::Repeat`/`Command::Shuffle` →
`Message::ToggleRepeat`/`Message::ToggleShuffle`,
src/ipc/protocol/dispatch.rs) flip flags the settings file persists — the
`repeat=`/`shuffle=` lines `Settings::to_text` always writes
(src/settings/text/encode.rs), which the loader parses through
`parse_into` (src/settings/text/mod.rs) and
`SettingsSnapshot::apply_to` restores at boot
(src/settings/snapshot.rs) — and the central save point persists each
toggle (`ToggleRepeat`/`ToggleShuffle` are not in
`skips_settings_persist`, src/ui/mod.rs). Nothing reads them back today:
`--now-playing` reports only `playing`/`paused`/`stopped`, the track label,
and the elapsed-over-total readout (src/ui/handlers/now_playing.rs). These
two local-only flags print the saved state without a window, socket contact,
or settings write — the `--print-eq` shape, the family's state-owned
flag with defaults.

**Output decision (settled here; no design question left).** Each flag
prints one line — `repeat on` or `repeat off` (likewise `shuffle`) — the
exact wording `eq_state_text` uses for `eq on`/`eq off` and
`auto on`/`auto off` (src/cli/print.rs). No settings file, or a missing
`repeat=`/`shuffle=` line, prints `off`: the default the next launch
restores, which is what the `PrintEq` arm does with no file ("the loader's
defaults print the state the next launch resumes with", src/main.rs) — not
the `--print-title-format` empty case, which prints nothing because
`title_format` is an `Option<String>` with no default while repeat/shuffle
are `bool`s `apply_to` always restores. The file stores Rust booleans
(`true`/`false`); the flags print the family's `on`/`off` words.

**Approach.** Two local-only print flags:

1. Getters: add `#[must_use] pub fn repeat(&self) -> bool` and
   `#[must_use] pub fn shuffle(&self) -> bool` to the `impl Settings`
   block in src/settings/fields.rs beside `fade_out_secs()` — the fields
   are private today (src/settings.rs) and have no getters.
2. Pure renderers in src/cli/print.rs beside `eq_state_text`: one per
   flag, taking `Option<&Settings>` and rendering `repeat on`/`repeat off`
   (and `shuffle on`/`shuffle off`), with `None` rendering `off` — the
   default the next launch restores. Pure over the loaded values, so the
   wording is testable without touching the environment or the filesystem.
   The text is words only, so no terminal-escape step is needed.
3. Parse: `"--print-repeat" => CliAction::PrintRepeat` and
   `"--print-shuffle" => CliAction::PrintShuffle` in src/cli/parse.rs —
   the plain valueless arms beside `"--print-title-format"`/`"--print-skin"`,
   so the trailing `extra_or` guard refuses any trailing token like every
   other flag. Add the two `CliAction` variants with doc comments in
   src/cli/mod.rs.
4. Arms in src/main.rs beside `PrintEq`: the read-only
   `settings::file_store::FileStore::load_from_environment()` load, print
   the renderer's text, and exit 0. A malformed `repeat=`/`shuffle=` line
   carries only the loader's own stderr report (the slot keeps its default);
   the missing-file case prints the default `off` like `--print-eq`. No
   window, sign-in, socket contact, or settings write.
5. Inventory and help: add both flags to the `local_only` list in
   src/cli/inventory.rs — neither has a wire command (`--repeat`/`--shuffle`
   are wire commands, the print flags are not), and the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check
   requires the listing — and one line each to `HELP_TEXT` in
   src/cli/help.rs beside the `--print-fade-out`/`--print-output-device`
   lines.
6. Docs: the README Usage print-flags sentence and `docs/usage.md`'s
   print-flag prose — both scanned by `src/repo_hygiene/cli_docs.rs` — and
   `docs/invariants.md` `## Command line` naming both flags and their
   outcomes.
7. Tests: pure renderer pins and parser pins in src/cli/tests.rs; binary
   end-to-end cases in tests/print_saved_state_diagnostic.rs — the family's
   stdout/stderr/exit-code contract — whose saved-content file gives the two
   flags opposite boolean values so a swapped renderer fails. That file is
   also edited by the in-flight bugfix branch (temp-dir rework), so anchor
   on symbol names and rebase.

Note for the implementer: `src/cli/{mod,parse,print,inventory,help}.rs`,
`src/main.rs`, `src/settings/fields.rs`, `src/cli/tests.rs`, `README.md`,
and `docs/usage.md` are also edited by the in-flight `--print-volume`/
`--print-balance` entry — anchor edits on the symbol anchors above and
rebase rather than assuming a clean tree.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/main.rs`,
`src/settings/fields.rs`, `src/cli/tests.rs`,
`tests/print_saved_state_diagnostic.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-repeat` with a saved `repeat=true` prints `repeat on`
  on one line and exits 0; `repeat=false` prints `repeat off`.
- `nostalgia --print-shuffle` has the same shape: `shuffle on` /
  `shuffle off`.
- With no settings file, or with the `repeat=`/`shuffle=` line missing,
  each flag prints the default the next launch restores — `repeat off` /
  `shuffle off` — and exits 0; the loader's missing-file silence stands,
  with no new stderr promise.
- A hand-edited unusable line (say `repeat=abc`) prints the default `off`;
  the loader's own stderr report for the line stands.
- A trailing token after either flag is the extra-argument error every
  other valueless flag reports; neither flag contacts the socket, opens a
  window, or writes the settings file.
- The renderer's `on`/`off` wording and its `None`-defaults case are pinned
  by pure tests, and the parser arms — including the extra-argument refusal
  — are pinned in src/cli/tests.rs.
- The binary end-to-end cases run each flag against a scratch settings file
  carrying opposite boolean values (`repeat=true`, `shuffle=false`) and see
  `repeat on` and `shuffle off` on stdout, an empty stderr, and exit 0 — a
  swapped or cross-rendering arm fails.
- HELP_TEXT, README.md, and docs/usage.md name both flags, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names both flags and their outcomes.
- `cargo build --locked` exits 0.

## Done
