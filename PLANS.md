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

### Add a `--now-playing` remote query that prints the current track and transport state (planned 2026-12-17 by the plan role)

**Goal.** Every remote-control flag today is a fire-and-forget action: the listener queues one
`Message` and answers `ok <line>` (`reply_for` in `src/ipc/unix.rs`), and the client treats any
non-`ok` reply as a refusal (`refusal` in `src/ipc/client.rs`). There is no way to ask a running
player what it is playing. Add one read-only query, `--now-playing`, that prints the current track
and transport state as one line on stdout, so scripts and status bars can read the player without
parsing the window. The flag joins the existing CLI vocabulary, the existing wire-command
vocabulary, and the existing bounded-reply machinery; no playback, panel, browse, or settings state
changes.

**Ground truth verified this run.** The parser's flag set and `parse_line`'s command vocabulary are
cross-checked in both directions by `the_parser_and_wire_protocol_name_the_same_commands` and
`the_parser_and_help_text_name_the_same_flags` (`src/cli/inventory.rs`), so a flag and its wire
command must land together, and the repo-hygiene CLI scans (`the_readme_documents_the_cli_flags`,
`the_help_text_documents_the_cli_flags`, `the_usage_reference_documents_the_cli_flags` — wherever
the in-flight `repo_hygiene` split has left them) require README, `--help`, and `docs/usage.md` to
name every accepted flag in the same change. The client already reads a whole bounded reply
(`read_reply_within`, capped at `MAX_REPLY_BYTES`, in `src/ipc/unix.rs`), and the listener already
serves one connection at a time over `std::sync::mpsc` (`spawn_listener`/`reply_for`). The strings
the query reports all exist as player accessors the LCD path uses: the bar's label (the number
prefix plus `presentation::format_track_text`'s output, honoring a saved `title_format`),
`WinampPlayer::now_playing_time` (the `<elapsed>/<total>` string, elapsed-only when the total is
the `--:--` placeholder), and the playing/paused/stopped triple the window-title suffix uses
(`docs/invariants.md` `## Now Playing label` and `## Window shade`). Track text is untrusted API
input at a terminal sink; the codebase's settled stance escapes control and Unicode format
characters (`escaped_reply_reason` in `src/ipc/client.rs`, `unrecognized_text` for arguments).
Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for a now-playing/status
remote query: the archive's `now playing` hits are the LCD's own text and test-module moves; no
planned, finished, or open entry adds a query command.

**Approach.**

1. Add `Command::NowPlaying` (`src/ipc/protocol/mod.rs`) with the wire word `now-playing` in
   `parse_line`'s match arm (`src/ipc/protocol/parse.rs`, scannable by `wire_commands_in`) and its
   `line()` arm (`src/ipc/protocol/line.rs`), plus an `is_query` helper on `Command` that is true
   only for this variant. `dispatch.rs`'s `message()` gains no action mapping for it — the query is
   answered, not queued; keep the mapping total for every action variant.
2. Add the CLI side: `--now-playing` parses to `CliAction::Remote(Command::NowPlaying)` in
   `src/cli/parse.rs` with no argument (an argument after it is refused by the existing
   extra-argument check), and `HELP_TEXT` (`src/cli/help.rs`) lists it. `src/main.rs`'s
   `CliAction::Remote` arm branches on `command.is_query()`: a query goes through a new
   `ipc::send_query` (`src/ipc/unix.rs`, mirroring `send_within` — same socket-trust checks, same
   `IO_TIMEOUT` write and bounded reply read) that returns the payload line; `main` prints it to
   stdout and exits 0, and a `SendFailure` prints `failure.report(&path)` on stderr and exits 1,
   exactly as today's actions do.
3. Add the reply path in `reply_for` (`src/ipc/unix.rs`): for a query, create a
   `std::sync::mpsc` pair, send a new `Message` variant (e.g.
   `Message::RemoteNowPlaying(std::sync::mpsc::Sender<String>)`, `src/ui/message.rs`) carrying the
   sender, and wait on the receiver with the listener's existing `IO_TIMEOUT` deadline. On the
   reply, write the payload line; on a timeout or a closed channel, write the existing
   `error: the player is not accepting commands` line so the client reports a refusal, not an
   absent player. Action commands keep the queued-then-`ok` order unchanged.
4. Add the UI handler (`src/ui/handlers/` next to the other remote handlers): read the live player
   state and send back one line — `nostalgia: nothing playing` when no track is current; otherwise
   `<state>: <label> <time>` with `<state>` one of `playing`, `paused`, `stopped`, `<label>` the
   same string the Now Playing bar's label path renders (number prefix and saved `title_format`
   included), and `<time>` the `now_playing_time` string under its existing `--:--` rule. Escape
   every control character and Unicode format character in the label before writing it, sharing
   `escaped_reply_reason`'s implementation (move it to a shared spot or duplicate behind one
   helper — one stance, two call sites), so a crafted Apple Music title cannot drive the terminal.
   The handler reads state only; it publishes no change and touches no epoch.
