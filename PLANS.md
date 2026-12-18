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

### Add a `--print-signed-in` flag that prints whether a MusicKit sign-in is saved and exit (planned 2026-12-18 by the plan role)

**Goal.** Complete the saved-state readback family. Every field the settings file
persists has a `--print-*` flag except the saved `MusicKit` sign-in token
(`music_kit_user_token=`, held as a `Secret` in src/settings/secret.rs). Today the
only way to answer "is a sign-in saved?" without opening the GUI is to read the
settings file directly — which carries the bearer credential in plaintext — so the
diagnostic exposes the secret. `nostalgia --print-signed-in` prints `signed in` or
`not signed in` on one line and exits 0, never showing the token or any part of it.
It is the first thing to check when the library unexpectedly falls back to the sample
library, and a safe readback for scripts.

**Approach.**
1. src/cli/mod.rs: a `PrintSignedIn` variant at the end of the print-variant group,
   with a family-style doc comment.
2. src/cli/parse.rs: `"--print-signed-in" => CliAction::PrintSignedIn` after the last
   print arm; the extra-argument guard keeps a trailing token an extra-argument report.
3. src/cli/print.rs: a `sign_in_state_text(settings: Option<&crate::settings::Settings>) -> String`
   renderer beside `repeat_state_text`, printing `signed in\n` when
   `settings.is_some_and(|s| s.music_kit_user_token().is_some())` and `not signed in\n`
   otherwise — including the no-file case, which prints `not signed in` because the
   default snapshot holds no token, mirroring `repeat_state_text`'s no-file shape.
   A custom renderer, not `toggle_state_text`: the family's `<subject> on/off` wording
   reads wrong for a sign-in, and the two fixed lines are the whole contract. The body
   reads the token only through the public `Settings::music_kit_user_token()` accessor
   (src/settings/fields.rs) as an `Option<&str>` presence check — never
   `Secret::as_deref`/`as_ref` — so the token bytes cannot reach stdout or any
   formatting path.
4. src/cli/dispatch.rs: a `cli::CliAction::PrintSignedIn =>
   print_saved_settings(cli::sign_in_state_text)` arm after the `PrintRepeat`/`PrintShuffle`
   arms, modeled on them exactly: the settings load through
   `FileStore::load_from_environment()` (the loader's existing stderr reports unchanged —
   silent for a missing file), the text to stdout, exit 0 before sign-in, any window, or
   any socket contact. No settings write.
5. src/cli/inventory.rs: `"--print-signed-in"` in `accepted()` and in the `local_only`
   list inside `the_parser_and_wire_protocol_name_the_same_commands` — every other
   `--print-*` flag is local-only, and without this the parser↔wire cross-check fails.
6. src/cli/help.rs: a `HELP_TEXT` line in the same column as the other print flags.
7. Docs in the same commit: README.md's Usage print-flag list, docs/usage.md's
   print-flag section (a paragraph beside `--print-repeat`'s, naming the no-token
   default and stating the token itself is never printed), and docs/invariants.md —
   add the flag to the `## Command line` local-only exclusion enumeration and describe
   the outcome in its print-flag history, mirroring the `--print-shade` and
   `--print-visualizer-mode` addition sentences.
8. Tests in src/cli/tests.rs mirroring the `--print-repeat` precedent (in-process; the
   end-to-end saved-scalar diagnostic file is for value scalars and stays untouched):
   a parser test (`run(&["--print-signed-in"])` is `CliAction::PrintSignedIn`; a trailing
   token exits 2 with the family's extra-argument error), renderer tests for the token
   set (via `Settings::set_music_kit_user_token`), the no-token default, and `None`,
   and a redaction pin: with a fixture settings file whose token line carries a
   distinctive value, the rendered text is exactly one of the two fixed lines and
   contains no substring of the token value.

**Files touched.** src/cli/mod.rs, src/cli/parse.rs, src/cli/print.rs,
src/cli/dispatch.rs, src/cli/inventory.rs, src/cli/help.rs, src/cli/tests.rs,
README.md, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**
- With a settings file whose `music_kit_user_token=` line holds a non-empty value,
  `nostalgia --print-signed-in` prints exactly `signed in` on stdout, one line, and
  exits 0.
- With no `music_kit_user_token=` line — a file of other keys, or a token-less file —
  it prints exactly `not signed in` and exits 0.
- With no usable settings file (no path resolves, the file is missing, unreadable, or
  malformed), it prints exactly `not signed in`, exits 0, and stderr carries only the
  loader's existing reports — a missing file stays silent, a damaged file reports as it
  does for every other flag; the renderer adds no stderr behavior of its own.
- In no case does stdout contain the saved token or any substring of it: the only
  possible outputs are the two fixed lines. The renderer sees the token only as an
  `Option<&str>` presence check through the public accessor, and `Secret`'s `Debug`
  stays redacted, so even a failing assertion cannot leak it.
- `--print-signed-in extra` prints the family's extra-argument usage error and exit 2.
- `the_parser_and_wire_protocol_name_the_same_commands` stays green with the flag in
  the local-only list: the flag names no wire command, like every other `--print-*`
  flag.
- `nostalgia --help` lists the flag with its description in the same column as the
  other print flags; README.md and docs/usage.md name it; the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's local-only
  enumeration and print-flag history name the flag and its outcome.
- `cargo build --locked` exits 0.

## Done
