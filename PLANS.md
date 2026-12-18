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

### Add `--print-list-remotes` and `--print-resume-positions` flags that print the saved list remotes and resume positions and exit (planned 2026-12-18 by the plan role)

**Goal.** Two local-only print flags that complete the saved-settings
readback family with the last two persisted fields that have no flag:
`nostalgia --print-list-remotes` prints the saved lists' Apple Music remote
playlist ids — the file's `user_playlist_remote=<name>:<id>` lines — one
`<name>: <id>` line per entry in name order, and `nostalgia --print-resume-positions`
prints the saved whole-second resume positions — the file's
`resume-<song-id>=<seconds>` lines — one `<song-id>: <seconds>` line per
entry in song-id order. Each exits 0 without opening a window. Both
copy the `--print-notes` map shape (`saved_notes_text` in
src/cli/print.rs: `<part>: <part>` per line through `lines_text`, empty
output when nothing is saved). After these, the only `Settings` field
without a readback flag is the sensitive `music_kit_user_token`, which no
flag should print.

**Output decisions (settled here; no design question left).** Each line is
`<name>: <id>` / `<song-id>: <seconds>` with a colon and one space, the
`--print-notes` precedent; entries print in the loaded map's `BTreeMap`
order — name order for remotes, song-id order for resume positions — and
the seconds print as the stored `u64` decimal. With no settings loaded — no
path resolves, or the file is missing, unreadable, or timed out — or with
the map empty, each flag prints nothing: the family's empty case, not a
refusal and not an empty line. The remotes loader refuses a blank,
colon-less, or control-character-bearing name or id at load
(`parse_user_playlist_remote`'s `carries_control` guard in
src/settings/text/keys.rs) and skips a remote line whose name names no
saved list, so those lines never reach the renderer — a skipped line prints
no output and the loader's own stderr report stands. The resume id is kept
verbatim by the loader (`parse_resume_position` has no control-character
refusal, like the `note-` rows), so the renderer's
`report_text::escape_terminal_text` guard is what keeps a control character
in a saved id from reaching the terminal raw — the `--print-notes` guard.

**Approach.** Two flags, the `--print-notes` shape — one new map renderer
per field, no settings code changes: both accessors already exist
(`Settings::saved_playlist_remotes()` in src/settings/fields.rs,
`Settings::resume_positions()` in src/settings/snapshot.rs).

1. src/cli/print.rs: `saved_list_remotes_text(settings: Option<&Settings>) -> String`
   beside `saved_notes_text` — `lines_text` over
   `settings.saved_playlist_remotes().iter().map(|(name, remote)| format!("{name}: {remote}"))`,
   empty on `None` or an empty map; and `saved_resume_positions_text` beside
   it — `lines_text` over
   `settings.resume_positions().iter().map(|(id, seconds)| format!("{id}: {seconds}"))`.
   Doc comments in the family's style: the line shape, the order, the empty
   case, and which field's loader keeps its text verbatim (resume) or
   refuses control characters at load (remotes).
2. src/cli/mod.rs: `CliAction::PrintListRemotes` and
   `CliAction::PrintResumePositions` variants beside `PrintNotes`, with the
   family's doc comments (what they print, the empty case).
3. src/cli/parse.rs: a `"--print-list-remotes"` and a
   `"--print-resume-positions"` arm beside the `"--print-notes"` arm; no
   short form, no value; a second argument is the shared unit-flag
   `ExtraArgument` refusal, never `Unrecognized`.
4. src/cli/dispatch.rs: both arms beside the `PrintNotes` arm (the
   `saved_notes_text` arm): the same read-only
   `settings::file_store::FileStore::load_from_environment()` load, then
   `print!` the new renderer's text, `return Ok(())`. No window, sign-in,
   socket contact, or settings write.
5. src/cli/inventory.rs: both flags into the `local_only` array of
   `the_parser_and_wire_protocol_name_the_same_commands` — the flags have no
   wire command, and the cross-check test fails without the entries.
6. src/cli/tests.rs: a parse test per flag beside
   `print_notes_flag_prints_the_saved_notes` pinning the flag to its variant
   and `["<flag>", "extra"]` to
   `ExtraArgument { flag: "<flag>", extra: "extra" }`; and renderer tests
   per flag beside the three `saved_notes_text` tests — remotes: entries
   print `<name>: <id>` one per line in name order from a `Settings::from_text`
   fixture carrying a `user_playlist=` line the remote names (the
   loader-accepted shape
   `user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones` in
   src/settings/tests/saved_lists.rs pins), and `None` and
   `Settings::default()` render `""`; resume: entries print
   `<song-id>: <seconds>` one per line in song-id order, `None` and
   `Settings::default()` render `""`, and a control-character-bearing resume
   id renders debug-escaped — the loader keeps that id verbatim.
