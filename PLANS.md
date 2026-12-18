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

_None yet._

### Add a `--print-playlist-window-shade` flag that prints the saved playlist-window shade flag and exits (planned 2026-12-18 by the plan role)

**Goal.** The playlist editor window's shade state persists as
`playlist_window_shaded=` (default `false`, src/settings.rs default block) and
is toggled at runtime by the wire commands `--playlist-window-shade` and
`--playlist-window-unshade` (`Message::SetPlaylistWindowShade`,
src/ipc/protocol/dispatch.rs), but nothing reads it back without opening a
window. This local-only flag prints the saved state and exits, joining the
`--print-manual-advance` / `--print-autoscroll` readback family. The flag is
local-only: the wire name `playlist-window-shade` belongs to the toggle
command, so the print flag joins the `local_only` list in
src/cli/inventory.rs rather than the wire vocabulary.

**Output decision (settled here; no design question left).** The flag prints
`playlist window shade on` or `playlist window shade off` — the family's
`on`/`off` words, matching the wire command's own name. The saved field is a
`bool` the boot restore always applies, so with no settings loaded — no path
resolves, or the file is missing, unreadable, or timed out — or with the
`playlist_window_shaded=` line missing or malformed, the default the next
launch resumes with prints: `playlist window shade off`, the
`manual_advance_state_text` no-settings shape rather than the family's empty
case.

**Approach.** One local-only print flag:

1. Renderer `playlist_window_shade_state_text` in src/cli/print.rs, shaped
   exactly like `manual_advance_state_text`: a `match` returning
   `"playlist window shade on\n"` when the saved flag is true and
   `"playlist window shade off\n"` otherwise (including `None`).
2. `CliAction::PrintPlaylistWindowShade` in src/cli/mod.rs beside the other
   print variants; a parse arm `"--print-playlist-window-shade"` in
   src/cli/parse.rs; a dispatch arm in src/cli/dispatch.rs mirroring the
   `PrintManualAdvance` arm — a read-only
   `settings::file_store::FileStore::load_from_environment()` load (no
   window, socket contact, or settings write), print the renderer's text to
   stdout, `Ok(())`.
3. Add `"--print-playlist-window-shade"` to the `local_only` list in
   `the_parser_and_wire_protocol_name_the_same_commands` (src/cli/inventory.rs)
   so the parser↔wire cross-check passes.
4. A `HELP_TEXT` line in src/cli/help.rs beside the other print-flag lines.
5. Docs: the README Usage print-flags sentence and `docs/usage.md`'s
   print-flag prose — both scanned by `src/repo_hygiene/cli_docs.rs` — and
   the `docs/invariants.md` `## Command line` section naming the flag and
   its outcome.

**Files touched.** src/cli/print.rs, src/cli/mod.rs, src/cli/parse.rs,
src/cli/dispatch.rs, src/cli/inventory.rs, src/cli/help.rs, src/cli/tests.rs,
tests/print_saved_state_diagnostic.rs, README.md, docs/usage.md,
docs/invariants.md.

**Acceptance criteria.**

- With a settings file carrying `playlist_window_shaded=true`, the flag
  prints `playlist window shade on` on stdout and exits 0, opening no window
  and contacting no socket.
- With `playlist_window_shaded=false`, or with the line missing, the flag
  prints `playlist window shade off` and exits 0.
- With no settings file (or a missing file in a trusted dir), the flag prints
  the default `playlist window shade off`; a hand-edited unusable line prints
  the same default and the loader's own stderr report for the line stands
  (criterion promises no silence beyond the missing-file case).
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag contacts no socket, opens no window, and
  writes no settings file.
- The renderer's two-word wording and its `None`-defaults-to-off case are
  pinned by pure tests on the literal words, and the parser arm — including
  the extra-argument refusal — is pinned in src/cli/tests.rs.
- The binary end-to-end cases extend tests/print_saved_state_diagnostic.rs:
  the saved-state table gains the flag against a scratch settings file
  carrying `playlist_window_shaded=true` (seeing `playlist window shade on`,
  exit 0), and the no-settings case sees the `playlist window shade off`
  default — a renderer that ignores the saved value or gets the default
  backwards fails. The file-format round trip is already pinned by
  `playlist_window_state_round_trips_and_ignores_malformed_values`
  (src/settings/tests/window_state.rs); no settings-test change is needed.
