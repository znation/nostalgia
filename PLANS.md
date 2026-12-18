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

### Add a `--print-recently-played` flag that prints the saved Recently Played song ids and exits (planned 2026-12-18 by the plan role)

**Needs review 2026-12-18 by feature: plan defect — acceptance criterion 2's hand-edited all-empty-token case demands non-empty stderr ("the loader's own report for the skipped line stands"), but the `recently_played` loader emits no report: the `"recently_played"` arm in src/settings/text/mod.rs:191 calls `parse_recently_played` with no `reports.applied`/`reports.unusable` wrapper (the `bookmark=` arm below it does), and `from_text_keeps_an_all_empty_recently_played_value_silent` (src/settings/tests/parse_reports.rs:257) pins `reports.is_empty()` for `recently_played=,,` — an all-empty value is a valid empty list, not a defect. The entry's own scope ("The `recently_played=` loader, encoder, cap ... are unchanged, and no settings, snapshot, or UI code changes") rules out adding the missing report, so the criterion cannot be met as written; the Goal's "The loader skips and reports a malformed line on its own stderr" sentence misdescribes this field. Suggested fix: expect empty stderr for the all-empty-token case — the loader's silence stands, like the missing-line and empty-line cases — and restate the entry; the rest is buildable as written.**

**Goal.** `nostalgia --print-recently-played` prints the signed-out Recently Played list's saved
song ids — one per line on stdout, in stored order (newest first, the order the Recently Played
view shows) — and exits 0 without opening a window. It joins the collection-printer family
(`--print-lists`, `--print-bookmarks`, `--print-notes`, `--print-keys`): the settings file stores
the list as one `recently_played=<id>,<id>,…` line (src/settings/text/encode.rs), the loader
parses it through `parse_recently_played` (src/settings/text/keys.rs), and no local flag reads it
back today. It is distinct from the `recently-played` word `--view` accepts and that
`--print-views` prints — a vocabulary word for a browse view, not this saved list.

**Output decision (settled here; no design question left).** The saved ids print one per line,
newest first, exactly as stored — the `--print-list` shape for a list's ids, minus the name
argument. With no settings loaded — no path resolves, or the file is missing, unreadable, or timed
out — or with the `recently_played=` line missing, empty, or all-empty tokens, the flag prints
nothing: the family's empty case (`saved_bookmark_urls_text` in src/cli/print.rs), not a refusal
and not an empty line. The loader skips and reports a malformed line on its own stderr and leaves
the field alone, and caps the kept ids at the newest `RECENTLY_PLAYED_LIMIT` (512,
src/settings/text/mod.rs); the flag reuses those loader reports and the capped field as they are
and adds no filtering or reordering of its own — per the family's L5 rule, no criterion promises
silence beyond the missing-file case.

**Approach.** One local-only print flag, the `--print-bookmarks` shape:

1. Renderer: add `#[must_use] pub fn saved_recently_played_ids_text(settings:
   Option<&crate::settings::Settings>) -> String` in src/cli/print.rs beside
   `saved_bookmark_urls_text`: a `Some` settings render `lines_text(settings.recently_played())`
   — the accessor already exists in src/settings/fields.rs, so no settings code changes — and the
   `None` arm renders the empty string. The ids are kept verbatim by the loader, so the shared
   `lines_text` renderer's terminal escape is what keeps a control-bearing id off the terminal
   raw, exactly as `--print-list`'s id renderer relies on it. Pure in the loaded settings, so the
   wording is testable without touching the environment or the filesystem.
2. `src/cli/mod.rs`: add `CliAction::PrintRecentlyPlayed` beside `PrintBookmarks`.
3. `src/cli/parse.rs`: a `"--print-recently-played"` arm beside the `"--print-bookmarks"` arm;
   no short form, no value; a second argument is the shared unit-flag `ExtraArgument` refusal,
   never `Unrecognized`.
4. `src/cli/dispatch.rs`: a `PrintRecentlyPlayed` arm beside `PrintBookmarks`: the same read-only
   `settings::file_store::FileStore::load_from_environment()` load, `print!` of
   `cli::saved_recently_played_ids_text(settings.as_ref())`, `return Ok(())`. No window, sign-in,
   socket contact, or settings write.
