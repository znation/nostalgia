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

### Add a `--print-eq-presets` flag that lists the built-in and saved equalizer preset names and exits (planned 2026-12-17 by the plan role)

**Needs review 2026-12-17 by feature: plan defect — the approach's prescribed mechanism contradicts acceptance criterion 3. Step 4 says to load the customs with `FileStore::at(path).load()`, but `load()` prints on stderr in two of criterion 3's three failure cases: one stderr line per unparseable settings line (`src/settings/file_store/load.rs`, the `for report in reports { eprintln!("{report}") }` loop over `Settings::from_text_with_reports`), and a read-failure report for any non-NotFound read error (`src/settings/file_store/reports.rs`, `read_failure_message`). Measured with the built binary: a one-line corrupt settings file printed 145 bytes on stderr, and a `chmod 000` file printed "failed to read the settings file …: Permission denied …; using defaults" — both exit 0 with only the 19 built-ins on stdout. The plan's ground-truth check verified `load()`'s return type (`Option<Settings>`) but not its stderr side effects; `environment_path()` + `at()` avoids only `from_environment()`'s disabled-persistence report. Criterion 3's "prints nothing on stderr" therefore needs either (a) relaxation to admit `load()`'s file diagnostics on stderr (the launch behavior, and the smallest rework), or (b) a silent-load mechanism the approach and files-touched list do not cover (a silent seam in the settings module, or fd-level stderr suppression around the load — both design calls the plan role should make). The rest of the plan built cleanly and passed its targeted tests before the revert; only this contradiction blocks it.**

**Goal.** `--eq-preset <name>` takes any saved or built-in preset name, and a script driving the
player from the command line has no way to ask which names exist: the built-ins live in the
`PRESETS` constant (`src/equalizer.rs`, 19 entries) and the saved customs persist in the settings
file (`CustomPreset` there; `Settings::eq_custom_presets()` in `src/settings/fields.rs`), visible
only in the equalizer panel's pick list. Add one local diagnostic flag, `--print-eq-presets`, that
prints every preset name the equalizer would accept — the built-ins in `PRESETS` order, then the
saved customs in stored order — one name per line on stdout, and exits without opening a window,
signing in, or contacting a running player, in the same shape as `--version`/`--help` (exit 0 in
every outcome; the name list carries the state, so scripts get one channel and one exit code).
This is the local sibling of `--settings-path`: both read the resolved settings location directly,
neither touches the wire, and this entry joins the queue after it.

**Ground truth verified this run.** The pick list's preset ordering is documented in
`preset_choices` (`src/ui/views/equalizer.rs`): the Save/Rename/Delete rows are UI-only, and the
presets themselves are "the built-ins in [`PRESETS`] order, then `customs` in stored order" — the
flag reproduces exactly that preset ordering. `FileStore::environment_path()`
(`src/settings/file_store/mod.rs`) resolves the path printing nothing, while
`FileStore::from_environment()` prints the disabled-persistence report on stderr, so the flag must
use `environment_path()` plus `FileStore::at(path)` (also `pub` there) to keep stdout the only
channel. `FileStore::load()` (`src/settings/file_store/load.rs`) returns `Option<Settings>` —
`None` for a missing, unreadable, or timed-out file — and `Settings::eq_custom_presets()` returns
`&[CustomPreset]`, each with a `pub name: String`. Local-only flags join the `local_only` list in
`the_parser_and_wire_protocol_name_the_same_commands` (`src/cli/inventory.rs`) beside
`--help`/`--version`, and `HELP_TEXT` (`src/cli/help.rs`), README.md, and docs/usage.md are all
scanned for every flag (`src/repo_hygiene/cli_docs.rs`). Grepped PLANS.md, PLANS-DONE.md, BUGS.md,
BUGS-FIXED.md, README.md, and docs/usage.md for a preset-listing flag (`print-eq`, `list-eq`,
`eq-presets`, "print presets", "list presets"): no hit — the only finished preset entries are test
module splits. The waiting `--settings-path` entry shares the `local_only` list and the three doc
scans but no other machinery; this entry comes later in the queue, so the merges are sequential.

**Approach.**

1. `src/equalizer.rs`: `pub fn preset_names(customs: &[CustomPreset]) -> Vec<String>` — the
   `PRESETS` names in `PRESETS` order, then each `customs` entry's `name` in the order given. Pure,
   with unit tests in the file's existing `mod tests`.
2. `src/cli/mod.rs`: add `CliAction::PrintEqPresets` beside `PrintVersion`/`PrintHelp`.
3. `src/cli/parse.rs`: a `"--print-eq-presets"` arm beside the `--version`/`--help` arms; no short
   form, no value, following the parser's existing unit-flag handling.
