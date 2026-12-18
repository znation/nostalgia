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

### Add a `--print-visualization-window-position` flag that prints the saved visualization-window position and exit (planned 2026-12-18 by the plan role)

**Goal.** Finish the geometry family's readback with the one saved position
field that has no flag: `Settings::visualization_window_position` — the
visualization window's saved spot, adopted at boot in src/ui/player/persist.rs
and handed to `visualization_launch_position(player.visualization_window_position)`
in src/ui/handlers/window/visualization.rs. `nostalgia
--print-visualization-window-position` prints the saved `x,y` pair on one line
and exits 0, reading the settings file offline — no window, no sign-in, no
socket contact, no settings write.

**Approach.**
1. Renderer: reuse `saved_window_position_text(position: Option<(f32, f32)>) -> String`
   in src/cli/print.rs — the pure renderer the
   `--print-window-position`/`--print-playlist-window-position` entry adds
   beside `saved_mixer_level_text` (`Some((x, y))` → `format!("{x},{y}\n")` in
   the writer's f32 vocabulary, `None` → empty, no terminal escapes). If that
   entry has not merged when this one is claimed, add the renderer here first
   in that shape and pin it with that entry's unit test; do not add a second
   position renderer.
2. src/cli/mod.rs: a `PrintVisualizationWindowPosition` variant with a
   family-style doc comment at the end of the print-variant group, after
   `PrintLastPlayUrl`.
3. Parse: `"--print-visualization-window-position" => CliAction::PrintVisualizationWindowPosition`
   in src/cli/parse.rs after the last print arm; the `extra_or` guard keeps a
   trailing token an extra-argument report.
4. Dispatch: an arm after the position pair's arms in src/cli/dispatch.rs,
   modeled on `PrintTitleFormat` — the same read-only
   `FileStore::load_from_environment()` load, printing
   `cli::saved_window_position_text(settings.as_ref().map(|s| s.visualization_window_position()))`,
   then `return Ok(())`.
5. Accessor: `Settings::visualization_window_position()` already exists in
   src/settings/fields.rs — no new seam.
6. Loader behavior the flag reports on: the `visualization_window_position=`
   arm in src/settings/text/mod.rs is wrapped
   (`reports.applied(parse_window_position(...))`), so a malformed line (`abc`,
   a pair with no comma, a non-finite half) records an unusable-value report
   the loader prints on stderr and leaves the field unset;
   `parse_window_position` accepts negative coordinates — a monitor left of or
   above the primary. The writer emits `visualization_window_position={x},{y}`
   in src/settings/text/encode.rs, and
   `visualization_window_position_round_trips_and_ignores_malformed_values`
   in src/settings/tests/window_state.rs already pins both directions, so no
   new loader test.
7. Inventory: the flag joins the `local_only` list in src/cli/inventory.rs
   after `"--print-last-play-url"` — local-only, and
   `the_parser_and_wire_protocol_name_the_same_commands` requires it there.
8. HELP_TEXT: one line in src/cli/help.rs after `--print-last-play-url` —
   "Print the saved visualization-window position and exit". The flag name is
   wider than any flag now in HELP_TEXT's aligned column, so the description
   column shifts right for every line to keep the two-space gutter; the doc
   scans read flag tokens, not columns.
9. Docs: a README Usage print-flags sentence; a docs/usage.md paragraph beside
   the `--print-playlist-window-shade` entry; docs/invariants.md — the flag
   joins the print-flag cross-check enumeration and the readback section
   beside the other geometry flags, with the family's history sentence. The
   `src/repo_hygiene/cli_docs.rs` scans cover the docs.
10. Coordination: this entry sits at the back of the queue behind the
    `--print-window-position`/`--print-playlist-window-position` entry (in
    flight) and the `--print-playlist-window-size`/`--print-visualization-window-size`
    entry, all of which edit the same parse/dispatch/inventory/HELP_TEXT/doc
    anchors and the tests/print_saved_scalars_diagnostic.rs fixture; append
    after whatever the merges left, so each conflict is one array entry and one
    doc line.

**Acceptance criteria.**
- With a saved `visualization_window_position=-30,80.5` line, `nostalgia
  --print-visualization-window-position` prints `-30,80.5` followed by one
  newline on stdout, an empty stderr, and exit 0.
- With no settings file, no such line, or an empty value, stdout is empty — no
  empty line — and exit 0: the family's empty case, not a refusal.
- With a malformed `visualization_window_position=` line — say `abc`, or `-30`
  with no comma — stdout is empty and exit 0, and the loader's unusable-value
  report for that line appears on stderr as it does for every other wrapped
  key; the field stays unset.
- `--print-visualization-window-position extra` prints the same extra-argument
  usage error and exit 2 as the other print flags.
- The flag opens no window, contacts no socket, and writes no settings file.
- The parser arm is pinned in src/cli/tests.rs mirroring
  `print_title_format_flag_prints_the_saved_title_format`: the bare flag parses
  to its variant, and a trailing token yields `CliAction::ExtraArgument` naming
  the flag and the token.
- The binary end-to-end cases extend tests/print_saved_scalars_diagnostic.rs:
  the fixture gains a `visualization_window_position=-30,80.5` line, the case
  list gains `("--print-visualization-window-position", "-30,80.5\n")` so an
  arm that reads another window's position fails, and the flag joins the
  no-file empty-case loop.
- `nostalgia --help` lists the flag with its description in the same column as
  the other local print flags.
- README.md and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's cross-check
  enumeration names it and its readback section describes the outcome.
- `cargo build --locked` exits 0.

### Add `--print-playlist-window-size` and `--print-visualization-window-size` flags that print the saved window sizes and exit (planned 2026-12-18 by the plan role)

**Goal.** Extend the saved-settings readback family to the two window-size
fields the launch restore consumes: `Settings::playlist_window_size` — the
size the playlist editor resumes at, consumed by
`playlist_window_settings(playlist_launch_position, saved shade, playlist_window_size)`
— and `Settings::visualization_window_size`, which the visualization window
resumes at. `nostalgia --print-playlist-window-size` prints the saved
playlist window's `width,height` pair on one line and exits 0; `nostalgia
--print-visualization-window-size` does the same for the visualization window.
Both read the settings file offline — no window, no sign-in, no socket
contact, no settings write — continuing the geometry series one entry at a
time after the in-flight position pair.

**Approach.**
1. Renderer: a new pure function `saved_window_size_text(size: Option<(f32, f32)>) -> String`
   in src/cli/print.rs beside `saved_mixer_level_text`: `Some((width, height))` renders
   `format!("{width},{height}\n")` — the same f32 vocabulary the writer emits for the
   `playlist_window_size={width},{height}` and `visualization_window_size={width},{height}` lines in
   src/settings/text/encode.rs — and `None` renders `String::new()`, the family's empty case.
   No terminal escape: the loader only assigns positive finite f32 pairs no larger than
   `MAX_WINDOW_DIMENSION`, so the rendered text is digits, commas, and at most one
   decimal point — never a minus sign, the rationale `saved_mixer_level_text`'s doc gives.
2. src/cli/mod.rs: `PrintPlaylistWindowSize` and `PrintVisualizationWindowSize`
   variants with family-style doc comments at the end of the print-variant group.
3. Parse: `"--print-playlist-window-size" => CliAction::PrintPlaylistWindowSize` and
   `"--print-visualization-window-size" => CliAction::PrintVisualizationWindowSize`
   in src/cli/parse.rs after the last print arm (currently `--print-last-play-url`, or the
   position pair's two arms if the in-flight entry merges first); the `extra_or` guard
   keeps a trailing token an extra-argument report.
4. Dispatch: two arms after the `PrintPlaylistWindowShade` arm in src/cli/dispatch.rs,
   modeled on `PrintTitleFormat`: the same read-only
   `FileStore::load_from_environment()` load, printing
   `cli::saved_window_size_text(settings.as_ref().map(|s| s.playlist_window_size()))`
   (respectively `visualization_window_size()`), then `return Ok(())`.
5. Accessors: `playlist_window_size` and `visualization_window_size` already exist
   in src/settings/fields.rs — no new seam.
6. Loader behavior the flags report on: the `playlist_window_size=` and
   `visualization_window_size=` arms in src/settings/text/mod.rs are wrapped
   (`reports.applied(parse_window_size(...))`), and `parse_window_size` accepts only
   pairs whose halves are positive finite numbers no larger than
   `MAX_WINDOW_DIMENSION` (65_535.0) — unlike a position, a zero, a negative, or an
   oversized half is malformed — so `0,500` records an unusable-value report the loader
   prints on stderr and leaves the field unset. The rejection is already pinned by
   `playlist_window_size_round_trips_and_ignores_malformed_values` and
   `visualization_window_size_round_trips_and_ignores_malformed_values` in
   src/settings/tests/window_state.rs; the flags report on existing behavior and add
   no loader test.
7. Inventory: both flags join the `local_only` list in src/cli/inventory.rs after
   `"--print-last-play-url"` — local-only flags, and
   `the_parser_and_wire_protocol_name_the_same_commands` requires them there.
8. HELP_TEXT: two lines in src/cli/help.rs after `--print-playlist-window-shade`
   — "Print the saved playlist-window size and exit" and "Print the saved
   visualization-window size and exit" — at the existing description column.
9. Docs: a README Usage print-flags sentence; docs/usage.md paragraphs beside
   the `--print-playlist-window-shade` entry; docs/invariants.md — the flags
   join the cross-check enumeration and the print-flag section beside the
   playlist-window entries. The `src/repo_hygiene/cli_docs.rs` scans cover
   the docs.
10. Coordination: the in-flight `--print-recently-played` and
    `--print-window-position`/`--print-playlist-window-position` entries edit the same
    parse/dispatch/inventory/help/doc anchors and the same diagnostic-test fixture;
    this entry appends after both in the queue so the merges compose, each conflict
    one array entry, one doc line, and one fixture line.

**Acceptance criteria.**
- With a saved `playlist_window_size=900,500` line, `nostalgia
  --print-playlist-window-size` prints `900,500` followed by one newline on
  stdout, an empty stderr, and exit 0; with a saved
  `visualization_window_size=640,480` line, `nostalgia
  --print-visualization-window-size` prints `640,480` followed by one newline,
  an empty stderr, and exit 0.
- With no settings file or no size line, stdout is empty — no empty line —
  and exit 0: the family's empty case, not a refusal.
- With a malformed `playlist_window_size=` line — say `abc`, `0,500`, or
  `-300,500` — stdout is empty and exit 0, and the loader's unusable-value
  report for that line appears on stderr as it does for every other wrapped
  key; the field stays unset. A zero or negative half is rejected here where
  the position flags accept it.
- `--print-playlist-window-size extra` prints the same extra-argument usage
  error and exit 2 as the other print flags.
- The flag opens no window, contacts no socket, and writes no settings file.
- The parser arms are pinned in src/cli/tests.rs mirroring
  `print_title_format_flag_prints_the_saved_title_format`: the bare flag
  parses to its variant, and a trailing token yields `CliAction::ExtraArgument`
  naming the flag and the token.
- The renderer is pinned by a unit test with expected texts derived from the
  f32 Display and the writer's `{width},{height}` vocabulary: `Some((900.0,
  500.0))` → `900,500\n`, `Some((640.5, 480.0))` → `640.5,480\n`, `None` →
  empty.
- The binary end-to-end cases extend tests/print_saved_scalars_diagnostic.rs:
  the fixture gains a `playlist_window_size=900,500` and a
  `visualization_window_size=640,480` line — distinct values so an arm that
  reads the other field's value fails — the case list gains
  `("--print-playlist-window-size", "900,500\n")` and
  `("--print-visualization-window-size", "640,480\n")`, and both flags join
  the no-file empty-case loop.
- HELP_TEXT, README.md, and docs/usage.md name both flags, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's cross-check
  enumeration names both flags and its print-flag section describes the
  outcome.
- `cargo build --locked` exits 0.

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