5. `src/cli/inventory.rs`: add `"--print-recently-played"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands` — the flag has no wire command, and the
   cross-check test fails without the entry.
6. `src/cli/tests.rs`: a parse test beside the `--print-bookmarks` parse test pinning
   `--print-recently-played` to `CliAction::PrintRecentlyPlayed` and
   `["--print-recently-played", "extra"]` to `ExtraArgument { flag:
   "--print-recently-played", extra: "extra" }`; and pure renderer tests beside
   `saved_bookmark_urls_text_lists_every_url_one_per_line_in_saved_order` pinning: a settings
   whose `recently_played` field holds ids in stored order render them one per line in that
   order; an empty field and `None` each render the empty string.
7. `tests/print_saved_state_diagnostic.rs`: add a `recently_played=song-7,song-3\n` line to the
   saved-state fixture file and a case pinning `--print-recently-played` to
   `song-7\nsong-3\n` on stdout with empty stderr and exit 0; and add the flag to the
   no-settings-file test's four-collection-printers loop, pinning the empty stdout.
8. Docs in the same change: a `HELP_TEXT` line beside the other `--print-*` lines (src/cli/help.rs);
   the README.md Usage list beside `--print-bookmarks`; the docs/usage.md local-flag paragraph
   beside `--print-bookmarks`, wording the flag apart from the `recently-played` browse view and
   `--print-views`; and the docs/invariants.md `## Command line` section — the flag joins the
   parser/wire cross-check enumeration sentence, gains a paragraph beside the `--print-bookmarks`
   paragraph, and its test name joins the section's pinned-test list. The
   `src/repo_hygiene/cli_docs.rs` scans pass.

**Dedupe and scope.** Grepped `src/`, `tests/`, `docs/`, README.md, PLANS.md, PLANS-DONE.md, and
BUGS-FIXED.md for `print-recently-played`, `PrintRecentlyPlayed`, and
`saved_recently_played`: zero hits outside this entry. The waiting `--print-library-view` entry and
the pending `--print-playlist-window-shade` / `--print-eq-panel` / `--print-library-panel` /
`--print-visualizer-mode` entries cover other saved values; the finished `--print-views` prints the
`--view` vocabulary (including the `recently-played` word) and reads no file. The waiting entries
share the `local_only` array, `HELP_TEXT`, `parse.rs`, `dispatch.rs`, and the doc sentences —
conflicts likely, resolutions one array entry and one doc line each; this entry comes last in the
queue, so the merges are sequential. The `recently_played=` loader, encoder, cap, and the
Recently Played browse view are unchanged, and no settings, snapshot, or UI code changes.

**Files touched.** `src/cli/print.rs` (one renderer function), `src/cli/mod.rs`,
`src/cli/parse.rs`, `src/cli/dispatch.rs`, `src/cli/inventory.rs` (one list entry),
`src/cli/tests.rs` (parse and renderer tests), `tests/print_saved_state_diagnostic.rs` (one fixture
line, one case, one loop entry), `src/cli/help.rs`, README.md, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**

1. Given a settings file whose `recently_played=` line is `song-7,song-3`, `nostalgia
   --print-recently-played` with that file prints exactly `song-7\nsong-3\n` on stdout — newest
   first, the stored order — nothing on stderr, and exits 0. No window opens and no socket is
   contacted.
2. Given no settings file (a path nothing writes), the flag prints nothing on stdout with empty
   stderr and exits 0 — the family's empty case. Given a file with no `recently_played=` line, or
   an empty one, the same empty stdout and exit 0. Given a hand-edited all-empty-token line, the
   field keeps whatever it held (or stays empty), the flag exits 0, and stderr is not empty: the
   loader's own report for the skipped line stands.
3. Given any arguments, the flag takes no value: a second argument is reported as an unexpected
   argument naming both the flag and the argument, and exits 2 — the unit-flag rule the other
   print flags share.
4. The `recently-played` word `--view` accepts and `--print-views` prints is unchanged: `--print-views`
   still prints the vocabulary's bare words and reads no file; HELP_TEXT, README.md, and
   docs/usage.md name the flag apart from that view word.
