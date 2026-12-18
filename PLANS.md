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

### Add a `--print-playlist-window` flag that prints the saved playlist-window open flag and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the playlist editor window's open state —
the persisted boolean the `--playlist-window` wire command toggles
(`Command::PlaylistWindow` → `Message::TogglePlaylistWindow`,
src/ipc/protocol/dispatch.rs). The toggle persists (the snapshot carries
`playlist_window_visible` — src/ui/player/persist.rs
`set_playlist_window_visible`), boot restores it (`adopt_saved_settings`
reads `saved.playlist_window_visible()` back into the player,
src/ui/player/persist.rs, and `restore_playlist_window` —
src/ui/handlers/window/playlist.rs — reopens the window before the first
update only when the saved value says so), and the settings file stores it
as the `playlist_window_visible=true`/`false` line `Settings::to_text`
always writes (src/settings/text/encode.rs), parsed by `parse_into`
(src/settings/text/mod.rs). Nothing reads it back today. This local-only
flag prints the saved state without a window, socket contact, or settings
write — the `--print-manual-advance` shape, the family's state-owned flag
with defaults.

**Output decision (settled here; no design question left open).** The flag
prints one line — `playlist window on` or `playlist window off` — through
the family's existing `toggle_state_text` helper (src/cli/print.rs), in the
`<setting> <value word>` shape with the `on`/`off` words every bool flag in
the family uses (`eq on`/`eq off`, `manual advance on`/`off`). The field
`playlist_window_visible` is a `bool` that defaults to `false`
(src/settings.rs), i.e. closed — the state the next launch resumes with,
because `adopt_saved_settings` applies the saved value over the player's
field and the boot restore reopens the window only when the saved line says
so — so the no-settings-file case, a missing `playlist_window_visible=`
line, and an unusable line all print `playlist window off`: the
`PrintManualAdvance` arm precedent (src/cli/dispatch.rs, "the `--print-eq`
no-file shape, not the family's empty case"), not the `--print-volume`
empty case, which prints nothing when no file is saved while
playlist-window-visible is a state-owned boolean the boot restore always
applies. The file stores the boolean; the flag prints the `on`/`off` words,
exactly as `--print-manual-advance` prints `on`/`off` for
`manual_advance=true`/`false` — no bool-to-word mapping is invented here.

**Approach.** One local-only print flag:

1. No new getter: `Settings::playlist_window_visible()` already exists
   (src/settings/fields.rs, `#[must_use] pub fn playlist_window_visible(&self)
   -> bool`). The flag reads it straight through; src/settings/fields.rs is
   not touched.
2. Pure renderer in src/cli/print.rs beside `manual_advance_state_text`:
   `playlist_window_state_text` taking `Option<&Settings>` and rendering
   `playlist window on`/`playlist window off` through the existing
   `toggle_state_text` helper, with `None` rendering `playlist window off` —
   the default the next launch resumes with. Pure over the loaded value, so
   the wording is testable without the environment or the filesystem. Words
   only, so no terminal-escape step is needed.
3. Parse: `"--print-playlist-window" => CliAction::PrintPlaylistWindow` in
   src/cli/parse.rs — the plain valueless arm beside
   `"--print-manual-advance"`, so the trailing `extra_or` guard refuses any
   trailing token like every other flag. Add the
   `CliAction::PrintPlaylistWindow` variant with a doc comment in
   src/cli/mod.rs.
4. Arm in src/cli/dispatch.rs beside the `PrintManualAdvance` arm: the
   read-only `settings::file_store::FileStore::load_from_environment()`
   load, print the renderer's text, and exit 0. An unusable
   `playlist_window_visible=` line keeps the default (`parse_into`'s `_ =>`
   arm reports it and leaves the slot, src/settings/text/mod.rs) and carries
   only the loader's own stderr report; the missing-file case prints the
   default `playlist window off` like `--print-manual-advance`. No window,
   sign-in, socket contact, or settings write.
5. Inventory and help: add the flag to the `local_only` list in
   src/cli/inventory.rs — it has no wire command (`--playlist-window` is a
   wire command, the print flag is not), and the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check
   requires the listing — and one line to `HELP_TEXT` in src/cli/help.rs
   beside the `--print-manual-advance` line.
6. Docs: the README Usage print-flags sentence and `docs/usage.md`'s
   print-flag prose — a paragraph beside the `--print-manual-advance` one,
   phrased as the state the `--playlist-window` command toggles — both
   scanned by `src/repo_hygiene/cli_docs.rs` — and `docs/invariants.md`
   `## Command line` naming the flag and its outcome.
7. Tests: pure renderer pins in src/cli/tests.rs beside
   `manual_advance_state_text_renders_the_saved_flag` (both words, the
   `None`-defaults-to-off case, and the default-`Settings` and
   malformed-line cases, pinned on the literal wording) and a parser pin;
   binary end-to-end cases in tests/print_saved_state_diagnostic.rs beside
   `the_manual_advance_printer_prints_the_saved_flag_on_stdout_and_exit_0` —
   the family's stdout/stderr/exit-code contract — whose saved-content file
   gains a `playlist_window_visible=true` line so the flag sees
   `playlist window on` while the no-file case sees the
   `playlist window off` default, so a swapped or wrong-default renderer
   fails. The file's boolean line also pins the file vocabulary against the
   renderer at the binary level; the settings-level round-trip test
   `playlist_window_state_round_trips_and_ignores_malformed_values`
   (src/settings/tests/window_state.rs) already pins it inside the loader.
   That test file is also edited by the in-flight entries, so anchor on
   symbol names and rebase.

Note for the implementer: `src/cli/{mod,parse,print,inventory,help}.rs`,
`src/cli/dispatch.rs`, `src/cli/tests.rs`, `README.md`,
`tests/print_saved_state_diagnostic.rs`, and `docs/usage.md` are also edited
by the in-flight `--print-time-display`, `--print-always-on-top`, and
`--print-shade` entries — anchor edits on the symbol anchors above and
rebase rather than assuming a clean tree. `src/settings/fields.rs` is NOT
touched (the getter already exists).

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/cli/dispatch.rs`,
`src/cli/tests.rs`, `tests/print_saved_state_diagnostic.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-playlist-window` with a saved
  `playlist_window_visible=true` prints `playlist window on` on one line and
  exits 0; `playlist_window_visible=false` prints `playlist window off`.
- With no settings file, or with the `playlist_window_visible=` line
  missing, the flag prints `playlist window off` — the default the next
  launch resumes with — and exits 0; the loader's missing-file silence
  stands, with no new stderr promise.
- A hand-edited unusable line (say `playlist_window_visible=abc`) prints
  the default `playlist window off`; the loader's own stderr report for the
  line stands.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag contacts no socket, opens no window, and
  writes no settings file.
- The renderer's two-word wording and its `None`-defaults-to-off case are
  pinned by pure tests on the literal words, and the parser arm — including
  the extra-argument refusal — is pinned in src/cli/tests.rs.
- The binary end-to-end cases run the flag against a scratch settings file
  carrying `playlist_window_visible=true` and see `playlist window on` on
  stdout, an empty stderr, and exit 0, and against a missing file see the
  `playlist window off` default — a renderer that ignores the saved value or
  gets the default backwards fails.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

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

### Add a `--print-visualization-window` flag that prints the saved visualization-window open flag and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the visualization window's open flag: the
persisted toggle the `--visualization-window` wire command flips and no
readback flag prints. `--visualization-window`
(`CliAction::Remote(Command::VisualizationWindow)`, src/cli/parse.rs) sends
the wire word `visualization-window` (src/ipc/protocol/line.rs), which maps
to `Message::ToggleVisualizationWindow` (src/ipc/protocol/dispatch.rs);
src/ui/mod.rs dispatches it to
`handlers::window::toggle_visualization_window`. The player owns the saved
flag: it copies its open-window state onto the snapshot before saving
(`snapshot.set_visualization_window_visible(self.visualization_window.is_some())`
in src/ui/player/persist.rs), and boot reopens the window from the loaded
flag via `handlers::window::restore_visualization_window` (called from
src/ui/mod.rs boot; pinned by
`restore_visualization_window_opens_only_when_saved_visible` in
src/ui/tests/visualization_window_tests.rs). The file round-trip is pinned
by `visualization_window_round_trips_and_ignores_malformed_values` in
src/settings/tests/window_state.rs. Nothing reads the flag back today —
the same gap `--print-manual-advance` recorded for its toggle. This
local-only flag prints the saved state without a window, socket contact,
or settings write — the `--print-manual-advance` shape.

**Output decision (settled here; no design question left).** The flag prints
one line — `visualization window on` or `visualization window off` — the
`manual_advance_state_text` shape in src/cli/print.rs: a match on the loaded
settings returning `"visualization window on\n"` / `"visualization window
off\n"`. The subject is spelled out from the wire command's own name
(`--visualization-window`), the way `manual advance` comes from
`--manual-advance`. No settings file, or a missing or malformed
`visualization_window_visible=` line, prints `visualization window off`: the
default the next launch resumes with (`visualization_window_visible: false`
in src/settings.rs's default block), which is what `manual_advance_state_text`
does with no file — not the `--print-title-format` empty case, which prints
nothing because `title_format` is an `Option<String>` with no default while
this is a `bool` the player's save always writes (src/settings/text/encode.rs
writes the `visualization_window_visible=` line unconditionally). The file
stores a Rust boolean (`true`/`false`); the flag prints the family's
`on`/`off` words.

**Approach.** One local-only print flag:

1. Renderer: add `#[must_use] pub fn visualization_window_state_text(
   settings: Option<&crate::settings::Settings>) -> String` to src/cli/print.rs
   beside `manual_advance_state_text` — the `manual_advance_state_text`
   shape: a match returning `"visualization window on\n"` when the loaded
   settings' `visualization_window_visible()` is true, `"visualization window
   off\n"` otherwise (the `None` case falls to the same `off` arm). The
   getter `Settings::visualization_window_visible()` already exists
   (src/settings/fields.rs), so fields.rs is untouched. Pure in the loaded
   settings — no load step — so the wording is testable without touching
   the environment or the filesystem.
2. Action: add the `PrintVisualizationWindow` variant to the `CliAction`
   enum in src/cli/mod.rs beside `PrintAutoscroll`, with a doc comment in
   the family's style ("`--print-visualization-window`: print the saved
   visualization-window open flag — `visualization window on` or
   `visualization window off` …").
3. Parse: `"--print-visualization-window" => CliAction::PrintVisualizationWindow`
   in src/cli/parse.rs — the plain valueless arm beside `"--print-autoscroll"`;
   the `extra_or` guard at the end of `parse` gives the extra-argument
   refusal every valueless flag shares.
4. Inventory: add `"--print-visualization-window"` to the `local_only` list
   in `the_parser_and_wire_protocol_name_the_same_commands` (src/cli/inventory.rs)
   beside `"--print-manual-advance"` — the print flag itself has no wire
   command (the `--visualization-window` toggle is a different string);
   without the inventory entry the parser↔wire cross-check fails.
5. Dispatch: the `cli::CliAction::PrintVisualizationWindow` arm in
   src/cli/dispatch.rs beside `PrintManualAdvance` — the same read-only
   `settings::file_store::FileStore::load_from_environment()` load, `print!("{}",
   cli::visualization_window_state_text(settings.as_ref()))`, `return
   Ok(())`. No window, sign-in, socket contact, or settings write; the
   loader's own stderr reports stand as they are.
6. Docs: the HELP_TEXT line in src/cli/help.rs beside the `--print-manual-advance`
   line ("Print the saved visualization-window open flag and exit"), keeping
   the file's column alignment; the README.md Usage paragraph beside
   `--print-manual-advance`; the docs/usage.md flag section beside the
   `--print-manual-advance` paragraph; and docs/invariants.md's
   `## Command line` section plus its local-flag note (the
   "The local `--print-manual-advance` flag …" style) naming this flag and
   its outcome.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/cli/dispatch.rs`,
`src/cli/tests.rs`, `tests/print_saved_state_diagnostic.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Coordination.** The pending `--print-shade` and `--print-playlist-window`
entries and the in-flight `--print-always-on-top` entry edit the same files
(the `src/cli/*` family and the docs). Anchor every edit on the symbol
anchors above — the `manual_advance_state_text`/`PrintManualAdvance`/
`"--print-manual-advance"` neighbors — so the merges compose; if those
entries land first, this flag's renderer, parse arm, inventory entry, and
help line sit beside the flags they joined.

**Acceptance criteria.**

- `nostalgia --print-visualization-window` with a saved
  `visualization_window_visible=true` prints `visualization window on` on
  one line and exits 0; `visualization_window_visible=false` prints
  `visualization window off`.
- With no settings file, or with the `visualization_window_visible=` line
  missing, the flag prints `visualization window off` — the default the
  next launch resumes with — and exits 0; the loader's missing-file silence
  stands, with no new stderr promise.
- A hand-edited unusable line (say `visualization_window_visible=abc`)
  prints the default `visualization window off`; the loader's own stderr
  report for the line stands.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag contacts no socket, opens no window, and
  writes no settings file.
- The renderer's `on`/`off` wording and its `None`-defaults-to-`off` case
  are pinned by pure tests beside `manual_advance_state_text`'s tests in
  src/cli/tests.rs, and the parser arm — including the extra-argument
  refusal — is pinned there too.
- The binary end-to-end cases extend tests/print_saved_state_diagnostic.rs
  following the `--print-manual-advance` cases: a scratch settings file
  carrying `visualization_window_visible=true` sees `visualization window
  on` on stdout, an empty stderr, and exit 0, and a missing file sees the
  `visualization window off` default — a renderer that ignores the saved
  value or gets the default backwards fails.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

## Done
