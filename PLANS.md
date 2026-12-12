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

### Move the remote-flag mapping test out of `src/cli/tests.rs` into a focused `remote_flags.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/cli/tests.rs` (about 1,776 lines) still holds one 359-line test,
`remote_flags_parse_to_their_commands`, that pins that each remote flag parses to its `Command`.
It is the file's largest single block and its subject — the flag-to-command mapping — stands
alone. Move it verbatim into a sibling `src/cli/tests/remote_flags.rs` so the parent shrinks by
about a fifth and the mapping reads on its own. No production code and no test-body change.

**Ground truth verified this run.** The block is one contiguous function: the `#[test]`
immediately above `fn remote_flags_parse_to_their_commands`, through that function's closing
brace, immediately before the `#[test]` above `fn quit_flag_parses_to_the_quit_command` (about
359 lines). The function declares no helper, no local `use`, and no `let` binding: every
statement is `assert_eq!(run(&[…]), CliAction::Remote(Command::…))`, using `run`, `CliAction`,
and `Command` (plus string literals and `.to_string()`). All three resolve through the parent
test module's `use super::*;` (with `Command` coming from the parent's
`use crate::ipc::{Command, SortField, ViewName};`). The tests immediately around it,
`version_text_names_the_package_version` and `quit_flag_parses_to_the_quit_command`, stay.

**Approach and files.**

1. `src/cli/tests.rs`: cut the block from the `#[test]` above
   `fn remote_flags_parse_to_their_commands` through that function's closing brace, keeping the
   attribute, name, and body. Leave `run`, the imports, and every other test in place.
2. Create `src/cli/tests/remote_flags.rs`: a `//!` doc naming the subject (every remote flag
   parses to its command), then `use super::*;`, then the cut block verbatim in source order.
3. `src/cli/tests.rs`: register `mod remote_flags;` immediately after `mod extra_arguments;`,
   keeping the declarations alphabetical.
4. `docs/invariants.md`: no change. Grepped it for `remote_flags_parse_to_their_commands`: it is
   pinned nowhere, and every pinned cli test keeps naming the file that defines it.

**Acceptance criteria.**

- `src/cli/tests/remote_flags.rs` defines exactly `remote_flags_parse_to_their_commands` with its
  `#[test]` attribute, name, body, inputs, and expected commands unchanged; `src/cli/tests.rs`
  defines it no more, and its diff removes nothing beyond the moved block.
- Test discovery lists the test once under `cli::tests::remote_flags` with the original leaf
  name; `make test-one TEST=remote_flags` runs it and passes; the staying tests, including
  `version_text_names_the_package_version` and `quit_flag_parses_to_the_quit_command`, still run.
- Behavior is unchanged: `run(&["--play"])` yields `CliAction::Remote(Command::Play)`; each flag
  that takes a value (e.g. `--play-list "Morning Drive"`, `--search echo`, `--select-row 3`)
  yields its command carrying that value; and the test's last case remains
  `run(&["--catalog-search", "catalog hit"])` yielding
  `Command::CatalogSearch("catalog hit".to_string())`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and `src/cli/`
for `remote_flags` and `remote_flags.rs`: no such module exists. The finished
`extra_arguments.rs` split moved a different test out of this file and left this one; the
finished entries that mention `remote_flags_parse_to_their_commands` only appended flag cases to
it. No pending or finished entry moves it, and no pending change edits `src/cli/tests.rs`. Out
of scope: splitting the one test into per-flag tests (a restructure, not a verbatim move), the
per-flag validation tests that stay, `run`, and production parse code.

**Size.** One 359-line test moved verbatim, one module registration, one module doc — no
production code, no test logic, and no documentation pins.

## Done
