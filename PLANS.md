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

### Add `--print-volume` and `--print-balance` flags that print the saved volume and saved balance and exit (planned 2026-12-17 by the plan role)

**Goal.** Finish readback for the last two saved scalars that have a valued
setter command but no CLI readback: the mixer level — written by
`--volume <0-100>` (`Command::Volume(u8)` → `Message::SetVolume`,
src/ipc/protocol/dispatch.rs) and the volume slider, stored as the file's
`volume=` line — and the stereo balance — written by `--balance <0-100>`
(`Command::Balance(u8)` → `Message::BalanceChange`, the same file shape) and
the balance slider. These two local-only flags print the saved level without
a window, socket contact, or settings write, the `--print-fade-out` /
`--print-output-device` entry's shape. With the in-flight pair and the merged
`--print-title-format`/`--print-skin` entry, every saved scalar with a valued
setter command then has a readback flag.

**Vocabulary decision (settled here; no design question left).** The file
stores the mixer values as the state's clamped fractions — `volume` in
`0.0..=1.0` (default `0.5`), `balance` in `-1.0..=1.0` (default `0.0`,
center), both written on every save
(`src/settings/text/encode.rs`), while the setter commands' vocabulary is the
0–100 whole-number level (`src/ipc/protocol/dispatch.rs`: volume is
`level / 100.0`, balance is `level / 50.0 - 1.0`). The flags print the saved
level in the **same 0–100 vocabulary the setters accept** — the exact inverse
of those dispatch mappings, rounded to the nearest whole level — so a
readback round-trips through `--volume`/`--balance`: the level
`--volume 73` stored prints back as `73`. The raw fraction is not printed:
it belongs to the file's internal shape, and the setter vocabulary is what a
user scripting the CLI already works in.

**Approach.** Two local-only print flags:

1. `--print-volume`: the read-only
   `settings::file_store::FileStore::load_from_environment()` load the
   `PrintTitleFormat` arm in `src/main.rs` uses, then print the loaded
   `volume` as a 0–100 level plus one newline. Add
   `#[must_use] pub fn volume(&self) -> f32` and
   `#[must_use] pub fn balance(&self) -> f32` accessors to the
   `impl Settings` block in `src/settings/fields.rs` beside `fade_out_secs()`
   — the fields are private today and have no getters. The loader always
   yields a finite fraction when a file loads — a malformed `volume=` line is
   rejected by `parse_number_into` (src/settings/text/mod.rs) with the
   loader's own stderr report and falls back to the default half volume — so
   the flag always prints a number when a file loads and has no
   empty-but-loaded case.
2. `--print-balance`: the same read-only load; the same shape, with the
   balance's center printing `50`.
3. Pure renderers in `src/cli/mod.rs` beside `saved_setting_value_text`:
   one level renderer taking the loaded fraction and the dispatch mapping's
   scale (×100 for volume, (x + 1.0) × 50 for balance), clamping through the
   same `clamp_volume`/`clamp_balance` the player applies at restore
   (`src/state.rs`) so a hand-edited out-of-range line prints the level the
   player would actually hold, then rounding to the nearest whole level and
   formatting with one newline. The rendered text is decimal digits only, so
   no terminal-escape step is needed (unlike the string-valued flags). The
   renderer stays pure over the loaded values, so the wording is testable
   without touching the environment or the filesystem.
4. Parse: `"--print-volume" => CliAction::PrintVolume` and
   `"--print-balance" => CliAction::PrintBalance` in `src/cli/parse.rs` —
   the plain valueless arms beside `"--print-title-format"`, so the trailing
   `extra_or` guard refuses any trailing token as an extra argument like
   every other flag. Add the two `CliAction` variants in `src/cli/mod.rs`.
5. Inventory and help: add both flags to the `local_only` list in
   `src/cli/inventory.rs` (neither has a wire command; the
   `the_parser_and_wire_protocol_name_the_same_commands` cross-check requires
   the listing), and one line each to `HELP_TEXT` in `src/cli/help.rs` beside
   the `--print-title-format`/`--print-skin` lines.
6. Arms in `src/main.rs` beside the `PrintTitleFormat`/`PrintSkin` arms:
   `Some`/loaded prints the renderer's text and exits 0; the `None` load
   prints nothing and exits 0 — the family's empty case, not the
   `--print-list` exit-2 refusal. No window, sign-in, socket contact, or
   settings write.
7. Docs: the README Usage print-flags sentence and `docs/usage.md`'s
   print-flag prose — both scanned by `src/repo_hygiene/cli_docs.rs` — and
   `docs/invariants.md` `## Command line` naming both flags and their
   outcomes.

Note for the implementer: `src/cli/{mod,parse,inventory,help}.rs`,
`src/main.rs`, `README.md`, and `docs/usage.md` are also edited by the
in-flight `--print-fade-out`/`--print-output-device` and `--set-key`
entries — anchor edits on the symbol anchors above and rebase rather than
assuming a clean tree.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/inventory.rs`,
`src/cli/help.rs`, `src/main.rs`, `src/settings/fields.rs`, `src/cli/tests.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- `nostalgia --print-volume` with a saved `volume=0.73` prints `73` on one
  line and exits 0 — the same level `--volume 73` sets; the round-trip holds
  for every whole level 0–100 the setter accepts.
- `nostalgia --print-balance` with a saved `balance=0` prints `50` (center);
  `balance=-1` prints `0`; `balance=1` prints `100`; a level set by
  `--balance <n>` prints back as `n`.
- A slider-set fraction prints the nearest whole level in the 0–100
  vocabulary (a saved `volume=0.256` prints `26`; a saved `balance=0.3`
  prints `65`).
- A hand-edited out-of-range line prints the level the player would hold at
  restore, inside the vocabulary: `volume=5` prints `100`, `volume=-2`
  prints `0`, `balance=-2` prints `0`, `balance=3` prints `100` — the same
  clamping `AppState::set_volume`/`set_balance` apply
  (`clamp_volume`/`clamp_balance`, src/state.rs).
- With no settings file, no `volume=`/`balance=` line, or an unusable line
  (say `volume=abc`), the flag prints the level the next launch restores —
  `50` for both defaults — and the loader's own stderr reports for the
  malformed line stand; no new stderr promise beyond the missing-file case.
- With no settings file the flags print nothing and exit 0 — the family's
  empty case, like `--print-title-format`.
- A trailing token after either flag is the extra-argument error every other
  valueless flag reports; neither flag contacts the socket, opens a window,
  or writes the settings file.
- The renderer's rounding and clamping are pinned by pure tests over loaded
  values, with expectations derived from the dispatch mappings above — not
  from the renderer's own output.
- HELP_TEXT, README.md, and docs/usage.md name both flags, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; the `docs/invariants.md`
  `## Command line` section names both flags and their outcomes.
- `cargo build --locked` exits 0.

## Done
