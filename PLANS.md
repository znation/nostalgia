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

### Add a `--print-visualizers` flag that lists the words `--visualizer` accepts and exits (planned 2026-12-17 by the plan role)

**Goal.** `nostalgia --print-visualizers` prints the three mode words `--visualizer` accepts —
`spectrum`, `scope`, `off`, one per line — and exits 0 without opening a window. It is the third
fixed-vocabulary local flag of the print family beside the waiting `--print-views` entry: the
vocabulary is a compile-time constant, the flag reads no state, and it has no failure mode beyond
the extra-argument rule the other unit flags share.

**Approach.**

1. `src/settings/visualizer_mode.rs`: add
   `pub const ALL: [VisualizerMode; 3] = [VisualizerMode::Spectrum, VisualizerMode::Scope, VisualizerMode::Off];`
   and make `from_key` iterate `ALL` instead of its inline three-variant array — same words, same
   order, and the file's existing test module already covers `from_key`.
2. `src/cli/mod.rs`: add `CliAction::PrintVisualizers` beside `PrintSettingsPath` and `PrintLists`.
3. `src/cli/parse.rs`: a `"--print-visualizers"` arm beside the `"--print-lists"` arm; no short
   form, no value.
4. `src/main.rs`: a `PrintVisualizers` arm beside the other local-flag arms: print each
   `VisualizerMode::ALL` member's `key()` on its own stdout line and `return Ok(())`. No settings
   resolution, no window, sign-in, socket, or write — the flag reads nothing, so no loader stderr
   report applies in any outcome.
5. `src/cli/inventory.rs`: add `"--print-visualizers"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands`.
6. `src/settings/visualizer_mode.rs` (existing test module): pin that `VisualizerMode::ALL`'s
   `key()`s, in `ALL` order, are exactly `spectrum`, `scope`, `off` — the literal words the flag
   prints. The existing tests derive expected words from `key()` itself, so no test pins the
   literals today.
7. Docs in the same change: a `HELP_TEXT` line beside `--print-lists` (`src/cli/help.rs`); the
   README.md Usage sentence that names `--version`/`--help`/`--settings-path`/`--print-lists` as
   exiting without opening a window; the docs/usage.md local-flag paragraph beside `--print-lists`;
   and docs/invariants.md, whose CLI section names the local-only flags in its parser/wire
   cross-check sentence (today `--help`, `--version`, `--settings-path`, and `--print-lists`) and
   lists the CLI tests under "Pinned by" — both gain this change's flag and test name.

**Dedupe and scope.** Grepped PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md,
docs/usage.md, docs/invariants.md, and `src/` for a visualizer-vocabulary flag
(`print-visualizers`, `print_visualizers`, `PrintVisualizers`, "visualizer vocabulary", "mode
words"): the only hits are the waiting `--print-views` entry's out-of-scope sentence naming the
`--visualizer` modes as a possible later sibling and the finished `visualizer.rs` drawing split
(unrelated); no planned, open, or finished entry adds the flag. The waiting entries share the
`local_only` array, `HELP_TEXT`, and the doc scans but no other machinery; this entry comes later
in the queue, so the merges are sequential and each adds one array entry and one doc line. The
`--visualizer` flag's own parsing, value handling, and nearest-word suggestion (`visualizer_action`
in `src/cli/parse.rs`) are unchanged.

**Files touched.** `src/settings/visualizer_mode.rs` (one const, `from_key`'s iterator, one test
in the existing module), `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`,
`src/cli/inventory.rs` (one list entry), `src/cli/help.rs`, README.md, docs/usage.md,
docs/invariants.md, and the CLI parse tests in `src/cli/tests.rs`.

**Acceptance criteria.**

1. Given any environment, `nostalgia --print-visualizers` prints exactly three stdout lines —
   `spectrum`, `scope`, `off`, one word per line in `VisualizerMode::ALL` order — and exits 0. No
   window, no socket contact, and nothing on stderr in any outcome; `NOSTALGIA_SETTINGS_PATH`
   cannot change the output because the flag reads no file.
2. The printed words are exactly `--visualizer`'s accepted vocabulary: the new test pins the three
   literal words in `ALL` order, `VisualizerMode::from_key` still accepts exactly those words and
   rejects others (its existing tests pass unchanged), and a mistyped `--visualizer` value's
   nearest-accepted-word error keeps naming from the same vocabulary.
3. `parse(&["--print-visualizers"])` yields `CliAction::PrintVisualizers` (test in
   `src/cli/tests.rs` beside `print_lists_flag_prints_the_saved_list_names`); the flag takes no
   value and has no short form, and a trailing argument is reported as an extra argument for that
   flag with exit status 2, exactly as `--print-lists`' trailing argument is.
4. The vocabulary guards pass with only this change's one `local_only` array entry: the
   parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the
   README/help/usage doc scans all accept `--print-visualizers`; `--help` lists it.
5. The `--version`, `--help`, `--settings-path`, `--print-lists`, and `--visualizer` parse tests
   pass unchanged, and `cargo build --locked` succeeds.

**Size.** Roughly 60–90 lines including tests: one const and one iterator swap in
`visualizer_mode.rs`, one `CliAction` variant, one parse arm, a three-line main arm, one inventory
list entry, one `HELP_TEXT` line, four documentation lines, the parse test, and the literal pin —
the vocabulary is a compile-time constant with no load step and no failure modes. No design
question is left open: the flag name, the three words, their order, the output channel, and the
exit code are all fixed above.

## Done
