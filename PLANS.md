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

### Add a `--print-views` flag that lists the words `--view` accepts and exits (planned 2026-12-17 by the plan role)

**Goal.** `--view <name>` selects one of the browse's eight root lists, and its accepted words are
the `ViewName` keys (`src/ipc/protocol/values.rs`); a script driving the player has to read them
out of `--help`'s inline `--view <all-songs|…|composers>` list or provoke an error to enumerate
them. Add one local diagnostic flag, `--print-views`, that prints every word `--view` accepts — one
per line on stdout, in `ViewName::ALL` order — and exits without opening a window, signing in, or
reading the settings file or contacting a running player, in the same shape as
`--version`/`--help`/`--settings-path` (exit 0 in every outcome; the vocabulary is a compile-time
constant, so the flag has no failure mode and no stderr case). It joins `--settings-path`,
`--print-eq-presets`, and `--print-lists` as the local diagnostic family and is the sibling the
waiting `--print-lists` entry names as out of scope for a later entry.

**Ground truth verified this run.** `ViewName` is a Copy enum of the eight root views with
`pub const ALL: [Self; 8]` and `pub fn key()` returning `all-songs`, `all-albums`,
`recently-added`, `recently-played`, `playlists`, `genres`, `years`, and `composers`
(`src/ipc/protocol/values.rs`); `from_key` is the exact inverse of `key`, and `view_action`
(`src/cli/parse.rs`) routes the `--view` argument through `ViewName::from_key`, so those eight
words are exactly `--view`'s vocabulary — saved list names are not part of it (they open with
`--open-list`). Local-only flags live as `CliAction::PrintVersion`/`PrintHelp`/`PrintSettingsPath`
(`src/cli/mod.rs`), parse arms beside `"--settings-path" => CliAction::PrintSettingsPath`
(`src/cli/parse.rs`), main arms beside each other (`src/main.rs`), and one `local_only` array in
`the_parser_and_wire_protocol_name_the_same_commands` (`src/cli/inventory.rs`). `HELP_TEXT`
(`src/cli/help.rs`) carries a local-flags block beside the `--settings-path` line, and README.md
and docs/usage.md each carry a sentence naming `--version`/`--help`/`--settings-path` as exiting
without opening a window; the doc scans `the_readme_documents_the_cli_flags`,
`the_help_text_documents_the_cli_flags`, and `the_usage_reference_documents_the_cli_flags`
(`src/repo_hygiene/cli_docs.rs`) plus `the_parser_and_help_text_name_the_same_flags`
(`src/cli/inventory.rs`) require every flag named in all three docs. Existing coverage:
`view_takes_one_of_the_eight_root_names` (`src/cli/tests.rs`) round-trips `--view <name.key()>`
for every `ALL` member — deriving the expected words from `key()` itself, so no test pins the
eight literal words in order — and `src/ipc/protocol/values.rs` has no test module. Grepped
PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/usage.md, and `src/` for a
view-vocabulary flag (`print-views`, `print_views`, `PrintViews`, "view vocabulary", "accepted
view", "view words"): the only hit is the waiting `--print-lists` entry's out-of-scope sentence
naming `--print-views` as a possible later sibling; no planned, open, or finished entry adds the
flag. The waiting entries share the `local_only` array and the doc scans but no other machinery;
this entry comes later in the queue, so the merges are sequential.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintViews` beside `PrintVersion`/`PrintHelp`/`PrintSettingsPath`.
2. `src/cli/parse.rs`: a `"--print-views"` arm beside the `--settings-path` arm; no short form,
   no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintViews` arm beside the other local-flag arms: print each `ViewName::ALL`
   member's `key()` on its own stdout line and `return Ok(())`. No settings resolution, no window,
   sign-in, socket, or write.
4. `src/cli/inventory.rs`: add `"--print-views"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands`.
5. `src/ipc/protocol/values.rs` (new `mod tests`): pin that `ViewName::ALL`'s `key()`s, in `ALL`
   order, are exactly `all-songs`, `all-albums`, `recently-added`, `recently-played`, `playlists`,
   `genres`, `years`, `composers` — the literal words the flag prints.
6. Docs in the same change: a `HELP_TEXT` line beside the other local flags (`src/cli/help.rs`);
   the README.md Usage sentence that names `--version`/`--help`/`--settings-path` as exiting
   without opening a window; the docs/usage.md local-flag paragraph beside `--settings-path`.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs`
(one list entry), `src/cli/help.rs`, `src/ipc/protocol/values.rs` (test module only), README.md,
docs/usage.md, and the CLI parse tests.

**Acceptance criteria.**

1. Given any environment, `nostalgia --print-views` prints exactly eight stdout lines —
   `all-songs`, `all-albums`, `recently-added`, `recently-played`, `playlists`, `genres`, `years`,
   `composers`, one word per line in `ViewName::ALL` order — and exits 0. No window, no socket
   contact, no settings read (`NOSTALGIA_SETTINGS_PATH` cannot change the output), and nothing on
   stderr in any outcome.
2. The printed words are exactly `--view`'s accepted vocabulary: the new `values.rs` test pins the
   eight literal words in `ALL` order, the existing `view_takes_one_of_the_eight_root_names`
   round-trip test passes unchanged, and a mistyped `--view` value's nearest-accepted-word error keeps
   naming from the same `ViewName` vocabulary.
3. `parse(&["--print-views"])` yields `CliAction::PrintViews` (test in `src/cli/tests.rs` beside
   the `--settings-path` parse test); the flag takes no value and has no short form, and any trailing
   argument behaves as it does for the existing unit flags — no new argument handling.
4. The vocabulary guards pass with only this change's one `local_only` array entry: the
   parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the README/help/usage
   doc scans all accept `--print-views`; `--help` lists it.
5. The `--version`, `--help`, `--settings-path`, `--view`, and remote-flag parse tests pass
   unchanged — the change adds one parser arm, one match arm, and one list entry, and touches no
   existing behavior.

**Dedupe and scope.** Grepped the backlog and archives for a view-vocabulary flag: none exists
planned, open, or done; the only mention is the waiting `--print-lists` entry deferring this as a
possible later sibling. The flag reads no state — it prints a compile-time constant vocabulary — so
it rides no settings loader, no wire machinery, and no reply channel, and it is independent of the
waiting entries' settings-file work. Out of scope: saved-list names (the waiting `--print-lists`
entry), the `--sort`/`--sort-desc` field words and `--visualizer` modes (same fixed-vocabulary
pattern, later siblings if wanted), and any change to `--view`'s parsing or error suggestions.

**Size.** Roughly 50–80 lines including tests: one `CliAction` variant, one parse arm, a
three-line main arm, one inventory list entry, one `HELP_TEXT` line, four documentation lines, the
parse test, and the key-pin test — the smallest of the print flags because the vocabulary is a
compile-time constant with no load step and no failure modes. No design question is left open: the
flag name, the eight words, their order, the output channel, and the exit code are all fixed above.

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

### Add a `--print-sort-fields` flag that lists the words `--sort` and `--sort-desc` accept and exits (planned 2026-12-17 by the plan role)

**Goal.** `--sort <field>` and `--sort-desc <field>` both reorder the showing browse list by one
of six fields, and their accepted words are the `SortField` keys
(`src/ipc/protocol/values.rs`); a script driving the player has to read them out of `--help`'s
inline `--sort <field>` list or provoke an error to enumerate them. Add one local diagnostic flag,
`--print-sort-fields`, that prints every word `--sort`/`--sort-desc` accepts — one per line on
stdout, in `SortField::ALL` order — and exits without opening a window, signing in, or reading the
settings file or contacting a running player, in the same shape as
`--version`/`--help`/`--settings-path` (exit 0 in every outcome; the vocabulary is a compile-time
constant, so the flag has no failure mode and no stderr case). It joins `--settings-path`,
`--print-eq-presets`, `--print-lists`, and `--print-views` as the local diagnostic family and is
the sibling the waiting `--print-views` entry names as out of scope for a later entry.

**Ground truth verified this run.** `SortField` is a Copy enum of the six sort fields with
`pub const ALL: [Self; 6]` and `pub fn key()` returning `name`, `artist`, `album`, `track`,
`length`, and `year` (`src/ipc/protocol/values.rs`); `from_key` is the exact inverse of `key`.
Note the `TrackNumber` key is `track`, not `track-number`, and keys are lowercase — the existing
`sort_flags_carry_the_field_and_direction` test (`src/cli/tests.rs`) already treats `"Artist"` and
`"track-number"` as refused values. `sort_action` (`src/cli/parse.rs`) routes both `--sort` and
`--sort-desc` through `SortField::from_key`, so those six words are exactly the two flags'
shared vocabulary. `sort_flags_carry_the_field_and_direction` round-trips `--sort <field.key()>`
for every `ALL` member — deriving expected words from `key()` itself, so no test pins the six
literal words in order. `src/ipc/protocol/values.rs` has no test module (verified by reading the
file whole). Local-only flags live as `CliAction::PrintVersion`/`PrintHelp`/`PrintSettingsPath`
(`src/cli/mod.rs`), parse arms beside `"--settings-path" => CliAction::PrintSettingsPath`
(`src/cli/parse.rs`), main arms beside each other (`src/main.rs`), and one `local_only` array in
`the_parser_and_wire_protocol_name_the_same_commands` (`src/cli/inventory.rs`). `HELP_TEXT`
(`src/cli/help.rs`) carries a local-flags block beside the `--settings-path` line, and README.md
and docs/usage.md each carry a sentence naming `--version`/`--help`/`--settings-path` as exiting
without opening a window; the doc scans `the_readme_documents_the_cli_flags`,
`the_help_text_documents_the_cli_flags`, and `the_usage_reference_documents_the_cli_flags`
(`src/repo_hygiene/cli_docs.rs`) plus `the_parser_and_help_text_name_the_same_flags`
(`src/cli/inventory.rs`) require every flag named in all three docs. Grepped PLANS.md,
PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/usage.md, and `src/` for a
sort-vocabulary flag (`print-sort`, `print_sort`, `PrintSort`, "sort vocabulary", "field
words"): the only hits are the waiting `--print-views` entry's out-of-scope sentence naming
`--sort`/`--sort-desc` field words as a possible later sibling and finished Sort-panel entries
about the panel UI, not a flag; no planned, open, or finished entry adds the flag.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintSortFields` beside `PrintVersion`/`PrintHelp`/`PrintSettingsPath`.
2. `src/cli/parse.rs`: a `"--print-sort-fields"` arm beside the `--settings-path` arm; no short
   form, no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintSortFields` arm beside the other local-flag arms: print each
   `SortField::ALL` member's `key()` on its own stdout line and `return Ok(())`. No settings
   resolution, no window, sign-in, socket, or write.
4. `src/cli/inventory.rs`: add `"--print-sort-fields"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands`.
5. `src/cli/tests.rs` (new test beside `sort_flags_carry_the_field_and_direction`): pin that
   `SortField::ALL`'s `key()`s, in `ALL` order, are exactly `name`, `artist`, `album`, `track`,
   `length`, `year` — the literal words the flag prints, including `track` for `TrackNumber`.
   The pin lives in `src/cli/tests.rs`, not a new `values.rs` test module, so it does not collide
   with the waiting `--print-views` entry's `values.rs` test module.
6. Docs in the same change: a `HELP_TEXT` line beside the other local flags (`src/cli/help.rs`);
   the README.md Usage sentence that names `--version`/`--help`/`--settings-path` as exiting
   without opening a window; the docs/usage.md local-flag paragraph beside `--settings-path`.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs`
(one list entry), `src/cli/help.rs`, `src/cli/tests.rs` (one new test), README.md, docs/usage.md.

**Acceptance criteria.**

1. Given any environment, `nostalgia --print-sort-fields` prints exactly six stdout lines —
   `name`, `artist`, `album`, `track`, `length`, `year`, one word per line in `SortField::ALL`
   order — and exits 0. No window, no socket contact, no settings read (`NOSTALGIA_SETTINGS_PATH`
   cannot change the output), and nothing on stderr in any outcome.
2. The printed words are exactly `--sort`/`--sort-desc`'s accepted vocabulary: the new pin test in
   `src/cli/tests.rs` holds the six literal words in `ALL` order (and would fail if `TrackNumber`
   printed anything but `track` or the order changed), the existing
   `sort_flags_carry_the_field_and_direction` round-trip test passes unchanged, and a mistyped
   `--sort`/`--sort-desc` value's nearest-accepted-word error keeps naming from the same
   `SortField` vocabulary.
3. `parse(&["--print-sort-fields"])` yields `CliAction::PrintSortFields` (test in `src/cli/tests.rs`
   beside `settings_path_flag_prints_the_settings_location`); the flag takes no value and has no
   short form, and any trailing argument behaves as it does for the existing unit flags — no new
   argument handling.
4. The vocabulary guards pass with only this change's one `local_only` array entry: the
   parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the README/help/usage
   doc scans all accept `--print-sort-fields`; `--help` lists it.
5. The `--version`, `--help`, `--settings-path`, `--sort`/`--sort-desc`, and `--view` parse tests
   pass unchanged — the change adds one parser arm, one match arm, and one list entry, and touches
   no existing behavior.

**Dedupe and scope.** Grepped the backlog and archives for a sort-vocabulary flag: none exists
planned, open, or done; the only mention is the waiting `--print-views` entry deferring this as a
possible later sibling. The flag reads no state — it prints a compile-time constant vocabulary —
so it rides no settings loader, no wire machinery, and no reply channel, and it is independent of
the waiting entries' settings-file work. Out of scope: the `--visualizer` mode words (same
fixed-vocabulary pattern, a later sibling if wanted), saved-list and view names (the waiting
`--print-lists`/`--print-views` entries), and any change to `--sort`/`--sort-desc` parsing or
error suggestions.

**Size.** Roughly 50–80 lines including tests: one `CliAction` variant, one parse arm, a
three-line main arm, one inventory list entry, one `HELP_TEXT` line, four documentation lines, the
parse test, and the key-pin test — the same shape as the waiting print flags because the
vocabulary is a compile-time constant with no load step and no failure modes. No design question
is left open: the flag name, the six words, their order, the output channel, and the exit code
are all fixed above.

## Done