5. The parser arm and its extra-argument refusal, and the renderer's saved-order and `None`/empty
   outcomes, are pinned by tests in src/cli/tests.rs; the binary outcomes by the new case and the
   extended no-file loop in tests/print_saved_state_diagnostic.rs; and
   `the_parser_and_wire_protocol_name_the_same_commands` plus the `src/repo_hygiene/cli_docs.rs`
   scans pass with the flag named in HELP_TEXT, README.md, docs/usage.md, docs/invariants.md, and
   the `local_only` array.
6. `cargo build --locked` exits 0.

### Add a `--print-current-track` flag that prints the saved current-track id and exits (planned 2026-12-18 by the plan role)

**Goal.** Give the saved `current_track=` line — the last-played track id
that every save writes and the next launch resumes from (`Settings`'s
`current_track` field, carried through `src/settings/snapshot.rs`) — a
readback flag in the `--print-title-format`/`--print-skin` shape:
`nostalgia --print-current-track` prints the saved id on one line and exits
0, reading the settings file offline — no window, no sign-in, no socket
contact, no settings write. This is distinct from the live `--now-playing`
remote query, which needs a running player and answers from its state; this
flag answers from the file alone.

**Approach.**
1. Accessor: `pub fn current_track(&self) -> Option<&str>` in
   src/settings/fields.rs beside `title_format`, mirroring it (`#[must_use]`,
   `as_deref`, a family-style doc comment: the player-owned last-played track
   id, carried through the snapshot and restored at boot). The field is
   private and only in-module tests read it today, so this accessor is the
   seam the flag uses.
2. src/cli/mod.rs: a `PrintCurrentTrack` variant with a family-style doc
   comment at the end of the print-variant group, after `PrintLibraryPanel`.
3. Parse: `"--print-current-track" => CliAction::PrintCurrentTrack` in
   src/cli/parse.rs appended after the last print arm; the `extra_or` guard
   keeps a trailing token an extra-argument report.
4. Dispatch: an arm after the `PrintSkin` arm in src/cli/dispatch.rs doing
   the same read-only `FileStore::load_from_environment()` load and printing
   `cli::saved_setting_value_text(settings.as_ref().and_then(|s| s.current_track()))`.
   The loader keeps the id verbatim (its `non_empty` rule), so the shared
   renderer's `escape_terminal_text` escape is the guard against a hand-edited
   control character, exactly as for `--print-skin`. No new renderer.
5. Inventory: `"--print-current-track"` joins the `local_only` list in
   src/cli/inventory.rs beside `"--print-library-panel"` — a local-only flag,
   and `the_parser_and_wire_protocol_name_the_same_commands` requires it
   there.
6. HELP_TEXT: a line in src/cli/help.rs after `--print-skin` — "Print the
   saved current-track id and exit" — at the existing description column.
7. Docs: a README Usage print-flags sentence; a docs/usage.md paragraph
   beside `--print-skin`; docs/invariants.md — the flag joins the
   cross-check enumeration and the print-flag section beside the
   `--print-title-format`/`--print-skin` paragraph. The
   `src/repo_hygiene/cli_docs.rs` scans cover the docs.
8. Coordination: the in-flight `--print-visualizer-mode` and
   `--print-library-view` entries and the pending `--print-recently-played`
   plan edit the same inventory/help/parse/dispatch/doc anchors; append
   after the existing entries so the merges compose — each conflict is one
   array entry and one doc line.

**Acceptance criteria.**
- `nostalgia --print-current-track` with a saved `current_track=song-7`
  prints `song-7` followed by one newline on stdout, an empty stderr, and
  exit 0.
- With no settings file, no `current_track=` line, or an empty value, stdout
  is empty — no empty line — and exit 0: the family's empty case, not a
  refusal. The loader's own stderr reports for a malformed or unreadable
  file stand as they are.
- A hand-edited `current_track=` line carrying control characters never
  reaches the terminal raw: the renderer's escape prints the value
  debug-escaped.
- `--print-current-track extra` prints the same extra-argument usage error
  and exit 2 as the other unit print flags.
- The flag opens no window, contacts no socket, and writes no settings file.
- The parser arm is pinned in src/cli/tests.rs mirroring
  `print_title_format_flag_prints_the_saved_title_format`: the bare flag
  parses to `CliAction::PrintCurrentTrack`, and a trailing token yields
  `CliAction::ExtraArgument` naming the flag and the token.
