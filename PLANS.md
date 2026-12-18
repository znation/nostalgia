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

### Add a `--print-manual-advance` flag that prints the saved manual-advance flag and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the third persisted transport toggle with a
remote toggle setter: Manual playlist advance. `--manual-advance`
(`CliAction::Remote(Command::ManualAdvance)`, src/cli/parse.rs →
`Message::ToggleManualAdvance`, src/ipc/protocol/dispatch.rs) flips the
`manual_advance` flag the settings file persists — the `manual_advance=`
line `Settings::to_text` always writes (src/settings/text/encode.rs), which
the loader parses through `parse_into` (src/settings/text/mod.rs) and
`SettingsSnapshot::apply_to` restores at boot (src/settings/snapshot.rs) —
and the central save point persists the toggle because
`ToggleManualAdvance` is not in `skips_settings_persist` (src/ui/mod.rs).
Nothing reads it back today: `--now-playing` reports only playing state,
the track label, and the time readout (src/ui/handlers/now_playing.rs).
This local-only flag prints the saved state without a window, socket
contact, or settings write — the `--print-eq` shape, the family's
state-owned flag with defaults, mirroring the `--print-repeat`/
`--print-shuffle` entry queued just above.

**Output decision (settled here; no design question left).** The flag prints
one line — `manual advance on` or `manual advance off` — the `on`/`off` words
`eq_state_text` uses for `eq on`/`eq off` (src/cli/print.rs), with the phrase
matching the wire command's own name (`--manual-advance`). No settings file,
or a missing or malformed `manual_advance=` line, prints `off`: the default
the next launch restores (`manual_advance: false` in src/settings.rs's
default block), which is what the `PrintEq` arm does with no file — not the
`--print-title-format` empty case, which prints nothing because
`title_format` is an `Option<String>` with no default while `manual_advance`
is a `bool` `apply_to` always restores. The file stores a Rust boolean
(`true`/`false`); the flag prints the family's `on`/`off` words.

**Approach.** One local-only print flag:

1. Getter: add `#[must_use] pub fn manual_advance(&self) -> bool` to the
   `impl Settings` block in src/settings/fields.rs beside `fade_out_secs()` —
   the field is private today (src/settings.rs) and has no getters.
2. Pure renderer in src/cli/print.rs beside `eq_state_text`: takes
   `Option<&Settings>` and renders `manual advance on`/`manual advance off`,
   with `None` rendering `off` — the default the next launch restores. Pure
   over the loaded values, so the wording is testable without touching the
   environment or the filesystem. Words only, so no terminal-escape step.
3. Parse: `"--print-manual-advance" => CliAction::PrintManualAdvance` in
   src/cli/parse.rs — the plain valueless arm beside `"--print-repeat"`, so
   the trailing `extra_or` guard refuses any trailing token like every other
   flag. Add the `CliAction` variant with a doc comment in src/cli/mod.rs.
4. Arm in src/main.rs beside `PrintEq`/`PrintRepeat`: the read-only
   `settings::file_store::FileStore::load_from_environment()` load, print the
   renderer's text, and exit 0. A malformed `manual_advance=` line carries
   only the loader's own stderr report (the slot keeps its default);
   the missing-file case prints the default `off` like `--print-eq`. No
   window, sign-in, socket contact, or settings write.
5. Inventory and help: add the flag to the `local_only` list in
   src/cli/inventory.rs — it has no wire command (`--manual-advance` is a
   wire command, the print flag is not), and the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check requires
   the listing — and one line to `HELP_TEXT` in src/cli/help.rs beside the
   `--print-repeat`/`--print-shuffle` lines.
6. Docs: the README Usage print-flags sentence and `docs/usage.md`'s
   print-flag prose — both scanned by `src/repo_hygiene/cli_docs.rs` — and
   `docs/invariants.md` `## Command line` naming the flag and its outcome.
7. Tests: pure renderer pin and parser pin in src/cli/tests.rs (the
   `print_volume_flag_prints_the_saved_volume_level` shape); binary
   end-to-end case in tests/print_saved_state_diagnostic.rs — the family's
   stdout/stderr/exit-code contract — with the saved-content file carrying
   `manual_advance=true` so a default-rendering arm fails.