- The `local_only` inventory entry is in place, so the parser↔wire
  cross-check in src/cli/inventory.rs passes with the new flag absent from
  the wire vocabulary.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

### Add `--print-eq-panel` and `--print-library-panel` flags that print the saved panel-visibility flags and exit (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the two docked panel-visibility flags:
`eq_panel_visible` and `library_panel_visible` — the persisted toggles the
`--equalizer` and `--library` wire commands flip and no readback flag prints.
`--equalizer` (`CliAction::Remote(Command::EqualizerPanel)`, src/cli/parse.rs)
maps to `Message::ToggleEqualizerPanel` (src/ipc/protocol/dispatch.rs), and
`--library` (`Command::LibraryPanel`) to `Message::ToggleLibraryPanel`;
src/ui/mod.rs dispatches both to
`handlers::window::toggle_equalizer_panel` / `toggle_library_panel`
(src/ui/handlers/window/panels.rs). The player owns the saved flags: it
copies the panel state onto the snapshot before saving
(`snapshot.set_eq_panel_visible(self.eq_panel_visible)` and
`snapshot.set_library_panel_visible(self.library_panel_visible)` in
src/ui/player/persist.rs), and boot restores them from the loaded flags
(`self.eq_panel_visible = saved.eq_panel_visible();` and the library line in
the same file). The file round-trip is pinned by
`panel_visibility_round_trips_and_ignores_malformed_values` in
src/settings/tests/display_and_window_fields.rs. Nothing reads either flag
back today — the `--print-always-on-top` entry parked panel-visibility among
its remaining gaps; the `--print-eq-panel`/`--print-library-panel` names
avoid the `--print-eq` and `--equalizer`/`--library` collisions, the print
flags being local-only and the toggle words different strings. This plan
closes the gap in the `--print-manual-advance` shape — no window, no socket
contact, no settings write.

**Output decision (settled here; no design question left open).** Each flag
prints one line — `eq panel on` or `eq panel off` for `--print-eq-panel`,
`library panel on` or `library panel off` for `--print-library-panel` — the
`toggle_state_text` shape in src/cli/print.rs (the `repeat on`/`shuffle off`
wording), the subject spelled out from the flag's own name the way `manual
advance` comes from `--manual-advance`. The subject words come from the field
names (`eq_panel_visible`, `library_panel_visible`); the "panel" suffix is
what keeps `--print-eq-panel` from reading as `--print-eq`'s equalizer state
and `--print-library-panel` from reading as a library listing. **These two
flags default to `on`, not the family's usual `off`:** both fields default to
true (`eq_panel_visible: true`, `library_panel_visible: true` in
src/settings.rs's default block), so the no-file case and the malformed-line
case print `on` — the default the next launch resumes with. The renderer must
therefore map `None` to `true` (`settings.map_or(true, |s| s.eq_panel_visible())`),
not `settings.is_some_and(...)`, which maps `None` to false and would print
`off`. A malformed line (`eq_panel_visible=abc`) fails `parse_into`
(src/settings/text/mod.rs), the loader's own stderr report stands, and the
field keeps its default — so the flag prints `on`. The file stores a Rust
boolean (`true`/`false`); the flag prints the family's `on`/`off` words.

**Approach.** Two local-only print flags:

1. Renderer: add `#[must_use] pub fn eq_panel_state_text(settings: Option<&crate::settings::Settings>) -> String`
   and `library_panel_state_text` to src/cli/print.rs beside
   `manual_advance_state_text` — `toggle_state_text("eq panel", settings.map_or(true, |s| s.eq_panel_visible()))`
   and `toggle_state_text("library panel", settings.map_or(true, |s| s.library_panel_visible()))`.
   The getters already exist (src/settings/fields.rs), so fields.rs is
   untouched. Pure in the loaded settings — no load step — so the wording is
   testable without touching the environment or the filesystem.
2. Action: add the `PrintEqPanel` and `PrintLibraryPanel` variants to the
   `CliAction` enum in src/cli/mod.rs beside `PrintManualAdvance`, each with a
   doc comment in the family's style ("`--print-eq-panel`: print the saved
   equalizer-panel visibility — `eq panel on` or `eq panel off` …").