4. `src/main.rs`: a `PrintEqPresets` arm beside the `PrintVersion`/`PrintHelp` arms: resolve the
   path with `FileStore::environment_path()`; when it is `Some`, load with
   `FileStore::at(path).load()` and take `eq_custom_presets()`, otherwise an empty slice; print
   `preset_names(&customs)` one line at a time on stdout and return `Ok(())`. No window, sign-in,
   socket, or settings write.
5. `src/cli/inventory.rs`: add `"--print-eq-presets"` to the `local_only` list in
   `the_parser_and_wire_protocol_name_the_same_commands`.
6. Docs in the same change: a `HELP_TEXT` line beside the other local flags (`src/cli/help.rs`);
   the README.md Usage sentence that names `--version`/`--help` as exiting without opening a
   window; the docs/usage.md local-flag paragraph beside `--settings-path`.

**Files touched.** `src/equalizer.rs` (one function plus its tests), `src/cli/mod.rs`,
`src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs` (one list entry), `src/cli/help.rs`,
`README.md`, `docs/usage.md`, and the CLI parse tests.

**Acceptance criteria.**

1. Given no settings file anywhere, `nostalgia --print-eq-presets` prints the 19 built-in preset
   names, one per line, in `PRESETS` order, and exits 0 — no window, no socket contact, nothing on
   stderr.
2. Given `NOSTALGIA_SETTINGS_PATH` pointing at a settings file with saved presets, those names
   print after the built-ins, in stored order, one per line, and the command exits 0.
3. Given the settings path resolves but the file is missing, corrupt, or unreadable, the command
   prints only the built-ins, exits 0, and prints nothing on stderr.
4. `parse(&["--print-eq-presets"])` yields `CliAction::PrintEqPresets` (test in `src/cli/tests.rs`
   beside the version/help parse tests); the flag takes no value and has no short form, and any
   trailing argument behaves as it does for the existing unit flags — no new argument handling.
5. `preset_names` unit tests pin the order contract: with no customs, exactly the `PRESETS` names
   in `PRESETS` order; with customs, the built-ins first and then every custom name once, in the
   order passed in (no sorting, no dedupe against built-in names).
6. The vocabulary guards pass with only the one `local_only` list entry: the parser/wire
   cross-check, `the_parser_and_help_text_name_the_same_flags`, and the README/help/usage doc scans
   all accept `--print-eq-presets`; `--help` lists it; `--version`, `--help`, `--settings-path`,
   and every remote flag behave exactly as before.

**Size.** Roughly 120–160 lines including tests: one pure function with its tests, two
`CliAction`/match-arm additions, one main arm, one inventory list entry, four documentation lines,
and the parse test. No design question is left open: the flag name, ordering, output channel,
exit code, and the load-failure outcome are all fixed above.

### Add a `--print-lists` flag that lists the saved playlist names and exits (planned 2026-12-17 by the plan role)

**Goal.** The remote flags `--play-list <name>`, `--open-list <name>`, `--rename-list <name>`, and
`--add-to-list <name>` each take the name of a saved playlist, but a script driving the player from
the command line has no way to ask which saved lists exist: the saved lists persist in the settings
file (`SavedPlaylist` in `src/settings.rs`; `Settings::saved_playlists()` in
`src/settings/fields.rs`), and their names surface only in the running UI. Add one local diagnostic
flag, `--print-lists`, that prints every saved list's name — one per line on stdout, in stored
order — and exits without opening a window, signing in, or contacting a running player, in the same
shape as `--version`/`--help` (exit 0 in every outcome; the name list carries the state, so scripts
get one channel and one exit code). This is the local sibling of `--print-eq-presets`: both read the
resolved settings location directly, neither touches the wire, and this entry joins the queue after it.

