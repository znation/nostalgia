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

### Add a `--print-actions` flag that prints the keymap's action names and exit (planned 2026-12-18 by the plan role)

**Goal.** Finish the vocabulary-flag family. Every flag that takes a name from
a known space has a flag that lists that space — `--view` with
`--print-views`, `--sort`/`--sort-desc` with `--print-sort-fields`,
`--visualizer` with `--print-visualizers`, the preset flags with
`--print-eq-presets`, the list flags with `--print-lists`,
`--set-output-device` with `--print-devices` — but `--set-key
<action>=<keysym>`'s action names, taken from the keymap's `ACTIONS` table in
src/settings/keymap/actions.rs, have no listing flag: `--print-keys` prints
only the saved overrides ("The default bindings are never listed"), and the
names live only in docs/usage.md and docs/invariants.md prose, which can drift
from the table. `nostalgia --print-actions` prints every configurable action
name, one per line in `ACTIONS` table order, and exits 0 — the names `--set-key`
accepts, rendered from the one table `set_key_unknown_action_text` in
src/cli/errors.rs already suggests from, so the output cannot drift from the
table. The flag prints names only: saved overrides stay `--print-keys`'s
output and the defaults stay in the docs, so the two flags stay orthogonal.

**Approach.**
1. src/cli/mod.rs: a `PrintActions` variant with a family-style doc comment at
   the end of the print-variant group.
2. Parse: `"--print-actions" => CliAction::PrintActions` in src/cli/parse.rs
   after the last print arm (currently `--print-playlist-window-position`, or
   the position/size/list-remotes arms if the in-flight entries merge first);
   the `extra_or` guard keeps a trailing token an extra-argument report.
3. Dispatch: an arm after `PrintVisualizers` in src/cli/dispatch.rs, modeled on
   `PrintViews`/`PrintSortFields`: iterate
   `crate::settings::keymap::ACTIONS` — the same import src/cli/errors.rs
   already carries — and `println!("{}", definition.name)` per entry. No
   settings read, no window, no sign-in, no socket contact, no settings write,
   and nothing on stderr: the vocabulary is a compile-time constant, so the
   flag has no failure mode and no file fixture to exercise.
4. Inventory: the flag joins the `local_only` list in src/cli/inventory.rs
   after `"--print-playlist-window-position"` — local-only, and
   `the_parser_and_wire_protocol_name_the_same_commands` requires them there.
5. HELP_TEXT: one line in src/cli/help.rs after `--print-visualizers` in the
   vocabulary group — "Print the action names --set-key accepts and exit" — at
   the existing description column.
6. Docs: a README Usage print-flags sentence beside the `--print-keys`
   sentence; a docs/usage.md paragraph beside the `--print-keys` entry naming
   the flag and pointing at the `--set-key` value rules, plus a mention in the
   `--set-key` rules section; docs/invariants.md — the flag joins the
   `## Command line` cross-check enumeration of local-only flags, the
   print-flag section beside `--print-views`/`--print-sort-fields`/
   `--print-visualizers` describes the outcome, and the `## Configurable
   keymap` section names the flag as the CLI listing of the action table. The
   `src/repo_hygiene/cli_docs.rs` scans cover the docs.
7. Tests: a parser-arm test in src/cli/tests.rs mirroring
   `print_views_flag_prints_the_view_words` — the bare flag parses to its
   variant, and a trailing token yields `CliAction::ExtraArgument` naming the
   flag and the token — plus a literal vocabulary pin mirroring
   `sort_field_keys_are_the_words_the_sort_flags_accept`: the test enumerates
   every current action name as a literal in table order, so adding or
   renaming an action fails the test until the pin is updated. No existing test
   pins the literal action names — the keymap's own tests and the `--set-key`
   diagnostics use single names or derive them from the table — so the pin is
   new. No binary end-to-end case is added: the vocabulary flags have none, the
   dispatch arm reading a compile-time table having no file fixture to
   exercise.
8. Coordination: the in-flight `--print-visualization-window-position` and
   `--print-playlist-window-size`/`--print-visualization-window-size` entries
   and the pending `--print-list-remotes`/`--print-resume-positions` entry edit
   the same parse/dispatch/inventory/help anchors and the same doc paragraphs;
   this entry appends after all of them in the queue, and each conflict is one
   array entry, one help line, and one doc line. Unlike those entries, this one
   reads no settings file, adds no renderer to src/cli/print.rs, and its
   dispatch arm sits in the vocabulary cluster beside `PrintVisualizers` rather
   than the saved-field cluster they extend.

**Acceptance criteria.**
- `nostalgia --print-actions` prints every configurable action name in the
  keymap's `ACTIONS` table — the same names `--set-key` accepts and the
  `--set-key` unknown-action refusal suggests — one per line in table order,
  and exits 0 with an empty stderr. The output is the table rendered one name
  per line, so a rename or addition shows up in the output at once.
- The flag reads no settings file: it prints the same names with no settings
  path resolved, and the run opens no window, signs in nowhere, contacts no
  socket, and writes no settings file.
- `--print-actions extra` prints the same extra-argument usage error and exit 2
  as the other print flags.
- The parser arm is pinned in src/cli/tests.rs mirroring
  `print_views_flag_prints_the_view_words`, and the literal pin test enumerates
  every current action name as a literal in table order, so a table change
  fails the pin until the pin is updated.
- `nostalgia --help` lists the flag with its description in the same column as
  the other vocabulary flags.
- README.md and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's cross-check
  enumeration names the flag and its print-flag section describes the outcome.
- `cargo build --locked` exits 0.

## Done
