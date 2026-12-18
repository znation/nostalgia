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

### Add `--print-window-position` and `--print-playlist-window-position` flags that print the saved window positions and exit (planned 2026-12-18 by the plan role)

**Goal.** Extend the saved-settings readback family to the two window-position
fields the launch restore consumes: `Settings::window_position` — the main
window's saved spot, applied through
`handlers::window::launch_position(saved.window_position())` in src/ui/mod.rs
— and `Settings::playlist_window_position`. `nostalgia
--print-window-position` prints the saved main-window `x,y` pair on one line
and exits 0; `nostalgia --print-playlist-window-position` does the same for
the playlist window. Both read the settings file offline — no window, no
sign-in, no socket contact, no settings write — completing the geometry family
the series has been building one setting at a time.

**Approach.**
1. Renderer: a new pure function `saved_window_position_text(position: Option<(f32, f32)>) -> String`
   in src/cli/print.rs beside `saved_mixer_level_text`: `Some((x, y))` renders
   `format!("{x},{y}\n")` — the same f32 vocabulary the writer emits for the
   `window_position={x},{y}` and `playlist_window_position={x},{y}` lines in
   src/settings/text/encode.rs — and `None` renders `String::new()`, the
   family's empty case. No terminal escape: the loader only assigns finite
   f32 pairs, so the rendered text is digits, commas, and at most one minus
   sign — the rationale `saved_mixer_level_text`'s doc gives.
2. src/cli/mod.rs: `PrintWindowPosition` and `PrintPlaylistWindowPosition`
   variants with family-style doc comments at the end of the print-variant
   group.
3. Parse: `"--print-window-position" => CliAction::PrintWindowPosition` and
   `"--print-playlist-window-position" => CliAction::PrintPlaylistWindowPosition`
   in src/cli/parse.rs after the last print arm; the `extra_or` guard keeps a
   trailing token an extra-argument report.
4. Dispatch: two arms after the `PrintPlaylistWindowShade` arm in
   src/cli/dispatch.rs, modeled on `PrintTitleFormat`: the same read-only
   `FileStore::load_from_environment()` load, printing
   `cli::saved_window_position_text(settings.as_ref().map(|s| s.window_position()))`
   (respectively `playlist_window_position()`), then `return Ok(())`.
5. Accessors: `window_position` and `playlist_window_position` already exist
   in src/settings/fields.rs — no new seam.
6. Loader behavior the flags report on: the `window_position=` and
   `playlist_window_position=` arms in src/settings/text/mod.rs are wrapped
   (`reports.applied(parse_window_position(...))`), so a malformed line
   (`abc`, or a pair with no comma, or a non-finite number) records an
   unusable-value report the loader prints on stderr and leaves the field
   unset; `parse_window_position` accepts negative coordinates — a monitor
   left of or above the primary. The loader's own reports stand as they are.
7. Inventory: both flags join the `local_only` list in src/cli/inventory.rs
   beside `"--print-playlist-window-shade"` — local-only flags, and
   `the_parser_and_wire_protocol_name_the_same_commands` requires them there.
8. HELP_TEXT: two lines in src/cli/help.rs after `--print-playlist-window-shade`
   — "Print the saved main-window position and exit" and "Print the saved
   playlist-window position and exit" — at the existing description column.
9. Docs: a README Usage print-flags sentence; docs/usage.md paragraphs beside
   the `--print-playlist-window-shade` entry; docs/invariants.md — the flag
   joins the cross-check enumeration and the print-flag section beside the
   playlist-window entries. The `src/repo_hygiene/cli_docs.rs` scans cover
   the docs.
10. Coordination: the in-flight `--print-recently-played` entry edits the same
    parse/dispatch/inventory/help/doc anchors and comes first in the queue;
    `--print-last-play-url` and the rest of the print family merged 2026-12-18, so
    their anchors are already in main — append after the existing entries so the
    merges compose, each conflict one array entry and one doc line.

**Acceptance criteria.**
- With a saved `window_position=-3.5,200` line, `nostalgia
  --print-window-position` prints `-3.5,200` followed by one newline on
  stdout, an empty stderr, and exit 0; with a saved
  `playlist_window_position=800,100` line, `nostalgia
  --print-playlist-window-position` prints `800,100` followed by one newline,
  an empty stderr, and exit 0.
- With no settings file, no position line, or an empty value, stdout is
  empty — no empty line — and exit 0: the family's empty case, not a refusal.
- With a malformed `window_position=` line — say `abc`, or `1` with no comma —
  stdout is empty and exit 0, and the loader's unusable-value report for that
  line appears on stderr as it does for every other wrapped key; the field
  stays unset.
- `--print-window-position extra` prints the same extra-argument usage error
  and exit 2 as the other print flags.
- The flag opens no window, contacts no socket, and writes no settings file.
- The parser arms are pinned in src/cli/tests.rs mirroring
  `print_title_format_flag_prints_the_saved_title_format`: the bare flag
  parses to its variant, and a trailing token yields `CliAction::ExtraArgument`
  naming the flag and the token.
- The renderer is pinned by a unit test with expected texts derived from the
  f32 Display and the writer's `{x},{y}` vocabulary: `Some((-3.5, 200.0))` →
  `-3.5,200\n`, `Some((0.0, 0.0))` → `0,0\n`, `None` → empty.
- The binary end-to-end cases extend tests/print_saved_scalars_diagnostic.rs:
  the fixture gains a `window_position=-3.5,200` and a
  `playlist_window_position=800,100` line, the case list gains
  `("--print-window-position", "-3.5,200\n")` and
  `("--print-playlist-window-position", "800,100\n")` so an arm that reads the
  other field's value fails, and both flags join the no-file empty-case loop.
- HELP_TEXT, README.md, and docs/usage.md name both flags, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's cross-check
  enumeration names both flags and its print-flag section describes the
  outcome.
- `cargo build --locked` exits 0.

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

## Done