- The binary end-to-end cases extend tests/print_saved_scalars_diagnostic.rs:
  a scratch file's fixture gains a `current_track=song-7` line and the case
  list gains `("--print-current-track", "song-7\n")`, so an arm that reads
  another field's value fails; the flag joins the no-file empty-case loop.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's
  cross-check enumeration names the flag and its print-flag section
  describes the outcome.
- `cargo build --locked` exits 0.

### Add a `--print-last-play-url` flag that prints the saved last-played URL and exits (planned 2026-12-18 by the plan role)

**Goal.** `nostalgia --print-last-play-url` prints the saved last-played Play URL — the file's
`last_play_url=` line — as one line on stdout (the stored URL followed by one newline) and exits 0
without opening a window. It completes the readback family for persisted settings that have a
remote setter: the `--play-url <url>` wire command plays a URL and a matching successful settle
records it as `WinampPlayer::last_play_url` (`play_url_remote` → `play_url_settled` in
src/ui/handlers/play_url.rs), as does the Play URL panel's submit, and no local flag reads it back
today. It is distinct from `--now-playing`, which reports the current track and transport state
from the running player, not the remembered stream URL from the settings file.

**Output decision (settled here; no design question left).** The line is the saved URL verbatim
followed by one newline — the `--print-skin`/`--print-title-format` scalar shape, not the
`<setting> <word>` shape the toggle and mode flags use: the URL is free text the file stores
verbatim (`split_once` stops at the first `=`, so query punctuation survives, per the loader's own
comment in src/settings/text/mod.rs), so there is no subject word to prepend. `last_play_url` is
an `Option<String>` with no default, like `skin=` and `title_format=`, so there is no default to
fall back to either. With no settings loaded — no path resolves, or the file is missing,
unreadable, or timed out — or with the `last_play_url=` line missing or empty (the loader's
`non_empty` rule), the flag prints nothing: the family's empty case (`saved_setting_value_text` in
src/cli/print.rs), not a refusal and not an empty line. The loader keeps the line's text verbatim
— unlike `title_format=`, it has no control-character refusal at load — so the shared renderer's
`report_text::escape_terminal_text` escape is the guard that keeps a hand-edited control character
from reaching the terminal raw, exactly the `--print-skin` guard. The loader's own stderr reports
for a malformed or unreadable file stand as they are.

**Approach.** One local-only print flag, the `--print-skin` shape — no new renderer function, since
the value is a plain string the shared scalar renderer already renders:

1. `src/cli/mod.rs`: add a `CliAction::PrintLastPlayUrl` variant beside `PrintSkin` and
   `PrintTitleFormat`, with a doc comment in the family's style (what it prints, the empty case).
2. `src/cli/parse.rs`: a `"--print-last-play-url"` arm beside the `"--print-skin"` and
   `"--print-title-format"` arms; no short form, no value; a second argument is the shared
   unit-flag `ExtraArgument` refusal, never `Unrecognized`.
3. `src/cli/dispatch.rs`: a `PrintLastPlayUrl` arm beside `PrintSkin`: the same read-only
   `settings::file_store::FileStore::load_from_environment()` load, then
   `print!("{}", cli::saved_setting_value_text(settings.as_ref().and_then(|s| s.last_play_url())))`,
   `return Ok(())`. No window, sign-in, socket contact, or settings write. The accessor
   `Settings::last_play_url()` already exists in src/settings/fields.rs, so no settings code
   changes.
4. `src/cli/inventory.rs`: add `"--print-last-play-url"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands` — the flag has no wire command, and the
   cross-check test fails without the entry.
5. `src/cli/tests.rs`: a parse test beside `print_skin_flag_prints_the_saved_skin_path` pinning
   `--print-last-play-url` to `CliAction::PrintLastPlayUrl` and
   `["--print-last-play-url", "extra"]` to `ExtraArgument { flag:
   "--print-last-play-url", extra: "extra" }`; and extend
   `saved_setting_value_text_renders_the_loaded_scalar_settings` so its `Settings::from_text`
   fixtures also carry `last_play_url=https://example.com/live?x=1&y=2` — rendering that URL plus
   one newline through `saved_setting_value_text(settings.last_play_url())` — an empty
   `last_play_url=` value renders `""`, and a control-bearing hand-edited `last_play_url=` line
   renders debug-escaped: the three cases the test already pins for `skin=`.