**Ground truth verified this run.** A saved list is `SavedPlaylist { pub name: String, pub
song_ids: Vec<String> }` (`src/settings.rs`), and `Settings::saved_playlists()`
(`src/settings/fields.rs`) returns `&[SavedPlaylist]` in stored order — the settings tests
(`src/settings/tests/saved_lists.rs`) pin that each valid `user_playlist=` line loads in file order
with its trimmed name. Unlike the equalizer, saved lists have no built-in set: every name comes from
the settings file, so with no readable settings the flag prints nothing. `FileStore::environment_path()`
(`src/settings/file_store/mod.rs`) resolves the path printing nothing, while
`FileStore::from_environment()` prints the disabled-persistence report on stderr, so the flag must
use `environment_path()` plus `FileStore::at(path)` (both `pub` there) and `FileStore::load()`
(`src/settings/file_store/load.rs`, returns `Option<Settings>`, `None` for a missing, unreadable, or
timed-out file). `load()` stays silent for a missing file in a trusted directory — the normal
first-run case — but emits the loader's existing stderr reports for a malformed, unreadable, or
untrusted file, which this flag neither adds to nor suppresses. Local-only flags join the
`local_only` list in `the_parser_and_wire_protocol_name_the_same_commands` (`src/cli/inventory.rs`)
beside `--help`/`--version`, and `HELP_TEXT` (`src/cli/help.rs`), README.md, and docs/usage.md are
all scanned for every flag (`the_parser_and_help_text_name_the_same_flags` in
`src/cli/inventory.rs`; `the_readme_documents_the_cli_flags`, `the_help_text_documents_the_cli_flags`,
and `the_usage_reference_documents_the_cli_flags` in `src/repo_hygiene/cli_docs.rs`). Grepped
PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/usage.md, and `src/` for a
saved-list discovery flag (`print-lists`, `print_lists`, `PrintLists`, "list names", "saved lists"):
the archive's saved-list entries are argument-text rules, settings persistence, and test-module
moves — no planned, open, or finished entry adds a flag that prints list names. The waiting
`--settings-path` and `--print-eq-presets` entries share the `local_only` list and the doc scans but
no other machinery; this entry comes later in the queue, so the merges are sequential.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintLists` beside `PrintVersion`/`PrintHelp`.
2. `src/cli/parse.rs`: a `"--print-lists"` arm beside the `--version`/`--help` arms; no short form,
   no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintLists` arm beside the `PrintVersion`/`PrintHelp` arms: resolve the path
   with `FileStore::environment_path()`; when it is `Some`, load with `FileStore::at(path).load()`
   and print each `saved_playlists()` entry's `name` one per line on stdout; when the path is `None`
   or `load()` returns `None`, print nothing. Then `return Ok(())`. No window, sign-in, socket, or
   settings write.
4. `src/cli/inventory.rs`: add `"--print-lists"` to the `local_only` list in
   `the_parser_and_wire_protocol_name_the_same_commands`.
5. Docs in the same change: a `HELP_TEXT` line beside the other local flags (`src/cli/help.rs`);
   the README.md Usage sentence that names `--version`/`--help` as exiting without opening a window;
   the docs/usage.md local-flag paragraph beside `--settings-path` and `--print-eq-presets`.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs` (one
list entry), `src/cli/help.rs`, `README.md`, `docs/usage.md`, and the CLI parse tests.

**Acceptance criteria.**

1. Given `NOSTALGIA_SETTINGS_PATH` pointing at a valid settings file with saved lists,
   `nostalgia --print-lists` prints each saved list's name on its own stdout line in stored order and
   exits 0 — no window, no socket contact.
2. Given the settings file is valid but holds no saved lists, the command prints nothing on stdout
   and exits 0.
3. Given the settings path does not resolve or the file it names is missing, the command prints
   nothing on stdout and exits 0; a missing settings file in a trusted directory is the loader's
   normal first-run case and is not reported.
4. The flag reuses the settings loader unchanged: a malformed, unreadable, or untrusted settings file
   still exits 0 and prints no saved-list names, and any stderr text is the loader's existing report
   — the flag adds no stderr output of its own.
5. `parse(&["--print-lists"])` yields `CliAction::PrintLists` (test in `src/cli/tests.rs` beside the
   version/help parse tests); the flag takes no value and has no short form, and any trailing argument
   behaves as it does for the existing unit flags — no new argument handling.
6. The vocabulary guards pass with only the one `local_only` list entry this change adds: the
   parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the README/help/usage
   doc scans all accept `--print-lists`; `--help` lists it; `--version`, `--help`, and every remote
   flag behave exactly as before.

**Dedupe and scope.** Grepped the backlog and archives for a saved-list discovery flag: none exists
planned, open, or done; the saved-list entries that exist are argument-text rules, settings
persistence, and test-module moves, and none prints names. This flag reads settings only — it does
not create, rename, delete, open, or play a list, and it touches no wire machinery, so it is
independent of the waiting `--now-playing` query and rides no reply mechanism. Out of scope: song ids
or per-list track counts, the built-in browse-view names (`--view`'s vocabulary, a possible later
`--print-views` sibling), and any change to how lists are saved, merged, or mirrored.

**Size.** Roughly 70–110 lines including tests: two `CliAction`/match-arm additions, one main arm,
one inventory list entry, four documentation lines, and the parse test — smaller than
`--print-eq-presets` because saved lists have no built-in set to concatenate and no ordering helper to
pin (stored order is already pinned by the settings load/save tests). No design question is left open:
the flag name, output channel, exit code, stored-order output, and the no-lists/no-settings outcome
are all fixed above.

## Done