Note for the implementer: src/cli/{mod,parse,print,inventory,help}.rs,
`src/main.rs`, `src/settings/fields.rs`, `src/cli/tests.rs`,
`tests/print_saved_state_diagnostic.rs`, `README.md`, `docs/usage.md`, and
`docs/invariants.md` are also edited by the queued `--print-repeat`/
`--print-shuffle` entry above — anchor edits on the symbol anchors above and
rebase rather than assuming a clean tree.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/main.rs`,
`src/settings/fields.rs`, `src/cli/tests.rs`,
`tests/print_saved_state_diagnostic.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-manual-advance` with a saved `manual_advance=true`
  prints `manual advance on` on one line and exits 0; `manual_advance=false`
  prints `manual advance off`.
- With no settings file, or with the `manual_advance=` line missing, the flag
  prints the default the next launch restores — `manual advance off` — and
  exits 0; the loader's missing-file silence stands, with no new stderr
  promise.
- A hand-edited unusable line (say `manual_advance=abc`) prints the default
  `off`; the loader's own stderr report for the line stands.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag does not contact the socket, open a
  window, or write the settings file.
- The renderer's `on`/`off` wording and its `None`-defaults case are pinned
  by a pure test, and the parser arm — including the extra-argument refusal —
  is pinned in src/cli/tests.rs.
- The binary end-to-end case runs the flag against a scratch settings file
  carrying `manual_advance=true` and sees `manual advance on` on stdout, an
  empty stderr, and exit 0 — a default-rendering or swapped arm fails.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

### Move the CLI dispatch match and its exit helpers out of `fn main()` into `src/cli/dispatch.rs` (planned 2026-12-18 by the organize role)

**Goal.** `src/main.rs` is 631 lines and roughly 500 of them are a single
`fn main()` (lines 90–587): a `match` over `cli::CliAction` whose arms are
the ~19 `--print-*`/diagnostic arms, ~39 one-line argument-refusal arms, and
the ~138-line `Remote` arm (skin-path canonicalization, seven pre-send
name-refusal guards, socket-path resolution, query/action dispatch), followed
by ~26 lines of UI startup. The entry point should read as "parse → dispatch
→ launch the UI", and the handling of `CliAction` belongs with the `cli`
module that already owns the action model (`CliAction`), the parser
(`parse`), the print renderers (`print`), and the refusal wording (`errors`).
This moves where the dispatch code lives; it changes no behavior.

**Target structure.**

- New `src/cli/dispatch.rs`:
  - `pub fn dispatch(action: CliAction) -> iced::Result` — the
    `match action` holds every arm except `CliAction::Run`: the print arms,
    the refusal arms, and the whole `Remote` arm with its guards and socket
    code. Arm bodies move verbatim, byte-identical including comments; the
    arms' `cli::`, `settings::`, `ipc::`, `audio::`, and `equalizer::` paths
    resolve unchanged from inside the `cli` module, and
    `crate::skin::canonical_pack_path` is already fully qualified.
  - The three exit helpers move with the code that uses them — `refuse`,
    `print_text_or_exit`, and `canonical_skin_command`, doc comments
    included — private to `dispatch.rs`. No module outside `src/main.rs`
    references any of the three (verified by grep over src, tests, docs).
- `src/cli/mod.rs`: add `mod dispatch;` and `pub use dispatch::dispatch;`
  beside the existing `mod print;` / `pub use print::*;` pair, and extend the
  module doc's "This module holds the action model…" sentence to name the
  dispatch.
- `src/main.rs`: keep the module declarations and reduce `fn main()` to:

  ```rust
  fn main() -> iced::Result {
      match cli::parse(std::env::args_os().skip(1)) {
          cli::CliAction::Run => {}
          action => return cli::dispatch(action),
      }
      // UI startup unchanged: FileStore::from_environment, load, apply_to,
      // AppState, apple_music::init_service, ui::init_ui.
  }
  ```

  `Run` stays the only arm that falls through to the UI; `main.rs` lands at
  roughly 150 lines.

**Behavior.** None: every arm moves byte-identical, so exit codes (0/1/2),
stdout/stderr text, and their order are unchanged. The binary e2e families
that drive these arms through the built binary are the contract and stay
unedited.

**Files touched.** `src/cli/dispatch.rs` (new), `src/cli/mod.rs`,
`src/main.rs`, `docs/invariants.md`.

**Acceptance criteria.**

- `cargo build --locked` exits 0 and `make check` is green.
- The moved match arms and the three helpers are byte-identical to their
  pre-move `src/main.rs` lines (diff the moved block against the original
  ranges; comments included).
- `src/main.rs` holds no `refuse`, `print_text_or_exit`, or
  `canonical_skin_command`, no `CliAction::` arm other than `Run`, and is
  under 200 lines.
- The binary e2e families pass unchanged: `tests/refusal_arms.rs`,
  `tests/remote_arm_refusals_diagnostic.rs`,
  `tests/print_saved_scalars_diagnostic.rs`,
  `tests/print_saved_state_diagnostic.rs`,
  `tests/set_skin_command_diagnostic.rs`,
  `tests/print_devices_diagnostic.rs`,
  `tests/print_list_diagnostic.rs`.
- `docs/invariants.md`: every line pinning a moved arm or helper is
  repointed from `src/main.rs` to `src/cli/dispatch.rs` (today that is the
  `set_key` Remote-arm guard near line 1762, the `PrintList` and `PrintPreset`
  arm pins near lines 6755 and 6775, and the `play_list` pre-send guard pin
  near line 7584 — re-grep `main.rs` after the move for the exact set); the
  pin naming the UI-startup path resolution (`FileStore::from_environment` →
  `ui::init_ui`, near line 3532) stays on `main.rs`.
- A grep for `canonical_skin_command`, `print_text_or_exit`, and `refuse`
  over src, tests, and markdown docs finds no stale reference to `main.rs`
  as their home.
- No user-visible change: `README.md`, `docs/usage.md`, and `HELP_TEXT` are
  untouched.

Note for the implementer: the in-flight `--print-volume`/`--print-balance`
entry adds two more print arms to this same match and lists `src/main.rs`
in its files touched. If that entry lands first, move its two arms into
`dispatch.rs` with the rest; if this restructure lands first, the feature adds
its arms (and its renderers' wording) in `src/cli/dispatch.rs` and
`src/cli/print.rs` instead, and updates its own files-touched list.

### Add a `--print-autoscroll` flag that prints the saved autoscroll flag and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for one more persisted transport toggle that has a
remote toggle setter but no query path: the Now Playing title's autoscroll
choice. `--autoscroll` (`Command::Autoscroll` → `Message::ToggleAutoscroll`,
src/ipc/protocol/dispatch.rs) flips a flag the settings file persists — the
`autoscroll=` line `Settings::to_text` always writes
(src/settings/text/encode.rs), which the loader parses through `parse_into`
(src/settings/text/mod.rs) — and the toggle persists (`ToggleAutoscroll` is not
in `skips_settings_persist`, src/ui/mod.rs, so the central save point writes it).
Nothing reads it back today. This local-only flag prints the saved state
without a window, socket contact, or settings write — the `--print-eq` shape,
the family's state-owned flag with defaults. It is the autoscroll sibling of the
queued `--print-repeat`/`--print-shuffle` pair and the pending
`--print-manual-advance` entry, but its own flag and its own entry.

**Output decision (settled here; no design question left).** The flag prints
one line — `autoscroll on` or `autoscroll off` — the exact wording
`eq_state_text` uses for `auto on`/`auto off` (src/cli/print.rs). The
`autoscroll` field is a `bool` that defaults to `true` (src/settings.rs), so
the no-settings-file case and a missing `autoscroll=` line print
`autoscroll on`: the default the next launch resumes with, which is what the
`PrintEq` arm does with no file ("the loader's defaults print the state the
next launch resumes with", src/main.rs) — not the `--print-volume` empty case,
which prints nothing when no file is saved while autoscroll is a state-owned
flag whose default the launch always resumes with. The file stores Rust
booleans (`true`/`false`); the flag prints the family's `on`/`off` words.

**Approach.** One local-only print flag:

1. No new getter: `Settings::autoscroll()` already exists
   (src/settings/fields.rs, `#[must_use] pub fn autoscroll(&self) -> bool`),
   unlike the repeat/shuffle fields this family added getters for. The flag
   reads it straight through.
