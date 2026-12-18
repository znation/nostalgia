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

### Add a `--print-time-display` flag that prints the saved time-display mode and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the one remaining persisted LCD-readout
setting with a remote toggle setter but no query path: the Now Playing
time readout's elapsed/remaining mode. `--time-display`
(`Command::TimeDisplay` → `Message::ToggleTimeDisplay`,
src/ipc/protocol/dispatch.rs) flips `views::TimeDisplay` on the player
(src/ui/handlers/playback.rs `toggle_time_display`); the toggle persists
(`ToggleTimeDisplay` is not in `skips_settings_persist`, src/ui/mod.rs,
so the central save point writes it), the snapshot carries it
(src/ui/player/persist.rs `set_time_display_remaining`), and boot restores
it (persist.rs reads `saved.time_display_remaining()` back into
`player.time_display`). The settings file stores it as the
`time_display=remaining`/`time_display=elapsed` line `Settings::to_text`
always writes (src/settings/text/encode.rs), parsed by `parse_into`
(src/settings/text/mod.rs). Nothing reads it back today. This local-only
flag prints the saved mode without a window, socket contact, or settings
write — the `--print-eq` shape, the family's state-owned flag with
defaults.

**Output decision (settled here; no design question left).** The flag
prints one line — `time display remaining` or `time display elapsed` —
using the file format's own vocabulary words (src/settings/text/encode.rs
and the parse arms in src/settings/text/mod.rs), in the family's
`<setting> <value word>` shape (`eq on`/`eq off` from `eq_state_text`,
src/cli/print.rs). The field `time_display_remaining` is a `bool` that
defaults to `false` (src/settings.rs), i.e. elapsed — the mode the next
launch resumes with (boot starts the player at `TimeDisplay::Elapsed`,
src/ui/player.rs, and persist.rs restores the saved mode over it) — so
the no-settings-file case, a missing `time_display=` line, and an
unusable line all print `time display elapsed`: the `PrintEq` arm
precedent (src/main.rs, "the loader's defaults print the state the next
launch resumes with"), not the `--print-volume` empty case, which prints
nothing when no file is saved while time-display is a state-owned flag
whose default the launch always resumes with. The file stores the two
words; the flag prints them too, so no bool-to-word mapping is invented
here.

**Approach.** One local-only print flag:

1. No new getter: `Settings::time_display_remaining()` already exists
   (src/settings/fields.rs, `#[must_use] pub fn time_display_remaining(&self)
   -> bool`). The flag reads it straight through; src/settings/fields.rs is
   not touched.
2. Pure renderer in src/cli/print.rs beside `eq_state_text`:
   `time_display_state_text` taking `Option<&Settings>` and rendering
   `time display remaining`/`time display elapsed`, with `None` rendering
   `time display elapsed` — the default the next launch resumes with. The
   existing `toggle_state_text` helper is for the family's `on`/`off` pair
   and does not fit a two-word vocabulary; render directly. Pure over the
   loaded value, so the wording is testable without the environment or the
   filesystem. Words only, so no terminal-escape step is needed.
3. Parse: `"--print-time-display" => CliAction::PrintTimeDisplay` in
   src/cli/parse.rs — the plain valueless arm beside
   `"--print-title-format"`/`"--print-skin"`, so the trailing `extra_or`
   guard refuses any trailing token like every other flag. Add the
   `CliAction::PrintTimeDisplay` variant with a doc comment in
   src/cli/mod.rs.
4. Arm in src/main.rs beside the `PrintRepeat`/`PrintShuffle` arms: the
   read-only `settings::file_store::FileStore::load_from_environment()`
   load, print the renderer's text, and exit 0. An unusable
   `time_display=` line keeps the default (`parse_into`'s `_ =>`
   arm reports it and leaves the slot, src/settings/text/mod.rs) and
   carries only the loader's own stderr report; the missing-file case
   prints the default `time display elapsed` like `--print-eq`. No window,
   sign-in, socket contact, or settings write.
5. Inventory and help: add the flag to the `local_only` list in
   src/cli/inventory.rs — it has no wire command (`--time-display` is a
   wire command, the print flag is not), and the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check
   requires the listing — and one line to `HELP_TEXT` in src/cli/help.rs
   beside the `--print-repeat`/`--print-shuffle` lines.
6. Docs: the README Usage print-flags sentence and `docs/usage.md`'s
   print-flag prose — both scanned by `src/repo_hygiene/cli_docs.rs` —
   and `docs/invariants.md` `## Command line` naming the flag and its
   outcome.
7. Tests: pure renderer pins (both words and the `None`-defaults-to-elapsed
   case, pinned on the literal wording) and a parser pin in
   src/cli/tests.rs; binary end-to-end cases in
   tests/print_saved_state_diagnostic.rs — the family's
   stdout/stderr/exit-code contract — whose saved-content file gains a
   `time_display=remaining` line so the flag sees `time display remaining`
   while the no-file case sees the `time display elapsed` default, so a
   swapped or wrong-default renderer fails. The file's `remaining` line
   also pins the file vocabulary against the renderer at the binary level;
   the settings-level round-trip test
   `time_display_round_trips_both_words_and_ignores_unknown_values`
   (src/settings/tests.rs) already pins it inside the loader. That test
   file is also edited by the in-flight `--print-manual-advance` and
   `--print-autoscroll` entries, so anchor on symbol names and rebase.

Note for the implementer: `src/cli/{mod,parse,print,inventory,help}.rs`,
`src/main.rs`, `src/cli/tests.rs`, `README.md`, and `docs/usage.md` are
also edited by the in-flight `--print-manual-advance` and
`--print-autoscroll` entries — anchor edits on the symbol anchors above
and rebase rather than assuming a clean tree. `src/settings/fields.rs` is
NOT touched (the getter already exists).

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/main.rs`, `src/cli/tests.rs`,
`tests/print_saved_state_diagnostic.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-time-display` with a saved `time_display=remaining`
  prints `time display remaining` on one line and exits 0;
  `time_display=elapsed` prints `time display elapsed`.
- With no settings file, or with the `time_display=` line missing, the
  flag prints `time display elapsed` — the default the next launch resumes
  with — and exits 0; the loader's missing-file silence stands, with no
  new stderr promise.
- A hand-edited unusable line (say `time_display=abc`) prints the default
  `time display elapsed`; the loader's own stderr report for the line
  stands.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag contacts no socket, opens no window,
  and writes no settings file.
- The renderer's two-word wording and its `None`-defaults-to-elapsed case
  are pinned by pure tests on the literal words, and the parser arm —
  including the extra-argument refusal — is pinned in src/cli/tests.rs.
- The binary end-to-end cases run the flag against a scratch settings file
  carrying `time_display=remaining` and see `time display remaining` on
  stdout, an empty stderr, and exit 0, and against a missing file see the
  `time display elapsed` default — a renderer that ignores the saved value
  or gets the default backwards fails.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

### Add a `--print-shade` flag that prints the saved window-shade flag and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the main window's shade mode: the one
persisted window-state toggle with remote toggles (`--shade`/
`--unshade` → `Command::Shade`/`Command::Unshade`,
src/ipc/protocol/parse.rs) but no query path. The settings file stores the
main window's shade flag as the `shade=true`/`shade=false` line
`Settings::to_text` always writes (src/settings/text/encode.rs), parsed by
`parse_into` (src/settings/text/mod.rs, whose comment already calls the
malformed case "the default unshaded window"); boot restores it (`shaded()`
getter in src/settings/fields.rs; restore pinned by
`saved_shade_is_restored_on_boot`, src/ui/tests/toggle_persist_tests.rs).
Nothing reads it back today. This local-only flag prints the saved shade
flag without a window, socket contact, or settings write — the
`--print-manual-advance` shape.

**Output decision (settled here; no design question left).** The flag
prints one line — `shade on` or `shade off` — the phrase matching the
`--shade` wire command's own name, de-hyphenated exactly as `--print-
manual-advance` renders `manual advance on`/`manual advance off` from
`--manual-advance`; the state word `on`/`off` is the line's last word, the
same words `eq_state_text` and `repeat_state_text` use. With no settings
loaded — no path resolves, or the file is missing, unreadable, or timed
out — or with the `shade=` line missing or malformed, the line prints
`shade off`, the `shade: false` default the next launch restores (the
`manual_advance_state_text` no-settings shape, because `shade` is a `bool`
the boot restore always applies). The loader's own stderr reports for a
malformed line stand as they are; the flag adds nothing to stderr itself.
An extra argument after the flag is refused the same way `--print-manual-
advance`'s is (the parse.rs zero-argument flag handling).

**Approach.** Mirror `--print-manual-advance` end to end: a new
`CliAction::PrintShade` variant (src/cli/mod.rs), a `"--print-shade"` arm
in the flag match (src/cli/parse.rs), a dispatch arm in src/cli/dispatch.rs
beside `PrintManualAdvance` doing the same read-only
`settings::file_store::FileStore::load_from_environment()` and printing the
rendered text, and a new `pub fn shade_state_text(settings:
Option<&crate::settings::Settings>) -> String` in src/cli/print.rs modeled
on `manual_advance_state_text` (match on `settings` with
`settings.is_some_and(|s| s.shaded())`, else the `shade off` default).
The getter `shaded()` already exists, so src/settings/fields.rs is
untouched.

**Files touched.** src/cli/mod.rs, src/cli/parse.rs, src/cli/dispatch.rs,
src/cli/print.rs, src/cli/help.rs, src/cli/inventory.rs, src/cli/tests.rs,
tests/print_saved_state_diagnostic.rs, README.md, docs/usage.md,
docs/invariants.md.

**Acceptance criteria.**
- `nostalgia --print-shade` against a settings file containing
  `shade=true` prints `shade on\n` on stdout and exits 0; against
  `shade=false` it prints `shade off\n` and exits 0.
- With no settings file, and with a settings file whose `shade=` line is
  missing or malformed, `--print-shade` prints `shade off\n` and exits 0;
  in all three cases stderr carries nothing the flag itself adds (the
  loader's own reports for a malformed line are unchanged behavior).
- `--print-shade extra` is refused as an extra argument, the same
  refusal `--print-manual-advance extra` gets.
- `shade_state_text` has unit tests in src/cli/tests.rs beside
  `manual_advance_state_text_renders_the_saved_flag`: `shade on` for
  `shade=true`, `shade off` for `shade=false`, `shade off` for `None`, and
  `shade off` for a valid file with no `shade=` line — the expected words
  written out literally in the assertions, not derived from the code.
- tests/print_saved_state_diagnostic.rs gains `--print-shade` cases beside
  its `--print-manual-advance` ones: exit 0 with the exact stdout line for
  a saved `true` and a saved `false`, and the `shade off` default with a
  missing file and a malformed file.
- The flag joins the `local_only` list in src/cli/inventory.rs, so
  `the_parser_and_wire_protocol_name_the_same_commands` passes (no wire
  command exists for it, per the test's design).
- HELP_TEXT (src/cli/help.rs), README.md, and docs/usage.md name the flag
  and its outcome, and the `src/repo_hygiene/cli_docs.rs` scans pass; the
  `docs/invariants.md` `## Command line` section names the flag, its
  `shade on`/`shade off` wording, and its default-off cases.
- `cargo build --locked` exits 0.

### Add a `--print-always-on-top` flag that prints the saved always-on-top flag and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the last persisted toggle that has a remote
toggle setter and no readback: always-on-top. `--always-on-top`
(`CliAction::Remote(Command::AlwaysOnTop)`, src/cli/parse.rs) sends the wire
command `always-on-top` (src/ipc/protocol/line.rs and parse.rs), which maps
to `Message::ToggleAlwaysOnTop` (src/ipc/protocol/dispatch.rs); the handler
flips the flag and sets the window level (src/ui/mod.rs dispatches it to
`handlers::window::toggle_always_on_top`). The settings file persists the
toggle — the `always_on_top=` line `Settings::to_text` always writes
(src/settings/text/encode.rs), which the loader parses through `parse_into`
(src/settings/text/mod.rs) and the snapshot restores at boot (pinned by
`saved_always_on_top_is_restored_on_boot` in
src/ui/tests/toggle_persist_tests.rs) — and the central save point persists
it because `ToggleAlwaysOnTop` falls through `skips_settings_persist`'s
`_ => false` arm (src/ui/mod.rs). Nothing reads it back today:
`--now-playing` reports only the playing state, the track label, and the
time readout — the same gap the `--print-manual-advance` entry records for
its toggle. This local-only flag prints the saved state without a window,
socket contact, or settings write — the `--print-repeat`/`--print-shuffle`
shape, the family's state-owned flag with defaults. With it, every
persisted toggle and scalar that has a remote setter has a readback, apart
from the parked window-geometry, shade, panel-visibility, visualizer-mode,
and library-view settings (multi-line shapes or flag-name collisions).

**Output decision (settled here; no design question left).** The flag prints
one line — `always on top on` or `always on top off` — the `on`/`off` words
`toggle_state_text` (src/cli/print.rs) uses for `repeat on`/`shuffle on`,
with the subject spelled out from the wire command's own name
(`--always-on-top`), the way the in-flight `--print-manual-advance` entry
spells `manual advance on` from `--manual-advance`. The subject's trailing
"top" sits immediately before the state word, and the state is always the
line's last word, so the reading is unambiguous to a human or a script; the
awkward doubled word is the family shape applied to a three-word subject,
and it is settled here so the implementer chooses no wording. No settings
file, or a missing or malformed `always_on_top=` line, prints `off`: the
default the next launch resumes with (`always_on_top: false` in
src/settings.rs's default block), which is what `repeat_state_text` and
`eq_state_text` do with no file — not the `--print-title-format` empty
case, which prints nothing because `title_format` is an `Option<String>`
with no default while `always_on_top` is a `bool` the snapshot always
restores. The file stores a Rust boolean (`true`/`false`); the flag prints
the family's `on`/`off` words.

**Approach.** One local-only print flag:

1. Renderer: add `#[must_use] pub fn always_on_top_state_text(settings:
   Option<&crate::settings::Settings>) -> String` to src/cli/print.rs beside
   `shuffle_state_text` — the `repeat_state_text` shape:
   `toggle_state_text("always on top",
   settings.is_some_and(|settings| settings.always_on_top()))`. The getter
   `Settings::always_on_top()` already exists (src/settings/fields.rs), so
   fields.rs is untouched. Pure in the loaded settings — the flag renders
   the loaded settings the way `repeat_state_text` does, with no load step —
   so the wording is testable without touching the environment or the
   filesystem.
2. Action: add the `PrintAlwaysOnTop` variant to the `CliAction` enum in
   src/cli/mod.rs beside `PrintShuffle`, with a doc comment in the family's
   style ("`--print-always-on-top`: print the saved always-on-top toggle —
   `always on top on` or `always on top off` …").
3. Parse: `"--print-always-on-top" => CliAction::PrintAlwaysOnTop` in
   src/cli/parse.rs — the plain valueless arm beside `"--print-repeat"`/
   `"--print-shuffle"`; the `extra_or` guard at the end of `parse` gives the
   extra-argument refusal every valueless flag shares.
4. Inventory: add `"--print-always-on-top"` to the `local_only` list in
   `the_parser_and_wire_protocol_name_the_same_commands` (src/cli/inventory.
   rs) beside `"--print-shuffle"` — a local-only flag with no wire command;
   without it the parser↔wire cross-check fails.
5. Dispatch: the `cli::CliAction::PrintAlwaysOnTop` arm in src/main.rs
   beside `PrintShuffle` — the same read-only
   `settings::file_store::FileStore::load_from_environment()` load as the
   `PrintRepeat` arm, `print!("{}",
   cli::always_on_top_state_text(settings.as_ref()))`, `return Ok(())`. No
   window, sign-in, socket contact, or settings write; the loader's own
   stderr reports stand as they are.
6. Docs: the HELP_TEXT line in src/cli/help.rs beside the `--print-repeat`/
   `--print-shuffle` lines ("Print the saved always-on-top toggle and
   exit"), keeping the file's column alignment; the README.md Usage
   paragraph beside `--print-repeat`/`--print-shuffle`; the docs/usage.md
   flag section beside `--print-repeat`; and docs/invariants.md's
   `## Command line` section plus the local-flag note that names
   `--print-repeat`/`--print-shuffle` name this flag and its outcome.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/main.rs`, `src/cli/tests.rs`,
`tests/print_saved_state_diagnostic.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Coordination.** The in-flight `--print-autoscroll` entry and the pending
`--print-time-display` entry edit the same files. Anchor every edit on the
symbol anchors above — the `shuffle_state_text`/`PrintShuffle`/
`"--print-shuffle"` neighbors — so the merges compose; if those entries land
first, this flag's renderer, parse arm, inventory entry, and help line sit
beside the flags they joined.

**Acceptance criteria.**

- `nostalgia --print-always-on-top` with a saved `always_on_top=true` prints
  `always on top on` on one line and exits 0; `always_on_top=false` prints
  `always on top off`.
- With no settings file, or with the `always_on_top=` line missing, the flag
  prints `always on top off` — the default the next launch resumes with —
  and exits 0; the loader's missing-file silence stands, with no new stderr
  promise.
- A hand-edited unusable line (say `always_on_top=abc`) prints the default
  `always on top off`; the loader's own stderr report for the line stands.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports; the flag contacts no socket, opens no window, and
  writes no settings file.
- The renderer's `on`/`off` wording and its `None`-defaults-to-`off` case
  are pinned by pure tests beside
  `repeat_state_text_renders_the_saved_toggle_and_the_default` in
  src/cli/tests.rs, and the parser arm — including the extra-argument
  refusal — is pinned there too.
- The binary end-to-end cases extend tests/print_saved_state_diagnostic.rs
  following the `--print-repeat` cases: a scratch settings file carrying
  `always_on_top=true` sees `always on top on` on stdout, an empty stderr,
  and exit 0, and a missing file sees the `always on top off` default — a
  renderer that ignores the saved value or gets the default backwards fails.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names the flag and its outcome.
- `cargo build --locked` exits 0.

## Done