7. Docs in the same change: a HELP_TEXT line per flag beside the
   `--print-notes` line in src/cli/help.rs, the description column staying
   aligned with the shared column (both flags are shorter than the longest,
   so the padding check is to keep the column, not re-align it); the
   README.md Usage list that names every `--print-*` flag as exiting without
   opening a window gains both, beside the `--print-lists` mention; the
   docs/usage.md local-flag paragraph beside the `--print-notes` paragraph
   words each flag apart from `--print-lists` (names only) and, for remotes,
   from the signed-in save flow that creates them; and the
   docs/invariants.md `## Command line` section — both flags join the
   parser/wire cross-check enumeration sentence and gain a paragraph beside
   the `--print-notes` paragraph, and its pinned-test list names the new
   tests.
8. The `src/repo_hygiene/cli_docs.rs` scans pass with both flags named in
   HELP_TEXT, README.md, and docs/usage.md.

**Dedupe and scope.** Grepped PLANS.md, PLANS-DONE.md, BUGS.md,
BUGS-FIXED.md, README.md, docs/, src/, and tests/ for
`--print-list-remotes`, `--print-resume-positions`, `PrintListRemotes`,
`PrintResumePositions`, `saved_list_remotes_text`,
`saved_resume_positions_text`, and `playlist-remotes`: zero hits — the
`saved_playlist_remotes` and `resume_positions` hits are the settings seam,
the signed-in save/mirror flow, and the playback resume handler, not print
flags. The waiting `--print-window-position`/`--print-playlist-window-position`,
`--print-visualization-window-position`, and
`--print-playlist-window-size`/`--print-visualization-window-size` entries
print geometry, not these maps; the finished `--print-lists`/`--print-list`
entries print list names and song ids, the finished `--print-notes` and
`--print-keys` entries their own maps, and the finished `--print-current-track`
entry the track id, not its resume position. The waiting entries share
parse.rs, dispatch.rs, inventory.rs, help.rs, print.rs, and the doc
sentences — conflicts likely, resolutions one array entry, one arm, and one
doc line each; this entry comes last in the queue, so the merges are
sequential. No settings, snapshot, loader, writer, IPC, or UI code changes.

**Files touched.** src/cli/print.rs, src/cli/mod.rs, src/cli/parse.rs,
src/cli/dispatch.rs, src/cli/inventory.rs (two list entries),
src/cli/tests.rs, src/cli/help.rs, README.md, docs/usage.md,
docs/invariants.md.

**Acceptance criteria.**

1. Given a settings file carrying a saved list and its remote in the
   loader-accepted shape
   `user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones`'s
   fixture uses, `nostalgia --print-list-remotes` with that file prints
   exactly `<name>: <id>\n` per remote entry in name order on stdout, nothing
   on stderr, and exits 0. No window opens and no socket is contacted. A
   remote line whose name names no saved list prints no line and the loader's
   own stderr report stands.
2. Given a settings file with `resume-<id>=<seconds>` lines the loader
   accepts, `nostalgia --print-resume-positions` with that file prints
   exactly `<id>: <seconds>\n` per entry in song-id order on stdout, nothing
   on stderr, and exits 0. A malformed seconds value prints no line and the
   loader's own report stands.
3. Given no settings file (a path nothing writes), both flags print nothing
   — empty stdout, empty stderr, exit 0 — the family's empty case; a file
   without the lines prints the same empty output.
4. Given a hand-edited `resume-` line whose id carries a control character,
   `--print-resume-positions` prints that entry's id debug-escaped — one
   whole line, no raw control character on the terminal — and exits 0.
5. Given any arguments, each flag takes no value: a second argument is
   reported as an unexpected argument naming both the flag and the argument,
   and exits 2 — the unit-flag rule the other print flags share.
6. The parse arms and their extra-argument refusals, and both renderers'
   saved-, empty-, and (for resume) control-character outcomes, are pinned by
   tests in src/cli/tests.rs; `the_parser_and_wire_protocol_name_the_same_commands`
   plus the `src/repo_hygiene/cli_docs.rs` scans pass with both flags named
   in HELP_TEXT, README.md, docs/usage.md, docs/invariants.md, and the
   `local_only` array.
7. `cargo build --locked` exits 0.

## Done