2. Pure renderer in src/cli/print.rs beside `eq_state_text`:
   `autoscroll_state_text` taking `Option<&Settings>` and rendering
   `autoscroll on`/`autoscroll off`, with `None` rendering `autoscroll on` —
   the default the next launch resumes with. Pure over the loaded value, so the
   wording is testable without touching the environment or the filesystem. The
   text is words only, so no terminal-escape step is needed.
3. Parse: `"--print-autoscroll" => CliAction::PrintAutoscroll` in
   src/cli/parse.rs — the plain valueless arm beside
   `"--print-title-format"`/`"--print-skin"`, so the trailing `extra_or` guard
   refuses any trailing token like every other flag. Add the
   `CliAction::PrintAutoscroll` variant with a doc comment in src/cli/mod.rs.
4. Arm in src/main.rs beside `PrintEq`: the read-only
   `settings::file_store::FileStore::load_from_environment()` load, print the
   renderer's text, and exit 0. A malformed `autoscroll=` line keeps the default
   (`parse_into` leaves the slot unchanged, src/settings/text/mod.rs) and
   carries only the loader's own stderr report; the missing-file case prints the
   default `autoscroll on` like `--print-eq`. No window, sign-in, socket
   contact, or settings write.
5. Inventory and help: add the flag to the `local_only` list in
   src/cli/inventory.rs — it has no wire command (`--autoscroll` is a wire
   command, the print flag is not), and the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check requires the
   listing — and one line to `HELP_TEXT` in src/cli/help.rs beside the
   `--print-fade-out`/`--print-volume` lines.