6. `tests/print_saved_scalars_diagnostic.rs`: the saved-values fixture gains a
   `last_play_url=https://example.com/live?x=1&y=2` line and the case list gains
   `( "--print-last-play-url", "https://example.com/live?x=1&y=2\n" )`, so an arm that reads
   another field's value fails; the flag joins the no-file empty-case loop that asserts empty
   stdout and exit 0. The module doc's flag list gains the name.
7. Docs in the same change: a `HELP_TEXT` line beside the `--print-skin` line (src/cli/help.rs);
   the README.md Usage list that names every `--print-*` flag as exiting without opening a window
   gains `nostalgia --print-last-play-url` printing the saved last-played stream URL beside the
   `--print-skin` mention; the docs/usage.md local-flag paragraph beside `--print-skin` wording
   the flag apart from `--play-url` (the command that stores the URL) and `--now-playing` (which
   reports the current track from the running player); and the docs/invariants.md `## Command line`
   section — the flag joins the parser/wire cross-check enumeration sentence, gains a paragraph
   beside the `--print-title-format`/`--print-skin` paragraph (noting the loader keeps the line
   verbatim, so the renderer's escape is the guard), and its pinned-test list names the new tests.
   The `src/repo_hygiene/cli_docs.rs` scans pass.

**Dedupe and scope.** Grepped PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/,
and `src/` for `print-last-play-url`, `PrintLastPlayUrl`, and `last-play-url`: zero hits outside
this entry — the `last_play_url` hits are the settings seam, the Play URL panel/handler, and the
save-merge tests, not a print flag. The waiting `--print-recently-played`, `--print-library-view`,
and `--print-current-track` entries print saved track ids, not this URL; the finished
`--print-visualizer-mode`, `--print-eq-panel`, `--print-library-panel`, `--print-playlist-window`,
`--print-playlist-window-shade`, and `--print-visualization-window` entries cover other fields,
and the finished `--print-always-on-top` entry's parked-list note does not name this field. The
waiting entries share the `local_only` array, `HELP_TEXT`, `parse.rs`, `dispatch.rs`, and the doc
sentences — conflicts likely, resolutions one array entry and one doc line each; this entry comes
last in the queue, so the merges are sequential. The `--play-url` wire command's parsing and the
Play URL panel/handler are unchanged, and no settings, snapshot, loader, or UI code changes.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/dispatch.rs`,
`src/cli/inventory.rs` (one list entry), `src/cli/tests.rs` (parse and renderer tests),
`tests/print_saved_scalars_diagnostic.rs` (fixture line and two case-list edits), `src/cli/help.rs`,
README.md, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**

1. Given a settings file whose `last_play_url=` line is `https://example.com/live?x=1&y=2`,
   `nostalgia --print-last-play-url` with that file prints exactly
   `https://example.com/live?x=1&y=2\n` on stdout, nothing on stderr, and exits 0. No window opens
   and no socket is contacted.
2. Given no settings file (a path nothing writes), the flag prints nothing — empty stdout, empty
   stderr, exit 0 — the family's empty case; a `last_play_url=` line with an empty value prints the
   same empty output, the loader's `non_empty` rule storing no value.
3. Given a hand-edited `last_play_url=` line carrying a control character, the flag prints the URL
   debug-escaped — one whole line, no raw control character on the terminal — and exits 0; the
   loader's own stderr reports stand.
4. Given any arguments, the flag takes no value: a second argument is reported as an unexpected
   argument naming both the flag and the argument, and exits 2 — the unit-flag rule the other print
   flags share.
5. `--now-playing` is unchanged: it still reports the current track and transport state from the
   running player over the socket; HELP_TEXT, README.md, and docs/usage.md name the flag apart
   from `--play-url` (which stores the URL) and `--now-playing` (which reports the playing track).
6. The parser arm and its extra-argument refusal, and the renderer's saved-, empty-, and
   control-character outcomes, are pinned by tests in src/cli/tests.rs; the binary outcomes by the
   cases in tests/print_saved_scalars_diagnostic.rs; and
   `the_parser_and_wire_protocol_name_the_same_commands` plus the `src/repo_hygiene/cli_docs.rs`
   scans pass with the flag named in HELP_TEXT, README.md, docs/usage.md, docs/invariants.md, and
   the `local_only` array.
7. `cargo build --locked` exits 0.

## Done