5. Update the docs in the same change: the README Usage flag list, `docs/usage.md`'s `## Remote
   control` section (the one-line contract, the three state words, the nothing-playing line, the
   exit codes, and the escape stance), and `docs/invariants.md`'s `## Command line` section (a
   paragraph on the query's guarantee and its `Pinned by` entries, each resolving to a test the
   change adds or keeps).
6. Tests: a `src/cli/tests.rs` parse test (`--now-playing` with and without an extra argument),
   listener tests in `src/ipc/tests/` for the query reply (payload, timeout/absent-UI refusal, and
   that an action command's `ok` path is unchanged), a client-side test that the payload reaches
   stdout verbatim and an `error:` reply reports a refusal, a `src/ipc/tests/command_mapping.rs`
   inventory update, and UI handler tests covering playing/paused/stopped/no-current-track/no-
   reported-position/saved-`title_format`/control-character-escaping, plus one test that a query
   leaves playback state untouched.

**Files touched.** `src/ipc/protocol/mod.rs`, `src/ipc/protocol/parse.rs`,
`src/ipc/protocol/line.rs`, `src/ipc/protocol/dispatch.rs`, `src/ipc/unix.rs`,
`src/ipc/client.rs`, `src/main.rs`, `src/cli/parse.rs`, `src/cli/help.rs`, `src/ui/message.rs`,
`src/ui/handlers/` (one new handler module or arm), plus tests under `src/cli/tests.rs`,
`src/ipc/tests/`, and `src/ui/tests/`; docs: `README.md`, `docs/usage.md`,
`docs/invariants.md`, `PLANS.md`.

**Acceptance criteria.**

- With a player running and a track selected, `nostalgia --now-playing` prints exactly one line to
  stdout and exits 0: `playing: <label> <elapsed>/<total>` (or `paused: …`, `stopped: …`) where
  `<label> <time>` equals the strings the Now Playing bar draws for that track, and a saved
  `title_format` changes the printed label the same way it changes the bar's.
- With no current track the command prints `nostalgia: nothing playing` and exits 0; with a loaded
  preview that reports no position yet, the time part follows `now_playing_time`'s existing
  no-position rendering, unchanged by the query.
- `nostalgia --now-playing extra` exits 2 with the existing unexpected-argument report naming both
  the argument and the flag, and a near-miss like `--now-plaiing` is suggested `--now-playing` on
  the same line, both through the existing machinery with no new code paths.
- With no player answering, the command prints the existing "no running player answered" report on
  stderr and exits 1; a query that arrives while the UI is not accepting commands reports the
  existing refusal line and exits 1, never an absent-player line.
- A track whose title carries a newline or an escape sequence prints with those characters
  debug-escaped — the stdout line never carries a raw control or format character — while ordinary
  printable text, including the saved format's own punctuation, prints as-is.
- Repeating the query leaves playback, selection, panels, and settings untouched: state before and
  after a query is identical, pinned by the state-unchanged test.
- `--help` lists `--now-playing`, the README flag list and `docs/usage.md`'s Remote control section
  document it, `docs/invariants.md`'s Command line section carries the new guarantee with resolving
  pins, and the CLI-doc scans, both vocabulary cross-checks, and the pin scan all pass; `make check`
  exits 0.

**Dedupe and scope.** Grepped the backlog and archives for a now-playing/status/query command:
none exists planned, open, or done; the waiting `repo_hygiene` split moves the CLI-doc scans but
changes no assertion, and this plan only adds documentation those scans check, so the two are
independent and may merge in either order (the only shared file is `docs/invariants.md`, in
different sections). Out of scope: any second query flag or multi-field output, querying from a
second running player, a response payload for action commands, changing the listener's one-
connection-at-a-time model, and any playback or panel behavior.

**Size.** Roughly 350–450 lines including tests: one new `Command`/`Message` variant and their
match arms, one `send_query` mirroring `send_within`, one listener branch, one UI handler reusing
existing player accessors, one escaped-label helper sharing, and the documentation lines. No design
question is left open: the wire word, the reply contract, the escape stance, and the mechanism
(per-connection `std::sync::mpsc` pair, bounded by the existing timeout) are all fixed above.

### Add a `--settings-path` flag that prints the resolved settings file location and exits (planned 2026-12-17 by the plan role)

**Goal.** The settings file location resolves at launch from `NOSTALGIA_SETTINGS_PATH`, then
`XDG_CONFIG_HOME`, then `HOME` (`FileStore::environment_path` in
`src/settings/file_store/mod.rs`), and when nothing resolves the app says so once on stderr
(`disabled_persistence_report` in `src/settings/file_store/reports.rs`: "settings are not saved:
no settings file location could be resolved from …"). Finding out where settings will be saved
today means knowing those three variables and their precedence; there is no way to ask. Add one
local diagnostic flag, `--settings-path`, that prints exactly one line on stdout — the resolved
settings file path, or the existing no-path report when nothing resolves — and exits without
opening a window, loading settings, or contacting a running player, in the same shape as
`--version`/`--help` (exit 0 in both outcomes; the line's content carries the state, so scripts
get one channel and one exit code).

**Ground truth verified this run.** Local-only flags are an established category: `CliAction::PrintVersion`
and `CliAction::PrintHelp` (variants in `src/cli/mod.rs`, arms in `src/cli/parse.rs` at
`"--version" | "-V" => CliAction::PrintVersion`) are answered in `src/main.rs` before settings
load, sign-in, or the window. `the_parser_and_wire_protocol_name_the_same_commands`
(`src/cli/inventory.rs`) strips `local_only = ["--help", "--version"]` from the parser set before
cross-checking it against the wire vocabulary, so a new local flag must join that list in the same
change or the cross-check fails. `the_parser_and_help_text_name_the_same_flags` (same file) requires
`HELP_TEXT` (`src/cli/help.rs`) to list every accepted flag, and the repo-hygiene CLI scans
`the_readme_documents_the_cli_flags`, `the_help_text_documents_the_cli_flags`, and
`the_usage_reference_documents_the_cli_flags` (`src/repo_hygiene/cli_docs.rs`) require README.md and
docs/usage.md to name every flag. `FileStore::environment_path()` prints nothing and treats empty
values as unset, with a relative `XDG_CONFIG_HOME` counting as unset; `disabled_persistence_report`
is `pub(super)` in the private `reports` module, so the flag's no-path line needs a public seam
returning the identical text rather than a reworded copy. Grepped PLANS.md, PLANS-DONE.md, BUGS.md,
and BUGS-FIXED.md for a settings-path/location flag or launch diagnostic: the hits are internal
test names about path resolution; no planned, finished, or open entry adds this flag. The waiting
`--now-playing` entry is a wire query sharing no machinery with this local flag — only the three
documentation scans both touch.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintSettingsPath` beside `PrintVersion`/`PrintHelp`.
2. `src/cli/parse.rs`: a `"--settings-path"` arm beside the `--version`/`--help` arms; no short
   form, no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintSettingsPath` arm beside the `PrintVersion`/`PrintHelp` arms printing one
   line on stdout and returning `Ok(())`: `FileStore::environment_path()` when it resolves, else the
   existing no-path report text. No settings load, sign-in, window, or socket contact.
4. `src/settings/file_store/mod.rs`: one small `pub` function on `FileStore` delegating to
   `disabled_persistence_report`, so the flag's no-path line is byte-identical to the startup stderr
   line; no behavior change to the launch path.
5. `src/cli/inventory.rs`: add `"--settings-path"` to the `local_only` list in
   `the_parser_and_wire_protocol_name_the_same_commands`.
6. Docs in the same change: a `HELP_TEXT` line beside the `-V, --version` line
   (`src/cli/help.rs`); the README.md Usage sentence that names `--version`/`--help` as exiting
   without opening a window; the docs/usage.md local-flag paragraph ("`nostalgia --version` (or
   `-V`) prints the version and `nostalgia --help` (or `-h`) prints the flags and those two
   variables …").

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`,
`src/settings/file_store/mod.rs` (one delegating function), `src/cli/inventory.rs` (one list
entry), `src/cli/help.rs`, `README.md`, `docs/usage.md`, and the CLI tests.

**Acceptance criteria.**

1. Given `NOSTALGIA_SETTINGS_PATH=/tmp/n/settings.ini`, `nostalgia --settings-path` prints exactly
   that path on stdout and exits 0, with no window and no settings file read or written.
2. Given `NOSTALGIA_SETTINGS_PATH` unset and `XDG_CONFIG_HOME` unset, it prints the resolved
   `$HOME/.config/nostalgia/settings.ini` path and exits 0.
3. Given none of the three variables usable, it prints on stdout the same one line the startup
   stderr report uses when persistence is disabled (the existing "settings are not saved: no
   settings file location could be resolved from NOSTALGIA_SETTINGS_PATH, XDG_CONFIG_HOME or HOME,
   …" text, not a new wording) and exits 0 — one line.
4. `parse(&["--settings-path"])` yields `CliAction::PrintSettingsPath` (test in `src/cli/tests.rs`
   beside `version_flags_print_the_version`), and the flag behaves like the other unit flags with
   respect to any trailing argument — no new argument-handling behavior.
5. The vocabulary guards pass with no exception entries: the parser/wire cross-check strips the new
   local flag via the same `local_only` list as `--help`/`--version`, and
   `the_parser_and_help_text_name_the_same_flags`, `the_readme_documents_the_cli_flags`,
   `the_help_text_documents_the_cli_flags`, and `the_usage_reference_documents_the_cli_flags` all
   accept `--settings-path`.
6. `--help` lists the flag; `--version`, `--help`, and every remote flag behave exactly as before.

**Size.** Roughly 80–120 lines including tests: two `CliAction`/match-arm additions, one main arm,
one delegating function, one inventory list entry, four documentation lines, and the parse test.
No design question is left open: the flag name, output channel, exit code, and the no-path text's
source are all fixed above.

### Add a `--print-eq-presets` flag that lists the built-in and saved equalizer preset names and exits (planned 2026-12-17 by the plan role)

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

## Done