6. Docs: the README Usage print-flags sentence and `docs/usage.md`'s print-flag
   prose — both scanned by `src/repo_hygiene/cli_docs.rs` — and
   `docs/invariants.md` `## Command line` naming the flag and its outcome.
7. Tests: pure renderer pins and a parser pin in src/cli/tests.rs; binary
   end-to-end cases in tests/print_saved_state_diagnostic.rs — the family's
   stdout/stderr/exit-code contract — whose saved-content file gains an
   `autoscroll=false` line so the flag sees `autoscroll off` while the no-file
   case sees the `autoscroll on` default, so a swapped or wrong-default renderer
   fails. That file is also edited by the in-flight `--print-repeat`/
   `--print-shuffle` entry and the pending `--print-manual-advance` entry, so
   anchor on symbol names and rebase.

Note for the implementer: `src/cli/{mod,parse,print,inventory,help}.rs`,
`src/main.rs`, `src/cli/tests.rs`, `README.md`, and `docs/usage.md` are also
edited by the in-flight `--print-repeat`/`--print-shuffle` entry and the pending
`--print-manual-advance` entry — anchor edits on the symbol anchors above and
rebase rather than assuming a clean tree. `src/settings/fields.rs` is NOT
touched (the autoscroll getter already exists).

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/main.rs`, `src/cli/tests.rs`,
`tests/print_saved_state_diagnostic.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-autoscroll` with a saved `autoscroll=true` prints
  `autoscroll on` on one line and exits 0; `autoscroll=false` prints
  `autoscroll off`.
- With no settings file, or with the `autoscroll=` line missing, the flag prints
  `autoscroll on` — the default the next launch resumes with — and exits 0; the
  loader's missing-file silence stands, with no new stderr promise.
- A hand-edited unusable line (say `autoscroll=abc`) prints the default
  `autoscroll on`; the loader's own stderr report for the line stands.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag contacts no socket, opens no window, and
  writes no settings file.
- The renderer's `on`/`off` wording and its `None`-defaults-to-`autoscroll on`
  case are pinned by pure tests, and the parser arm — including the
  extra-argument refusal — is pinned in src/cli/tests.rs.
- The binary end-to-end cases run the flag against a scratch settings file
  carrying `autoscroll=false` and see `autoscroll off` on stdout, an empty
  stderr, and exit 0, and against a missing file see the `autoscroll on`
  default — a renderer that ignores the saved value or gets the default
  backwards fails.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

## Done