3. Parse: `"--print-eq-panel" => CliAction::PrintEqPanel` and
   `"--print-library-panel" => CliAction::PrintLibraryPanel` in
   src/cli/parse.rs — the plain valueless arms beside
   `"--print-manual-advance"`; the `extra_or` guard at the end of `parse`
   gives the extra-argument refusal every valueless flag shares.
4. Inventory: add `"--print-eq-panel"` and `"--print-library-panel"` to the
   `local_only` list in `the_parser_and_wire_protocol_name_the_same_commands`
   (src/cli/inventory.rs) beside `"--print-manual-advance"` — neither print
   flag has a wire command (the `--equalizer`/`--library` toggles are
   different strings); without the inventory entries the parser↔wire
   cross-check fails.
5. Dispatch: the `cli::CliAction::PrintEqPanel` and `PrintLibraryPanel` arms
   in src/cli/dispatch.rs beside `PrintManualAdvance` — the same read-only
   `settings::file_store::FileStore::load_from_environment()` load,
   `print!("{}", cli::eq_panel_state_text(settings.as_ref()))` (and the
   library renderer), `return Ok(())`. No window, sign-in, socket contact, or
   settings write; the loader's own stderr reports stand as they are.
6. Docs: the HELP_TEXT lines in src/cli/help.rs beside the
   `--print-manual-advance` line ("Print the saved equalizer-panel visibility
   and exit" / "Print the saved library-panel visibility and exit"), keeping
   the file's column alignment; the README.md Usage paragraph beside
   `--print-manual-advance`; the docs/usage.md flag section beside the
   `--print-manual-advance` paragraph; and docs/invariants.md's
   `## Command line` section plus its local-flag note naming both flags and
   their outcomes.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/cli/dispatch.rs`,
`src/cli/tests.rs`, `tests/print_saved_state_diagnostic.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Coordination.** The in-flight `--print-shade`, `--print-playlist-window`,
`--print-visualization-window` entries and the pending
`--print-playlist-window-shade` plan edit the same anchors (the `local_only`
array, help.rs, parse.rs, dispatch.rs arms, doc sentences). Anchor every edit
on the `--print-manual-advance` neighbors above so the merges compose; this
entry appends at the same `## Planned`-end spot, so an ordering-only conflict
is possible and both entries survive.

**Acceptance criteria.**

- `nostalgia --print-eq-panel` with a saved `eq_panel_visible=true` prints
  `eq panel on` on one line and exits 0; `eq_panel_visible=false` prints
  `eq panel off`. `nostalgia --print-library-panel` follows the same shape on
  `library_panel_visible=` — `library panel on` / `library panel off`.
- With no settings file, or with the line missing, both flags print their
  `on` default (`eq panel on`, `library panel on`) — the defaults the next
  launch resumes with — and exit 0; the loader's missing-file silence stands,
  with no new stderr promise.
- A hand-edited unusable line (say `eq_panel_visible=abc`) prints `eq panel
  on`; the loader's own stderr report for the line stands.
- A trailing token after either flag is the extra-argument error every other
  valueless flag reports; neither flag contacts a socket, opens a window, or
  writes a settings file.
- The renderers' `on`/`off` wording and their `None`-defaults-to-`on` case
  are pinned by pure tests beside `manual_advance_state_text`'s tests in
  src/cli/tests.rs — a renderer that mapped `None` to `off` via `is_some_and`
  fails those tests — and the parser arms, including the extra-argument
  refusals, are pinned there too.
- The binary end-to-end cases extend tests/print_saved_state_diagnostic.rs
  following the `--print-manual-advance` cases: a scratch settings file
  carrying `eq_panel_visible=true` sees `eq panel on` on stdout, an empty
  stderr, and exit 0; `eq_panel_visible=false` sees `eq panel off`; a missing
  file sees the `eq panel on` default — a renderer that inverts the default
  fails. The same three cases cover `--print-library-panel`.
- HELP_TEXT, README.md, and docs/usage.md name both flags, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names both flags and their outcomes.
- `cargo build --locked` exits 0.

### Add a `--print-visualizer-mode` flag that prints the saved visualizer mode and exits (planned 2026-12-18 by the plan role)

**Goal.** `nostalgia --print-visualizer-mode` prints the saved visualizer mode as one line —
`visualizer spectrum`, `visualizer scope`, or `visualizer off` — and exits 0 without opening a
window. It completes the readback family for persisted settings that have a remote setter: the
`--visualizer <spectrum|scope|off>` wire command sets the mode, and no local flag reads it back
today. It is distinct from the finished `--print-visualizers` flag (2026-12-17), which lists the
three words `--visualizer` accepts, reads no file, and prints three bare words; this flag reads the
settings file and prints the saved mode under the flag's own subject.

**Output decision (settled here; no design question left).** The line is `visualizer <word>`, where
`<word>` is the saved mode's own `VisualizerMode::key()` word — the file's `visualizer_mode=` word —
following the family's `<setting> <value word>` shape `time_display_state_text` (src/cli/print.rs)
uses for `time display remaining`/`time display elapsed`. The subject is spelled from the
`--visualizer` wire command's own name, and the mode word is always the line's last word, so a
script or a human reads it unambiguously — including `visualizer off`, which is the saved mode word
(the mode that hides the visualizer), not a toggle state. With no settings loaded — no path
resolves, or the file is missing, unreadable, or timed out — or with the `visualizer_mode=` line
missing or malformed, the default `visualizer spectrum` prints: `visualizer_mode:
VisualizerMode::Spectrum` in `Settings::default` (src/settings.rs) and the enum's `#[default]`.
The mode is a value the boot restore always applies, so this is the `eq_state_text` no-file shape,
not the family's empty case; a malformed line keeps the default and the loader's own stderr report
for that line stands as it is. The legacy `visualizer_visible=true|false` line (src/settings/text/
mod.rs) maps to `spectrum`/`off` at load, so the flag reports what the file actually holds.

**Approach.** One local-only print flag, the `--print-time-display`/`--print-shade` shape:

1. Renderer: add `#[must_use] pub fn visualizer_mode_state_text(settings:
   Option<&crate::settings::Settings>) -> String` in src/cli/print.rs beside
   `time_display_state_text` and `shade_state_text`: a `Some` settings render
   `format!("visualizer {}\n", settings.visualizer_mode().key())` — the accessor already exists in
   src/settings/fields.rs, so no settings code changes — and the `_` arm (no settings loaded)
   renders `visualizer spectrum\n`. Words only, so no terminal-escape step; pure in the loaded
   settings, so the wording is testable without touching the environment or the filesystem. The
   default arm must render the *Spectrum* word: a renderer that prints `off` for anything but an
   explicitly saved `spectrum` fails a saved `scope` — the pinned saved-word cases below catch it.
2. `src/cli/mod.rs`: add `CliAction::PrintVisualizerMode` beside `PrintVisualizers` and
   `PrintShade`.
3. `src/cli/parse.rs`: a `"--print-visualizer-mode"` arm beside the `"--print-visualizers"` and
   `"--print-shade"` arms; no short form, no value; a second argument is the shared unit-flag
   `ExtraArgument` refusal, never `Unrecognized`.
4. `src/cli/dispatch.rs`: a `PrintVisualizerMode` arm beside `PrintShade`: the same read-only
   `settings::file_store::FileStore::load_from_environment()` load, `print!` of
   `cli::visualizer_mode_state_text(settings.as_ref())`, `return Ok(())`. No window, sign-in,
   socket contact, or settings write.
5. `src/cli/inventory.rs`: add `"--print-visualizer-mode"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands` — the flag has no wire command, and the
   cross-check test fails without the entry.
6. `src/cli/tests.rs`: a parse test beside `print_shade_flag_prints_the_saved_shade_state` pinning
   `--print-visualizer-mode` to `CliAction::PrintVisualizerMode` and
   `["--print-visualizer-mode", "extra"]` to `ExtraArgument { flag:
   "--print-visualizer-mode", extra: "extra" }`; and pure renderer tests beside the other
   `*_state_text` tests pinning each saved mode to its own line — `visualizer spectrum\n`,
   `visualizer scope\n`, `visualizer off\n` — and `None` to `visualizer spectrum\n`. The literal
   words are already pinned by `all_names_the_three_words_the_cli_accepts` in
   src/settings/visualizer_mode.rs, unchanged.
7. `tests/print_saved_state_diagnostic.rs`: a new test function beside
   `the_shade_printer_prints_the_saved_flag_on_stdout_and_exit_0`, using the same
   `common::scratch_dir`/`common::run` helpers: a file carrying `visualizer_mode=scope` prints
   `visualizer scope\n` on stdout with empty stderr and exit 0; `visualizer_mode=off` prints
   `visualizer off\n`; `visualizer_mode=spectrum` prints `visualizer spectrum\n`; a path nothing
   writes prints the `visualizer spectrum` default with empty stderr; a hand-edited
   `visualizer_mode=maybe` prints the same default, exits 0, and reports the loader's unusable-line
   stderr; the legacy `visualizer_visible=false` prints `visualizer off\n`.
8. Docs in the same change: a `HELP_TEXT` line beside the other `--print-*` lines (src/cli/help.rs);
   the README.md Usage list that names every `--print-*` flag as exiting without opening a window;
   the docs/usage.md local-flag paragraph beside `--print-visualizers` and `--print-time-display`,
   wording the two apart (accepted words vs the saved mode); and the docs/invariants.md
   `## Command line` section — the flag joins the parser/wire cross-check enumeration sentence, gains
   a paragraph beside the `--print-shade` paragraph, and its test name joins the section's
   pinned-test list. The `src/repo_hygiene/cli_docs.rs` scans pass.

**Dedupe and scope.** Grepped PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/,
and `src/` for `print-visualizer-mode`, `PrintVisualizerMode`, `visualizer_mode_state`, and
`print_visualizer_mode`: zero hits outside this entry. The waiting `--print-playlist-window`,
`--print-playlist-window-shade`, and `--print-visualization-window` entries and the pending
`--print-eq-panel`/`--print-library-panel` plan cover window and panel flags, not the visualizer
mode; the finished `--print-visualizers` lists the vocabulary and reads no file. The waiting
entries share the `local_only` array, `HELP_TEXT`, `parse.rs`, `dispatch.rs`, and the doc sentences
— conflicts likely, resolutions one array entry and one doc line each; this entry comes last in the
queue, so the merges are sequential. The `--visualizer` wire command's own parsing, value handling,
and nearest-word suggestion (`visualizer_action` in `src/cli/parse.rs`) are unchanged, and no
settings, snapshot, loader, or UI code changes.

**Files touched.** `src/cli/print.rs` (one renderer function), `src/cli/mod.rs`,
`src/cli/parse.rs`, `src/cli/dispatch.rs`, `src/cli/inventory.rs` (one list entry),
`src/cli/tests.rs` (parse and renderer tests), `tests/print_saved_state_diagnostic.rs` (one e2e
test function), `src/cli/help.rs`, README.md, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**

1. Given a settings file whose `visualizer_mode=` line is `scope`, `nostalgia
   --print-visualizer-mode` with that file prints exactly `visualizer scope\n` on stdout, nothing on
   stderr, and exits 0; a file holding `off` or `spectrum` prints `visualizer off\n` or
   `visualizer spectrum\n` the same way. No window opens and no socket is contacted.
2. Given the legacy `visualizer_visible=false` line, the flag prints `visualizer off\n` — what the
   loader maps the line to — and `visualizer_visible=true` prints `visualizer spectrum\n`.
3. Given no settings file (a path nothing writes), the flag prints `visualizer spectrum\n` — the
   default the next launch resumes with — with empty stderr and exit 0. Given a hand-edited
   `visualizer_mode=maybe` line, it prints the same `visualizer spectrum\n` default, exits 0, and
   stderr is not empty: the loader's own report for the unusable line stands.
4. Given any arguments, the flag takes no value: a second argument is reported as an unexpected
   argument naming both the flag and the argument, and exits 2 — the unit-flag rule the other
   print flags share.
5. `nostalgia --print-visualizers` is unchanged: it still prints the three bare words `spectrum`,
   `scope`, `off`, one per line, and reads no file; HELP_TEXT, README.md, and docs/usage.md name
   the two flags apart (accepted words vs the saved mode).
6. The parser arm and its extra-argument refusal, and the renderer's saved-and-`None` outcomes, are
   pinned by tests in src/cli/tests.rs; the binary outcomes by the new case in
   tests/print_saved_state_diagnostic.rs; and `the_parser_and_wire_protocol_name_the_same_commands`
   plus the `src/repo_hygiene/cli_docs.rs` scans pass with the flag named in HELP_TEXT, README.md,
   docs/usage.md, docs/invariants.md, and the `local_only` array.
7. `cargo build --locked` exits 0.

## Done
